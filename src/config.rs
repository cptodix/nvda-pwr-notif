use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub interval_minutes: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self { interval_minutes: 5 }
    }
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = config_path() else {
            return Self::default();
        };
        fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str::<Config>(&s).ok())
            .filter(|c| c.interval_minutes >= 1)
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Some(dir) = path.parent()
            && let Err(e) = fs::create_dir_all(dir)
        {
            eprintln!("failed to create config directory: {e}");
            return;
        }
        match toml::to_string(self) {
            Ok(s) => {
                if let Err(e) = fs::write(&path, s) {
                    eprintln!("failed to write {}: {e}", path.display());
                }
            }
            Err(e) => eprintln!("failed to serialize config: {e}"),
        }
    }
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("nvda-pwr-notif").join("config.toml"))
}