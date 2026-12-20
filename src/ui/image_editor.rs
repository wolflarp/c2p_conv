use eframe::egui::{Button, Ui};

use crate::AppState;

pub(super) fn button(_app: &mut AppState, ui: &mut Ui) {
    ui.add_enabled(false, Button::new("Image editor (wip)"));
}