use std::{io, os::unix::fs::symlink, path::Path};

use moop_core::files::{Place, PlaceKind};

const STORAGE: &str = "/storage/emulated/0";

/// Makes phone storage reachable from the terminal as `~/phone`.
pub fn link_storage(home: &Path) -> io::Result<()> {
    match symlink(STORAGE, home.join("phone")) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        result => result,
    }
}

/// The folders offered in the file explorer, in the order they are shown.
pub fn on_phone(home: &Path) -> Vec<Place> {
    let shared = |name: &str, kind, folder: &str| Place {
        name: name.into(),
        path: Path::new(STORAGE).join(folder).components().collect(),
        kind,
    };
    vec![
        Place { name: "Home".into(), path: home.to_owned(), kind: PlaceKind::Home },
        shared("Phone storage", PlaceKind::Storage, ""),
        shared("Camera", PlaceKind::Camera, "DCIM/Camera"),
        shared("Screenshots", PlaceKind::Screenshots, "DCIM/Screenshots"),
        shared("Pictures", PlaceKind::Pictures, "Pictures"),
        shared("Videos", PlaceKind::Videos, "Movies"),
        shared("Downloads", PlaceKind::Downloads, "Download"),
        shared("Documents", PlaceKind::Documents, "Documents"),
        shared("Music", PlaceKind::Music, "Music"),
    ]
}
