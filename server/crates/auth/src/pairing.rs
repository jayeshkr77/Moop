use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use moop_core::browser::{
    ApprovedBrowser, BrowserAdmin, BrowserGate, BrowserId, BrowserStore, PairingError,
    PairingStatus, PairingTicket, PendingBrowser, StoredBrowser,
};
use sha2::{Digest, Sha256};
use tokio::sync::{broadcast, watch};

const MAX_PENDING: usize = 4;
const PENDING_LIFETIME: Duration = Duration::from_secs(180);
const MAX_LABEL_CHARS: usize = 60;

struct Request {
    browser: PendingBrowser,
    ticket_hash: String,
    created: Instant,
    approved: bool,
}

struct State {
    requests: Vec<Request>,
    approved: Vec<StoredBrowser>,
}

/// Implements both sides of approval over one shared list of browsers.
pub struct Pairing<S> {
    store: S,
    state: Mutex<State>,
    changes: watch::Sender<u64>,
    revocations: broadcast::Sender<BrowserId>,
}

impl<S: BrowserStore> Pairing<S> {
    pub fn new(store: S) -> std::io::Result<Self> {
        let approved = store.load()?;
        Ok(Self {
            store,
            state: Mutex::new(State { requests: Vec::new(), approved }),
            changes: watch::Sender::new(0),
            revocations: broadcast::Sender::new(16),
        })
    }

    /// Locks the state with expired requests already dropped.
    fn state(&self) -> MutexGuard<'_, State> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let before = state.requests.len();
        state.requests.retain(|r| r.created.elapsed() < PENDING_LIFETIME);
        if state.requests.len() != before {
            self.changed();
        }
        state
    }

    fn changed(&self) {
        self.changes.send_modify(|n| *n = n.wrapping_add(1));
    }
}

impl<S: BrowserStore> BrowserGate for Pairing<S> {
    fn request(&self, label: &str) -> Result<PairingTicket, PairingError> {
        let mut state = self.state();
        if state.requests.len() >= MAX_PENDING {
            return Err(PairingError::TooMany);
        }
        let ticket = random_hex::<32>();
        let code = loop {
            let code = random_code();
            if state.requests.iter().all(|r| r.browser.code != code) {
                break code;
            }
        };
        state.requests.push(Request {
            browser: PendingBrowser {
                id: BrowserId(random_hex::<8>()),
                code: code.clone(),
                label: label.chars().filter(|c| !c.is_control()).take(MAX_LABEL_CHARS).collect(),
            },
            ticket_hash: hash(&ticket),
            created: Instant::now(),
            approved: false,
        });
        drop(state);
        self.changed();
        Ok(PairingTicket { ticket, code })
    }

    fn status(&self, ticket: &str) -> Result<PairingStatus, PairingError> {
        let ticket_hash = hash(ticket);
        let mut state = self.state();
        let Some(index) = state.requests.iter().position(|r| r.ticket_hash == ticket_hash) else {
            return Ok(PairingStatus::Closed);
        };
        if !state.requests[index].approved {
            return Ok(PairingStatus::Pending);
        }

        // Access starts only when the browser collects its token, so an abandoned
        // request never leaves an entry behind.
        let token = random_hex::<32>();
        let request = &state.requests[index].browser;
        let mut approved = state.approved.clone();
        approved.push(StoredBrowser {
            browser: ApprovedBrowser {
                id: request.id.clone(),
                label: request.label.clone(),
                approved_at: unix_time(),
            },
            token_hash: hash(&token),
        });
        self.store.save(&approved)?;
        state.requests.remove(index);
        state.approved = approved;
        drop(state);
        self.changed();
        Ok(PairingStatus::Approved { token })
    }

    fn authenticate(&self, token: &str) -> Option<BrowserId> {
        let token_hash = hash(token);
        let state = self.state();
        state.approved.iter().find(|b| b.token_hash == token_hash).map(|b| b.browser.id.clone())
    }

    fn is_approved(&self, id: &BrowserId) -> bool {
        self.state().approved.iter().any(|b| b.browser.id == *id)
    }

    fn revocations(&self) -> broadcast::Receiver<BrowserId> {
        self.revocations.subscribe()
    }
}

impl<S: BrowserStore> BrowserAdmin for Pairing<S> {
    fn pending(&self) -> Vec<PendingBrowser> {
        self.state().requests.iter().filter(|r| !r.approved).map(|r| r.browser.clone()).collect()
    }

