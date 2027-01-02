//! Serve the same local fonts in dev and in the immutable assets directory.
use std::sync::LazyLock;

use crate::render::fingerprint;

pub const LICENSE: &str = include_str!("../apps/footers/fonts/OFL.txt");

pub struct Font {
    pub family: &'static str,
    pub filename: String,
    pub data: &'static [u8],
}

impl Font {
    fn new(family: &'static str, name: &str, data: &'static [u8]) -> Self {
        Self {
            family,
            filename: format!("{name}-{}.woff2", fingerprint(data)),
            data,
        }
    }
}

pub static FONTS: LazyLock<[Font; 2]> = LazyLock::new(|| {
    [
        Font::new(
            "Geist",
            "geist",
            include_bytes!("../apps/footers/fonts/geist.woff2"),
        ),
        Font::new(
            "Geist Mono",
            "geist-mono",
            include_bytes!("../apps/footers/fonts/geist-mono.woff2"),
        ),
    ]
});
