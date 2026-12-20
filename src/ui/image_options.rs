use eframe::egui::{ComboBox, Ui};

use crate::{AppState, enums::ImageSize};

pub(super) fn size(app: &mut AppState, ui: &mut Ui) {
    ComboBox::new("size_combo", "Image size")
        .selected_text(String::from(app.img_size))
        .show_ui(ui, |ui| {
            for size in [ImageSize::Fit, ImageSize::Stretch] {
                ui.selectable_value(&mut app.img_size, size, String::from(size));
            }
        });
}
