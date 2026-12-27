use std::{io, path::PathBuf};

use bytes::Bytes;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

pub type TerminalId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct TerminalSize {
    pub cols: u16,
    pub rows: u16,
}

impl Default for TerminalSize {
    fn default() -> Self {
        Self { cols: 80, rows: 24 }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct NewTerminal {
    pub folder: Option<PathBuf>,
    /// Typed into the shell once it starts, so its output stays on screen afterwards.
    pub input: Option<String>,
    /// Known up front, a size saves the shell from redrawing its first prompt.
    pub size: Option<TerminalSize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TerminalInfo {
    pub id: TerminalId,
    pub folder: PathBuf,
}

/// Recent output, followed by everything after it. The channel closes when the shell exits.
pub struct Attachment {
    pub replay: Bytes,
    pub output: broadcast::Receiver<Bytes>,
}

/// Shell sessions that keep running while no browser is looking.
pub trait Terminals: Send + Sync {
    fn list(&self) -> Vec<TerminalInfo>;
    fn open(&self, request: NewTerminal) -> io::Result<TerminalInfo>;
    fn attach(&self, id: TerminalId) -> Option<Attachment>;
    fn write(&self, id: TerminalId, input: Bytes);
    fn resize(&self, id: TerminalId, size: TerminalSize);
    fn close(&self, id: TerminalId);
}

/// How to start a shell right now.
#[derive(Clone, Debug)]
pub struct ShellEnvironment {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub variables: Vec<(String, String)>,
    pub home: PathBuf,
}

pub trait EnvironmentSource: Send + Sync {
    fn shell(&self) -> ShellEnvironment;
}
