#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum ImageSize {
    #[default]
    Fit,
    Stretch,
    Custom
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