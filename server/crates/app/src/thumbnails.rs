use std::{
    collections::HashMap,
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    time::Duration,
};

use moop_core::thumbnails::{ThumbnailSize, Thumbnails};
use serde::Serialize;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const TIMEOUT: Duration = Duration::from_secs(20);

/// Asks the Android app to draw a thumbnail of `source` into `output`.
#[derive(Debug, Serialize)]
pub struct ThumbnailRequest {
    id: u64,
    source: PathBuf,
    output: PathBuf,
    size: u32,
}

/// Thumbnails drawn by Android, which knows every format the phone's camera produces.
pub struct AndroidThumbnails {
    folder: PathBuf,
    requests: UnboundedSender<ThumbnailRequest>,
    waiting: Mutex<HashMap<u64, SyncSender<bool>>>,
    next_id: AtomicU64,
}

impl AndroidThumbnails {
    pub fn new(folder: PathBuf) -> io::Result<(Self, UnboundedReceiver<ThumbnailRequest>)> {
        fs::create_dir_all(&folder)?;
        let (requests, receiver) = unbounded_channel();
        let next_id = AtomicU64::new(0);
        Ok((Self { folder, requests, waiting: Mutex::default(), next_id }, receiver))
    }

    /// Reports the app's answer to a request.
    pub fn finished(&self, id: u64, drawn: bool) {
        if let Some(waiter) = self.waiting().remove(&id) {
            let _ = waiter.send(drawn);
        }
    }

    fn waiting(&self) -> std::sync::MutexGuard<'_, HashMap<u64, SyncSender<bool>>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn draw(&self, source: &Path, output: &Path, size: ThumbnailSize) -> io::Result<()> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        // Drawn under another name, so an unfinished picture is never served.
        let part = output.with_extension(format!("{id}.part"));
        let (sender, answer) = sync_channel(1);
        self.waiting().insert(id, sender);
        let request = ThumbnailRequest {
            id,
            source: source.to_owned(),
            output: part.clone(),
            size: size.pixels(),
        };
        let drawn = self.requests.send(request).is_ok()
            && answer.recv_timeout(TIMEOUT).is_ok_and(|drawn| drawn);
        self.waiting().remove(&id);
        if drawn {
            return fs::rename(part, output);
        }
        let _ = fs::remove_file(part);
        Err(io::Error::new(ErrorKind::Unsupported, "no thumbnail for this file"))
    }
}

impl Thumbnails for AndroidThumbnails {
    fn create(&self, file: &Path, size: ThumbnailSize) -> io::Result<File> {
        let mut hasher = DefaultHasher::new();
        (file, fs::metadata(file)?.modified()?, size).hash(&mut hasher);
        let output = self.folder.join(format!("{:016x}.jpg", hasher.finish()));
        if let Ok(existing) = File::open(&output) {
            return Ok(existing);
        }
        self.draw(file, &output, size)?;
        File::open(output)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn draws_once_and_reports_failures() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("a.jpg");
        fs::write(&photo, "photo").unwrap();
        let (thumbnails, mut requests) = AndroidThumbnails::new(dir.path().join("cache")).unwrap();
        let thumbnails = Arc::new(thumbnails);

        let app = thumbnails.clone();
        std::thread::spawn(move || {
            app.finished(requests.blocking_recv().unwrap().id, false);
            let request = requests.blocking_recv().unwrap();
            fs::write(request.output, "drawn").unwrap();
            app.finished(request.id, true);
        });
        let small = || thumbnails.create(&photo, ThumbnailSize::Small);
        assert_eq!(small().unwrap_err().kind(), ErrorKind::Unsupported);
        assert_eq!(io::read_to_string(small().unwrap()).unwrap(), "drawn");
        // Nobody answers any more, so this one must come from the cache.
        assert_eq!(io::read_to_string(small().unwrap()).unwrap(), "drawn");
    }
}
