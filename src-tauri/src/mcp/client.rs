use crate::mcp::types::{McpClient, McpContent, McpResponse, McpResult, McpTool, McpTransport};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::time::Duration;

const MCP_JSONRPC_VERSION: &str = "2.0";

#[derive(Debug)]
#[allow(dead_code)]
struct LifecycleConfig {
    health_check_interval: Duration,
    max_restart_attempts: u32,
    min_restart_delay: Duration,
    max_restart_delay: Duration,
    rpc_timeout: Duration,
}

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            health_check_interval: Duration::from_secs(30),
            max_restart_attempts: 5,
            min_restart_delay: Duration::from_secs(1),
            max_restart_delay: Duration::from_secs(60),
            rpc_timeout: Duration::from_secs(60),
        }
    }
}

impl McpClient {
    fn lifecycle_config(&self) -> &LifecycleConfig {
        static LIFECYCLE_CONFIG: std::sync::LazyLock<LifecycleConfig> =
            std::sync::LazyLock::new(LifecycleConfig::default);
        &LIFECYCLE_CONFIG
    }

    pub async fn connect(&mut self) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        if self.process.is_some() {
            bail!("MCP server {} is already connected", self.server_id);
        }

        let (command, args) = match &self.config.transport {
            Some(McpTransport::Stdio { command, args, .. }) => (command.clone(), args.clone()),
            _ => bail!("MCP server {} not configured for stdio transport", self.server_id),
        };

        let child = std::process::Command::new(&command)
            .args(&args)
            .env("AI_ASSISTANT_ROOT", "/home/spike/AI-Assistant")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .stdin(std::process::Stdio::piped())
            .spawn()
            .with_context(|| format!("Failed to spawn MCP server: {}", command))?;

        self.process = Some(child);
        println!("[MCP {}] Server spawned successfully", self.server_id);

        if let Err(e) = self.initialize_connection().await {
            self.handle_initialization_error(&e).await?;
        }

        println!("[MCP {}] Connection initialized successfully", self.server_id);
        self.discover_tools().await?;

