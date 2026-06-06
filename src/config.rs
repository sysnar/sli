use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::fs;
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
    pub fn get_path() -> Result<PathBuf> {
        dirs::config_dir()
            .map(|p| p.join("sli").join("config.toml"))
            .ok_or_else(|| anyhow!("Could not find configuration directory"))
    }

    /// Loads the configuration file. Returns default (empty) config if the file doesn't exist.
    pub fn load() -> Result<Self> {
        let path = Self::get_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read configuration file at '{}'", path.to_string_lossy()))?;
        let config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse configuration file TOML at '{}'", path.to_string_lossy()))?;
        Ok(config)
    }

    /// Saves the configuration to the file, creating directories if necessary.
    pub fn save(&self) -> Result<()> {
        let path = Self::get_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config directory at '{}'", parent.to_string_lossy()))?;
        }
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize configuration to TOML")?;
        fs::write(&path, content)
            .with_context(|| format!("Failed to write configuration file at '{}'", path.to_string_lossy()))?;
        Ok(())
    }
}

pub fn get_config() {
    println!("Getting config");
}