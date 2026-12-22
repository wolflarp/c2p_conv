pub mod settings_window;

use crate::{Size, enums::{CompressionLevel, ImageSize}};

#[derive(Default)]
pub struct Settings {
    pub open: bool,

    pub img_size: ImageSize,
    pub img_size_custom: Size,

    pub compression_level: CompressionLevel
}

impl Settings {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self { ..Default::default() }
    }
}