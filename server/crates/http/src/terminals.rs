use axum::{
    Extension, Json,
    extract::{
        Path, State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use bytes::Bytes;
use moop_core::{
    browser::BrowserId,
    terminal::{NewTerminal, TerminalId, TerminalInfo, TerminalSize},
};
use tokio::sync::broadcast::error::RecvError;

use crate::{
    Services,
    access::{REVOKED, revoked},
    files::Failure,
};

/// Application close code: the shell has exited, so there is nothing to reconnect to.
const EXITED: u16 = 4404;
/// Resets the browser's terminal before output is replayed from the start.
const RESET: &[u8] = b"\x1bc";

pub async fn list(State(s): State<Services>) -> Json<Vec<TerminalInfo>> {
    Json(s.terminals.list())
}

pub async fn open(
    State(s): State<Services>,
    Json(request): Json<NewTerminal>,
) -> Result<Json<TerminalInfo>, Failure> {
    Ok(Json(s.terminals.open(request)?))
}

pub async fn close(State(s): State<Services>, Path(id): Path<TerminalId>) {
    s.terminals.close(id);
}

pub async fn connect(
    State(s): State<Services>,
    Path(id): Path<TerminalId>,
    Extension(browser): Extension<BrowserId>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(move |mut socket| async move {
        let code = tokio::select! {
            code = relay(&mut socket, &s, id) => code,
            () = revoked(&*s.gate, &browser) => Some(REVOKED),
        };
        if let Some(code) = code {
            let frame = CloseFrame { code, reason: "".into() };
            let _ = socket.send(Message::Close(Some(frame))).await;
        }
    })
}

/// Binary messages carry terminal input and output; text messages from the browser carry its
/// size as JSON. Returns the close code to send, or None if the browser left.
async fn relay(socket: &mut WebSocket, s: &Services, id: TerminalId) -> Option<u16> {
    loop {
        let Some(mut attached) = s.terminals.attach(id) else { return Some(EXITED) };
        let replay = Bytes::from([RESET, &attached.replay].concat());
        socket.send(Message::Binary(replay)).await.ok()?;
        loop {
            tokio::select! {
                output = attached.output.recv() => match output {
                    Ok(bytes) => socket.send(Message::Binary(bytes)).await.ok()?,
                    // Too far behind to catch up. Start again from the replay.
                    Err(RecvError::Lagged(_)) => break,
                    Err(RecvError::Closed) => return Some(EXITED),
                },
                message = socket.recv() => match message?.ok()? {
                    Message::Binary(input) => s.terminals.write(id, input),
                    Message::Text(text) => {
                        if let Ok(size) = serde_json::from_str::<TerminalSize>(&text) {
                            s.terminals.resize(id, size);
                        }
                    }
                    Message::Close(_) => return None,
                    Message::Ping(_) | Message::Pong(_) => {}
                }
            }
        }
    }
}
