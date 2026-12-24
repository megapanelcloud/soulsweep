//! The only module that reads files: the plugin's `config.toml`.

use std::path::Path;

use soulshale_plugin::data_dir;

use crate::config::Settings;

/// Reads `config.toml` again. Call it off the game.
pub fn read_config() -> Result<Settings, String> {
    let folder = data_dir().map_err(|e| e.to_string())?;
    read(&folder.join("config.toml"))
}

fn read(path: &Path) -> Result<Settings, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    Settings::parse(&text)
}
