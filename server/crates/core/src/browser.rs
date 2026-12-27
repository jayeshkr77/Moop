use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, watch};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BrowserId(pub String);

/// A browser waiting for a decision on the phone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PendingBrowser {
    pub id: BrowserId,
    pub code: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovedBrowser {
    pub id: BrowserId,
    pub label: String,
    /// Seconds since the Unix epoch.
    pub approved_at: u64,
}

/// What a browser receives when it asks to connect. `ticket` is secret, `code` is shown.
#[derive(Clone, Debug, Serialize)]
pub struct PairingTicket {
    pub ticket: String,
    pub code: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PairingStatus {
    Pending,
    /// Returned exactly once, with the token the browser must keep.
    Approved {
        token: String,
    },
    /// Denied, expired or never existed. Deliberately indistinguishable.
    Closed,
}

#[derive(Debug, thiserror::Error)]
pub enum PairingError {
    #[error("too many browsers are waiting for approval")]
    TooMany,
    #[error("could not save approved browsers: {0}")]
    Store(#[from] std::io::Error),
}

/// The network-facing side: ask for access, then prove it.
pub trait BrowserGate: Send + Sync {
    fn request(&self, label: &str) -> Result<PairingTicket, PairingError>;
    fn status(&self, ticket: &str) -> Result<PairingStatus, PairingError>;
    fn authenticate(&self, token: &str) -> Option<BrowserId>;
    fn is_approved(&self, id: &BrowserId) -> bool;
    /// Emits browsers whose access was withdrawn, so open connections can be cut.
    fn revocations(&self) -> broadcast::Receiver<BrowserId>;
}

/// The phone-facing side: decide who gets access. Never exposed over the network.
pub trait BrowserAdmin: Send + Sync {
    fn pending(&self) -> Vec<PendingBrowser>;
    fn approved(&self) -> Vec<ApprovedBrowser>;
    fn approve(&self, id: &BrowserId);
    fn deny(&self, id: &BrowserId);
    fn revoke(&self, id: &BrowserId) -> Result<(), PairingError>;
    fn changes(&self) -> watch::Receiver<u64>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredBrowser {
    #[serde(flatten)]
    pub browser: ApprovedBrowser,
    /// Hex SHA-256 of the token. The token itself is never stored.
    pub token_hash: String,
}

pub trait BrowserStore: Send + Sync {
    fn load(&self) -> std::io::Result<Vec<StoredBrowser>>;
    fn save(&self, browsers: &[StoredBrowser]) -> std::io::Result<()>;
}
