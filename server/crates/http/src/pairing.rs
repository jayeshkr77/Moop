use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use moop_core::browser::{PairingError, PairingStatus};
use serde::Deserialize;
use serde_json::json;

use crate::{Services, access::session_cookie};

#[derive(Deserialize)]
pub struct StatusRequest {
    ticket: String,
}

pub async fn request(State(services): State<Services>, headers: HeaderMap) -> Response {
    let agent = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    match services.gate.request(&describe(agent)) {
        Ok(ticket) => Json(ticket).into_response(),
        Err(e) => failure(e),
    }
}

pub async fn status(State(services): State<Services>, Json(body): Json<StatusRequest>) -> Response {
    match services.gate.status(&body.ticket) {
        Ok(PairingStatus::Pending) => Json(json!({ "status": "pending" })).into_response(),
        Ok(PairingStatus::Closed) => Json(json!({ "status": "closed" })).into_response(),
        Ok(PairingStatus::Approved { token }) => {
            let cookie = [(header::SET_COOKIE, session_cookie(&token))];
            (cookie, Json(json!({ "status": "approved" }))).into_response()
        }
        Err(e) => failure(e),
    }
}

fn failure(error: PairingError) -> Response {
    let status = match error {
        PairingError::TooMany => StatusCode::TOO_MANY_REQUESTS,
        PairingError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({ "error": error.to_string() }))).into_response()
}

/// "Chrome on Windows": enough for a person to recognise their own browser.
fn describe(agent: &str) -> String {
    // Order matters: Edge and Opera also claim to be Chrome, and Chrome claims Safari.
    const BROWSERS: [(&str, &str); 5] = [
        ("Edg/", "Edge"),
        ("OPR/", "Opera"),
        ("Firefox/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ];
    const SYSTEMS: [(&str, &str); 7] = [
        ("Windows", "Windows"),
        ("Android", "Android"),
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Mac OS", "Mac"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ];
    let find = |names: &[(&str, &'static str)], other| {
        names.iter().find(|(key, _)| agent.contains(key)).map_or(other, |(_, name)| *name)
    };
    format!("{} on {}", find(&BROWSERS, "Browser"), find(&SYSTEMS, "unknown system"))
}

#[cfg(test)]
mod tests {
    use super::describe;

    #[test]
    fn names_common_browsers() {
        let chrome = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/140.0 Safari/537.36";
        assert_eq!(describe(chrome), "Chrome on Windows");
        assert_eq!(describe(&format!("{chrome} Edg/140.0")), "Edge on Windows");
        assert_eq!(describe(""), "Browser on unknown system");
    }
}
