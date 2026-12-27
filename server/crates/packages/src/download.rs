//! Fetches packages ahead of apt. Some connections to the package servers crawl, and apt stays
//! on the one it has. This drops slow connections, resumes on new ones, and fetches several
//! files at once. apt still checks every file's signature chain before using it.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Duration,
};

const AT_ONCE: usize = 4;
const ATTEMPTS: usize = 40;
/// Connections slower than this many bytes a second are replaced...
const TOO_SLOW: u32 = 150_000;
/// ...except after this many attempts, when the network itself must be slow.
const PATIENT_AFTER: usize = 6;
const PATIENT_TOO_SLOW: u32 = 3_000;

#[derive(Debug, PartialEq, Eq)]
pub struct Download {
    url: String,
    name: String,
    size: u64,
}

/// Reads the output of `apt-get --print-uris`: `'https://host/a.deb' a.deb 123 SHA256:...`
pub fn parse(output: &str) -> Vec<Download> {
    let parse = |line: &str| {
        let (url, rest) = line.strip_prefix('\'')?.split_once("' ")?;
        let mut words = rest.split_whitespace();
        let (name, size) = (words.next()?, words.next()?.parse().ok()?);
        // The name becomes a path, so it must not be able to leave the folder.
        (!name.contains('/')).then(|| Download { url: url.into(), name: name.into(), size })
    };
    output.lines().filter_map(parse).collect()
}

/// Puts `downloads` in `folder`, reporting bytes done and in total. Files that can't be fetched
/// are left out, for apt to try itself.
pub fn fetch(
    curl: &Path,
    environment: &[(String, String)],
    folder: &Path,
    downloads: &[Download],
    report: &dyn Fn(u64, u64),
) -> io::Result<()> {
    let partial = folder.join("partial");
    fs::create_dir_all(&partial)?;
    let total = downloads.iter().map(|d| d.size).sum();
    let done = || {
        let size = |path: PathBuf| fs::metadata(path).map_or(0, |m| m.len());
        let one = |d: &Download| size(folder.join(&d.name)).max(size(partial.join(&d.name)));
        downloads.iter().map(|d| one(d).min(d.size)).sum()
    };
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        let work = || {
            while let Some(download) = downloads.get(next.fetch_add(1, Ordering::Relaxed)) {
                fetch_one(curl, environment, download, &partial, folder);
            }
        };
        let workers: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(work)).collect();
        while workers.iter().any(|w| !w.is_finished()) {
            report(done(), total);
            thread::sleep(Duration::from_millis(500));
        }
    });
    Ok(())
}

fn fetch_one(
    curl: &Path,
    environment: &[(String, String)],
    download: &Download,
    partial: &Path,
    folder: &Path,
) {
    let file = partial.join(&download.name);
    for attempt in 0..ATTEMPTS {
        let length = fs::metadata(&file).map_or(0, |m| m.len());
        if length == download.size {
            let _ = fs::rename(&file, folder.join(&download.name));
            return;
        }
        if length > download.size {
            let _ = fs::remove_file(&file);
        }
        if attempt > PATIENT_AFTER {
            thread::sleep(Duration::from_secs(2));
        }
        let limit = if attempt < PATIENT_AFTER { TOO_SLOW } else { PATIENT_TOO_SLOW };
        let _ = Command::new(curl)
            .args(["--silent", "--fail", "--location", "--proto", "=https"])
            .args(["--connect-timeout", "10", "--continue-at", "-"])
            .args(["--speed-time", "5", "--speed-limit", &limit.to_string()])
            .arg("--output")
            .arg(&file)
            .arg(&download.url)
            .env_clear()
            .envs(environment.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_apt_uris_and_refuses_paths() {
        let output = "Reading lists...\n\
            'https://x/p/python_1%3a3.14_aarch64.deb' python_1%3a3.14_aarch64.deb 4901048 SHA256:ab\n\
            'https://x/evil.deb' ../evil.deb 5 SHA256:cd\n";
        let expected = Download {
            url: "https://x/p/python_1%3a3.14_aarch64.deb".into(),
            name: "python_1%3a3.14_aarch64.deb".into(),
            size: 4_901_048,
        };
        assert_eq!(parse(output), [expected]);
    }

    #[test]
    fn finished_files_are_moved_into_place_without_the_network() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("partial")).unwrap();
        fs::write(dir.path().join("partial/a.deb"), "12345").unwrap();
        let wanted = [Download { url: String::new(), name: "a.deb".into(), size: 5 }];
        fetch(Path::new("/none"), &[], dir.path(), &wanted, &|_, _| {}).unwrap();
        assert_eq!(fs::read_to_string(dir.path().join("a.deb")).unwrap(), "12345");
    }
}
