//! Access rules, exercised through the real router.

use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use moop_auth::{FileBrowserStore, Pairing};
use moop_core::{
    asset::{Asset, AssetSource, Encoding},
    browser::BrowserAdmin,
    editor::Editor,
    stream::Connecting,
    thumbnails::{ThumbnailSize, Thumbnails},
    web::WebBrowser,
};
use moop_files::LocalFiles;
use moop_http::{Services, router};
use moop_monitor::PhoneMonitor;
use moop_packages::Toolchain;
use moop_terminal::ShellTerminals;
use tower::ServiceExt;

struct OnePage;
impl AssetSource for OnePage {
    fn get(&self, path: &str, _: bool) -> Option<Asset> {
        (path == "index.html").then_some(Asset { bytes: b"<html>", encoding: Encoding::Identity })
    }
}

struct NoThumbnails;
impl Thumbnails for NoThumbnails {
    fn create(&self, _: &std::path::Path, _: ThumbnailSize) -> std::io::Result<std::fs::File> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

struct NoWeb;
impl WebBrowser for NoWeb {
    fn screen(&self, _: f32) -> Connecting<'_> {
        Box::pin(async { Err(std::io::ErrorKind::Unsupported.into()) })
    }
    fn sound(&self) -> Connecting<'_> {
        self.screen(1.0)
    }
    fn is_open(&self) -> bool {
        false
    }
}

struct NoEditor;
impl Editor for NoEditor {
    fn connect(&self) -> Connecting<'_> {
        Box::pin(async { Err(std::io::ErrorKind::NotFound.into()) })
    }
}

type TestPairing = Pairing<FileBrowserStore>;

fn app(dir: &tempfile::TempDir) -> (Router, Arc<TestPairing>) {
    let pairing = Arc::new(Pairing::new(FileBrowserStore::new(dir.path().join("b.json"))).unwrap());
    let files = Arc::new(LocalFiles::new(vec![]));
    let tools = Arc::new(Toolchain::new(dir.path(), dir.path().join("none")).unwrap());
    let services = Services {
        gate: pairing.clone(),
        files: files.clone(),
        file_changes: files,
        thumbnails: Arc::new(NoThumbnails),
        terminals: Arc::new(ShellTerminals::new(tools.clone())),
        setup: tools,
        web: Arc::new(NoWeb),
        monitor: Arc::new(PhoneMonitor::new(
            "/".into(),
            tokio::sync::watch::channel(None).1,
            tokio::sync::watch::Sender::new(0),
        )),
        editor: Arc::new(NoEditor),
        assets: Arc::new(OnePage),
        ca_certificate: "CERT".into(),
        device_name: "Phone".into(),
    };
    (router(services), pairing)
}

fn request(method: Method, path: &str) -> axum::http::request::Builder {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "192.168.1.5:8443")
        .header(header::ORIGIN, "https://192.168.1.5:8443")
        .header(header::CONTENT_TYPE, "application/json")
}

async fn json(app: &Router, request: Request<Body>) -> serde_json::Value {
    let body = app.clone().oneshot(request).await.unwrap().into_body();
    serde_json::from_slice(&body.collect().await.unwrap().to_bytes()).unwrap()
}

async fn code(app: &Router, request: Request<Body>) -> StatusCode {
    app.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn protected_routes_refuse_unknown_browsers() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = app(&dir);
    let paths = [
        (Method::GET, "/api/session"),
        (Method::POST, "/api/web/start"),
        (Method::GET, "/api/web/screen"),
        (Method::GET, "/api/web/sound"),
        (Method::GET, "/api/monitor/socket"),
        (Method::DELETE, "/api/monitor/processes/1"),
        (Method::GET, "/code/"),
        (Method::GET, "/code/static/a.js"),
        (Method::POST, "/code/x"),
        (Method::GET, "/api/events"),
        (Method::POST, "/api/setup/tools"),
        (Method::GET, "/api/files/places"),
        (Method::GET, "/api/files/list?path=/"),
        (Method::GET, "/api/files/view?path=/"),
        (Method::GET, "/api/files/thumbnail?path=/"),
        (Method::GET, "/api/files/download?path=/"),
        (Method::PUT, "/api/files/upload?path=/x"),
        (Method::POST, "/api/files/delete"),
        (Method::GET, "/api/terminals"),
        (Method::POST, "/api/terminals"),
        (Method::DELETE, "/api/terminals/1"),
        (Method::GET, "/api/terminals/1/socket"),
    ];
    for (method, path) in paths {
        for cookie in ["", "__Host-moop=guess", "moop=guess"] {
            let r = request(method.clone(), path)
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap();
            assert_eq!(code(&app, r).await, StatusCode::UNAUTHORIZED, "{path} {cookie}");
        }
    }
}

#[tokio::test]
async fn approval_grants_access_until_revoked() {
    let dir = tempfile::tempdir().unwrap();
    let (app, pairing) = app(&dir);
    let ticket = json(&app, request(Method::POST, "/api/pair").body(Body::empty()).unwrap()).await;
    let poll = || {
        let body = serde_json::json!({ "ticket": ticket["ticket"] }).to_string();
        request(Method::POST, "/api/pair/status").body(Body::from(body)).unwrap()
    };
    assert_eq!(json(&app, poll()).await["status"], "pending");

    let id = pairing.pending()[0].id.clone();
    pairing.approve(&id);
    let response = app.clone().oneshot(poll()).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap().to_owned();
    for attribute in ["Secure", "HttpOnly", "SameSite=Strict", "Path=/"] {
        assert!(cookie.contains(attribute), "{attribute}");
    }

    let session = || {
        let value = cookie.split(';').next().unwrap();
        request(Method::GET, "/api/session")
            .header(header::COOKIE, value)
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(code(&app, session()).await, StatusCode::OK);
    pairing.revoke(&id).unwrap();
    assert_eq!(code(&app, session()).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn other_websites_cannot_post_or_open_sockets() {
    let dir = tempfile::tempdir().unwrap();
    let (app, pairing) = app(&dir);
    let foreign = |method, path| {
        Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, "192.168.1.5:8443")
            .header(header::ORIGIN, "https://evil.example")
    };
    let post = foreign(Method::POST, "/api/pair").body(Body::empty()).unwrap();
    assert_eq!(code(&app, post).await, StatusCode::FORBIDDEN);
    let socket = foreign(Method::GET, "/api/events").header(header::UPGRADE, "websocket");
    assert_eq!(code(&app, socket.body(Body::empty()).unwrap()).await, StatusCode::FORBIDDEN);
    assert!(pairing.pending().is_empty());
}

#[tokio::test]
async fn the_page_itself_loads_before_approval() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _) = app(&dir);
    let page =
        app.clone().oneshot(request(Method::GET, "/").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    assert!(page.headers().contains_key(header::CONTENT_SECURITY_POLICY));
    let missing = request(Method::GET, "/../secret").body(Body::empty()).unwrap();
    assert_eq!(code(&app, missing).await, StatusCode::NOT_FOUND);
}
