use std::{
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::PathBuf,
};

use moop_core::files::Upload;

/// Receives into a hidden sibling, so a broken transfer never looks like a finished file.
pub struct LocalUpload {
    file: File,
    partial: PathBuf,
    target: PathBuf,
}

impl LocalUpload {
    pub fn begin(target: PathBuf) -> io::Result<Self> {
        let name = target.file_name().unwrap_or_default().to_string_lossy();
        let partial = target.with_file_name(format!(".{name}.uploading"));
        Ok(Self { file: File::create(&partial)?, partial, target })
    }
}

impl Write for LocalUpload {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Upload for LocalUpload {
    fn finish(self: Box<Self>) -> io::Result<()> {
        if self.target.symlink_metadata().is_ok() {
            return Err(ErrorKind::AlreadyExists.into());
        }
        fs::rename(&self.partial, &self.target)
    }
}

impl Drop for LocalUpload {
    fn drop(&mut self) {
        // Already renamed if the upload finished, in which case this finds nothing.
        let _ = fs::remove_file(&self.partial);
    }
}
