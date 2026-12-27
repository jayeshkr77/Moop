use std::{
    fs::File,
    io::{self, ErrorKind, Seek, SeekFrom, Write},
    ops::RangeInclusive,
    path::PathBuf,
};

use axum::{
    Json,
    body::Body,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use moop_core::{
    files::{Entry, PlaceStatus},
    thumbnails::ThumbnailSize,
};
use serde::Deserialize;
use serde_json::json;
use tokio::{io::AsyncReadExt, sync::mpsc};
use tokio_stream::{StreamExt, wrappers::ReceiverStream};
use tokio_util::io::ReaderStream;

use crate::Services;

const CHUNK: usize = 64 * 1024;
const PDF: &str = "application/pdf";

pub struct Failure(io::Error);

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self(error)
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let (status, message) = match self.0.kind() {
            ErrorKind::NotFound => (StatusCode::NOT_FOUND, "It no longer exists."),
            ErrorKind::PermissionDenied => (StatusCode::FORBIDDEN, "Moop can't access that."),
            ErrorKind::AlreadyExists => {
                (StatusCode::CONFLICT, "Something with that name already exists.")
            }
            ErrorKind::StorageFull => (StatusCode::INSUFFICIENT_STORAGE, "The phone is full."),
            _ => {
                let message = json!({ "error": self.0.to_string() });
                return (StatusCode::UNPROCESSABLE_ENTITY, Json(message)).into_response();
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

/// File operations block, so they run away from the threads serving connections.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> Result<T, Failure> {
    Ok(tokio::task::spawn_blocking(work).await.map_err(io::Error::other)??)
}

#[derive(Deserialize)]
pub struct AtPath {
    path: PathBuf,
}

/// One item, or several as a JSON list because query strings have no lists of their own.
#[derive(Deserialize)]
pub struct Selection {
    path: Option<PathBuf>,
    paths: Option<String>,
}

impl Selection {
    fn items(self) -> io::Result<Vec<PathBuf>> {
        let mut items: Vec<PathBuf> = match self.paths {
            Some(list) => serde_json::from_str(&list)?,
            None => Vec::new(),
        };
        items.extend(self.path);
        if items.is_empty() {
            return Err(io::Error::new(ErrorKind::InvalidInput, "nothing was selected"));
        }
        Ok(items)
    }
}

#[derive(Deserialize)]
pub struct ThumbnailOf {
    path: PathBuf,
    #[serde(default)]
    size: ThumbnailSize,
}

#[derive(Deserialize)]
pub struct Rename {
    path: PathBuf,
    name: String,
}

#[derive(Deserialize)]
pub struct Transfer {
    paths: Vec<PathBuf>,
    folder: PathBuf,
}

#[derive(Deserialize)]
pub struct Paths {
    paths: Vec<PathBuf>,
}

pub async fn places(State(s): State<Services>) -> Result<Json<Vec<PlaceStatus>>, Failure> {
    Ok(Json(blocking(move || Ok(s.files.places())).await?))
}

pub async fn list(
    State(s): State<Services>,
    Query(at): Query<AtPath>,
) -> Result<Json<Vec<Entry>>, Failure> {
    Ok(Json(blocking(move || s.files.list(&at.path)).await?))
}

pub async fn create_folder(
    State(s): State<Services>,
    Json(at): Json<AtPath>,
) -> Result<(), Failure> {
    blocking(move || s.file_changes.create_folder(&at.path)).await
}

pub async fn create_file(State(s): State<Services>, Json(at): Json<AtPath>) -> Result<(), Failure> {
    blocking(move || s.file_changes.create_file(&at.path)).await
}

pub async fn rename(State(s): State<Services>, Json(r): Json<Rename>) -> Result<(), Failure> {
    blocking(move || s.file_changes.rename(&r.path, &r.name)).await
}

pub async fn copy(State(s): State<Services>, Json(t): Json<Transfer>) -> Result<(), Failure> {
    blocking(move || t.paths.iter().try_for_each(|p| s.file_changes.copy(p, &t.folder))).await
}

pub async fn relocate(State(s): State<Services>, Json(t): Json<Transfer>) -> Result<(), Failure> {
    blocking(move || t.paths.iter().try_for_each(|p| s.file_changes.relocate(p, &t.folder))).await
}

pub async fn delete(State(s): State<Services>, Json(d): Json<Paths>) -> Result<(), Failure> {
    blocking(move || d.paths.iter().try_for_each(|p| s.file_changes.delete(p))).await
}

pub async fn upload(
    State(s): State<Services>,
    Query(at): Query<AtPath>,
    body: Body,
) -> Result<(), Failure> {
    let mut stream = body.into_data_stream();
    let mut upload = blocking(move || s.file_changes.upload(&at.path)).await?;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(io::Error::other)?;
        upload = blocking(move || upload.write_all(&chunk).map(|()| upload)).await?;
    }
    blocking(move || upload.finish()).await
}

/// Shows a file inside the page. Anything that could run as a web page is sent as plain text.
pub async fn view(
    State(s): State<Services>,
    Query(at): Query<AtPath>,
    request: HeaderMap,
) -> Result<Response, Failure> {
    let kind = media_type(&at.path).unwrap_or("text/plain; charset=utf-8");
    let range = request.get(header::RANGE).and_then(|r| r.to_str().ok()).map(str::to_owned);
    let mut response = send(s, at.path, range).await?;
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
    // An SVG opened directly could otherwise run scripts as if it were Moop. Browsers won't
    // show PDFs in a sandbox, but they already keep those apart from the page.
    let policy = if kind == PDF { "frame-ancestors 'self'" } else { "sandbox" };
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(policy));
    Ok(response)
}