    fn approved(&self) -> Vec<ApprovedBrowser> {
        self.state().approved.iter().map(|b| b.browser.clone()).collect()
    }

    fn approve(&self, id: &BrowserId) {
        if let Some(request) = self.state().requests.iter_mut().find(|r| r.browser.id == *id) {
            request.approved = true;
        }
        self.changed();
    }

    fn deny(&self, id: &BrowserId) {
        self.state().requests.retain(|r| r.browser.id != *id);
        self.changed();
    }

    fn revoke(&self, id: &BrowserId) -> Result<(), PairingError> {
        let mut state = self.state();
        // Withdraw access before saving: a full disk must not keep a browser connected.
        state.approved.retain(|b| b.browser.id != *id);
        let saved = self.store.save(&state.approved);
        drop(state);
        let _ = self.revocations.send(id.clone());
        self.changed();
        Ok(saved?)
    }

    fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }
}

fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).expect("the operating system provides randomness");
    bytes
}

fn random_hex<const N: usize>() -> String {
    hex(&random::<N>())
}

/// Six digits. Modulo bias over 64 bits is negligible.
fn random_code() -> String {
    format!("{:06}", u64::from_le_bytes(random::<8>()) % 1_000_000)
}

fn hash(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unix_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileBrowserStore;

    fn pairing(dir: &tempfile::TempDir) -> Pairing<FileBrowserStore> {
        Pairing::new(FileBrowserStore::new(dir.path().join("browsers.json"))).unwrap()
    }

    fn first_pending(p: &Pairing<FileBrowserStore>) -> BrowserId {
        p.pending()[0].id.clone()
    }

    fn connect(p: &Pairing<FileBrowserStore>) -> (BrowserId, String) {
        let ticket = p.request("Chrome").unwrap();
        let id = first_pending(p);
        p.approve(&id);
        match p.status(&ticket.ticket).unwrap() {
            PairingStatus::Approved { token } => (id, token),
            other => panic!("expected approval, got {other:?}"),
        }
    }

    #[test]
    fn waits_until_the_phone_approves() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        let ticket = p.request("Chrome").unwrap();
        assert_eq!(p.status(&ticket.ticket).unwrap(), PairingStatus::Pending);
        assert_eq!(p.pending()[0].code, ticket.code);
        assert_eq!(ticket.code.len(), 6);
    }

    #[test]
    fn token_is_handed_out_once_and_works() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        let ticket = p.request("Chrome").unwrap();
        let id = first_pending(&p);
        p.approve(&id);
        let PairingStatus::Approved { token } = p.status(&ticket.ticket).unwrap() else { panic!() };
        assert_eq!(p.status(&ticket.ticket).unwrap(), PairingStatus::Closed);
        assert_eq!(p.authenticate(&token), Some(id));
        assert_eq!(p.authenticate("wrong"), None);
    }

    #[test]
    fn the_displayed_code_is_not_a_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        let ticket = p.request("Chrome").unwrap();
        p.approve(&first_pending(&p));
        assert_eq!(p.status(&ticket.code).unwrap(), PairingStatus::Closed);
    }

    #[test]
    fn denied_requests_get_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        let ticket = p.request("Chrome").unwrap();
        p.deny(&first_pending(&p));
        assert_eq!(p.status(&ticket.ticket).unwrap(), PairingStatus::Closed);
        assert!(p.approved().is_empty());
    }

    #[test]
    fn revoking_ends_access_and_announces_it() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        let (id, token) = connect(&p);
        let mut revocations = p.revocations();
        p.revoke(&id).unwrap();
        assert_eq!(p.authenticate(&token), None);
        assert!(!p.is_approved(&id));
        assert_eq!(revocations.try_recv().unwrap(), id);
    }

    #[test]
    fn approvals_survive_a_restart_without_storing_the_token() {
        let dir = tempfile::tempdir().unwrap();
        let (id, token) = connect(&pairing(&dir));
        let saved = std::fs::read_to_string(dir.path().join("browsers.json")).unwrap();
        assert!(!saved.contains(&token));
        assert_eq!(pairing(&dir).authenticate(&token), Some(id));
    }

    #[test]
    fn waiting_browsers_are_limited() {
        let dir = tempfile::tempdir().unwrap();
        let p = pairing(&dir);
        for _ in 0..MAX_PENDING {
            p.request("Chrome").unwrap();
        }
        assert!(matches!(p.request("Chrome"), Err(PairingError::TooMany)));
    }
}
