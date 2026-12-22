use std::{ffi::OsStr, path::{Path, PathBuf}};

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
                const PICTURE_FOLDER: &str = r#"D:\Picture\c2p files"#;

                if Path::new(PICTURE_FOLDER).is_dir() {
                    let path = Path::new(&app.load_path);
                    let file_name = path.file_prefix().unwrap_or(OsStr::new("output"));

                    let file_path = PathBuf::from(PICTURE_FOLDER);
                    let mut file_path = file_path.join(file_name);
                    file_path.set_extension("c2p");

                    app.save_image(&file_path.to_string_lossy());
                } else {
                    println!("calculator not connected or Pictures folder not found");
                }
            }
        });
    });
}
