#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Identity,
    Brotli,
}

pub struct Asset {
    pub bytes: &'static [u8],
    pub encoding: Encoding,
}

/// Provides the built web interface.
pub trait AssetSource: Send + Sync {
    /// Returns the best available form of `path`, compressed only if `accepts_brotli`.
    fn get(&self, path: &str, accepts_brotli: bool) -> Option<Asset>;
}
