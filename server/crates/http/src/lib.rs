//! Translates HTTP and WebSocket traffic into calls on the core traits.

mod access;
mod assets;
mod editor;
mod events;
mod files;
mod monitor;
mod pairing;
mod session;
mod setup;
mod terminals;
mod web;

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, header},
    middleware,
    response::Response,
    routing::{any, delete, get, post, put},
};
use moop_core::{
    asset::AssetSource,
    browser::BrowserGate,
    editor::Editor,
    files::{FileReader, FileWriter},
    monitor::Monitor,
    setup::Setup,
    terminal::Terminals,
    thumbnails::Thumbnails,
    web::WebBrowser,
};

#[derive(Clone)]
pub struct Services {
    pub gate: Arc<dyn BrowserGate>,
    pub assets: Arc<dyn AssetSource>,
    pub files: Arc<dyn FileReader>,
    pub file_changes: Arc<dyn FileWriter>,
    pub thumbnails: Arc<dyn Thumbnails>,
    pub terminals: Arc<dyn Terminals>,
    pub setup: Arc<dyn Setup>,
    pub web: Arc<dyn WebBrowser>,
    pub monitor: Arc<dyn Monitor>,
    pub editor: Arc<dyn Editor>,
    pub ca_certificate: Arc<str>,
    pub device_name: Arc<str>,
}

pub fn router(services: Services) -> Router {
    // Everything here needs an approved browser. Add new features to this group.
    let approved_only = Router::new()
        .route("/api/session", get(session::show))
        .route("/api/events", get(events::connect))
        .route("/api/setup/{part}", post(setup::start))
        .route("/api/files/places", get(files::places))
        .route("/api/files/list", get(files::list))
        .route("/api/files/view", get(files::view))
        .route("/api/files/thumbnail", get(files::thumbnail))
        .route("/api/files/download", get(files::download))
        .route("/api/files/upload", put(files::upload))
        .route("/api/files/create-folder", post(files::create_folder))
        .route("/api/files/create-file", post(files::create_file))
        .route("/api/files/rename", post(files::rename))
        .route("/api/files/copy", post(files::copy))
        .route("/api/files/move", post(files::relocate))
        .route("/api/files/delete", post(files::delete))
        .route("/api/terminals", get(terminals::list).post(terminals::open))
        .route("/api/terminals/{id}", delete(terminals::close))
        .route("/api/terminals/{id}/socket", get(terminals::connect))
        .route("/api/web/start", post(web::start))
        .route("/api/web/screen", get(web::screen))
        .route("/api/web/sound", get(web::sound))
        .route("/api/monitor/socket", get(monitor::connect))
        .route("/api/monitor/processes/{pid}", delete(monitor::end_process))
        .route_layer(middleware::from_fn_with_state(services.clone(), access::require_approval));

    // Sets its own headers, because its pages need different rules than Moop's.
    let editor = Router::new()
        .route(&format!("{}/", editor::PREFIX), any(editor::proxy))
        .route(&format!("{}/{{*path}}", editor::PREFIX), any(editor::proxy))
        .route_layer(middleware::from_fn_with_state(services.clone(), access::require_approval));

    let open = Router::new()
        .route("/api/pair", post(pairing::request))
        .route("/api/pair/status", post(pairing::status))
        .route("/ca.crt", get(assets::ca_certificate));

    approved_only
        .merge(open)
        .fallback(assets::serve)
        .layer(middleware::map_response(security_headers))
        .merge(editor)
        .layer(middleware::from_fn(access::require_same_origin))
        .with_state(services)
}

async fn security_headers(mut response: Response) -> Response {
    const HEADERS: [(HeaderName, &str); 3] = [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
             frame-ancestors 'self'; base-uri 'none'; form-action 'self'",
        ),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "same-origin"),
    ];
    for (name, value) in HEADERS {
        response.headers_mut().entry(name).or_insert(HeaderValue::from_static(value));
    }
    response
}
