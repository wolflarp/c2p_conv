use std::path::Path;

use eframe::egui::{Align, Button, Color32, ComboBox, Layout, Panel, RichText, TextEdit, Ui, Widget};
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

            if edit.lost_focus() {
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
                    },
                    None => { println!("cancelled opening"); }
                }
            }

            ui.add_space(10.0);

            ui.add_enabled_ui(false, |ui| {
                ComboBox::new("size_combo", "Image size (wip)")
                    .selected_text(match app.img_size {
                        ImageSize::SqFit => "Square (fit)",
                        ImageSize::SqStretch => "Square (stretch)",
                        ImageSize::Original => "Original size",
                        ImageSize::CalcScreen => "320 x 528"
                    }) // hook up to selected value
                    .show_ui(ui, |ui| 
                {
                    ui.selectable_value(&mut app.img_size, ImageSize::SqFit, "Square (fit)");
                    ui.selectable_value(&mut app.img_size, ImageSize::SqStretch, "Square (stretch)");
                    ui.selectable_value(&mut app.img_size, ImageSize::Original, "Original size (may not be 1:1)");
                    ui.selectable_value(&mut app.img_size, ImageSize::CalcScreen, "320 x 528"); // fx-CP400 screen res
                });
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
            });
        });
    });
}