use std::{
    fs::{self, File, Permissions},
    io::{self, Read},
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
};

use zip::ZipArchive;

use crate::relocate::relocate;

const LINKS: &str = "SYMLINKS.txt";

/// Unpacks the base system into `prefix`, replacing whatever an earlier attempt left there.
pub fn unpack(archive: &Path, prefix: &Path) -> io::Result<()> {
    let staging = prefix.with_extension("staging");
    for old in [&staging, prefix] {
        if old.exists() {
            fs::remove_dir_all(old)?;
        }
    }
    let mut zip = ZipArchive::new(File::open(archive)?)?;
    let mut links = String::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let name = entry.enclosed_name().ok_or(io::ErrorKind::InvalidData)?;
        let path = staging.join(&name);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes)?;
        relocate(&mut bytes);
        if name == Path::new(LINKS) {
            links = String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData)?;
            continue;
        }
        fs::create_dir_all(path.parent().unwrap_or(&staging))?;
        let program = bytes.starts_with(b"\x7fELF") || bytes.starts_with(b"#!");
        fs::write(&path, bytes)?;
        fs::set_permissions(&path, Permissions::from_mode(if program { 0o700 } else { 0o600 }))?;
    }
    for line in links.lines() {
        let (target, link) = line.split_once('←').ok_or(io::ErrorKind::InvalidData)?;
        let link = staging.join(link);
        fs::create_dir_all(link.parent().unwrap_or(&staging))?;
        symlink(target, link)?;
    }
    fs::create_dir_all(staging.join("tmp"))?;
    fs::rename(staging, prefix)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    #[test]
    fn unpacks_relocates_and_links() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("b.zip");
        let mut zip = ZipWriter::new(File::create(&archive).unwrap());
        for (name, text) in [
            ("bin/tool", "#!/data/data/com.termux/files/usr/bin/sh\n"),
            ("etc/conf", "x"),
            (LINKS, "/data/data/com.termux/files/usr/bin/tool←./bin/alias\n"),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();

        let prefix = dir.path().join("usr");
        fs::create_dir(&prefix).unwrap();
        fs::write(prefix.join("leftover"), "").unwrap();
        unpack(&archive, &prefix).unwrap();

        let tool = prefix.join("bin/tool");
        assert_eq!(
            fs::read_to_string(&tool).unwrap(),
            "#!/data/data/moop.phone/files/usr/bin/sh\n"
        );
        assert_eq!(fs::metadata(&tool).unwrap().permissions().mode() & 0o777, 0o700);
        let alias = fs::read_link(prefix.join("bin/alias")).unwrap();
        assert_eq!(alias, Path::new("/data/data/moop.phone/files/usr/bin/tool"));
        assert!(!prefix.join("leftover").exists());
    }
}
