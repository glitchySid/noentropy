use colored::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use noentropy_core::error::Result;
use crate::prompt::Prompter;

pub fn default_categories() -> Vec<String> {
    vec![
        "Images".to_string(),
        "Documents".to_string(),
        "Installers".to_string(),
        "Music".to_string(),
        "Video".to_string(),
        "Archives".to_string(),
        "Code".to_string(),
        "Misc".to_string(),
    ]
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub download_folder: PathBuf,
    #[serde(default = "default_categories")]
    pub categories: Vec<String>,
}


impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;

        if !config_path.exists() {
            return Err("Config file not found".into());
        }

        let content = std::fs::read_to_string(&config_path)?;
        let config: Config = toml::from_str(&content)?;

        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        self.save_internal(false)
    }

    pub fn save_silent(&self) -> Result<()> {
        self.save_internal(true)
    }

    fn save_internal(&self, silent: bool) -> Result<()> {
        let config_path = Self::get_config_path()?;

        let toml_string = toml::to_string_pretty(self)?;

        std::fs::write(&config_path, toml_string)?;

        if !silent {
            println!(
                "{} Configuration saved to {}",
                "✓".green(),
                config_path.display().to_string().yellow()
            );
        }

        Ok(())
    }


    pub fn get_download_folder() -> Result<PathBuf> {
        match Self::load() {
            Ok(config) => Ok(config.download_folder),
            Err(_) => Err("Download folder not configured".into()),
        }
    }

    fn get_config_dir() -> Result<PathBuf> {
        match directories::ProjectDirs::from("dev", "noentropy", "NoEntropy") {
            Some(proj_dirs) => {
                let config_dir = proj_dirs.config_dir().to_path_buf();
                std::fs::create_dir_all(&config_dir)?;
                Ok(config_dir)
            }
            None => Err("Failed to determine config directory".into()),
        }
    }

    fn get_config_path() -> Result<PathBuf> {
        Ok(Self::get_config_dir()?.join("config.toml"))
    }

    pub fn get_data_dir() -> Result<PathBuf> {
        let config_dir = Self::get_config_dir()?;
        let data_dir = config_dir.join("data");
        fs::create_dir_all(&data_dir)?;
        Ok(data_dir)
    }

    pub fn get_undo_log_path() -> Result<PathBuf> {
        Ok(Self::get_data_dir()?.join("undo_log.json"))
    }
}



pub fn get_or_prompt_download_folder() -> Result<PathBuf> {
    if let Ok(config) = Config::load()
        && !config.download_folder.as_os_str().is_empty()
        && config.download_folder.exists()
    {
        return Ok(config.download_folder);
    }

    println!();
    println!("{}", "📁 Download folder not configured.".yellow());

    let folder_path = Prompter::prompt_download_folder()?;

    let mut config = Config::load().unwrap_or_default();
    config.download_folder = folder_path.clone();
    config.save()?;

    println!();
    Ok(folder_path)
}

pub fn get_or_prompt_config() -> Result<Config> {
    let mut config = Config::load().unwrap_or_default();
    let mut needs_save = false;


    // Check download folder
    if config.download_folder.as_os_str().is_empty() || !config.download_folder.exists() {
        println!();
        println!("{}", "📁 Download folder not configured.".yellow());
        config.download_folder = Prompter::prompt_download_folder()?;
        needs_save = true;
    }

    if needs_save {
        config.save()?;
        println!();
    }

    Ok(config)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            download_folder: PathBuf::new(),
            categories: default_categories(),
        }
    }
}
