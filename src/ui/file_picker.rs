use std::path::Path;

use eframe::egui::{Color32, RichText, TextEdit, Ui, Widget};
use rfd::FileDialog;

use crate::AppState;

const DIALOG_FILTER: &[&str] = &[
    "jpeg", "png", "gif", "webp", "bmp",
    "tiff", "ico", "avif", "tga", "dds",
    "exr", "hdr", "qoi", "pnm", "ff"
];

pub(super) fn path_field(app: &mut AppState, ui: &mut Ui) {
    let edit = TextEdit::singleline(&mut app.settings.load_path)
        .hint_text("Set load path directly..")
        .ui(ui);

    if edit.lost_focus() && !app.settings.load_path.is_empty() {
        app.path_invalid = !Path::new(&app.settings.load_path).is_file();

        if !app.path_validated_once {
            app.path_validated_once = !app.path_invalid;
        }
    }

    if app.path_invalid {
        ui.label(RichText::new("File doesn't exist!").color(Color32::from_rgb(162, 8, 50)));
    }
}

pub(super) fn browse(app: &mut AppState, ui: &mut Ui) {
    if ui.button("Browse...").clicked() {
        let opened = FileDialog::new()
            .add_filter("Image", DIALOG_FILTER)
            .pick_file();

        match opened {
            Some(path) => {
                app.settings.load_path = path.to_string_lossy().into_owned();
                app.path_validated_once = true;
                app.path_invalid = false;
                println!("browse returned {:?}", app.settings.load_path);
            }
            None => {
                println!("cancelled opening");
            }
        }
    }
}
