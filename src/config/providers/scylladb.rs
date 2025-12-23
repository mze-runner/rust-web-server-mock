// src/config/providers/scylladb.rs

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ScyllaConfig {
    /// Keyspace name
    pub keyspace: String,
    
    /// Consistency level: "one", "quorum", "all", etc.
    #[serde(default = "default_consistency")]
    pub consistency_level: String,
    
    /// Replication factor for development
    #[serde(default = "default_replication_factor")]
    pub replication_factor: u32,
    
    /// Load balancing policy
    #[serde(default = "default_load_balancing")]
    pub load_balancing_policy: String,
    
    /// Token awareness
    #[serde(default = "default_true")]
    pub token_aware: bool,
    
    /// Compression algorithm: "lz4", "snappy", "none"
    #[serde(default = "default_compression")]
    pub compression: String,
    
    /// Number of connections per host
    #[serde(default = "default_connections_per_host")]
    pub connections_per_host: u32,
}

fn default_consistency() -> String { 
    "quorum".to_string() 
}

fn default_replication_factor() -> u32 { 
    1 
}

fn default_load_balancing() -> String { 
    "round_robin".to_string() 
}

fn default_true() -> bool { 
    true 
}

fn default_compression() -> String { 
    "lz4".to_string() 
}

fn default_connections_per_host() -> u32 { 
    1 
}

impl Default for ScyllaConfig {
    fn default() -> Self {
        Self {
            keyspace: "app_ks".to_string(),
            consistency_level: default_consistency(),
            replication_factor: default_replication_factor(),
            load_balancing_policy: default_load_balancing(),
            token_aware: default_true(),
            compression: default_compression(),
            connections_per_host: default_connections_per_host(),
        }
    }
}