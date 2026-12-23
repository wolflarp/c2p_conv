use flate2::Compression;
use serde::{Deserialize, Serialize};

#[derive(Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum ImageSize {
    #[default]
    Fit,
    Stretch,
    Custom
}

#[derive(Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum CompressionLevel {
    Fast,
    #[default]
    Balanced,
    Best
}

impl From<ImageSize> for String {
    fn from(value: ImageSize) -> Self {
        match value {
            ImageSize::Fit       => String::from("Fit (borders)"),
            ImageSize::Stretch   => String::from("Stretch"),
            ImageSize::Custom    => String::from("Custom")
        }
    }
}

impl From<CompressionLevel> for String {
    fn from(value: CompressionLevel) -> Self {
        match value {
            CompressionLevel::Fast      => String::from("Fast"),
            CompressionLevel::Balanced  => String::from("Balanced"),
            CompressionLevel::Best      => String::from("Best")
        }
    }
}

impl From<CompressionLevel> for Compression {
    fn from(value: CompressionLevel) -> Self {
        match value {
            CompressionLevel::Fast      => Compression::fast(),
            CompressionLevel::Balanced  => Compression::new(6),
            CompressionLevel::Best      => Compression::best()
        }
    }
}