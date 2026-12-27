use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// `folder/name`, or `name (2)`, `name (3)` and so on if that is taken.
pub fn free_name(folder: &Path, name: &OsStr) -> PathBuf {
    let first = folder.join(name);
    if first.symlink_metadata().is_err() {
        return first;
    }
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or(name).to_string_lossy();
    let extension =
        path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2u32..)
        .map(|n| folder.join(format!("{stem} ({n}){extension}")))
        .find(|p| p.symlink_metadata().is_err())
        .expect("some number is free")
}
