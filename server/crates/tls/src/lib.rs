//! A certificate authority unique to this phone, and the server certificate it issues.

mod authority;
mod resolver;

pub use authority::{Authority, TlsError};
pub use resolver::CertificateSwitch;
