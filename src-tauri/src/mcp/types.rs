use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum McpTransport {
    Stdio,
    Http,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpServerConfig {
    pub enabled: bool,
    pub url: String,
    pub transport: Option<McpTransport>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpResponse {
    pub content: Vec<serde_json::Value>,
    pub is_error: bool,
    pub error_message: Option<String>,
}

pub struct McpClient {
    pub server_id: String,
    pub config: McpServerConfig,
    pub tools: HashMap<String, McpTool>,
}

impl McpClient {
    pub fn new(server_id: &str, config: McpServerConfig) -> Self {
        Self {
            server_id: server_id.to_string(),
            config,
            tools: HashMap::new(),
        }
    }
}
