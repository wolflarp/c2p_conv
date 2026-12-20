use eframe::egui::{ComboBox, Slider, Ui, Widget};

use crate::{AppState, enums::ImageSize};

pub(super) fn size(app: &mut AppState, ui: &mut Ui) {
    ComboBox::new("size_combo", "Image size")
        .selected_text(String::from(app.img_size))
        .show_ui(ui, |ui| {
            for size in [ImageSize::Fit, ImageSize::Stretch, ImageSize::Custom] {
                ui.selectable_value(&mut app.img_size, size, String::from(size));
            }
        });

    if app.img_size == ImageSize::Custom {
        Slider::new(&mut app.img_size_custom.x, 1.0..=310.0).step_by(1.0).fixed_decimals(0).ui(ui);
        Slider::new(&mut app.img_size_custom.y, 1.0..=401.0).step_by(1.0).fixed_decimals(0).ui(ui);
    }
}
