use crate::mcp::types::{McpClient, McpTool};
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;

/// Registry for discovered MCP servers and their tools
///
/// This registry provides a centralized cache for storing information about discovered
/// MCP servers and their available tools. It uses an in-memory cache with TTL to avoid
/// repeated JSON-RPC calls to tools/list after initial discovery.
#[derive(Debug)]
pub struct DiscoveryRegistry {
    /// Cache of discovered servers with their available tools
    servers: HashMap<String, DiscoveredServer>,
    /// Time-to-live for cached discovery results (default 1 hour)
    cache_ttl: Duration,
    /// In-memory cache storage using RwLock for concurrent access
    cache_store: Arc<tokio::sync::RwLock<HashMap<String, CacheEntry>>>,
}

impl DiscoveryRegistry {
    pub fn new(cache_ttl: Option<Duration>) -> Self {
        let cache_ttl = cache_ttl.unwrap_or(Duration::from_secs(3600));
        Self {
            servers: HashMap::new(),
            cache_ttl,
            cache_store: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        }
    }

    /// Discover tools from an MCP server, using cache if available
    pub async fn discover_server(&mut self, server_id: &str, client: &mut McpClient) -> Result<()> {
        // Remove old cache entry if exists
        self.cache_store.write().await.remove(server_id);

        // Discover tools (populates client.tools)
        client.discover_tools().await?;
        let tools: Vec<McpTool> = client.tools.values().cloned().collect();

        let discovered = DiscoveredServer {
            server_id: server_id.to_string(),
            tools,
            discovered_at: Utc::now(),
        };

        // Build the cache entry first (cloning once) so we can move the original into `servers`
        let cache_entry = CacheEntry {
            data: discovered.clone(),
            expires_at: Utc::now() + self.cache_ttl,
        };

        self.servers.insert(server_id.to_string(), discovered);
        self.cache_store
            .write()
            .await
            .insert(server_id.to_string(), cache_entry);

        Ok(())
    }

    /// Get discovered server from cache or registry
    pub async fn get_server(&self, server_id: &str) -> Option<DiscoveredServer> {
        // Snapshot the cache under a short-lived read guard so we never hold it across an await.
        let cached = {
            let cache = self.cache_store.read().await;
            cache.get(server_id).cloned()
        };

        if let Some(entry) = cached {
            if entry.expires_at > Utc::now() {
                return Some(entry.data);
            } else {
                // Cache expired, remove it
                self.cache_store.write().await.remove(server_id);
            }
        }

        // Fall back to registry
        self.servers.get(server_id).cloned()
    }

    /// Check if a tool is available in any discovered server
    pub async fn is_tool_available(&self, tool_name: &str) -> Option<&DiscoveredServer> {
        self.servers
            .values()
            .find(|server| server.tools.iter().any(|tool| tool.name == tool_name))
    }

    /// Get all discovered servers as owned objects
    pub fn get_all_servers_owned(&self) -> Vec<DiscoveredServer> {
        self.servers.values().cloned().collect()
    }

    /// Clear the cache
    pub async fn clear_cache(&self) {
        self.cache_store.write().await.clear();
    }

    /// Clear expired cache entries
    pub async fn clear_expired_cache(&self) {
        let now = Utc::now();
        let mut cache = self.cache_store.write().await;

        cache.retain(|_, entry| entry.expires_at > now);
    }

    /// Get cached discovery result for a server without removing it from registry
    pub async fn get_cached_discovery(&self, server_id: &str) -> Option<CacheEntry> {
        self.cache_store.read().await.get(server_id).cloned()
    }

    /// Remove a specific server from the registry
    pub async fn remove_server(&mut self, server_id: &str) -> bool {
        let removed = self.servers.remove(server_id);
        self.cache_store.write().await.remove(server_id);
        removed.is_some()
    }

    /// Check if a server has been discovered
    pub fn is_discovered(&self, server_id: &str) -> bool {
        self.servers.contains_key(server_id)
    }

    /// Get discovery statistics
    pub async fn stats(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        stats.insert("total_servers".to_string(), self.servers.len());

        // Calculate cache hit rate (simplified - would need request tracking for accurate stats)
        stats.insert(
            "cache_size".to_string(),
            self.cache_store.read().await.len(),
        );

        stats
    }
}

/// Represents tools discovered from an MCP server
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscoveredServer {
    pub server_id: String,
    pub tools: Vec<McpTool>,
    pub discovered_at: DateTime<Utc>,
}

impl DiscoveredServer {
    pub fn new(server_id: &str, tools: Vec<McpTool>) -> Self {
        Self {
            server_id: server_id.to_string(),
            tools,
            discovered_at: Utc::now(),
        }
    }

    /// Get a tool by name
    pub fn get_tool(&self, name: &str) -> Option<&McpTool> {
        self.tools.iter().find(|tool| &tool.name == name)
    }

    /// Check if a tool is available
    pub fn has_tool(&self, name: &str) -> bool {
        self.tools.iter().any(|tool| &tool.name == name)
    }

    /// Get all tools as a HashMap
    pub fn tools_map(&self) -> HashMap<String, &McpTool> {
        self.tools.iter().map(|t| (t.name.clone(), t)).collect()
    }
}

/// Cache entry with expiration time
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub data: DiscoveredServer,
    pub expires_at: DateTime<Utc>,
}

/// Duration type for cache TTL
pub type Duration = std::time::Duration;
