pub mod client;
pub mod discovery;
pub mod file_tools;
pub mod integrations;
pub mod lifecycle;
pub mod ollama;
pub mod permissions;
pub mod computer_control;
pub mod types;
pub mod agent;

pub use lifecycle::{LifecycleConfig, McpLifecycle, McpLifecycleManager, RestartHistory};
pub use types::{McpTool, ComputerAction};
// Discovery registry is now part of the public API
pub use discovery::{CacheEntry, DiscoveredServer, DiscoveryRegistry};
pub use permissions::*;
pub use computer_control::*;
