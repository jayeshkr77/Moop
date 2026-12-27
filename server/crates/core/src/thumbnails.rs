use std::{fs::File, io, path::Path};

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThumbnailSize {
    #[default]
    Small,
    /// Big enough to stand in for a photo the browser can't show itself.
    Large,
}

impl ThumbnailSize {
    pub fn pixels(self) -> u32 {
        match self {
            Self::Small => 256,
            Self::Large => 1600,
        }
    }
}

pub trait Thumbnails: Send + Sync {
    /// A JPEG of a photo, a video or an album cover. The caller must have checked that
    /// `file` may be read.
    fn create(&self, file: &Path, size: ThumbnailSize) -> io::Result<File>;
}
