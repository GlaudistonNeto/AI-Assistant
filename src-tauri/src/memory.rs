use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum MemoryScope {
    User,
    Session,
    Repo,
}

impl MemoryScope {
    pub fn to_path(&self) -> String {
        match self {
            MemoryScope::User => "/memories/".to_string(),
            MemoryScope::Session => "/memories/session/".to_string(),
            MemoryScope::Repo => "/memories/repo/".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub key: String,
    pub value: String,
}

pub struct MemoryManager {
    pub base_path: PathBuf,
}

impl MemoryManager {
    pub fn new(base_path: PathBuf) -> Self {
        Self {
            base_path,
        }
    }

    pub async fn save_memory(&self, scope: MemoryScope, key: &str, value: &str) -> Result<()> {
        let path = self.base_path.join(scope.to_path()).join(format!("{}.md", key));
        
        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(&path, value)?;
        Ok(())
    }

    pub async fn get_memory(&self, scope: MemoryScope, key: &str) -> Result<String> {
        let path = self.base_path.join(scope.to_path()).join(format!("{}.md", key));
        if !path.exists() {
            return Err(anyhow!("Memory entry {} not found", key));
        }
        
        Ok(fs::read_to_string(path)?)
    }

    pub async fn list_memories(&self, scope: MemoryScope) -> Result<Vec<String>> {
        let dir = self.base_path.join(scope.to_path());
        if !dir.exists() {
            return Ok(vec![]);
        }

        let mut entries = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) == Some("md") {
                entries.push(entry.path().file_stem().unwrap().to_str().unwrap().to_string());
            }
        }
        Ok(entries)
    }
}

pub struct WorkspaceInstructions {
    pub instructions: Vec<String>,
}

impl WorkspaceInstructions {
    pub fn load_from_files(files: Vec<&str>) -> Result<Self> {
        let mut instructions = Vec::new();
        for file in files {
            if let Ok(content) = fs::read_to_string(file) {
                instructions.push(content);
            }
        }
        Ok(Self { instructions })
    }

    pub fn get_all(&self) -> Vec<String> {
        self.instructions.clone()
    }
}
