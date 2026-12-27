//! The file explorer's view of the phone, limited to a fixed set of places.

mod archive;
mod names;
mod places;
mod upload;

use std::{
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use moop_core::files::{Entry, EntryKind, FileReader, FileWriter, Place, PlaceStatus, Upload};

use crate::{names::free_name, places::Places, upload::LocalUpload};

pub struct LocalFiles {
    places: Places,
}

impl LocalFiles {
    pub fn new(places: Vec<Place>) -> Self {
        Self { places: Places::new(places) }
    }
}

impl FileReader for LocalFiles {
    fn places(&self) -> Vec<PlaceStatus> {
        self.places.status()
    }

    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        let folder = self.places.existing(folder)?;
        let mut entries: Vec<Entry> =
            fs::read_dir(folder)?.filter_map(|e| describe(&e.ok()?)).collect();
        entries.sort_by_cached_key(|e| (e.kind == EntryKind::File, e.name.to_lowercase()));
        Ok(entries)
    }

    fn is_folder(&self, path: &Path) -> io::Result<bool> {
        Ok(fs::metadata(self.places.existing(path)?)?.is_dir())
    }

    fn open(&self, file: &Path) -> io::Result<File> {
        let path = self.places.existing(file)?;
        // Opening a pipe or device could block forever.
        if !fs::metadata(&path)?.is_file() {
            return Err(io::Error::new(ErrorKind::InvalidInput, "not a regular file"));
        }
        File::open(path)
    }

    fn archive(&self, items: &[PathBuf], output: &mut dyn Write) -> io::Result<()> {
        let items: Vec<_> =
            items.iter().map(|i| self.places.existing(i)).collect::<io::Result<_>>()?;
        archive::write_zip(&items, output)
    }
}

impl FileWriter for LocalFiles {
    fn create_folder(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(self.places.new_entry(path)?)
    }

    fn create_file(&self, path: &Path) -> io::Result<()> {
        File::create_new(self.places.new_entry(path)?).map(drop)
    }

    fn rename(&self, path: &Path, name: &str) -> io::Result<()> {
        let from = self.places.entry(path)?;
        let to = self.places.new_entry(&from.with_file_name(name))?;
        if to.file_name() != Some(name.as_ref()) || to.parent() != from.parent() {
            return Err(io::Error::new(ErrorKind::InvalidInput, "not a valid name"));
        }
        fs::rename(from, to)
    }

    fn copy(&self, path: &Path, folder: &Path) -> io::Result<()> {
        let (from, to) = self.transfer(path, folder)?;
        copy_tree(&from, &to)
    }

    fn relocate(&self, path: &Path, folder: &Path) -> io::Result<()> {
        if path.parent() == Some(folder) {
            return Ok(());
        }
        let (from, to) = self.transfer(path, folder)?;
        match fs::rename(&from, &to) {
            // Home and phone storage are different file systems.
            Err(e) if e.kind() == ErrorKind::CrossesDevices => {
                copy_tree(&from, &to)?;
                remove(&from)
            }
            result => result,
        }
    }

    fn delete(&self, path: &Path) -> io::Result<()> {
        remove(&self.places.entry(path)?)
    }

    fn upload(&self, path: &Path) -> io::Result<Box<dyn Upload>> {
        Ok(Box::new(LocalUpload::begin(self.places.new_entry(path)?)?))
    }
}

impl LocalFiles {
    fn transfer(&self, path: &Path, folder: &Path) -> io::Result<(PathBuf, PathBuf)> {
        let from = self.places.entry(path)?;
        let folder = self.places.existing(folder)?;
        let inside = fs::canonicalize(&folder)?.starts_with(fs::canonicalize(&from)?);
        if from.is_dir() && inside {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "a folder can't be placed inside itself",
            ));
        }
        let to = free_name(&folder, from.file_name().unwrap_or_default());
        Ok((from, to))
    }
}

fn describe(entry: &fs::DirEntry) -> Option<Entry> {
    // Follow links, but still show ones whose target is gone.
    let metadata = fs::metadata(entry.path()).or_else(|_| entry.metadata()).ok()?;
    Some(Entry {
        name: entry.file_name().into_string().ok()?,
        kind: if metadata.is_dir() { EntryKind::Folder } else { EntryKind::File },
        size: metadata.len(),
        modified: metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs()),
    })
}

/// Copies without following links, so a link never drags in files from elsewhere.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(from)?.file_type();
    if kind.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else if kind.is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(from)?, to)
    } else {
        fs::copy(from, to).map(drop)
    }
}

fn remove(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

#[cfg(test)]
mod tests;
