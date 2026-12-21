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
        let x_max = (app.img_data.width() as f32).min(310.0);
        let y_max = (app.img_data.height() as f32).min(401.0);

        Slider::new(&mut app.img_size_custom.x, 1.0..=x_max).step_by(1.0).fixed_decimals(0).ui(ui);
        Slider::new(&mut app.img_size_custom.y, 1.0..=y_max).step_by(1.0).fixed_decimals(0).ui(ui);
    }
}
