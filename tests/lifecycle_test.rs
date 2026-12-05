//! Tests for MCP client lifecycle management
use ai_assistant_lib::mcp::{McpClient, McpServerConfig, McpTransport};
use ai_assistant_lib::mcp::lifecycle::LifecycleConfig;

#[test]
fn test_lifecycle_config_defaults() {
    let config = LifecycleConfig::default();
    
    assert_eq!(config.health_check_interval.as_secs(), 30);
    assert_eq!(config.max_restart_attempts, 5);
    assert_eq!(config.min_restart_delay_ms, 1000);
    assert_eq!(config.max_restart_delay_ms, 60000);
}

#[test]
fn test_restart_delay_exponential_backoff() {
    let config = LifecycleConfig::default();
    
    // Test first restart delay
    let delay1 = config.restart_delay(1);
    assert!(delay1.as_millis() >= 1000 && delay1.as_millis() <= 2000);
    
    // Test second restart delay (should be higher)
    let delay2 = config.restart_delay(2);
    assert!(delay2.as_millis() > delay1.as_millis());
}

#[test]
fn test_restart_history_tracking() {
    use ai_assistant_lib::mcp::lifecycle::RestartHistory;
    
    let mut history = RestartHistory::new();
    
    assert_eq!(history.attempts, 0);
    assert!(history.last_restart.is_none());
    
    // Simulate failures
    history.on_failure("connection refused");
    assert_eq!(history.attempts, 1);
    
    history.on_failure("timeout");
    assert_eq!(history.attempts, 2);
}

#[test]
fn test_mcp_client_creation() {
    let config = McpServerConfig {
        enabled: true,
        transport: Some(McpTransport::Stdio {
            command: "echo".to_string(),
            args: vec!["hello".to_string()],
            env: std::collections::HashMap::new(),
        }),
        command: None,
        args: None,
        env: None,
    };
    
    let client = McpClient::new("test-server", config);
    assert_eq!(client.server_id, "test-server");
}
