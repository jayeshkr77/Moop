use std::time::Duration;

use axum::{
    Extension,
    extract::{
        State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use moop_core::{
    browser::BrowserId,
    setup::{Part, SetupStatus},
};
use serde::Serialize;
use tokio::sync::watch::Receiver;

use crate::{
    Services,
    access::{REVOKED, revoked},
};

const HEARTBEAT: Duration = Duration::from_secs(20);

/// Things the page hears about without asking.
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event<'a> {
    Setup { part: Part, status: &'a SetupStatus },
    Battery { percent: u8, charging: bool },
}

pub async fn connect(
    State(services): State<Services>,
    Extension(id): Extension<BrowserId>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |mut socket| async move {
        let was_revoked = tokio::select! {
            _ = run(&mut socket, &services) => false,
            () = revoked(&*services.gate, &id) => true,
        };
        if was_revoked {
            let frame = CloseFrame { code: REVOKED, reason: "revoked".into() };
            let _ = socket.send(Message::Close(Some(frame))).await;
        }
    })
}

/// Holds the page's live connection until it leaves.
async fn run(socket: &mut WebSocket, services: &Services) -> Option<()> {
    let mut heartbeat = tokio::time::interval(HEARTBEAT);
    let [mut tools, mut browser] = Part::ALL.map(|part| services.setup.status(part));
    tools.mark_changed();
    browser.mark_changed();
    let mut device = services.monitor.device();
    device.mark_changed();
    let mut battery = None;
    loop {
        tokio::select! {
            changed = tools.changed() => {
                changed.ok()?;
                send_setup(socket, Part::Tools, &mut tools).await?;
            }
            changed = browser.changed() => {
                changed.ok()?;
                send_setup(socket, Part::Browser, &mut browser).await?;
            }
            changed = device.changed() => {
                changed.ok()?;
                let now = device
                    .borrow_and_update()
                    .as_ref()
                    .map(|d| (d.battery.percent, d.battery.charging));
                // Other readings change every second while the monitor is open.
                let Some((percent, charging)) = now.filter(|_| now != battery) else { continue };
                battery = now;
                let text = serde_json::to_string(&Event::Battery { percent, charging }).ok()?;
                socket.send(Message::Text(text.into())).await.ok()?;
            }
            _ = heartbeat.tick() => socket.send(Message::Ping(Default::default())).await.ok()?,
            message = socket.recv() => {
                if let Message::Close(_) = message?.ok()? {
                    return None;
                }
            }
        }
    }
}

async fn send_setup(
    socket: &mut WebSocket,
    part: Part,
    status: &mut Receiver<SetupStatus>,
) -> Option<()> {
    let status = status.borrow_and_update().clone();
    let text = serde_json::to_string(&Event::Setup { part, status: &status }).ok()?;
    socket.send(Message::Text(text.into())).await.ok()
}
