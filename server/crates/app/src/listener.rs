use std::{
    io,
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, RwLock},
    time::Duration,
};

use axum::Router;
use hyper_util::{
    rt::{TokioExecutor, TokioIo},
    server::conn::auto,
    service::TowerToHyperService,
};
use moop_tls::CertificateSwitch;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_rustls::{TlsAcceptor, rustls};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

/// Addresses of the phone's own Wi-Fi, hotspot or cable networks. Connections arriving
/// anywhere else, such as over mobile data, are dropped before any bytes are read.
#[derive(Clone, Default)]
pub struct LocalAddresses(Arc<RwLock<Vec<IpAddr>>>);

impl LocalAddresses {
    pub fn set(&self, addresses: Vec<IpAddr>) {
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = addresses;
    }

    fn allows(&self, stream: &TcpStream) -> bool {
        stream.local_addr().is_ok_and(|local| {
            local.ip().is_loopback()
                || self.0.read().unwrap_or_else(|e| e.into_inner()).contains(&local.ip())
        })
    }
}

pub async fn bind(port: u16) -> io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await
}

pub fn tls_config(certificates: Arc<CertificateSwitch>) -> Result<TlsAcceptor, rustls::Error> {
    // Deprecated for lacking post-quantum key exchange. Its replacement needs a C++ toolchain
    // to cross-compile, which isn't worth it for connections that stay on a local network.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_cert_resolver(certificates);
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(TlsAcceptor::from(Arc::new(config)))
}

pub async fn serve_https(
    listener: TcpListener,
    tls: TlsAcceptor,
    app: Router,
    addresses: LocalAddresses,
) {
    loop {
        let stream = accept(&listener, &addresses).await;
        let (tls, app) = (tls.clone(), app.clone());
        tokio::spawn(async move {
            let Ok(Ok(stream)) = timeout(HANDSHAKE_TIMEOUT, tls.accept(stream)).await else {
                return;
            };
            let _ = auto::Builder::new(TokioExecutor::new())
                .serve_connection_with_upgrades(TokioIo::new(stream), TowerToHyperService::new(app))
                .await;
        });
    }
}

/// Plain HTTP only ever answers with the HTTPS address.
pub async fn serve_redirect(listener: TcpListener, https_port: u16, addresses: LocalAddresses) {
    loop {
        let mut stream = accept(&listener, &addresses).await;
        tokio::spawn(async move {
            let Ok(local) = stream.local_addr() else { return };
            let mut request = [0; 2048];
            let _ = timeout(HANDSHAKE_TIMEOUT, stream.read(&mut request)).await;
            let response = format!(
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: https://{}:{https_port}/\r\n\
                 Content-Length: 0\r\nConnection: close\r\n\r\n",
                local.ip()
            );
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}

async fn accept(listener: &TcpListener, addresses: &LocalAddresses) -> TcpStream {
    loop {
        match listener.accept().await {
            Ok((stream, _)) if addresses.allows(&stream) => {
                let _ = stream.set_nodelay(true);
                return stream;
            }
            Ok(_) => {}
            // Usually out of file descriptors; give connections a moment to close.
            Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
        }
    }
}
