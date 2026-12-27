use axum::{
    Extension, Json,
    extract::{
        State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use bytes::Bytes;
use moop_core::{browser::BrowserId, stream::Stream};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    Services,
    access::{REVOKED, revoked},
    files::Failure,
};

/// Application close codes. The display allows one viewer, so a new one ends the last.
const REPLACED: u16 = 4409;
const CLOSED: u16 = 4410;

const LARGEST_PIECE: usize = 64 << 10;
/// 20 ms of sound.
const SOUND_PIECE: usize = 48_000 / 50 * 4;

#[derive(Deserialize)]
pub struct Start {
    scale: f32,
}

/// Makes sure the browser runs. Separate from the socket, which couldn't say what went wrong.
pub async fn start(State(s): State<Services>, Json(start): Json<Start>) -> Result<(), Failure> {
    s.web.screen(start.scale).await?;
    Ok(())
}

pub async fn screen(
    State(s): State<Services>,
    Extension(browser): Extension<BrowserId>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |mut socket| async move {
        let code = tokio::select! {
            code = show(&mut socket, &s) => code,
            () = revoked(&*s.gate, &browser) => Some(REVOKED),
        };
        if let Some(code) = code {
            let frame = CloseFrame { code, reason: "".into() };
            let _ = socket.send(Message::Close(Some(frame))).await;
        }
    })
}

/// Returns the close code to send, or None if the viewer left.
async fn show(socket: &mut WebSocket, s: &Services) -> Option<u16> {
    // Not started here: a viewer that reconnects must not reopen a browser someone closed.
    if !s.web.is_open() {
        return Some(CLOSED);
    }
    let Ok(display) = s.web.screen(1.0).await else { return Some(CLOSED) };
    relay(socket, display).await?;
    Some(if s.web.is_open() { REPLACED } else { CLOSED })
}

/// Returns None if the viewer left, and Some when the display ended the connection.
async fn relay(socket: &mut WebSocket, display: Box<dyn Stream>) -> Option<()> {
    let (mut from_display, mut to_display) = tokio::io::split(display);
    let mut piece = vec![0; LARGEST_PIECE];
    loop {
        tokio::select! {
            read = from_display.read(&mut piece) => match read {
                Ok(0) | Err(_) => return Some(()),
                Ok(length) => {
                    let piece = Bytes::copy_from_slice(&piece[..length]);
                    socket.send(Message::Binary(piece)).await.ok()?;
                }
            },
            message = socket.recv() => match message?.ok()? {
                Message::Binary(input) => {
                    if to_display.write_all(&input).await.is_err() {
                        return Some(());
                    }
                }
                Message::Close(_) => return None,
                Message::Text(_) | Message::Ping(_) | Message::Pong(_) => {}
            }
        }
    }
}

pub async fn sound(
    State(s): State<Services>,
    Extension(browser): Extension<BrowserId>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |mut socket| async move {
        tokio::select! {
            _ = play(&mut socket, &s) => {}
            () = revoked(&*s.gate, &browser) => {}
        }
    })
}

/// Sends sound for as long as there is a listener.
async fn play(socket: &mut WebSocket, s: &Services) -> Option<()> {
    let mut sound = s.web.sound().await.ok()?;
    let mut piece = [0; SOUND_PIECE];
    let mut filled = 0;
    loop {
        tokio::select! {
            read = sound.read(&mut piece[filled..]) => {
                filled += read.ok().filter(|length| *length > 0)?;
                if filled < piece.len() {
                    continue;
                }
                filled = 0;
                // Silence would otherwise keep the network and both processors busy.
                if piece.iter().any(|byte| *byte != 0) {
                    socket.send(Message::Binary(Bytes::copy_from_slice(&piece))).await.ok()?;
                }
            }
            message = socket.recv() => if let Message::Close(_) = message?.ok()? {
                return None;
            }
        }
    }
}
