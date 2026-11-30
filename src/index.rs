use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IndexEntry {
    pub id: String,
    pub path: String,
    pub content: String,
    pub embedding: Vec<f32>,
    pub last_modified: u64,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Index {
    pub entries: HashMap<String, IndexEntry>,
    pub last_sync: u64,
}

impl Index {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            last_sync: 0,
        }
    }

    pub fn load(path: &Path) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let content = fs::read_to_string(path)?;
        let index: Index = serde_json::from_str(&content)?;
        Ok(index)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(&self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn add_entry(&mut self, entry: IndexEntry) {
        self.entries.insert(entry.id.clone(), entry);
    }

    pub fn remove_entry(&mut self, id: &str) {
        self.entries.remove(id);
    }

    pub fn get_entry(&self, id: &str) -> Option<&IndexEntry> {
        self.entries.get(id)
    }

    pub fn get_all_entries(&self) -> Vec<&IndexEntry> {
        self.entries.values().collect()
    }
}
