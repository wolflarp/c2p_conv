#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;
mod c2p;
pub mod enums;

use std::{fs::File, io::Write};

use eframe::{
    NativeOptions, egui::{
        CentralPanel, ColorImage, Context, Direction, Layout, TextureHandle, TextureOptions, Vec2, ViewportBuilder, include_image, load::SizedTexture, vec2,
    },
};

use image::RgbImage;

use crate::enums::ImageSize;

#[derive(Default)]
struct AppState {
    load_path: String,
    path_invalid: bool,
    path_validated_once: bool,
    path_loaded_once: bool,

    img_data: RgbImage,
    img_handle: Option<TextureHandle>,
    img_size: ImageSize,
    img_size_custom: Vec2,

    direct_save_info_open: bool, // nice name
}

impl eframe::App for AppState {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui::main_panel::ui(self, ui);

        if self.direct_save_info_open {
            ui::direct_save_info::show(self, ui);
        }

        CentralPanel::default().show(ui, |ui| {
            ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
                if let Some(tex) = &self.img_handle {
                    let size: Vec2 = match self.img_size {
                        ImageSize::Fit => { 
                            fill_area(
                                vec2(self.img_data.width() as f32, self.img_data.height() as f32), 
                                ui.available_size()
                            )
                        },

                        ImageSize::Stretch => { 
                            fill_area(vec2(310.0, 401.0), ui.available_size())
                        }

                        ImageSize::Custom => {
                            fill_area(self.img_size_custom, ui.available_size())
                        }
                    };

                    ui.image(SizedTexture::new(tex.id(), size));
                } else {
                    ui.image(include_image!(r#"..\assets\placeholder.png"#));
                }
            });
        });
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            img_size_custom: vec2(310.0, 401.0),
            ..Default::default()
        }
    }

    pub fn load_image(&mut self, ctx: &Context) -> Result<(), Box<dyn std::error::Error>> {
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

    pub fn save_image(&self, path: &str) {
        let bytes = self.img_data.clone();
        let bytes = c2p::convert::to_rgb565(&bytes.into_raw());
        
        let (bytes, new_size) = match self.img_size {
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
                let clamped = [self.img_size_custom.x.min(310.0) as usize, self.img_size_custom.y.min(401.0) as usize];
                c2p::transform::resize_stretch_custom(
                    &bytes, 
                    [self.img_data.width() as usize, self.img_data.height() as usize], 
                    clamped
                )
            }
        };

        println!("{:?}", new_size);
        
        let bytes = c2p::convert::compress(&bytes);

        let mut file = File::create(path).expect("couldnt create file");

        file.write(&c2p::file::header(bytes.len() as u32, new_size[0] as u32, new_size[1] as u32))
            .expect("couldnt write file header");
        
        file.write(&bytes).expect("couldnt write pixel data");

        file.write(&c2p::file::footer()).expect("couldnt write file footer");

        println!("saved {:?}", path);
    }
}

fn fill_area(size: Vec2, area: Vec2) -> Vec2 {
    let scale = (area.x as f32 / size.x as f32)
        .min(area.y as f32 / size.y as f32);

    let out_x = (size.x as f32 * scale).floor();
    let out_y = (size.y as f32 * scale).floor();

    vec2(out_x, out_y)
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

            let app = AppState::new();
            Ok(Box::new(app))
        })
    ).expect("nooo it fail");
}