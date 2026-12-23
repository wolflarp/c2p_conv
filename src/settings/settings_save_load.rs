use std::{fs, io::Write, path::PathBuf};

use crate::settings::Settings;

impl Settings {
    pub fn load(&mut self) {
        let path = config_file().unwrap(); // too lazy for error handling rn let it crash

        if path.is_file() {
            let data = fs::read(&path).unwrap(); // let it crash.

            match serde_json::from_slice(&data) {
                Ok(settings) => {
                    *self = settings;
                    println!("loaded settings from {:?}", path);
                }
                Err(err) => {
                    *self = Settings::new();
                    println!("invalid settings: {err}; loading defaults");
                }
            }
        } else {
            *self = Settings::new();
            println!("couldnt find settings at {:?}; loading defaults", path);
        }
    }

    pub fn save(&self) {
        let path = config_file().unwrap(); // yet again too lazy

        if path.exists() && !path.is_file() {
            println!("config file exists but isnt a file; skipping save ({:?})", path);
        } else {
            let data = serde_json::to_vec_pretty(self).unwrap(); // let the program burn in hell if it fails

            fs::create_dir_all(path.parent().unwrap()).unwrap(); // unwrapunwrapunwrapunwrapunwrap
            let mut file = fs::File::create(&path).unwrap(); // why is everything Option<>
            file.write_all(&data).unwrap();

            println!("saved settings at {:?}", path);
        }
    }
}

fn config_file() -> Result<PathBuf, ()> {
    if let Some(dirs) = directories::ProjectDirs::from("com", "wolflarp", "c2p_conv") {
        let mut path = PathBuf::from(dirs.data_local_dir()); 
        path.set_file_name("config");
        path.set_extension("json");

        Ok(path)
    } else {
        Err(())
    }
}