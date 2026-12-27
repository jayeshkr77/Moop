use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use moop_core::browser::{BrowserGate, BrowserId};
use tokio::sync::broadcast::error::RecvError;

use crate::Services;

/// Application close code telling the page its access was withdrawn.
pub const REVOKED: u16 = 4401;

/// The `__Host-` prefix makes browsers insist on Secure, Path=/ and no Domain.
const COOKIE: &str = "__Host-moop";
/// 400 days, the longest lifetime browsers honour.
const COOKIE_SECONDS: u32 = 34_560_000;

pub fn session_cookie(token: &str) -> String {
    format!("{COOKIE}={token}; Path=/; Max-Age={COOKIE_SECONDS}; Secure; HttpOnly; SameSite=Strict")
}

/// Whether a `name=value` pair is the one made by [`session_cookie`].
pub fn is_session_cookie(pair: &str) -> bool {
    pair.split_once('=').is_some_and(|(name, _)| name == COOKIE)
}

/// Rejects unapproved browsers and passes the browser's identity on to handlers.
pub async fn require_approval(
    State(services): State<Services>,
    mut request: Request,
    next: Next,
) -> Response {
    match token(request.headers()).and_then(|t| services.gate.authenticate(t)) {
        Some(id) => {
            request.extensions_mut().insert(id);
            next.run(request).await
        }
        None => StatusCode::UNAUTHORIZED.into_response(),
    }
}

/// Completes when the browser loses access. Every long-lived connection must watch this.
pub async fn revoked(gate: &dyn BrowserGate, id: &BrowserId) {
    let mut revocations = gate.revocations();
    // Checked after subscribing, in case access was withdrawn just before.
    while gate.is_approved(id) {
        if let Err(RecvError::Closed) = revocations.recv().await {
            return;
        }
    }
}

/// Stops other websites from making this browser act on the phone.
pub async fn require_same_origin(request: Request, next: Next) -> Response {
    let changes_state = !matches!(*request.method(), Method::GET | Method::HEAD);
    let upgrades = request.headers().contains_key(header::UPGRADE);
    if (changes_state || upgrades) && !same_origin(request.headers(), request.uri()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}

fn same_origin(headers: &HeaderMap, uri: &Uri) -> bool {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    // HTTP/2 carries the host in the URI instead of a Host header.
    let host = text(header::HOST).or(uri.authority().map(|a| a.as_str()));
    match (text(header::ORIGIN).and_then(|o| o.strip_prefix("https://")), host) {
        (Some(origin), Some(host)) => origin == host,
        _ => false,
    }
}

fn token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == COOKIE).then_some(value))
}
