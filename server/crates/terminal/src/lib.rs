//! Shell sessions on pseudo-terminals.

mod pty;
mod session;

use std::{
    collections::BTreeMap,
    io,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU32, Ordering},
    },
};

use bytes::Bytes;
use moop_core::terminal::{
    Attachment, EnvironmentSource, NewTerminal, TerminalId, TerminalInfo, TerminalSize, Terminals,
};

use crate::session::Session;

type Sessions = Arc<Mutex<BTreeMap<TerminalId, Arc<Session>>>>;

pub struct ShellTerminals {
    environment: Arc<dyn EnvironmentSource>,
    sessions: Sessions,
    next_id: AtomicU32,
}

impl ShellTerminals {
    pub fn new(environment: Arc<dyn EnvironmentSource>) -> Self {
        Self { environment, sessions: Sessions::default(), next_id: AtomicU32::new(1) }
    }

    fn get(&self, id: TerminalId) -> Option<Arc<Session>> {
        lock(&self.sessions).get(&id).cloned()
    }
}

impl Terminals for ShellTerminals {
    fn list(&self) -> Vec<TerminalInfo> {
        lock(&self.sessions)
            .iter()
            .map(|(id, s)| TerminalInfo { id: *id, folder: s.folder.clone() })
            .collect()
    }

    fn open(&self, request: NewTerminal) -> io::Result<TerminalInfo> {
        let shell = self.environment.shell();
        let folder = request.folder.unwrap_or_else(|| shell.home.clone());
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let sessions = self.sessions.clone();
        let mut sessions_guard = lock(&self.sessions);
        let size = request.size.unwrap_or_default();
        let input = request.input.map(Bytes::from);
        let session = Session::start(&shell, folder.clone(), size, input, move || {
            lock(&sessions).remove(&id);
        })?;
        sessions_guard.insert(id, Arc::new(session));
        Ok(TerminalInfo { id, folder })
    }

    fn attach(&self, id: TerminalId) -> Option<Attachment> {
        self.get(id).and_then(|s| s.attach())
    }

    fn write(&self, id: TerminalId, input: Bytes) {
        if let Some(session) = self.get(id) {
            session.write(input);
        }
    }

    fn resize(&self, id: TerminalId, size: TerminalSize) {
        if let Some(session) = self.get(id) {
            session.resize(size);
        }
    }

    fn close(&self, id: TerminalId) {
        if let Some(session) = self.get(id) {
            session.hang_up();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
