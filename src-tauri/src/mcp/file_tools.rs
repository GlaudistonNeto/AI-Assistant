<<<<<<< HEAD
use std::path::{Path, PathBuf};
use std::fs::{self, File};
use std::io::{Write, Read};
use anyhow::{Context, Result, anyhow};
use std::sync::Mutex;
use crate::config::AppConfig;
=======
use crate::errors::McpError;
use crate::models::AppConfig;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
>>>>>>> bf5fb52 (way more functional app)

pub struct FileToolManager {
    pub allowed_paths: Vec<PathBuf>,
    pub backup_dir: PathBuf,
    pub history: Mutex<Vec<FileOperation>>,
}

#[derive(Clone)]
pub struct FileOperation {
    pub original_path: PathBuf,
    pub backup_path: PathBuf,
    pub operation_type: String,
}

impl FileToolManager {
    pub fn new(config: &AppConfig) -> Self {
        let backup_dir = config.app_data_dir().join("backups");
        fs::create_dir_all(&backup_dir).unwrap_or_default();

        let allowed_paths = config
            .index_folders
            .iter()
            .map(|s| PathBuf::from(s))
            .collect();

        Self {
            allowed_paths,
            backup_dir,
            history: Mutex::new(Vec::new()),
        }
    }

    pub fn is_path_safe(&self, path: &Path) -> Result<bool, McpError> {
        for allowed in &self.allowed_paths {
            if path.starts_with(allowed) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn write_file(&self, path: &Path, content: &[u8]) -> Result<(), McpError> {
        if !self.is_path_safe(path)? {
            return Err(McpError::TransportError(
                "Path is outside of allowed directories".to_string(),
            ));
        }

        // Create backup if file exists
        if path.exists() {
            let backup_path = self.backup_dir.join(path.file_name().unwrap());
            fs::copy(path, &backup_path).map_err(|e| McpError::TransportError(e.to_string()))?;

            let mut history = self.history.lock().unwrap();
            history.push(FileOperation {
                original_path: path.to_path_buf(),
                backup_path,
                operation_type: "write".to_string(),
            });
        }

        fs::write(path, content).map_err(|e| McpError::TransportError(e.to_string()))?;
        Ok(())
    }

<<<<<<< HEAD
    pub fn undo(&self) -> Result<()> {
=======
    pub fn read_file(&self, path: &Path) -> Result<Vec<u8>, McpError> {
        if !self.is_path_safe(path)? {
            return Err(McpError::TransportError(
                "Path is outside of allowed directories".to_string(),
            ));
        }

        fs::read(path).map_err(|e| McpError::TransportError(e.to_string()))
    }

    pub fn undo(&self) -> Result<(), McpError> {
>>>>>>> bf5fb52 (way more functional app)
        let mut history = self.history.lock().unwrap();
        if let Some(op) = history.pop() {
            if op.operation_type == "write" {
                fs::copy(&op.backup_path, &op.original_path)
                    .map_err(|e| McpError::TransportError(e.to_string()))?;
                println!("Undo successful: restored {}", op.original_path.display());
            }
        } else {
            return Err(McpError::TransportError(
                "No operations to undo".to_string(),
            ));
        }
        Ok(())
    }
}
