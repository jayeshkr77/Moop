use std::{
    fs,
    io::{self, Write},
    net::IpAddr,
    path::{Path, PathBuf},
    sync::Arc,
};

use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, GeneralSubtree, IsCa, Issuer, KeyPair, KeyUsagePurpose,
    NameConstraints, SanType,
};
use rustls::{
    crypto::ring::sign::any_ecdsa_type,
    pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
    sign::CertifiedKey,
};
use time::{Duration, OffsetDateTime};

/// Browsers reject server certificates that live longer than about 13 months.
const SERVER_DAYS: i64 = 390;
const AUTHORITY_DAYS: i64 = 3650;
/// Certificates are reused up to this age.
const REUSE: std::time::Duration = std::time::Duration::from_secs(330 * 24 * 3600);

#[derive(Debug, thiserror::Error)]
pub enum TlsError {
    #[error("certificate files: {0}")]
    Io(#[from] io::Error),
    #[error("certificate: {0}")]
    Certificate(#[from] rcgen::Error),
    #[error("certificate key: {0}")]
    Key(#[from] rustls::Error),
}

pub struct Authority {
    issuer: Issuer<'static, KeyPair>,
    certificate_pem: String,
    dir: PathBuf,
}

impl Authority {
    /// Loads this phone's authority from `dir`, creating it on first use.
    pub fn load_or_create(dir: &Path) -> Result<Self, TlsError> {
        let (certificate_path, key_path) = (dir.join("ca.crt"), dir.join("ca.key"));
        if !certificate_path.exists() || !key_path.exists() {
            let key = KeyPair::generate()?;
            let certificate = authority_params().self_signed(&key)?;
            write_private(&key_path, &key.serialize_pem())?;
            fs::write(&certificate_path, certificate.pem())?;
        }
        let certificate_pem = fs::read_to_string(certificate_path)?;
        let key = KeyPair::from_pem(&fs::read_to_string(key_path)?)?;
        let issuer = Issuer::from_ca_cert_pem(&certificate_pem, key)?;
        Ok(Self { issuer, certificate_pem, dir: dir.to_owned() })
    }

    pub fn certificate_pem(&self) -> &str {
        &self.certificate_pem
    }

    /// A server certificate valid for `addresses` and localhost. The last one is kept and given
    /// again for the same addresses: a browser that was told to accept a certificate would
    /// otherwise warn about a new one after every restart.
    pub fn issue(&self, addresses: &[IpAddr]) -> Result<Arc<CertifiedKey>, TlsError> {
        let mut names: Vec<_> = addresses.iter().map(IpAddr::to_string).collect();
        names.sort();
        let names = names.join(" ");
        let path = self.dir.join("server.pem");
        if let Some(kept) = reusable(&path, &names) {
            return Ok(kept);
        }
        let pem = self.create(addresses)?;
        if !addresses.is_empty() {
            write_private(&path, &format!("{names}\n{pem}"))?;
        }
        certified(&pem)
    }

    /// The certificate and its key, as PEM.
    fn create(&self, addresses: &[IpAddr]) -> Result<String, TlsError> {
        let mut params = CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into()])?;
        params.subject_alt_names.extend(addresses.iter().copied().map(SanType::IpAddress));
        params.distinguished_name = name("Moop");
        params.not_before = OffsetDateTime::now_utc() - Duration::days(1);
        params.not_after = OffsetDateTime::now_utc() + Duration::days(SERVER_DAYS);
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        params.use_authority_key_identifier_extension = true;

        let key = KeyPair::generate()?;
        let certificate = params.signed_by(&key, &self.issuer)?;
        Ok(certificate.pem() + &key.serialize_pem())
    }
}

fn certified(pem: &str) -> Result<Arc<CertifiedKey>, TlsError> {
    let broken = |_| io::Error::from(io::ErrorKind::InvalidData);
    let certificate = CertificateDer::from_pem_slice(pem.as_bytes()).map_err(broken)?;
    let key = PrivateKeyDer::from_pem_slice(pem.as_bytes()).map_err(broken)?;
    Ok(Arc::new(CertifiedKey::new(vec![certificate], any_ecdsa_type(&key)?)))
}

/// The certificate in `path`, if it is for exactly `names` and not about to expire.
fn reusable(path: &Path, names: &str) -> Option<Arc<CertifiedKey>> {
    let age = fs::metadata(path).ok()?.modified().ok()?.elapsed().ok()?;
    let text = fs::read_to_string(path).ok()?;
    let (kept_for, pem) = text.split_once('\n')?;
    (age < REUSE && kept_for == names && !names.is_empty()).then(|| certified(pem).ok())?
}

/// The authority may only vouch for private addresses and localhost. If its key ever
/// leaked, it could not be used to impersonate a public website.
fn authority_params() -> CertificateParams {
    let mut params = CertificateParams::default();
    params.distinguished_name = name("Moop (this phone)");
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    params.not_before = OffsetDateTime::now_utc() - Duration::days(1);
    params.not_after = OffsetDateTime::now_utc() + Duration::days(AUTHORITY_DAYS);
    params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::DnsName("localhost".into()),
            subnet([10, 0, 0, 0], [255, 0, 0, 0]),
            subnet([172, 16, 0, 0], [255, 240, 0, 0]),
            subnet([192, 168, 0, 0], [255, 255, 0, 0]),
            subnet([127, 0, 0, 0], [255, 0, 0, 0]),
        ],
        excluded_subtrees: vec![],
    });
    params
}

