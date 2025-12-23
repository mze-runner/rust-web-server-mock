// src/config/database.rs

use serde::Deserialize;

#[cfg(feature = "postgres")]
use crate::config::providers::PostgresConfig;

/// Enhanced database configuration supporting multiple providers
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    /// Database provider: "memory", "postgres", "mongodb", "scylladb"
    #[serde(default = "default_provider")]
    pub provider: DatabaseProvider,
    
    /// Connection string for database (not needed for in-memory)
    pub connection_string: Option<String>,
    
    /// Connection pool size (default: 10)
    #[serde(default = "default_pool_size")]
    pub pool_size: u32,
    
    /// Connection timeout in seconds (default: 30)
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    
    /// Maximum number of retries for failed connections (default: 3)
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    
    /// Enable query logging for debugging (default: false)
    #[serde(default)]
    pub enable_query_logging: bool,
    
    /// Provider-specific configuration
    #[serde(flatten)]
    pub provider_config: ProviderConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseProvider {
    #[cfg(feature = "memory")]
    #[serde(alias = "memory")]
    InMemory,

    #[cfg(feature = "postgres")]
    #[serde(alias = "postgres", alias = "postgresql")]
    PostgreSQL,

    // #[cfg(feature = "scylladb")]
    // #[serde(alias = "scylla", alias = "scylladb")]
    // ScyllaDB,
}

/// Provider-specific configuration options
#[derive(Debug, Clone, Deserialize)]
pub struct ProviderConfig {
    /// PostgreSQL specific settings
    #[cfg(feature = "postgres")]
    pub postgres: Option<PostgresConfig>,
    
    // /// ScyllaDB specific settings
    // pub scylladb: Option<ScyllaConfig>,
}

// Default value functions
fn default_provider() -> DatabaseProvider {
    // Prefer memory for development, postgres for production
    #[cfg(all(feature = "memory", not(feature = "postgres")))]
    return DatabaseProvider::InMemory;
    
    #[cfg(all(feature = "postgres", not(feature = "memory")))]
    return DatabaseProvider::PostgreSQL;
    
    // If both features enabled, prefer memory for safety (development scenarios)
    #[cfg(all(feature = "memory", feature = "postgres"))]
    return DatabaseProvider::InMemory;
    
    // This should never happen due to compile_error! at bottom
    #[cfg(not(any(feature = "memory", feature = "postgres")))]
    unreachable!("At least one database provider feature must be enabled");
}

fn default_pool_size() -> u32 { 10 }
fn default_timeout() -> u64 { 30 }
fn default_max_retries() -> u32 { 3 }

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            provider: default_provider(),
            connection_string: None,
            pool_size: default_pool_size(),
            timeout_seconds: default_timeout(),
            max_retries: default_max_retries(),
            enable_query_logging: false,
            provider_config: ProviderConfig::default(),
        }
    }
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            #[cfg(feature = "postgres")]
            postgres: None,
            
            // scylladb: None,
        }
    }
}


impl DatabaseConfig {
pub fn connection_string(&self) -> anyhow::Result<Option<String>> {
        match self.provider {
            // in-memory does not need a connection string
            #[cfg(feature = "memory")]
            DatabaseProvider::InMemory => Ok(None),

            #[cfg(feature = "postgres")]
            DatabaseProvider::PostgreSQL => {
                // Check config first, then environment
                match &self.connection_string {
                    Some(conn_str) if !conn_str.is_empty() => Ok(Some(conn_str.clone())),
                    _ => {
                        // Either None or empty string - try environment
                        match std::env::var("DATABASE_URL") {
                            Ok(url) if !url.is_empty() => Ok(Some(url)),
                            Ok(_) => anyhow::bail!("DATABASE_URL environment variable is empty"),
                            Err(_) => anyhow::bail!(
                                "PostgreSQL provider requires a connection string. \
                                Please set either 'connection_string' in config or 'DATABASE_URL' environment variable"
                            ),
                        }
                    }
                }
            },
        }
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        // This will trigger connection string validation early
        self.connection_string()?;
        Ok(())
    }
}

// #[cfg(not(any(feature = "memory", feature = "postgres", feature = "scylladb")))]
#[cfg(not(any(feature = "memory", feature = "postgres")))]
compile_error!("At least one database provider feature must be enabled: memory or postgres");