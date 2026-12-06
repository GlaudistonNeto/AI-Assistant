pub mod types;
pub mod client;
pub mod lifecycle;
pub mod discovery;
pub mod ollama;
pub mod permissions;
pub mod integrations;
pub mod file_tools;

pub use types::*;
pub use lifecycle::{McpLifecycleManager, LifecycleConfig, RestartHistory, McpLifecycle};
// Discovery registry is now part of the public API
pub use discovery::{DiscoveryRegistry, DiscoveredServer, CacheEntry};
pub use permissions::*;