fn subnet(address: [u8; 4], mask: [u8; 4]) -> GeneralSubtree {
    GeneralSubtree::IpAddress(CidrSubnet::V4(address, mask))
}

fn name(common: &str) -> DistinguishedName {
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, common);
    name
}

fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(contents.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::{
        RootCertStore,
        client::{WebPkiServerVerifier, danger::ServerCertVerifier},
        pki_types::{ServerName, UnixTime},
    };

    fn trusts(authority: &Authority, certificate: &CertifiedKey, host: &str) -> bool {
        let root = CertificateDer::from_pem_slice(authority.certificate_pem().as_bytes()).unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(root).unwrap();
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier =
            WebPkiServerVerifier::builder_with_provider(roots.into(), provider).build().unwrap();
        let name = ServerName::try_from(host.to_owned()).unwrap();
        verifier.verify_server_cert(&certificate.cert[0], &[], &name, &[], UnixTime::now()).is_ok()
    }

    #[test]
    fn certificate_covers_the_current_address_only() {
        let dir = tempfile::tempdir().unwrap();
        let authority = Authority::load_or_create(dir.path()).unwrap();
        let certificate = authority.issue(&["192.168.1.20".parse().unwrap()]).unwrap();
        assert!(trusts(&authority, &certificate, "192.168.1.20"));
        assert!(trusts(&authority, &certificate, "localhost"));
        assert!(!trusts(&authority, &certificate, "192.168.1.21"));
    }

    #[test]
    fn public_addresses_are_refused_by_the_constraints() {
        let dir = tempfile::tempdir().unwrap();
        let authority = Authority::load_or_create(dir.path()).unwrap();
        let certificate = authority.issue(&["8.8.8.8".parse().unwrap()]).unwrap();
        assert!(!trusts(&authority, &certificate, "8.8.8.8"));
    }

    #[test]
    fn authority_is_kept_between_runs() {
        let dir = tempfile::tempdir().unwrap();
        let first = Authority::load_or_create(dir.path()).unwrap();
        let second = Authority::load_or_create(dir.path()).unwrap();
        assert_eq!(first.certificate_pem(), second.certificate_pem());
        let certificate = second.issue(&["10.0.0.5".parse().unwrap()]).unwrap();
        assert!(trusts(&first, &certificate, "10.0.0.5"));
    }

    #[test]
    fn certificate_is_kept_until_the_address_changes() {
        let dir = tempfile::tempdir().unwrap();
        let issue = |ip: &str| {
            let authority = Authority::load_or_create(dir.path()).unwrap();
            // Every start begins without addresses, which must not replace the kept one.
            authority.issue(&[]).unwrap();
            let certificate = authority.issue(&[ip.parse().unwrap()]).unwrap();
            assert!(trusts(&authority, &certificate, ip));
            certificate.cert[0].clone()
        };
        let first = issue("192.168.1.50");
        assert_eq!(first, issue("192.168.1.50"));
        assert_ne!(first, issue("192.168.1.7"));
    }
}
