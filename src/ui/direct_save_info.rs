use eframe::egui::{Ui, Window};

use crate::AppState;

pub fn show(app: &mut AppState, ui: &mut Ui) {
    Window::new("Info")
        .collapsible(false)
        .resizable(false)
        .default_width(400.0)
        .show(ui.ctx(), |ui|
    {
        const TEXT: &str = 
r#"This will save the output directly to
"D:\Picture\c2p files\<original name>.c2p

If <original name>.c2p already exists, it will overwrite that file.
If the path doesnt exist, nothing will be written.
"#;

        ui.label(TEXT);

        if ui.button("Ok").clicked() {
            app.direct_save_info_open = false;
        }
    });
}