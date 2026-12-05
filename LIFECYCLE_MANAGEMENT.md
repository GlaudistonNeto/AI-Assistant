# MCP Client Lifecycle Management

This module provides comprehensive lifecycle management for Model Context Protocol (MCP) clients, including connection handling, health checks, and automatic restart capabilities.

## Overview

The lifecycle management system ensures MCP servers remain connected and operational through:
- **Connection establishment** with proper initialization
- **Health checks** using periodic ping requests
- **Automatic restarts** with exponential backoff on failures
- **Graceful shutdown** handling
- **Restart history tracking** for monitoring and debugging

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│              MCP Lifecycle Manager                        │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────┐│
│  │              LifecycleConfig                         ││
│  │  • health_check_interval: Duration (default 30s)    ││
│  │  • max_restart_attempts: u32 (default 5)            ││
│  │  • min_restart_delay_ms: u64 (default 1000ms)       ││
│  │  • max_restart_delay_ms: u64 (default 60000ms)      ││
│  └─────────────────────────────────────────────────────┘│
│                                                          │
│  ┌─────────────────────────────────────────────────────┐│
│  │              RestartHistory                         ││
│  │  • attempts: u32 (count of restart attempts)         ││
│  │  • last_restart: Option<u64> (timestamp)             ││
│  └─────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Components

### McpClient

The main MCP client implementation with lifecycle-aware operations:

- **`connect()`** - Establishes connection to an MCP server with proper initialization
- **`ping()`** - Sends health check ping request
- **`call_tool()`** - Calls tools on the MCP server with timeout handling
- **`disconnect()`** - Gracefully shuts down the MCP server
- **`restart()`** - Restarts the MCP server (disconnects then reconnects)
- **`is_alive()`** - Checks if the server process is still running
- **`status()`** - Returns current server status string

### McpLifecycleManager

Manages the lifecycle of MCP clients with health monitoring:

- **`initialize_client()`** - Sets up a new client for lifecycle management
- **`health_check()`** - Performs health check on the client
- **`handle_health_check_failure()`** - Handles failed health checks with restart logic
- **`restart_server()`** - Restarts the MCP server
- **`status()`** - Returns lifecycle status information

### LifecycleConfig

Configuration structure for lifecycle behavior:

```rust
pub struct LifecycleConfig {
    /// Time between health check pings (default 30 seconds)
    pub health_check_interval: Duration,
    /// Maximum restart attempts before giving up (default 5)
    pub max_restart_attempts: u32,
    /// Minimum delay between restart attempts in milliseconds (default 1000ms)
    pub min_restart_delay_ms: u64,
    /// Maximum delay between restart attempts in milliseconds (default 60000ms)
    pub max_restart_delay_ms: u64,
    /// Timeout for JSON-RPC requests (default 60 seconds)
    pub rpc_timeout: Duration,
}
```

## Exponential Backoff Algorithm

The restart delay uses exponential backoff to prevent overwhelming the server:

```rust
delay = min(min_delay * 2^(attempt-1), max_delay)
```

Example delays:
- Attempt 1: 1000ms
- Attempt 2: 2000ms
- Attempt 3: 4000ms
- Attempt 4: 8000ms
- Attempt 5: 16000ms
- Attempt 6+: capped at 60000ms

## Usage Example

```rust
use ai_assistant_lib::mcp::{McpClient, McpServerConfig, McpTransport};
use ai_assistant_lib::mcp::lifecycle::{McpLifecycleManager, LifecycleConfig};

// Create a new MCP client
let config = McpServerConfig {
    enabled: true,
    transport: Some(McpTransport::Stdio {
        command: "example-mcp-server".to_string(),
        args: vec!["--config", "server.json".to_string()],
        env: std::collections::HashMap::new(),
    }),
    ..Default::default()
};

let client = McpClient::new("example-server", config);

// Connect to the server
client.connect().await?;

// Create lifecycle manager
let lifecycle_config = LifecycleConfig {
    health_check_interval: Duration::from_secs(30),
    max_restart_attempts: 5,
    ..Default::default()
};

let lifecycle_manager = McpLifecycleManager::new(lifecycle_config);

// Periodically perform health checks
tokio::spawn(async move {
    loop {
        tokio::time::sleep(lifecycle_config.health_check_interval).await;
        
        match client.ping().await {
            Ok(_) => println!("Health check passed"),
            Err(e) => {
                if let Err(restart_error) = lifecycle_manager
                    .handle_health_check_failure(&client.server_id, &e.to_string())
                    .await
                {
                    println!("{}", restart_error);
                }
            }
        }
    }
});
```

## Status Methods

### McpClient::status()

Returns a string describing the current server state:

- **"connected"** - Server is enabled and running
- **"disconnected"** - Server process has stopped
- **"disabled"** - Server is not enabled in config

### McpLifecycleManager::status()

Returns lifecycle status including restart history:

```
Server example-server: attempts=2, last_restart=30.45s ago
```

## Error Handling

The lifecycle management handles several error scenarios:

1. **Connection failures** - Attempted during initial `connect()` call
2. **Health check timeouts** - Trigger restart after failed pings
3. **Process crashes** - Detected via `try_wait()` on the child process
4. **Maximum restart attempts exceeded** - Server is disabled with clear error message

## Future Enhancements

Potential improvements for future iterations:

- [ ] Integration with Tauri app event system for automatic server restarts on app restart
- [ ] Persistent storage of restart history across application restarts
- [ ] Metrics collection and export (e.g., to Prometheus)
- [ ] Configuration file support for per-server lifecycle settings
- [ ] Cluster-aware health checks for distributed deployments

## Testing

Run tests for the lifecycle management:

```bash
cargo test --lib mcp::lifecycle
cargo test lifecycle_test
```

## See Also

- [`McpClient`](../../src-tauri/src/mcp/client.rs) - MCP client implementation
- [`types.rs`](../../src-tauri/src/mcp/types.rs) - Data structures and traits
- [`mod.rs`](../../src-tauri/src/mcp/mod.rs) - Module organization
