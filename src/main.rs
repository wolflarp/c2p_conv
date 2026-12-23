#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
mod c2p;
mod settings;
pub mod enums;

use std::{fs::File, io::Write};

use eframe::{
    NativeOptions, egui::{
        CentralPanel, ColorImage, Context, Direction, Layout, TextureHandle, TextureOptions, ViewportBuilder, include_image, load::SizedTexture, vec2,
    },
};

use image::RgbImage;
use crate::enums::ImageSize;
use crate::settings::Settings;

pub type Size = [usize; 2];

#[derive(Default)]
struct AppState {
    path_invalid: bool,
    path_validated_once: bool,
    path_loaded_once: bool,

    img_data: RgbImage,
    img_handle: Option<TextureHandle>,

    direct_save_info_open: bool, // nice name

    settings: Settings
}

impl eframe::App for AppState {
    fn auto_save_interval(&self) -> core::time::Duration { std::time::Duration::from_secs(15) }
    fn save(&mut self, _storage: &mut dyn eframe::Storage) { self.settings.save(); }

    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui::main_panel::ui(self, ui);

        if self.direct_save_info_open {
            ui::direct_save_info::show(self, ui);
        }

        CentralPanel::default().show(ui, |ui| {
            ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
                if let Some(tex) = &self.img_handle {
                    let available = [ui.available_width() as usize, ui.available_height() as usize];

                    let size: Size = match self.settings.img_size {
                        ImageSize::Fit => { 
                            fill_area([self.img_data.width() as usize, self.img_data.height() as usize], available)
                        },

                        ImageSize::Stretch => { 
                            fill_area([310, 401], available)
                        }

                        ImageSize::Custom => {
                            fill_area(self.settings.img_size_custom, available)
                        }
                    };

                    ui.image(SizedTexture::new(tex.id(), vec2(size[0] as f32, size[1] as f32)));
                } else {
                    ui.image(include_image!(r#"..\assets\placeholder.png"#));
                }
            });
        });
    }
}

impl AppState {
    pub fn new(ctx: &Context) -> Self {
        let mut settings = Settings::new();
        settings.load();

        let mut app = Self {
            settings,
            ..Default::default()
        };

        match app.load_image(ctx) {
            Ok(()) => {
                app.path_loaded_once = true; 
                app.path_validated_once = true; 
            }

            Err(_) => { 
                println!("image at {:?} has been moved or deleted; skipping load", app.settings.load_path);
                app.settings.load_path.clear(); 
            }
        }

        app
    }

    pub fn load_image(&mut self, ctx: &Context) -> Result<(), Box<dyn std::error::Error>> {
        println!("loading image at {}", self.settings.load_path);

        let img_buf = image::ImageReader::open(&self.settings.load_path)?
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

        settings::helper::validate_custom_img_size(&mut self.settings, &self.img_data);

        println!("loaded image");

        Ok(())
    }

    pub fn save_image(&self, path: &str) {
        let bytes = self.img_data.clone();
        let bytes = c2p::convert::to_rgb565(&bytes.into_raw());
        
        let (bytes, new_size) = match self.settings.img_size {
            ImageSize::Fit => {
                c2p::transform::resize_fit(
                    &bytes, 
                    [self.img_data.width() as usize, self.img_data.height() as usize]
                )
            }

            ImageSize::Stretch => {
                c2p::transform::resize_stretch(
                    &bytes, 
                    [self.img_data.width() as usize, self.img_data.height() as usize]
                )
            }

            ImageSize::Custom => {
                let clamped = [self.settings.img_size_custom[0].min(310), self.settings.img_size_custom[1].min(401)];

                c2p::transform::resize_stretch_custom(
                    &bytes, 
                    [self.img_data.width() as usize, self.img_data.height() as usize], 
                    clamped
                )
            }
        };
        
        let bytes = c2p::convert::compress(&bytes, self.settings.compression_level);

        let mut file = File::create(path).expect("couldnt create file");

        file.write(&c2p::file::header(bytes.len() as u32, new_size[0] as u32, new_size[1] as u32))
            .expect("couldnt write file header");
        
        file.write(&bytes).expect("couldnt write pixel data");

        file.write(&c2p::file::footer()).expect("couldnt write file footer");

        println!("saved {:?} @ {}x{}", path, new_size[0], new_size[1]);
    }
}

fn fill_area(size: Size, area: Size) -> Size {
    let scale = (area[0] as f32 / size[0] as f32)
        .min(area[1] as f32 / size[1] as f32);

    let out_x = (size[0] as f32 * scale).floor();
    let out_y = (size[1] as f32 * scale).floor();

    [out_x as usize, out_y as usize]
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

            let app = AppState::new(&cc.egui_ctx);
            Ok(Box::new(app))
        })
    ).expect("nooo it fail");
}