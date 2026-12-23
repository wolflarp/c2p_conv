pub mod settings_window;
pub mod settings_save_load;
pub mod helper;

use serde::{Deserialize, Serialize};

use crate::{Size, enums::{CompressionLevel, ImageSize}};

#[derive(Default, Deserialize, Serialize)]
pub struct Settings {
    #[serde(skip)]
    pub open: bool,

    pub load_path: String,

    pub img_size: ImageSize,
    pub img_size_custom: Size,

    pub compression_level: CompressionLevel
}

impl Settings {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self { 
            img_size_custom: [310, 401],
            ..Default::default()
        }
    }
}