        Ok(())
    }

    async fn initialize_connection(&mut self) -> Result<()> {
        let request = json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": "initialize",
            "params": {
                "roots": [{ "uri": "/workspace", "name": "AI Assistant Workspace" }]
            },
            "id": 1
        });

        let msg = serde_json::to_string(&request).map_err(|e| anyhow!("Failed to serialize: {}", e))?;
        println!("[MCP {}] Initializing connection...", self.server_id);

        let child = self.process.as_mut().ok_or_else(|| anyhow!("MCP server process not running"))?;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow!("MCP server stdin is not available"))?;

        stdin.write_all(msg.as_bytes()).context("Failed to write initialize request")?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;

        let response = self.read_response().await.context("Failed to read initialize response")?;

        if response.error.is_some() {
            bail!("Initialize response error: {}", response.error.unwrap());
        }

        println!("[MCP {}] Initialized successfully", self.server_id);
        Ok(())
    }

    /// Read and parse responses from the spawned MCP server process
    async fn read_response(&mut self) -> Result<McpResponse> {
        // Must take ownership of stdout, so we need &mut self
        let child = self.process.as_mut().ok_or_else(|| anyhow!("MCP server process not running"))?;
        
        let mut stdout = child.stdout.take()
            .ok_or_else(|| anyhow!("MCP server stdout was already taken or not available"))?;

        let mut buffer = Vec::new();
        
        // Read all available data from stdout
        match stdout.read_to_end(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read == 0 && buffer.is_empty() {
                    bail!("No response received from MCP server");
                }
            }
            Err(e) => return Err(anyhow!("Failed to read from server stdout: {}", e)),
        }

        // Parse JSON-RPC messages - handle case where multiple messages might come in batch
        let mut cursor = 0usize;
        
        loop {
            if let Some(newline_pos) = buffer[cursor..].iter().position(|&b| b == b'\n') {
                let message = &buffer[cursor..=cursor + newline_pos];
                
                match serde_json::from_slice::<McpResponse>(message) {
                    Ok(response) => return Ok(response),
                    Err(error) => {
                        return Err(anyhow!("Failed to parse response: {}", error));
                    }
                }
            } else if !buffer.is_empty() {
                // No newline found but buffer has data - try parsing anyway
                match serde_json::from_slice::<McpResponse>(&buffer) {
                    Ok(response) => return Ok(response),
                    Err(_) => bail!("Failed to parse response: incomplete message"),
                }
            } else if buffer.len() >= 65536 {
                // Buffer too large, need more data
                let mut additional = Vec::new();
                match stdout.read_to_end(&mut additional) {
                    Ok(bytes_read) => {
                        if bytes_read == 0 && additional.is_empty() {
                            bail!("Connection closed");
                        }
                        buffer.extend_from_slice(&additional);
                    }
                    Err(e) => return Err(anyhow!("Read error: {}", e)),
                }
            } else {
                bail!("Empty or incomplete response");
            }
        }
    }

    async fn handle_initialization_error(&mut self, initial_error: &anyhow::Error) -> Result<()> {
        println!("[MCP {}] Initialization failed: {}", self.server_id, initial_error);
        bail!("Initialization failed after retry: {}", initial_error)
    }

    async fn send_tools_list(&mut self) -> Result<Vec<McpTool>> {
        let request = json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": "tools/list",
            "params": {},
            "id": 2
        });

        let msg = serde_json::to_string(&request).map_err(|e| anyhow!("Failed to serialize: {}", e))?;
        println!("[MCP {}] Sending tools/list...", self.server_id);

        let child = self.process.as_mut().ok_or_else(|| anyhow!("MCP server process not running"))?;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow!("MCP server stdin is not available"))?;

        stdin.write_all(msg.as_bytes()).context("Failed to write tools/list request")?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;

        let response = self.read_response().await.context("Failed to read tools/list response")?;

        if let Some(error) = &response.error {
            bail!("Tools/list error: {}", error);
        }

        match &response.result {
            Some(McpResult { content, is_error, .. }) => {
                if is_error.is_some() {
                    return Ok(Vec::new());
                }
                
                let mut tools = Vec::new();
                for item in content {
                    if let McpContent::Text { text, .. } = item {
                        let parsed: serde_json::Value = serde_json::from_str(text)
                            .map_err(|e| anyhow!("Failed to parse tool schema: {}", e))?;
                        
                        let tool_name = parsed.get("name").and_then(|v| v.as_str()).unwrap_or("unknown");
                        
                        tools.push(McpTool {
                            name: tool_name.to_string(),
                            description: parsed.get("description")
                                .and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| "".to_string()),
                            input_schema: parsed.get("inputSchema")
                                .cloned()
                                .unwrap_or_else(|| json!({})),
                            annotations: None,
                        });
                    }
                }
                
                Ok(tools)
            }
            None => Ok(Vec::new()),
        }
    }

    pub async fn discover_tools(&mut self) -> Result<()> {
        let tools = self.send_tools_list().await?;
        for tool in tools {
            self.tools.insert(tool.name.clone(), tool);
        }
        Ok(())
    }

    fn encode_jsonrpc_message(&self, request: &Value) -> Result<String> {
        serde_json::to_string(request).map_err(|e| anyhow!("Failed to serialize JSON-RPC request: {}", e))
    }

    pub async fn call_tool(&mut self, name: &str, args: serde_json::Value) -> Result<McpResponse> {
        let request = json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": args
            },
            "id": 3
        });

        let msg = serde_json::to_string(&request).map_err(|e| anyhow!("Failed to serialize: {}", e))?;
        println!("[MCP {}] Calling tool: {}", self.server_id, name);

        let child = self.process.as_mut().ok_or_else(|| anyhow!("MCP server process not running"))?;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow!("MCP server stdin is not available"))?;

        stdin.write_all(msg.as_bytes()).context("Failed to write tools/call request")?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;

        let response = self.read_response().await.context("Failed to read tools/call response")?;
        Ok(response)
    }

    pub async fn ping(&mut self) -> Result<String> {
        let request = json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": "ping",
            "params": {},
            "id": 4
        });

        let msg = serde_json::to_string(&request).map_err(|e| anyhow!("Failed to serialize: {}", e))?;
        println!("[MCP {}] Sending ping...", self.server_id);

        let child = self.process.as_mut().ok_or_else(|| anyhow!("MCP server process not running"))?;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow!("MCP server stdin is not available"))?;

        stdin.write_all(msg.as_bytes()).context("Failed to write ping request")?;
        stdin.write_all(b"\n")?;
        stdin.flush()?;

        let response = self.read_response().await.context("Failed to read ping response")?;

        if let Some(error) = &response.error {
            bail!("Ping error: {}", error);
        }

        match &response.result {
            Some(McpResult { content, .. }) => {
                for item in content {
                    if let McpContent::Text { text, .. } = item {
                        let parsed: Value = serde_json::from_str(text)
                            .map_err(|e| anyhow!("Failed to parse ping result: {}", e))?;
                        return Ok(parsed.get("result")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "PONG".to_string()));
                    }
                }
                Ok("PONG".to_string())
            }
            None => Ok("PONG".to_string()),
        }
    }

    #[allow(dead_code)]
    async fn perform_health_check(&mut self) -> Result<()> {
        if self.process.is_none() {
            bail!("MCP server process not running");
        }
        match self.ping().await {
            Ok(_) => {
                println!("[MCP {}] Health check passed", self.server_id);
                Ok(())
            }
            Err(e) => self.handle_health_check_failure(&e).await,
        }
    }

    #[allow(dead_code)]
    async fn handle_health_check_failure(&mut self, error: &anyhow::Error) -> Result<()> {
        println!("[MCP {}] Health check failed: {}", self.server_id, error);
        Ok(())
    }

    pub async fn get_capabilities(&self) -> Result<Value> {
        Ok(json!({
            "capabilities": { "tools": {} },
            "protocolVersion": MCP_JSONRPC_VERSION
        }))
    }

    pub fn is_alive(&mut self) -> bool {
        match self.process.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    pub fn status(&self) -> String {
        if self.process.is_none() {
            "disconnected".to_string()
        } else if self.config.enabled {
            "connected".to_string()
        } else {
            "disabled".to_string()
        }
    }

    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut child) = self.process.take() {
            drop(child.stdin.take());
            let mut exited = false;
            for _ in 0..20 {
                if let Ok(Some(_)) = child.try_wait() {
                    exited = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if !exited {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        println!("[MCP {}] Disconnected successfully", self.server_id);
        Ok(())
    }

    pub async fn restart(&mut self) -> Result<()> {
        self.disconnect().await?;
        self.connect().await?;
        println!("[MCP {}] Server restarted successfully", self.server_id);
        Ok(())
    }
}
