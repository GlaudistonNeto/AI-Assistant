pub mod client;
pub mod discovery;
pub mod file_tools;
pub mod integrations;
pub mod lifecycle;
pub mod ollama;
<<<<<<< HEAD
=======
pub mod permissions;
pub mod types;
>>>>>>> bf5fb52 (way more functional app)

pub use lifecycle::{LifecycleConfig, McpLifecycle, McpLifecycleManager, RestartHistory};
pub use types::*;
// Discovery registry is now part of the public API
pub use discovery::{CacheEntry, DiscoveredServer, DiscoveryRegistry};
pub use permissions::*;
