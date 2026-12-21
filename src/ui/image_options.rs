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
        let x_max = (app.img_data.width()).min(310) as usize;
        let y_max = (app.img_data.height()).min(401) as usize;

        Slider::new(&mut app.img_size_custom[0], 1..=x_max).ui(ui);
        Slider::new(&mut app.img_size_custom[1], 1..=y_max).ui(ui);
    }
}
