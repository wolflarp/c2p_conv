use eframe::egui::{Ui, Window};
use image::RgbImage;

use crate::{settings, ui::image_options};

impl settings::Settings {
    pub fn show(&mut self, img_data: &RgbImage, ui: &mut Ui) {
        Window::new("Settings")
            .min_width(240.0).max_width(240.0) // yeah i dont fucking know
            .resizable(false)
            .collapsible(false)
            .show(ui.ctx(), |ui| 
        {
            ui.spacing_mut().slider_width = 
                ui.available_width() - 
                ui.spacing().interact_size.x -
                5.0;
                
            image_options::size(self, img_data, ui);
            image_options::compression(self, ui);
        });
    }
}