use eframe::egui::{ComboBox, Slider, Ui, Widget};
use image::RgbImage;

use crate::{enums::{CompressionLevel, ImageSize}, settings::Settings};

pub fn size(settings: &mut Settings, img_data: &RgbImage, ui: &mut Ui) {
    ComboBox::new("size_combo", "Image size")
        .selected_text(String::from(settings.img_size))
        .show_ui(ui, |ui| {
            for size in [ImageSize::Fit, ImageSize::Stretch, ImageSize::Custom] {
                ui.selectable_value(&mut settings.img_size, size, String::from(size));
            }
        });

    if settings.img_size == ImageSize::Custom {
        let x_max = (img_data.width()).min(310) as usize;
        let y_max = (img_data.height()).min(401) as usize;

        Slider::new(&mut settings.img_size_custom[0], 1..=x_max).ui(ui);
        Slider::new(&mut settings.img_size_custom[1], 1..=y_max).ui(ui);
    }
}

pub fn compression(settings: &mut Settings, ui: &mut Ui) {
    ComboBox::new("compression_combo", "Compression level")
        .selected_text(String::from(settings.compression_level))
        .show_ui(ui, |ui| {
            for level in [CompressionLevel::Fast, CompressionLevel::Balanced, CompressionLevel::Best] {
                ui.selectable_value(&mut settings.compression_level, level, String::from(level));
            }
        });
}