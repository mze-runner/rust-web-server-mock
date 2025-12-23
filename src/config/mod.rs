
use serde::Deserialize;

pub mod database;
pub mod providers;

pub use database::{DatabaseConfig, DatabaseProvider, ProviderConfig};

/// Top-level settings loaded from:
/// - Settings.toml (optional)
/// - Settings.local.toml (optional; ignored in prod builds)
/// - Environment variables with prefix AUTHZ__  (double underscore = nesting)
///
/// Example: AUTHZ__SERVER__PORT=8080  →  settings.server.port = 8080
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub server: Server,
    pub observability: Observability,
    pub database: DatabaseConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Server {
    /// e.g. "0.0.0.0"
    pub addr: String,
    /// e.g. 8080
    pub port: u16,
    /// e.g. 1 MiB default
    pub request_body_limit_bytes: usize,
}


#[derive(Debug, Clone, Deserialize)]
pub struct Observability {
    /// "json" or "pretty"
    pub log_format: LogFormat,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Json,
    Pretty,
}

impl Settings {
    /// Load layered configuration:
    /// - Settings.toml (optional)
    /// - Settings.local.toml (optional)
    /// - ENV (AUTHZ__*)
    pub fn load() -> anyhow::Result<Self> {
        use config::{Config, ConfigError, Environment, File};

        let builder = config::Config::builder()
            // Base (optional)
            .add_source(File::with_name("Settings").required(false))
            // Local overrides (optional; useful for dev)
            .add_source(File::with_name("Settings.local").required(false))
            // Environment variables: AUTHZ__SERVER__PORT=8080 etc.
            .add_source(
                Environment::with_prefix("APP")
                    .separator("_")
                    .try_parsing(true)
            );

        let cfg: Config = builder
            .build()
            .map_err(|e: ConfigError| anyhow::anyhow!(e))?;

        let s: Self = cfg.try_deserialize()?;
        Ok(s)
    }

    /// Convenience: socket address as a tuple usable with `SocketAddr::from`.
    pub fn socket_tuple(&self) -> (&str, u16) {
        (self.server.addr.as_str(), self.server.port)
    }
}
