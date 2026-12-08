use crate::models::AppConfig;
use std::fs;
use std::path::{Path, PathBuf};

pub fn load_config() -> AppConfig {
    load_config_from(Path::new("config.json")).unwrap_or_default()
}

pub fn save_config(config: &AppConfig) -> anyhow::Result<()> {
    save_config_to(Path::new("config.json"), config)
}

pub fn load_config_from(path: &Path) -> anyhow::Result<AppConfig> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(serde_json::from_str(&content).unwrap_or_default()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(AppConfig::default()),
        Err(error) => Err(error.into()),
    }
}

pub fn save_config_to(path: &Path, config: &AppConfig) -> anyhow::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(config)?;
    fs::write(path, content)?;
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

    #[test]
    fn test_config_persists_to_custom_path() {
        let dir = tempfile::tempdir().expect("Failed to create temp dir");
        let path = dir.path().join("settings").join("config.json");
        let config = AppConfig::default();

        save_config_to(&path, &config).expect("Failed to save config");
        let loaded = load_config_from(&path).expect("Failed to load config");

        assert_eq!(loaded.index_folders, config.index_folders);
        assert_eq!(loaded.max_file_size_mb, config.max_file_size_mb);
    }
}
