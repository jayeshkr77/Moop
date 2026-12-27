use serde::{Deserialize, Serialize};
use tokio::sync::watch;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum SetupStatus {
    Missing,
    Running { step: String, detail: String },
    Failed { message: String },
    Ready,
}

/// What can be installed, each on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    /// Python, Git and VS Code.
    Tools,
    /// Chromium.
    Browser,
}

impl Part {
    pub const ALL: [Self; 2] = [Self::Tools, Self::Browser];
}

pub trait Setup: Send + Sync {
    fn status(&self, part: Part) -> watch::Receiver<SetupStatus>;
    /// Does nothing if it is already being installed or installed.
    fn start(&self, part: Part);
}
