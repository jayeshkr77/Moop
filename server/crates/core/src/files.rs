use std::{
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceKind {
    Home,
    Storage,
    Camera,
    Screenshots,
    Pictures,
    Videos,
    Downloads,
    Documents,
    Music,
}

/// A folder listed in the file explorer's sidebar. Nothing outside a place is reachable.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub name: String,
    pub path: PathBuf,
    pub kind: PlaceKind,
}

#[derive(Clone, Debug, Serialize)]
pub struct PlaceStatus {
    #[serde(flatten)]
    pub place: Place,
    /// False while the phone's owner has not allowed access.
    pub readable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    Folder,
    File,
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
    /// Seconds since the Unix epoch.
    pub modified: u64,
}

pub trait FileReader: Send + Sync {
    fn places(&self) -> Vec<PlaceStatus>;
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>>;
    fn is_folder(&self, path: &Path) -> io::Result<bool>;
    fn open(&self, file: &Path) -> io::Result<File>;
    /// Writes a zip of files and folders as it goes, without buffering it.
    fn archive(&self, items: &[PathBuf], output: &mut dyn Write) -> io::Result<()>;
}

/// A file being received. It appears under its real name only after `finish`.
pub trait Upload: Write + Send {
    fn finish(self: Box<Self>) -> io::Result<()>;
}

/// Changes never overwrite: copies and moves pick a free name, everything else reports
/// `AlreadyExists`.
pub trait FileWriter: Send + Sync {
    fn create_folder(&self, path: &Path) -> io::Result<()>;
    fn create_file(&self, path: &Path) -> io::Result<()>;
    fn rename(&self, path: &Path, name: &str) -> io::Result<()>;
    fn copy(&self, path: &Path, folder: &Path) -> io::Result<()>;
    fn relocate(&self, path: &Path, folder: &Path) -> io::Result<()>;
    fn delete(&self, path: &Path) -> io::Result<()>;
    fn upload(&self, path: &Path) -> io::Result<Box<dyn Upload>>;
}
