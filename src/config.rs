use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct Config {
    pub repositories: Vec<Repository>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Repository {
    pub name: String,
    pub path: PathBuf,
}

impl Config {
    /// Returns the path to the configuration file (~/.config/sli/config.toml on Unix-like, AppData on Windows).
    pub fn get_path() -> Result<PathBuf, io::Error> {
        dirs::config_dir()
            .map(|p| p.join("sli").join("config.toml"))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Could not find config directory"))
    }

    /// Loads the configuration file. Returns default (empty) config if the file doesn't exist.
    pub fn load() -> Result<Self, io::Error> {
        let path = Self::get_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path)?;
        let config = toml::from_str(&content)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(config)
    }

    /// Saves the configuration to the file, creating directories if necessary.
    pub fn save(&self) -> Result<(), io::Error> {
        let path = Self::get_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, content)?;
        Ok(())
    }
}



