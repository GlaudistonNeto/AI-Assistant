use crate::mcp::types::{McpClient, McpTool, McpTransport};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::ChildStdout;

const MCP_JSONRPC_VERSION: &str = "2.0";
// Confirm the current protocol revision in the MCP specification.
const MCP_PROTOCOL_VERSION: &str = "2025-06-18";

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

/// Reads stdout line by line until the response with the given id arrives.
/// Notifications and server-initiated requests are skipped.
async fn read_matching(reader: &mut BufReader<ChildStdout>, id: u64) -> Result<Value> {
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).await? == 0 {
            bail!("server closed stdout");
        }
        let Ok(v) = serde_json::from_str::<Value>(line.trim()) else {
            continue; // not JSON (e.g. a stray log line)
        };
        if v.get("method").is_some() {
            continue; // notification or request coming from the server
        }
        if v.get("id") == Some(&json!(id)) {
            if let Some(err) = v.get("error") {
                bail!("JSON-RPC error: {err}");
            }
            return Ok(v.get("result").cloned().unwrap_or(Value::Null));
        }
    }
}

impl McpClient {
    fn lifecycle_config() -> &'static LifecycleConfig {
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

        let config = Self::lifecycle_config();
        let mut attempts: u32 = 0;

        loop {
            let outcome: Result<()> = async {
                self.spawn_process().await?;
                self.initialize_connection().await?;
                Ok(())
            }
            .await;

            match outcome {
                Ok(()) => break,
                Err(e) => {
                    let _ = self.disconnect().await; // kill any half-started process
                    attempts += 1;
                    if attempts > config.max_restart_attempts {
                        bail!(
                            "Failed to start MCP server {} after {} attempts: {}",
                            self.server_id,
                            attempts,
                            e
                        );
                    }
                    let delay = std::cmp::min(
                        config.max_restart_delay,
                        config.min_restart_delay * attempts,
                    );
                    println!(
                        "[MCP {}] Start failed (attempt {}/{}). Retrying in {}ms",
                        self.server_id,
                        attempts,
                        config.max_restart_attempts,
                        delay.as_millis()
                    );
                    tokio::time::sleep(delay).await;
                }
            }
        }

        println!("[MCP {}] Connection initialized", self.server_id);
        self.discover_tools().await?;
        Ok(())
    }

    async fn spawn_process(&mut self) -> Result<()> {
        let (command, args) = match &self.config.transport {
            Some(McpTransport::Stdio { command, args, .. }) => (command.clone(), args.clone()),
            _ => bail!(
                "MCP server {} not configured for stdio transport",
                self.server_id
            ),
        };



        // On Windows, npx is a .cmd shim.
        let program = if cfg!(windows) && command == "npx" {
            "npx.cmd".to_string()
        } else {
            command
        };

        // The child inherits this process's environment (including AI_ASSISTANT_ROOT if set).
        let mut child = tokio::process::Command::new(&program)
            .args(&args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null()) // never leave stderr undrained
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("Failed to spawn MCP server: {program}"))?;

        self.stdin = child.stdin.take();
        self.stdout = child.stdout.take().map(BufReader::new);
        self.process = Some(child);
        println!("[MCP {}] Server spawned", self.server_id);
        Ok(())
    }

    async fn write_line(&mut self, msg: &Value) -> Result<()> {
        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| anyhow!("MCP server stdin is not available"))?;
        stdin
            .write_all(serde_json::to_string(msg)?.as_bytes())
            .await?;
        stdin.write_all(b"\n").await?;
        stdin.flush().await?;
        Ok(())
    }

    async fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        self.write_line(&json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": method,
            "params": params
        }))
        .await
    }

    pub async fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.write_line(&json!({
            "jsonrpc": MCP_JSONRPC_VERSION,
            "method": method,
            "params": params,
            "id": id
        }))
        .await?;

        let timeout = Self::lifecycle_config().rpc_timeout;
        let reader = self
            .stdout
            .as_mut()
            .ok_or_else(|| anyhow!("MCP server stdout is not available"))?;

        match tokio::time::timeout(timeout, read_matching(reader, id)).await {
            Ok(result) => result.with_context(|| format!("MCP request '{method}' failed")),
            Err(_) => bail!(
                "MCP request '{method}' timed out after {}ms",
                timeout.as_millis()
            ),
        }
    }

    async fn initialize_connection(&mut self) -> Result<()> {
        println!("[MCP {}] Initializing...", self.server_id);
        self.request(
            "initialize",
            json!({
                "protocolVersion": MCP_PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": { "name": "ai-assistant", "version": env!("CARGO_PKG_VERSION") }
            }),
        )
        .await?;
        self.notify("notifications/initialized", json!({})).await
    }

    pub async fn discover_tools(&mut self) -> Result<()> {
        let list = self.send_tools_list().await?;
        self.tools = list.into_iter().map(|t| (t.name.clone(), t)).collect();
        println!(
            "[MCP {}] {} tools discovered",
            self.server_id,
            self.tools.len()
        );
        Ok(())
    }

    async fn send_tools_list(&mut self) -> Result<Vec<McpTool>> {
        let result = self.request("tools/list", json!({})).await?;
        let list = result["tools"].as_array().cloned().unwrap_or_default();

        Ok(list
            .into_iter()
            .map(|t| McpTool {
                name: t["name"].as_str().unwrap_or("unknown").to_string(),
                description: t["description"].as_str().unwrap_or("").to_string(),
                input_schema: t["inputSchema"].clone(),
                // Safe default: unknown tools require approval.
                risk_level: "high".to_string(),
                annotations: None,
            })
            .collect())
    }

    /// Calls a tool and returns the raw `result` object (content, isError, ...).
    /// Adjust the return type if other modules expect something else.
    #[allow(dead_code)]
    pub async fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value> {
        self.request(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        )
        .await
    }

    #[allow(dead_code)]
    async fn ping(&mut self) -> Result<String> {
        self.request("ping", json!({})).await?;
        Ok("PONG".to_string())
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
            "protocolVersion": MCP_PROTOCOL_VERSION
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
        self.stdin.take(); // closing stdin asks the server to exit
        self.stdout.take();
        if let Some(mut child) = self.process.take() {
            let mut exited = false;
            for _ in 0..20 {
                if let Ok(Some(_)) = child.try_wait() {
                    exited = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if !exited {
                let _ = child.kill().await; // kills and waits
            }
        }
        println!("[MCP {}] Disconnected", self.server_id);
        Ok(())
    }

    pub async fn restart(&mut self) -> Result<()> {
        self.disconnect().await?;
        self.connect().await?;
        println!("[MCP {}] Server restarted", self.server_id);
        Ok(())
    }
}
