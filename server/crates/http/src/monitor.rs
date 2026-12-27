use std::time::Duration;

use axum::{
    Extension,
    extract::{
        Path, State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use moop_core::browser::BrowserId;

use crate::{
    Services,
    access::{REVOKED, revoked},
    files::Failure,
};

const INTERVAL: Duration = Duration::from_secs(1);
/// Usage is a difference, so the first reading needs a second one soon after.
const FIRST: Duration = Duration::from_millis(250);

pub async fn end_process(State(s): State<Services>, Path(pid): Path<i32>) -> Result<(), Failure> {
    Ok(s.monitor.end_process(pid)?)
}

pub async fn connect(
    State(s): State<Services>,
    Extension(browser): Extension<BrowserId>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |mut socket| async move {
        tokio::select! {
            _ = run(&mut socket, &s) => {}
            () = revoked(&*s.gate, &browser) => {
                let frame = CloseFrame { code: REVOKED, reason: "".into() };
                let _ = socket.send(Message::Close(Some(frame))).await;
            }
        }
    })
}

/// Sends a snapshot every second until the browser leaves.
async fn run(socket: &mut WebSocket, s: &Services) -> Option<()> {
    let mut sampler = s.monitor.watch();
    sampler.sample();
    let mut wait = FIRST;
    loop {
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            message = socket.recv() => match message?.ok()? {
                Message::Close(_) => return None,
                _ => continue,
            }
        }
        wait = INTERVAL;
        let (returned, snapshot) = tokio::task::spawn_blocking(move || {
            let snapshot = sampler.sample();
            (sampler, snapshot)
        })
        .await
        .ok()?;
        sampler = returned;
        socket.send(Message::Text(serde_json::to_string(&snapshot).ok()?.into())).await.ok()?;
    }
}
