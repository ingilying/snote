use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const CONFIG_FILE_PATH: &str = "configures/web.toml";

#[derive(Deserialize, Serialize, Debug)]
pub struct Config {
    pub addr: String,
    pub not_found_page: String,
    pub jwt_secret: String,
}

pub static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn load_config_from_file() {
    CONFIG.get_or_init(|| {
        let config_str = std::fs::read_to_string(CONFIG_FILE_PATH)
            .expect(format!("Failed to read configuration file: {}", CONFIG_FILE_PATH).as_str());
        toml::from_str(&config_str).expect("Failed to parse configuration file")
    });
}
