use crate::models::AppConfig;
use std::fs;
use std::path::{Path, PathBuf};

pub fn load_config() -> AppConfig {
    let config_path = Path::new("config.json");
    if let Ok(content) = fs::read_to_string(config_path) {
        if let Ok(config) = serde_json::from_str::<AppConfig>(&content) {
            return config;
        }
    }
    AppConfig::default()
}

pub fn save_config(config: &AppConfig) -> anyhow::Result<()> {
    let content = serde_json::to_string_pretty(config)?;
    fs::write("config.json", content)?;
    Ok(())
}

pub fn add_index_folder(config: &mut AppConfig, path: PathBuf) {
    if !config.index_folders.contains(&path) {
        config.index_folders.push(path);
    }
}

pub fn remove_index_folder(config: &mut AppConfig, path: PathBuf) {
    config.index_folders.retain(|p| p != &path);
}

pub fn clear_index_folders(config: &mut AppConfig) {
    config.index_folders.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_add_index_folder() {
        let mut config = AppConfig::default();
        let path = PathBuf::from("/test/path");
        add_index_folder(&mut config, path.clone());
        assert!(config.index_folders.contains(&path));
    }

    #[test]
    fn test_remove_index_folder() {
        let mut config = AppConfig::default();
        let path = PathBuf::from("/test/path");
        add_index_folder(&mut config, path.clone());
        remove_index_folder(&mut config, path.clone());
        assert!(!config.index_folders.contains(&path));
    }

    #[test]
    fn test_clear_index_folders() {
        let mut config = AppConfig::default();
        config.index_folders.push(PathBuf::from("/test/path"));
        clear_index_folders(&mut config);
        assert!(config.index_folders.is_empty());
    }
}
