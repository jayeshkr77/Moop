use std::{fs, io, path::PathBuf};

use moop_core::browser::{BrowserStore, StoredBrowser};

/// Keeps approved browsers in a JSON file, replaced atomically.
pub struct FileBrowserStore {
    path: PathBuf,
}

impl FileBrowserStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl BrowserStore for FileBrowserStore {
    fn load(&self) -> io::Result<Vec<StoredBrowser>> {
        match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }

    fn save(&self, browsers: &[StoredBrowser]) -> io::Result<()> {
        let temporary = self.path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(browsers)?)?;
        fs::rename(temporary, &self.path)
    }
}