/// A small picture of a photo or video. The page adds the file's age to the address, so the
/// browser may keep it.
pub async fn thumbnail(
    State(s): State<Services>,
    Query(of): Query<ThumbnailOf>,
) -> Result<Response, Failure> {
    let picture = blocking(move || {
        // Fails unless the file is one the browser may read.
        s.files.open(&of.path)?;
        s.thumbnails.create(&of.path, of.size)
    })
    .await?;
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::CACHE_CONTROL, "private, max-age=604800, immutable"),
    ];
    Ok((headers, file_body(picture, u64::MAX)).into_response())
}

/// Saves a file as it is, and a folder or several items as a zip.
pub async fn download(
    State(s): State<Services>,
    Query(selection): Query<Selection>,
) -> Result<Response, Failure> {
    let items = selection.items()?;
    let files = s.files.clone();
    let (items, zipped) = blocking(move || {
        let zipped = items.len() > 1 || files.is_folder(&items[0])?;
        Ok((items, zipped))
    })
    .await?;
    let named_after = if items.len() > 1 { items[0].parent() } else { Some(&*items[0]) };
    let name = named_after.and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy();
    let (name, mut response) = if zipped {
        (format!("{name}.zip"), archive(s, items))
    } else {
        (name.into_owned(), send(s, items[0].clone(), None).await?)
    };
    let disposition = format!("attachment; filename*=UTF-8''{}", percent_encode(&name));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream"));
    let disposition = HeaderValue::from_str(&disposition).map_err(io::Error::other)?;
    headers.insert(header::CONTENT_DISPOSITION, disposition);
    Ok(response)
}

/// Sends a file, or the part of it a video player asks for when seeking.
async fn send(s: Services, path: PathBuf, range: Option<String>) -> Result<Response, Failure> {
    let (file, length, part) = blocking(move || {
        let mut file = s.files.open(&path)?;
        let length = file.metadata()?.len();
        let part = range.and_then(|r| requested_part(&r, length));
        if let Some(part) = &part {
            file.seek(SeekFrom::Start(*part.start()))?;
        }
        Ok((file, length, part))
    })
    .await?;
    let sent = part.as_ref().map_or(length, |p| p.end() - p.start() + 1);
    let mut response = file_body(file, sent).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(sent));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Some(part) = part {
        let range = format!("bytes {}-{}/{length}", part.start(), part.end());
        let range = HeaderValue::from_str(&range).map_err(io::Error::other)?;
        headers.insert(header::CONTENT_RANGE, range);
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
    }
    Ok(response)
}

fn file_body(file: File, length: u64) -> Body {
    let file = tokio::fs::File::from_std(file).take(length);
    Body::from_stream(ReaderStream::with_capacity(file, CHUNK))
}

/// Reads a `Range` header. Anything but one satisfiable range means the whole file, which
/// is always a valid answer.
fn requested_part(range: &str, length: u64) -> Option<RangeInclusive<u64>> {
    let (first, last) = range.strip_prefix("bytes=")?.split_once('-')?;
    let end = length.checked_sub(1)?;
    let part = if first.is_empty() {
        length.saturating_sub(last.parse().ok()?)..=end
    } else {
        let last = if last.is_empty() { end } else { last.parse().ok()? };
        first.parse().ok()?..=last.min(end)
    };
    (!part.is_empty()).then_some(part)
}

fn archive(s: Services, items: Vec<PathBuf>) -> Response {
    let (sender, receiver) = mpsc::channel::<io::Result<Bytes>>(4);
    tokio::task::spawn_blocking(move || {
        let mut output = io::BufWriter::with_capacity(CHUNK, ChannelWriter(sender.clone()));
        let result = s.files.archive(&items, &mut output).and_then(|()| output.flush());
        if let Err(e) = result {
            // Breaks the download off, so a partial zip is not mistaken for a whole one.
            let _ = sender.blocking_send(Err(e));
        }
    });
    Body::from_stream(ReceiverStream::new(receiver)).into_response()
}

struct ChannelWriter(mpsc::Sender<io::Result<Bytes>>);

impl Write for ChannelWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .blocking_send(Ok(Bytes::copy_from_slice(bytes)))
            .map_err(|_| io::Error::from(ErrorKind::BrokenPipe))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn media_type(path: &std::path::Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "avif" => Some("image/avif"),
        "bmp" => Some("image/bmp"),
        "ico" => Some("image/x-icon"),
        "svg" => Some("image/svg+xml"),
        "pdf" => Some(PDF),
        "mp4" | "m4v" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        "mov" => Some("video/quicktime"),
        "mkv" => Some("video/x-matroska"),
        "3gp" => Some("video/3gpp"),
        "mp3" => Some("audio/mpeg"),
        "m4a" => Some("audio/mp4"),
        "ogg" | "opus" => Some("audio/ogg"),
        "flac" => Some("audio/flac"),
        "wav" => Some("audio/wav"),
        _ => None,
    }
}

fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::requested_part;

    #[test]
    fn reads_ranges() {
        assert_eq!(requested_part("bytes=0-", 10), Some(0..=9));
        assert_eq!(requested_part("bytes=2-4", 10), Some(2..=4));
        assert_eq!(requested_part("bytes=5-99", 10), Some(5..=9));
        assert_eq!(requested_part("bytes=-3", 10), Some(7..=9));
        for whole in ["bytes=10-", "bytes=4-2", "bytes=-0", "bytes=0-1,3-4", "items=0-1", ""] {
            assert_eq!(requested_part(whole, 10), None, "{whole}");
        }
        assert_eq!(requested_part("bytes=0-", 0), None);
    }
}
