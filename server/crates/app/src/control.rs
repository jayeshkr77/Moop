use std::{error::Error, net::IpAddr, sync::Arc};

use moop_core::{
    browser::{ApprovedBrowser, BrowserAdmin, BrowserId, PendingBrowser},
    monitor::DeviceStatus,
};
use moop_tls::{Authority, CertificateSwitch};
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Stdout},
    sync::{mpsc::UnboundedReceiver, watch},
};

use crate::{
    listener::LocalAddresses,
    thumbnails::{AndroidThumbnails, ThumbnailRequest},
};

/// Messages from the Android app, one JSON object per line on stdin.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Command {
    Addresses {
        ips: Vec<IpAddr>,
    },
    Approve {
        id: BrowserId,
    },
    Deny {
        id: BrowserId,
    },
    Revoke {
        id: BrowserId,
    },
    /// Answers `Event::Thumbnail`.
    Thumbnail {
        id: u64,
        drawn: bool,
    },
    /// The battery and the like, sent when it changes and every second while watched.
    Device {
        status: Box<DeviceStatus>,
    },
}

/// Messages to the Android app, one JSON object per line on stdout.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    Ready {
        port: u16,
    },
    Browsers {
        pending: Vec<PendingBrowser>,
        approved: Vec<ApprovedBrowser>,
    },
    Thumbnail(ThumbnailRequest),
    /// Whether anyone has the system monitor open.
    Watch {
        on: bool,
    },
    Error {
        message: String,
    },
}

/// The private channel to the Android app. Only our parent process can reach it.
pub struct Control {
    pub admin: Arc<dyn BrowserAdmin>,
    pub authority: Authority,
    pub certificates: Arc<CertificateSwitch>,
    pub addresses: LocalAddresses,
    pub thumbnails: Arc<AndroidThumbnails>,
    pub thumbnail_requests: UnboundedReceiver<ThumbnailRequest>,
    pub device: watch::Sender<Option<DeviceStatus>>,
    pub watchers: watch::Receiver<usize>,
    pub https_port: u16,
}

impl Control {
    pub async fn run(mut self) -> Result<(), Box<dyn Error>> {
        let mut input = BufReader::new(tokio::io::stdin()).lines();
        let mut output = tokio::io::stdout();
        let mut changes = self.admin.changes();
        // Notices expired requests, which nothing else would trigger.
        let mut sweep = tokio::time::interval(std::time::Duration::from_secs(15));

        send(&mut output, &Event::Ready { port: self.https_port }).await?;
        send(&mut output, &self.browsers()).await?;
        loop {
            tokio::select! {
                line = input.next_line() => {
                    let Some(line) = line? else { return Ok(()) };
                    if let Err(e) = self.handle(&line) {
                        send(&mut output, &Event::Error { message: e.to_string() }).await?;
                    }
                }
                changed = changes.changed() => {
                    changed?;
                    send(&mut output, &self.browsers()).await?;
                }
                Some(request) = self.thumbnail_requests.recv() => {
                    send(&mut output, &Event::Thumbnail(request)).await?;
                }
                Ok(()) = self.watchers.changed() => {
                    let on = *self.watchers.borrow_and_update() > 0;
                    send(&mut output, &Event::Watch { on }).await?;
                }
                _ = sweep.tick() => { self.admin.pending(); }
            }
        }
    }

    fn handle(&self, line: &str) -> Result<(), Box<dyn Error>> {
        match serde_json::from_str(line)? {
            Command::Addresses { ips } => {
                self.certificates.replace(self.authority.issue(&ips)?);
                self.addresses.set(ips);
            }
            Command::Approve { id } => self.admin.approve(&id),
            Command::Deny { id } => self.admin.deny(&id),
            Command::Thumbnail { id, drawn } => self.thumbnails.finished(id, drawn),
            Command::Device { status } => {
                self.device.send_replace(Some(*status));
            }
            Command::Revoke { id } => self.admin.revoke(&id)?,
        }
        Ok(())
    }

    fn browsers(&self) -> Event {
        Event::Browsers { pending: self.admin.pending(), approved: self.admin.approved() }
    }
}

async fn send(output: &mut Stdout, event: &Event) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(event)?;
    line.push(b'\n');
    output.write_all(&line).await?;
    output.flush().await
}
