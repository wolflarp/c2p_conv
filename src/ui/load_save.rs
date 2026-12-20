use eframe::egui::{Align, Button, Layout, Ui, vec2};
use rfd::FileDialog;

use crate::AppState;

pub(super) fn load(app: &mut AppState, ui: &mut Ui) {
    ui.add_enabled_ui(!app.path_invalid && app.path_validated_once, |ui| {
        if ui.button("Load").clicked() {
            app.load_image(ui.ctx()).unwrap();
            app.path_loaded_once = true;
        }
    });
}

pub(super) fn save(app: &mut AppState, ui: &mut Ui) {
    ui.add_enabled_ui(!app.path_invalid && app.path_validated_once && app.path_loaded_once, |ui| {
            save_norm(app, ui);
            save_directly(app, ui);
        },
    );
}

fn save_norm(app: &mut AppState, ui: &mut Ui) {
    if ui.button("Save").clicked() {
        let opened = FileDialog::new().add_filter("Output", &["c2p"]).save_file();

        match opened {
            Some(path) => {
                println!("save {}", path.to_string_lossy());
                app.save_image(&path.to_string_lossy());
            }
            None => {
                println!("cancelled saving");
            }
        }
    }
}

fn save_directly(app: &mut AppState, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 0.0); // make the spacing look more unified

            if ui.button("ⓘ").clicked() {
                app.direct_save_info_open = true;
            }

            let button = ui.add_sized(ui.available_size(), Button::new("Save to calculator"));
            if button.clicked() {
                // yes i know this is a mess please ignore it and yes it overwrites but im lazy
                if std::fs::exists(r#"D:\Picture\c2p files"#).unwrap_or(false) {
                    let file_name = app.load_path.split(r#"\"#).last().unwrap_or("output");
                    let file_name = file_name.split_once(".").unwrap_or((file_name, "")).0;

                    let mut file_path = String::from(r#"D:\Picture\c2p files\"#);
                    file_path.push_str(file_name);
                    file_path.push_str(".c2p");

                    app.save_image(&file_path);
                } else {
                    println!("calculator not connected or Pictures folder not found");
                }
            }
        });
    });
}
