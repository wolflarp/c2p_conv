use eframe::egui::{Align, Layout, Panel, Ui};

use crate::ui::{file_picker, image_editor, image_options, load_save};
use crate::AppState;

pub fn ui(app: &mut AppState, ui: &mut Ui) {
    Panel::left("lpanel").exact_size(250.0).resizable(false).show(ui, |ui| {
        ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
            ui.spacing_mut().slider_width = 
                ui.available_width() - 
                ui.spacing().interact_size.x -
                5.0;

            ui.add_space(10.0);
            ui.heading("C2P image converter");
            ui.add_space(10.0);

            file_picker::path_field(app, ui);
            file_picker::browse(app, ui);

            ui.add_space(10.0);

            image_options::size(app, ui);

            ui.add_space(10.0);

            image_editor::button(app, ui);

            ui.add_space(10.0);

            load_save::load(app, ui);
            load_save::save(app, ui);
        });
    });
}