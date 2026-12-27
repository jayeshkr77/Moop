//! Wires the concrete pieces together. The Android app runs this as a child process.

mod assets;
mod config;
mod control;
mod listener;
mod places;
mod thumbnails;

use std::{error::Error, sync::Arc};

use moop_auth::{FileBrowserStore, Pairing};
use moop_chromium::Chromium;
use moop_editor::CodeServer;
use moop_files::LocalFiles;
use moop_http::{Services, router};
use moop_monitor::PhoneMonitor;
use moop_packages::Toolchain;
use moop_terminal::ShellTerminals;
use moop_tls::{Authority, CertificateSwitch};
use tokio::sync::watch;

use crate::{
    assets::EmbeddedAssets, config::Config, control::Control, listener::LocalAddresses,
    thumbnails::AndroidThumbnails,
};

#[tokio::main] // One thread for each processor core.
async fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::from_args(std::env::args().skip(1))?;
    std::fs::create_dir_all(&config.data_dir)?;

    let pairing =
        Arc::new(Pairing::new(FileBrowserStore::new(config.data_dir.join("browsers.json")))?);
    let authority = Authority::load_or_create(&config.data_dir)?;
    let certificates = Arc::new(CertificateSwitch::new(authority.issue(&[])?));
    let addresses = LocalAddresses::default();

    let tools = Arc::new(Toolchain::new(&config.files_dir, config.bootstrap)?);
    if let Err(e) = places::link_storage(tools.home()) {
        eprintln!("no shortcut to phone storage: {e}");
    }
    let files = Arc::new(LocalFiles::new(places::on_phone(tools.home())));
    let (thumbnails, thumbnail_requests) =
        AndroidThumbnails::new(config.cache_dir.join("thumbnails"))?;
    let thumbnails = Arc::new(thumbnails);
    let editor_socket = config.cache_dir.join("editor.sock");
    let editor = CodeServer::new(tools.clone(), tools.code_server(), editor_socket);
    let web = Chromium::new(tools.clone(), tools.chromium(), config.cache_dir.join("chromium"));
    let (device, device_status) = watch::channel(None);
    let (watchers, watcher_count) = watch::channel(0);
    let monitor = PhoneMonitor::new(tools.home().to_owned(), device_status, watchers);

    let app = router(Services {
        gate: pairing.clone(),
        files: files.clone(),
        file_changes: files,
        thumbnails: thumbnails.clone(),
        terminals: Arc::new(ShellTerminals::new(tools.clone())),
        setup: tools,
        web: Arc::new(web),
        monitor: Arc::new(monitor),
        editor: Arc::new(editor),
        assets: Arc::new(EmbeddedAssets),
        ca_certificate: authority.certificate_pem().into(),
        device_name: config.device_name.into(),
    });

    let https = listener::bind(config.https_port).await?;
    let http = listener::bind(config.http_port).await?;
    let tls = listener::tls_config(certificates.clone())?;
    tokio::spawn(listener::serve_https(https, tls, app, addresses.clone()));
    tokio::spawn(listener::serve_redirect(http, config.https_port, addresses.clone()));

    // Returns when the Android app closes our stdin, so the server never outlives it.
    Control {
        admin: pairing,
        authority,
        certificates,
        addresses,
        thumbnails,
        thumbnail_requests,
        device,
        watchers: watcher_count,
        https_port: config.https_port,
    }
    .run()
    .await?;
    Ok(())
}
