use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_SESSION_MEMORY_ENTRIES: usize = 50;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum MemoryScope {
    User,
    Session,
    Repo,
}

impl MemoryScope {
    pub fn to_path(&self) -> String {
        match self {
            MemoryScope::User => "memories".to_string(),
            MemoryScope::Session => "memories/session".to_string(),
            MemoryScope::Repo => "memories/repo".to_string(),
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
        Self { base_path }
    }

    pub async fn save_memory(&self, scope: MemoryScope, key: &str, value: &str) -> Result<()> {
        let path = self
            .base_path
            .join(scope.to_path())
            .join(format!("{}.md", key));

        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(&path, value)?;
        if matches!(scope, MemoryScope::Session) {
            self.prune_session_memories(MAX_SESSION_MEMORY_ENTRIES)?;
        }
        Ok(())
    }

    fn prune_session_memories(&self, max_entries: usize) -> Result<()> {
        let dir = self.base_path.join(MemoryScope::Session.to_path());
        if !dir.exists() {
            return Ok(());
        }

        let mut entries: Vec<(PathBuf, std::time::SystemTime)> = fs::read_dir(&dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("md"))
            .filter_map(|entry| {
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((entry.path(), modified))
            })
            .collect();

        if entries.len() <= max_entries {
            return Ok(());
        }

        entries.sort_by_key(|(_, modified)| *modified);
        let entries_to_remove = entries.len() - max_entries;
        for (path, _) in entries.into_iter().take(entries_to_remove) {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub async fn get_memory(&self, scope: MemoryScope, key: &str) -> Result<String> {
        let path = self
            .base_path
            .join(scope.to_path())
            .join(format!("{}.md", key));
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
                if let Some(name) = entry.path().file_stem().and_then(|s| s.to_str()) {
                    entries.push(name.to_string());
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn session_memory_is_stored_under_base_path_and_pruned() {
        let temp = tempfile::tempdir().unwrap();
        let manager = MemoryManager::new(temp.path().to_path_buf());

        for index in 0..MAX_SESSION_MEMORY_ENTRIES + 5 {
            manager
                .save_memory(
                    MemoryScope::Session,
                    &format!("step_{index}"),
                    &format!("value {index}"),
                )
                .await
                .unwrap();
        }

        let entries = manager.list_memories(MemoryScope::Session).await.unwrap();
        assert_eq!(entries.len(), MAX_SESSION_MEMORY_ENTRIES);
        assert!(temp.path().join("memories/session").is_dir());
    }
}
