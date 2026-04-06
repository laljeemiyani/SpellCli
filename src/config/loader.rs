//! Configuration file loader

use anyhow::Result;
use std::path::PathBuf;
use tracing::info;

use crate::config::schema::Config;

/// Load configuration from file
pub fn load() -> Result<Config> {
    let config_path = find_config_file()?;
    
    if let Some(path) = config_path {
        info!("Loading configuration from: {:?}", path);
        let content = std::fs::read_to_string(&path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    } else {
        info!("No configuration file found, using defaults");
        Ok(Config::default())
    }
}

/// Find configuration file in standard locations
fn find_config_file() -> Result<Option<PathBuf>> {
    // Check common locations:
    // 1. ~/.config/spellcli/spellclirc.yaml
    // 2. ~/.spellclirc.yaml
    // 3. ./spellclirc.yaml (current directory)
    
    let home_dir = directories::BaseDirs::new()
        .map(|d| d.home_dir().to_path_buf());
    
    let search_paths = vec![
        // XDG config location
        home_dir
            .as_ref()
            .map(|h| h.join(".config").join("spellcli").join("spellclirc.yaml")),
        // Home directory
        home_dir.as_ref().map(|h| h.join(".spellclirc.yaml")),
        // Current directory
        Some(std::env::current_dir()?.join("spellclirc.yaml")),
    ];
    
    for path in search_paths.into_iter().flatten() {
        if path.exists() {
            return Ok(Some(path));
        }
    }
    
    Ok(None)
}

/// Save configuration to file
pub fn save(config: &Config) -> Result<()> {
    let config_path = get_config_file_path()?;
    
    let content = serde_yaml::to_string(config)?;
    std::fs::write(&config_path, content)?;
    
    info!("Configuration saved to: {:?}", config_path);
    Ok(())
}

/// Get the primary config file path (for saving)
fn get_config_file_path() -> Result<PathBuf> {
    let home_dir = directories::BaseDirs::new()
        .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;
    
    let config_dir = home_dir.home_dir().join(".config").join("spellcli");
    
    // Create directory if it doesn't exist
    if !config_dir.exists() {
        std::fs::create_dir_all(&config_dir)?;
    }
    
    Ok(config_dir.join("spellclirc.yaml"))
}
