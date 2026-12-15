use std::path::Path;

use eframe::{NativeOptions, egui::{
    Align, Button, CentralPanel, Color32, ColorImage, ComboBox, Context, Direction, Layout, Panel, RichText, TextEdit, TextureHandle, TextureOptions, ViewportBuilder, Widget, include_image, load::SizedTexture, vec2
}};
use image::RgbImage;
use rfd::FileDialog;

#[derive(Default, PartialEq, Eq)]
enum ImageSize {
    #[default]
    SqFit,
    SqStretch,
    Original,
    CalcScreen
}

const DIALOG_FILTER: &[&str] = &[
    "jpeg", "png", "gif", "webp", "bmp",
    "tiff", "ico", "avif", "tga", "dds",
    "exr", "hdr", "qoi", "pnm", "ff"
];

#[derive(Default)]
struct AppState {
    load_path: String,
    path_invalid: bool,

    img_data: RgbImage,
    img_handle: Option<TextureHandle>,
    img_size: ImageSize
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        Panel::left("lpanel").exact_size(250.0).resizable(false).show(ui, |ui| {
            ui.with_layout(Layout::top_down_justified(Align::Center), |ui| {
                ui.add_space(10.0);
                ui.heading("C2P image converter");
                ui.add_space(10.0);

                let edit = TextEdit::singleline(&mut self.load_path)
                    .hint_text("Set load path directly..")
                    .ui(ui);

                if edit.lost_focus() {
                    self.path_invalid = !Path::new(&self.load_path).is_file();
                }

                if self.path_invalid {
                    ui.label(RichText::new("File doesn't exist!").color(Color32::RED));
                }

                if ui.button("Browse...").clicked() {
                    let opened = FileDialog::new()
                        .add_filter("Image", DIALOG_FILTER)
                        .pick_file();

                    match opened {
                        Some(path) => { self.load_path = path.into_string().unwrap(); },
                        None => { println!("cancelled opening"); }
                    }
                }

                ui.add_space(10.0);

                ComboBox::new("size_combo", "Image size")
                    .selected_text(match self.img_size {
                        ImageSize::SqFit => "Square (fit)",
                        ImageSize::SqStretch => "Square (stretch)",
                        ImageSize::Original => "Original size",
                        ImageSize::CalcScreen => "320 x 528"
                    }) // hook up to selected value
                    .show_ui(ui, |ui| 
                {
                    ui.selectable_value(&mut self.img_size, ImageSize::SqFit, "Square (fit)");
                    ui.selectable_value(&mut self.img_size, ImageSize::SqStretch, "Square (stretch)");
                    ui.selectable_value(&mut self.img_size, ImageSize::Original, "Original size (may not be 1:1)");
                    ui.selectable_value(&mut self.img_size, ImageSize::CalcScreen, "320 x 528"); // fx-CP400 screen res
                });

                ui.add_space(10.0);

                ui.add_enabled(false, Button::new("Image editor (wip)"));

                ui.add_space(10.0);

                if ui.add_enabled(!self.path_invalid, Button::new("Load")).clicked() {
                    self.load_image(ui.ctx()).unwrap();
                }

                if ui.button("Save").clicked() {
                    let opened = FileDialog::new()
                        .add_filter("Image", DIALOG_FILTER)
                        .save_file();

                    match opened {
                        Some(path) => { println!("save {path:?}"); },
                        None => { println!("cancelled saving"); }
                    }
                }
            });
        });

        CentralPanel::default().show(ui, |ui| {
            ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
                if let Some(tex) = &self.img_handle {
                    ui.image(SizedTexture::new(tex.id(), vec2(512.0, 512.0)));
                } else {
                    ui.image(include_image!("placeholder.png"));
                }
            });
        });
    }
}

impl AppState {
    fn load_image(&mut self, ctx: &Context) -> Result<(), Box<dyn std::error::Error>> {
        println!("loading {}", self.load_path);

        let img_buf = image::ImageReader::open(&self.load_path)?
                        .with_guessed_format()?
                        .decode()?
                        .to_rgb8();

        let tex = ctx.load_texture(
            "preview_texture",
            ColorImage::from_rgb([img_buf.width() as _, img_buf.height() as _], &img_buf),
            TextureOptions::LINEAR
        );

        self.img_data = img_buf;
        self.img_handle = Some(tex);

        Ok(())
    }
}

fn main() {
    let vp = ViewportBuilder {
        resizable: Some(false),
        ..Default::default()
    };

    let ntops = NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: vp,
        ..Default::default()
    };

    eframe::run_native(
        "c2pconv", 
        ntops, 
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            let app = AppState::default();
            Ok(Box::new(app))
        })
    ).expect("nooo it fail");
}