pub mod settings_window;

use crate::{Size, enums::ImageSize};

#[derive(Default)]
pub struct Settings {
    pub open: bool,

    pub img_size: ImageSize,
    pub img_size_custom: Size,
}

impl Settings {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self { ..Default::default() }
    }
}