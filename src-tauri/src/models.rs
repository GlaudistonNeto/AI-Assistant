use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::mcp::types::McpTransport;

#[derive(Debug, Serialize, Deserialize, Clone)]


pub struct TextContent {
    pub text: String,
    pub metadata: std::collections::HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct AppConfig {
    pub index_folders: Vec<PathBuf>,
    pub max_file_size_mb: u64,
    pub exclusions: Vec<String>,
    pub ollama_url: String,
    pub embedding_model: String,
    pub agent_settings: AgentSettings,
    pub mcp_servers: std::collections::HashMap<String, McpServerConfig>,
    pub workspace_root: String,
    pub indexing_settings: IndexingSettings,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentSettings {
    pub max_steps: usize,
    pub timeout_ms: u64,
    pub default_model: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpServerConfig {
    pub server_id: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub transport: Option<McpTransport>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub allowed_domains: Vec<String>,
    pub tools: Vec<crate::mcp::types::McpTool>,
    pub discovered_at: chrono::DateTime<chrono::Utc>,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            server_id: "".to_string(),
            enabled: true,
            url: "".to_string(),
            transport: None,
            command: None,
            args: Vec::new(),
            env: std::collections::HashMap::new(),
            allowed_domains: Vec::new(),
            tools: Vec::new(),
            discovered_at: chrono::Utc::now(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IndexingSettings {
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub separators: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            index_folders: Vec::new(),
            max_file_size_mb: 50,
            exclusions: vec![".git".to_string(), "node_modules".to_string()],
            ollama_url: "http://localhost:11434".to_string(),
            embedding_model: "llama3".to_string(),
            agent_settings: AgentSettings {
                max_steps: 10,
                timeout_ms: 30000,
                default_model: "llama3".to_string(),
            },
            mcp_servers: std::collections::HashMap::new(),
            workspace_root: "".to_string(),
            indexing_settings: IndexingSettings {
                chunk_size: 500,
                chunk_overlap: 20,
                separators: vec![
                    "\n\n".to_string(),
                    "\n".to_string(),
                    ". ".to_string(),
                    " ".to_string(),
                ],
            },
        }
    }
}

impl AppConfig {
    pub fn app_data_dir(&self) -> PathBuf {
        let root = if self.workspace_root.is_empty() {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            PathBuf::from(&self.workspace_root)
        };

        root.join(".ai-assistant")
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
    pub hash: String,
    pub status: String, // Ex: "indexed", "skipped", "error"
    pub is_supported: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchResult {
    pub name: String,
    pub path: String,
    pub folder: String,
    pub snippet: Option<String>,
    pub source: String,
    pub metadata: Option<FileMetadata>,
}
