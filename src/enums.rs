#[derive(Default, PartialEq, Eq)]
pub enum ImageSize {
    #[default]
    SqFit,
    SqStretch,
    Original,
    CalcScreen
}