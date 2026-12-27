use moop_core::asset::{Asset, AssetSource, Encoding};

// Sorted by name; see build.rs.
include!(concat!(env!("OUT_DIR"), "/web_files.rs"));

/// The web interface compiled into this binary, with `.br` siblings made at build time.
pub struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn get(&self, path: &str, accepts_brotli: bool) -> Option<Asset> {
        if accepts_brotli && let Some(bytes) = find(&format!("{path}.br")) {
            return Some(Asset { bytes, encoding: Encoding::Brotli });
        }
        find(path).map(|bytes| Asset { bytes, encoding: Encoding::Identity })
    }
}

fn find(path: &str) -> Option<&'static [u8]> {
    WEB_FILES.binary_search_by_key(&path, |(name, _)| name).ok().map(|i| WEB_FILES[i].1)
}
