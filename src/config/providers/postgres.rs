// src/config/providers/postgres.rs

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PostgresConfig {
    /// SSL mode: "disable", "require", "verify-ca", "verify-full"
    #[serde(default = "default_ssl_mode")]
    pub ssl_mode: String,
    
    /// Application name for connection
    pub application_name: Option<String>,
    
    /// Schema name (default: "public")
    #[serde(default = "default_schema")]
    pub schema: String,
    
    /// Enable prepared statements (default: true)
    #[serde(default = "default_true")]
    pub enable_prepared_statements: bool,
    
    /// Connection statement timeout in seconds
    #[serde(default = "default_statement_timeout")]
    pub statement_timeout_seconds: u64,
    
    /// Auto-vacuum settings
    #[serde(default)]
    pub enable_auto_vacuum: bool,
}

fn default_ssl_mode() -> String { 
    "disable".to_string() 
}

fn default_schema() -> String { 
    "public".to_string() 
}

fn default_true() -> bool { 
    true 
}

fn default_statement_timeout() -> u64 { 
    30 
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            ssl_mode: default_ssl_mode(),
            application_name: None,
            schema: default_schema(),
            enable_prepared_statements: default_true(),
            statement_timeout_seconds: default_statement_timeout(),
            enable_auto_vacuum: false,
        }
    }
}