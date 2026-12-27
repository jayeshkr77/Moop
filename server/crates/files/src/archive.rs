use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

/// Stores files uncompressed: on a local network the phone's CPU is slower than the link.
pub fn write_zip(items: &[PathBuf], output: &mut dyn Write) -> io::Result<()> {
    let mut zip = ZipWriter::new_stream(output);
    for item in items {
        let name = item.file_name().map_or("files".into(), |n| n.to_string_lossy());
        add(&mut zip, item, &name)?;
    }
    zip.finish()?.flush()
}

fn add<W: Write + io::Seek>(zip: &mut ZipWriter<W>, item: &Path, name: &str) -> io::Result<()> {
    let options =
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored).large_file(true);
    if !item.is_dir() {
        zip.start_file(name, options)?;
        return io::copy(&mut File::open(item)?, zip).map(drop);
    }
    zip.add_directory(name, options)?;
    for entry in fs::read_dir(item)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        // Links and special files are left out.
        if kind.is_dir() || kind.is_file() {
            add(zip, &entry.path(), &format!("{name}/{}", entry.file_name().to_string_lossy()))?;
        }
    }
    Ok(())
}
