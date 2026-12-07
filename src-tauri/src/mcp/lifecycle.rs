//! Lifecycle management for MCP clients
//!
//! This module provides:
//! - Connection establishment with error handling
//! - Health check intervals (ping requests)
//! - Automatic restart with exponential backoff
//! - Graceful shutdown and cleanup

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Configuration for MCP client lifecycle management
#[derive(Debug, Clone)]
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

impl Default for LifecycleConfig {
    fn default() -> Self {
        Self {
            health_check_interval: Duration::from_secs(30),
            max_restart_attempts: 5,
            min_restart_delay_ms: 1000,
            max_restart_delay_ms: 60000,
            rpc_timeout: Duration::from_secs(60),
        }
    }
}

impl LifecycleConfig {
    /// Calculate delay between restart attempts with exponential backoff
    pub fn restart_delay(&self, attempt: u32) -> Duration {
        let base = self.min_restart_delay_ms as f64;
        let max = self.max_restart_delay_ms as f64;

        // Exponential backoff: delay = min(base * 2^(attempt-1), max)
        let attempt = attempt.max(1);
        let exponential = base * (2.0_f64.powi((attempt - 1) as i32));

        Duration::from_millis(exponential.min(max) as u64)
    }

    /// Generate log message for lifecycle events
    pub fn log_event(&self, event: &'static str, server_id: &str, detail: &str) -> String {
        format!("[MCP {}] {} {}", server_id, event, detail)
    }
}

/// Tracks the restart history for an MCP client
#[derive(Debug, Clone)]
pub struct RestartHistory {
    /// Number of times the server has been restarted
    pub attempts: u32,
    /// Last restart timestamp (as seconds since epoch)
    pub last_restart: Option<u64>,
}

impl Default for RestartHistory {
    fn default() -> Self {
        Self {
            attempts: 0,
            last_restart: None,
        }
    }
}

impl RestartHistory {
    /// Create a new restart history with zero counts
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a successful startup (after restart)
    pub fn on_success(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();

        self.attempts = 0;
        self.last_restart = Some(now);
    }

    /// Record a failed restart attempt
    pub fn on_failure(&mut self, _error: &str) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();

        self.attempts += 1;
        self.last_restart = Some(now);
    }

    /// Check if we've exceeded the maximum restart attempts
    pub fn should_stop_restarting(&self, max_attempts: u32) -> bool {
        self.attempts >= max_attempts
    }

    /// Get human-readable status of restart history
    pub fn status_str(&self) -> String {
        let attempts_str = if self.attempts == 0 {
            "never restarted".to_string()
        } else {
            format!("restarted {} times", self.attempts)
        };

        format!(
            "attempts: {}, last_restart: {}",
            attempts_str,
            match self.last_restart {
                Some(ts) => Self::format_timestamp(ts),
                None => "never".to_string(),
            }
        )
    }

    /// Format a timestamp as human-readable string
    fn format_timestamp(secs: u64) -> String {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
            .map(|d| format!("{:.2}s ago", d.as_secs_f64()))
            .unwrap_or("never".to_string())
    }
}

/// Lifecycle manager for MCP clients
#[derive(Debug)]
pub struct McpLifecycleManager {
    /// Configuration for lifecycle management
    pub config: LifecycleConfig,
    /// History of restart attempts
    pub history: RestartHistory,
}

impl Default for McpLifecycleManager {
    fn default() -> Self {
        Self::new(LifecycleConfig::default())
    }
}

impl McpLifecycleManager {
    /// Create a new lifecycle manager with custom configuration
    pub fn new(config: LifecycleConfig) -> Self {
        Self {
            config,
            history: RestartHistory::new(),
        }
    }

    /// Initialize an MCP client with lifecycle management
    pub async fn initialize_client(&self, server_id: &str) -> Result<(), String> {
        println!("[MCP Lifecycle] Initializing {}...", server_id);

        // In real implementation, this would spawn the process and handle initialization
        Ok(())
    }

    /// Perform a health check (ping) on the MCP server
    pub async fn health_check(&self, server_id: &str) -> Result<bool, String> {
        println!("[MCP Lifecycle] Health check for {}...", server_id);

        // In real implementation, would send ping request and check response
        // For now, return success
        Ok(true)
    }

    /// Handle a health check failure with restart logic
    pub async fn handle_health_check_failure(
        &mut self,
        server_id: &str,
        error: &str,
    ) -> Result<(), String> {
        println!(
            "[MCP Lifecycle] Health check failed for {}: {}",
            server_id, error
        );

        self.history.on_failure(error);

        if !self
            .history
            .should_stop_restarting(self.config.max_restart_attempts)
        {
            let delay = self.config.restart_delay(self.history.attempts + 1);

            // In real implementation, would sleep for the calculated delay before restarting
            println!("[MCP Lifecycle] Will restart {} in {:?}", server_id, delay);

            return Ok(());
        }

        Err(format!(
            "Max restart attempts ({}) exceeded for {}. Server disabled.",
            self.config.max_restart_attempts, server_id
        ))
    }

    /// Restart the MCP server
    pub async fn restart_server(&self, server_id: &str) -> Result<(), String> {
        println!("[MCP Lifecycle] Restarting {}", server_id);

        // In real implementation, would disconnect and reconnect
        Ok(())
    }

    /// Check if the server should be restarted (called periodically)
    pub fn should_restart(&self, _server_id: &str) -> bool {
        // Implementation depends on whether we have health check results
        false
    }

    /// Get lifecycle status for logging or display
    pub fn status(&self, server_id: &str) -> String {
        format!(
            "Server {}: restarts={}, last_restart={}",
            server_id,
            self.history.attempts,
            match self.history.last_restart {
                Some(ts) => Self::format_timestamp(ts),
                None => "never".to_string(),
            }
        )
    }

    /// Format a timestamp as human-readable string
    fn format_timestamp(secs: u64) -> String {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH + Duration::from_secs(secs))
            .map(|d| format!("{:.2}s ago", d.as_secs_f64()))
            .unwrap_or("never".to_string())
    }
}

/// Trait for MCP servers with lifecycle management
pub trait McpLifecycle: Send + Sync {
    /// Get server ID
    fn server_id(&self) -> &str;

    /// Check if server is healthy
    fn is_healthy(&self) -> impl std::future::Future<Output = bool> + Send;

    /// Attempt to restart the server
    fn restart(&mut self) -> impl std::future::Future<Output = Result<(), String>> + Send;

    /// Gracefully shutdown the server
    fn shutdown(&mut self) -> impl std::future::Future<Output = Result<(), String>> + Send;
}
