use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::models::McpServerConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum McpTransport {
    Stdio {
        command: String,
        args: Vec<String>,
        env: HashMap<String, String>,
    },
    Http {
        url: String,
        headers: HashMap<String, String>,
    },
}

impl Serialize for McpTransport {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            McpTransport::Stdio { command, .. } => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("type", "stdio")?;
                map.serialize_entry("command", &command)?;
                map.end()
            }
            McpTransport::Http { url, .. } => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("type", "http")?;
                map.serialize_entry("url", url)?;
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for McpTransport {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;

        if value.get("type").and_then(|t| t.as_str()) == Some("stdio") {
            let command = value
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let args: Vec<String> = value
                .get("args")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|s| s.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let env = value
                .get("env")
                .and_then(|env| env.as_object())
                .map(|object| {
                    object
                        .iter()
                        .filter_map(|(key, value)| {
                            value.as_str().map(|value| (key.clone(), value.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            Ok(McpTransport::Stdio {
                command: command.to_string(),
                args,
                env,
            })
        } else if value.get("type").and_then(|t| t.as_str()) == Some("http") {
            let url = value
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            Ok(McpTransport::Http {
                url: url.to_string(),
                headers: HashMap::new(),
            })
        } else {
            Err(serde::de::Error::custom("Unknown transport type"))
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ComputerAction {
    MouseMove { x: i32, y: i32 },
    MouseClick { x: i32, y: i32, button: String },
    KeyPress { key: String },
    GetScreenshot,
    FocusWindow { window_title: String },
    GetActiveWindow,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
    pub risk_level: String,
    #[serde(default)]
    pub annotations: Option<serde_json::Value>,
}

/// Response from MCP server following JSON-RPC 2.0 spec
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpResponse {
    #[serde(rename = "jsonrpc")]
    pub jsonrpc: String,
    #[serde(rename = "id")]
    pub id: usize,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub result: Option<McpResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpResult {
    pub content: Vec<McpContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum McpContent {
    Text {
        #[serde(rename = "type")]
        type_: String,
        text: String,
    },
    Image {
        #[serde(rename = "type")]
        type_: String,
        data: String,
        #[serde(rename = "mimeType")]
        mime_type: String,
    },
}

#[derive(Debug)]
pub struct McpClient {
    pub server_id: String,
    pub config: McpServerConfig,
    pub tools: HashMap<String, McpTool>,
    pub process: Option<tokio::process::Child>,
    pub stdin: Option<tokio::process::ChildStdin>,
    pub stdout: Option<tokio::io::BufReader<tokio::process::ChildStdout>>,
    pub next_id: u64,
    pub ollama: crate::mcp::ollama::OllamaClient,
}

impl Default for McpClient {
    fn default() -> Self {
        Self::new("anonymous", McpServerConfig::default())
    }
}

impl McpClient {
    pub fn new(server_id: &str, config: McpServerConfig) -> Self {
        Self {
            server_id: server_id.to_string(),
            process: None,
            config,
            tools: HashMap::new(),
            stdin: None,
            stdout: None,
            next_id: 0,
            ollama: crate::mcp::ollama::OllamaClient::new(crate::mcp::ollama::OllamaConfig::default()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.config.enabled || self.process.is_some()
    }
}
