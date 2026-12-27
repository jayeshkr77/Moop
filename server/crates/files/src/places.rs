use std::{
    fs,
    io::{self, ErrorKind},
    path::{Component, Path, PathBuf},
};

use moop_core::files::{Place, PlaceStatus};

/// Turns untrusted paths into ones known to be inside a place.
pub struct Places(Vec<Place>);

impl Places {
    pub fn new(places: Vec<Place>) -> Self {
        Self(places)
    }

    /// Leaves out folders this phone doesn't have, but keeps ones it won't let us read.
    pub fn status(&self) -> Vec<PlaceStatus> {
        let status = |place: &Place| match fs::read_dir(&place.path) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            result => Some(PlaceStatus { place: place.clone(), readable: result.is_ok() }),
        };
        self.0.iter().filter_map(status).collect()
    }

    /// Something that exists, with links resolved. It may be a place itself.
    pub fn existing(&self, path: &Path) -> io::Result<PathBuf> {
        self.check(path, path)
    }

    /// An existing item that may be moved or deleted: not a place itself. If it is a link,
    /// this means the link, not its target.
    pub fn entry(&self, path: &Path) -> io::Result<PathBuf> {
        if self.0.iter().any(|p| p.path == path) {
            return Err(denied());
        }
        self.check(path, path.parent().ok_or_else(denied)?)?;
        path.symlink_metadata()?;
        Ok(path.to_owned())
    }

    /// A path that does not exist yet, in a folder that does.
    pub fn new_entry(&self, path: &Path) -> io::Result<PathBuf> {
        self.check(path, path.parent().ok_or_else(denied)?)?;
        if path.symlink_metadata().is_ok() {
            return Err(ErrorKind::AlreadyExists.into());
        }
        Ok(path.to_owned())
    }

    /// Requires a plain absolute path whose real location `on_disk` is inside a place.
    fn check(&self, path: &Path, on_disk: &Path) -> io::Result<PathBuf> {
        let plain =
            path.components().all(|c| matches!(c, Component::RootDir | Component::Normal(_)));
        if !path.is_absolute() || !plain {
            return Err(denied());
        }
        let real = fs::canonicalize(on_disk)?;
        let inside =
            |place: &Place| fs::canonicalize(&place.path).is_ok_and(|root| real.starts_with(root));
        if self.0.iter().any(inside) { Ok(path.to_owned()) } else { Err(denied()) }
    }
}

fn denied() -> io::Error {
    ErrorKind::PermissionDenied.into()
}
