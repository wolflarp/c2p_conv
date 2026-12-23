use image::RgbImage;

use crate::settings::Settings;

pub fn validate_custom_img_size(settings: &mut Settings, img_data: &RgbImage) {
    let x_max = (img_data.width() as usize).min(settings.img_size_custom[0]).min(310);
    let y_max = (img_data.height() as usize).min(settings.img_size_custom[0]).min(401);
    
    settings.img_size_custom = [x_max, y_max];
}