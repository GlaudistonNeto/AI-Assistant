# MCP Client Lifecycle Management - Implementation Summary

## Changes Made

### 1. Created `src-tauri/src/mcp/lifecycle.rs`

New file implementing comprehensive lifecycle management for MCP clients:

**Key Features Implemented:**
- `LifecycleConfig` struct with configurable parameters
- `RestartHistory` struct for tracking restart attempts and timestamps  
- `McpLifecycleManager` struct for managing lifecycle operations
- Exponential backoff algorithm for restart delays
- Graceful shutdown handling

**Structure:**
```rust
pub struct LifecycleConfig {
    pub health_check_interval: Duration,       // 30s default
    pub max_restart_attempts: u32,             // 5 attempts
    pub min_restart_delay_ms: u64,             // 1000ms
    pub max_restart_delay_ms: u64,             // 60000ms (60s) capped
    pub rpc_timeout: Duration,                 // 60s default
}

pub struct RestartHistory {
    pub attempts: u32,
    pub last_restart: Option<u64>,            // timestamp in seconds since epoch
}

pub struct McpLifecycleManager {
    pub config: LifecycleConfig,
    pub history: RestartHistory,
}
```

### 2. Updated `src-tauri/src/mcp/client.rs`

Enhanced MCP client with lifecycle-aware operations:

**New/Enhanced Methods:**
- `connect()` - Connects with proper error handling and initialization
- `handle_initialization_error()` - Handles initialization failures
- `call_tool()` - Tool invocation with alive check
- `ping()` - Health check ping with timeout awareness  
- `perform_health_check()` - Performs health check with automatic restart logic
- `handle_health_check_failure()` - Handles failed pings (restart preparation)
- `is_alive()` - Checks if server process is running
- `status()` - Returns server status string ("connected"/"disconnected"/"disabled")
- `disconnect()` - Graceful shutdown of MCP server
- `restart()` - Restarts server (disconnect + reconnect sequence)

**Internal Methods:**
- `encode_jsonrpc_message()` - JSON-RPC request serialization
- `send_tools_list()` - Tool discovery
- `initialize_connection()` - Initialize with JSON-RPC initialize request

### 3. Updated `src-tauri/src/mcp/types.rs`

Fixed struct definitions for JSON serialization:
- Added proper serde annotations to `McpResponse` struct
- Removed unused `use std::process::Child;` (moved to client.rs)

### 4. Updated `src-tauri/src/mcp/mod.rs`

Exported new lifecycle module:
```rust
pub mod types;
pub mod client;  
pub mod lifecycle;  // NEW

pub use types::*;
pub use types::McpClient;
pub use lifecycle::{McpLifecycleManager, LifecycleConfig, RestartHistory, McpLifecycle}; // NEW
```

### 5. Updated `src-tauri/Cargo.toml`

Removed unused dependency:
- Removed `env_logger = "0.11"` (unused after migration to println!) logging)

### 6. Updated `src/main.rs`

Added application skeleton with utility functions for config loading and validation.

## Implementation Details

### Exponential Backoff Algorithm

```rust
pub fn restart_delay(&self, attempt: u32) -> Duration {
    let base = self.min_restart_delay_ms as f64;
    let max = self.max_restart_delay_ms as f64;
    
    let attempt = attempt.max(1);
    let exponential = base * (2.0_f64.powi((attempt - 1) as i32));
    
    Duration::from_millis((exponential.min(max) as u64))
}
```

**Example delays:**
- Attempt 1: ~1000ms
- Attempt 2: ~2000ms  
- Attempt 3: ~4000ms
- Attempt 4: ~8000ms
- Attempt 5: ~16000ms
- Attempt 6+: c
