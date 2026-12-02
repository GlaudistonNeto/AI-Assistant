use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub index_folders: Vec<PathBuf>,
    pub max_file_size_mb: u64,
    pub exclusions: Vec<String>,
    pub ollama_url: String,
    pub embedding_model: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            index_folders: Vec::new(),
            max_file_size_mb: 50,
            exclusions: vec![".git".to_string(), "node_modules".to_string()],
            ollama_url: "http://localhost:11434".to_string(),
            embedding_model: "llama3".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Fragment {
    pub id: Option<i64>,
    pub file_id: i64,
    pub content: String,
    pub vector: Vec<f32>,
    pub page: Option<u32>,
    pub section: Option<String>,
    pub last_modified: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileMetadata {
    pub id: Option<i64>,
    pub path: String,
    pub name: String,
    pub size: u64,
    pub extension: String,
    pub permissions: String,
    pub owner: Option<String>,
    pub last_modified: String,
    pub hash_text_text: String,
    pub status: String, // Ex: "indexed", "skipped", "error"
    pub is_supported: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchResult {
    pub name: String,
    pub path: String,
    pub snippet: Option<String>,
    pub source: String,
    pub metadata: Option<FileMetadata>,
}

