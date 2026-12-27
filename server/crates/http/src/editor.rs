use std::{io, sync::Arc};

use axum::{
    Extension, Json,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use hyper::{client::conn::http1, upgrade::OnUpgrade};
use hyper_util::rt::TokioIo;
use moop_core::browser::{BrowserGate, BrowserId};
use serde_json::json;

use crate::{
    Services,
    access::{is_session_cookie, revoked},
};

/// Where VS Code appears to live. It uses relative links, so it doesn't need to know.
pub const PREFIX: &str = "/code";

/// Passes a request on to VS Code's own server.
pub async fn proxy(
    State(s): State<Services>,
    Extension(browser): Extension<BrowserId>,
    request: Request,
) -> Response {
    match forward(&s, browser, request).await {
        Ok(response) => response,
        Err(e) => {
            (StatusCode::BAD_GATEWAY, Json(json!({ "error": e.to_string() }))).into_response()
        }
    }
}

async fn forward(s: &Services, browser: BrowserId, mut request: Request) -> io::Result<Response> {
    prepare(&mut request)?;
    let from_browser = hyper::upgrade::on(&mut request);
    let stream = TokioIo::new(s.editor.connect().await?);
    let (mut sender, connection) = http1::handshake(stream).await.map_err(io::Error::other)?;
    tokio::spawn(connection.with_upgrades());

    let mut response = sender.send_request(request).await.map_err(io::Error::other)?;
    if response.status() == StatusCode::SWITCHING_PROTOCOLS {
        let from_editor = hyper::upgrade::on(&mut response);
        tokio::spawn(relay(from_browser, from_editor, s.gate.clone(), browser));
    } else {
        // These describe the connection to VS Code, not the one to the browser.
        for name in [header::CONNECTION, header::TRANSFER_ENCODING] {
            response.headers_mut().remove(name);
        }
        response.headers_mut().remove("keep-alive");
    }
    Ok(response.map(Body::new))
}

fn prepare(request: &mut Request) -> io::Result<()> {
    // HTTP/2 carries the host in the URI instead of a Host header.
    if let Some(host) = request.uri().authority().map(|a| a.to_string()) {
        let host = HeaderValue::from_str(&host).map_err(io::Error::other)?;
        request.headers_mut().insert(header::HOST, host);
    }
    let path = request.uri().path_and_query().map_or("/", |p| p.as_str());
    let path = path.strip_prefix(PREFIX).unwrap_or(path);
    *request.uri_mut() = Uri::try_from(path).map_err(io::Error::other)?;
    *request.version_mut() = axum::http::Version::HTTP_11;
    hide_session(request.headers_mut());
    Ok(())
}

/// Extensions run in VS Code's server, and have no business with this browser's access to Moop.
fn hide_session(headers: &mut HeaderMap) {
    let kept: Vec<_> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';').map(str::trim))
        .filter(|pair| !is_session_cookie(pair))
        .collect();
    let kept = HeaderValue::from_str(&kept.join("; ")).ok().filter(|v| !v.is_empty());
    headers.remove(header::COOKIE);
    if let Some(kept) = kept {
        headers.insert(header::COOKIE, kept);
    }
}

/// Carries a WebSocket until either side leaves or the browser loses access.
async fn relay(browser: OnUpgrade, editor: OnUpgrade, gate: Arc<dyn BrowserGate>, id: BrowserId) {
    let (Ok(browser), Ok(editor)) = tokio::join!(browser, editor) else { return };
    let (mut browser, mut editor) = (TokioIo::new(browser), TokioIo::new(editor));
    tokio::select! {
        _ = tokio::io::copy_bidirectional(&mut browser, &mut editor) => {}
        () = revoked(&*gate, &id) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_the_path_and_hides_the_session() {
        let mut request = Request::builder()
            .uri("https://192.168.1.50:8443/code/static/a.js?x=/code/1")
            .header(header::COOKIE, "a=1; __Host-moop=secret; b=2")
            .body(Body::empty())
            .unwrap();
        prepare(&mut request).unwrap();
        assert_eq!(request.uri(), "/static/a.js?x=/code/1");
        assert_eq!(request.headers()[header::HOST], "192.168.1.50:8443");
        assert_eq!(request.headers()[header::COOKIE], "a=1; b=2");

        request.headers_mut().insert(header::COOKIE, "__Host-moop=secret".parse().unwrap());
        hide_session(request.headers_mut());
        assert!(!request.headers().contains_key(header::COOKIE));
    }
}
