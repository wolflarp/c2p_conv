use std::path::Path;

use eframe::egui::{Align, Button, Color32, ComboBox, Layout, Panel, RichText, TextEdit, Ui, Widget, vec2};
use rfd::FileDialog;

use crate::{AppState};
use crate::enums::ImageSize;

const DIALOG_FILTER: &[&str] = &[
    "jpeg", "png", "gif", "webp", "bmp",
    "tiff", "ico", "avif", "tga", "dds",
    "exr", "hdr", "qoi", "pnm", "ff"
];

pub fn ui(app: &mut AppState, ui: &mut Ui) {
    Panel::left("lpanel").exact_size(250.0).resizable(false).show(ui, |ui| {
        ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
            ui.add_space(10.0);
            ui.heading("C2P image converter");
            ui.add_space(10.0);

            let edit = TextEdit::singleline(&mut app.load_path)
                .hint_text("Set load path directly..")
                .ui(ui);

            if edit.lost_focus() && !app.load_path.is_empty() {
                app.path_invalid = !Path::new(&app.load_path).is_file();
                
                if !app.path_validated_once {
                    app.path_validated_once = !app.path_invalid;
                }
            }

            if app.path_invalid {
                ui.label(RichText::new("File doesn't exist!").color(Color32::from_rgb(162, 8, 50)));
            }

            if ui.button("Browse...").clicked() {
                let opened = FileDialog::new()
                    .add_filter("Image", DIALOG_FILTER)
                    .pick_file();

                match opened {
                    Some(path) => { 
                        app.load_path = path.to_string_lossy().into_owned();
                        app.path_validated_once = true;
                        app.path_invalid = false;
                    },
                    None => { println!("cancelled opening"); }
                }
            }

            ui.add_space(10.0);

            ComboBox::new("size_combo", "Image size")
                .selected_text(String::from(app.img_size))
                .show_ui(ui, |ui| 
            {
                for size in [ImageSize::Fit, ImageSize::Stretch] {
                    ui.selectable_value(&mut app.img_size, size, String::from(size));
                }
            });

            ui.add_space(10.0);

            ui.add_enabled(false, Button::new("Image editor (wip)"));

            ui.add_space(10.0);

            ui.add_enabled_ui(!app.path_invalid && app.path_validated_once, |ui| {
                if ui.button("Load").clicked() {
                    app.load_image(ui.ctx()).unwrap();
                    app.path_loaded_once = true;
                }
            });

            ui.add_enabled_ui(!app.path_invalid && app.path_validated_once && app.path_loaded_once, |ui| {
                if ui.button("Save").clicked() {
                    let opened = FileDialog::new()
                        .add_filter("Output", &["c2p"])
                        .save_file();

                    match opened {
                        Some(path) => {
                            println!("save {}", path.to_string_lossy());
                            app.save_image(&path.to_string_lossy());
                        },
                        None => { println!("cancelled saving"); }
                    }
                }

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
            });
        });
    });
}