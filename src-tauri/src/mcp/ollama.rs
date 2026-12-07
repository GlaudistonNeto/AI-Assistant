use crate::errors::McpError;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaConfig {
    pub model: String,
    pub base_url: String,
    pub timeout: Duration,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            model: "llama3".to_string(),
            base_url: "http://localhost:11434".to_string(),
            timeout: Duration::from_secs(60),
        }
    }
}

#[derive(Debug)]
pub struct OllamaClient {
    pub config: OllamaConfig,
}

impl OllamaClient {
    pub fn new(config: OllamaConfig) -> Self {
        Self { config }
    }

    pub async fn generate_prompt(&self, _prompt: &str) -> Result<String, McpError> {
        // Implementation for calling Ollama API
        // For now, returning a mock response
        Ok(r#"{
            "steps": [
                {
                    "description": "Analyze the files in the current directory",
                    "tool_name": "list_files",
                    "tool_args": { "path": "." }
                }
            ]
        }"#
        .to_string())
    }
}
