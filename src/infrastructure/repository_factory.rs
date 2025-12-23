// src/infrastructure/repository_factory.rs

use crate::{
    config::{DatabaseConfig, DatabaseProvider},
    domain::{
        error::RepositoryError, repository::{ Repository, VisibilityScope }
    },
    infrastructure::repository_impl::TaskRepositoryImpl,  // ← Use concrete enum
};

/// Factory for creating repository implementations based on configuration
pub struct RepositoryFactory;

impl RepositoryFactory {
    /// Create a task repository based on the database configuration
    /// Returns concrete TaskRepositoryImpl for zero-cost dispatch
    pub async fn create_task_repository(
        config: &DatabaseConfig,
    ) -> Result<TaskRepositoryImpl, RepositoryError> {  // ← Concrete enum return type
        tracing::info!(
            provider = ?config.provider,
            pool_size = config.pool_size,
            timeout = config.timeout_seconds,
            "🏭 Creating task repository"
        );

        match config.provider {
            #[cfg(feature = "memory")]
            DatabaseProvider::InMemory => {
                tracing::info!("📝 Initializing in-memory task repository");
                Ok(TaskRepositoryImpl::new_in_memory())
            },
            
            #[cfg(feature = "postgres")]
            DatabaseProvider::PostgreSQL => {
                tracing::info!("🐘 Initializing PostgreSQL task repository");
                Self::create_postgres_repository(config).await
            },

            // Fallback errors for disabled features:
            // #[cfg(not(feature = "memory"))]
            // DatabaseProvider::InMemory => {
            //     Err(RepositoryError::UnsupportedProvider {
            //         provider: "InMemory".to_string(),
            //         message: "Memory provider not compiled. Enable 'memory' feature.".to_string(),
            //     })
            // },
    
            // #[cfg(not(feature = "postgres"))]
            // DatabaseProvider::PostgreSQL => {
            //     Err(RepositoryError::UnsupportedProvider {
            //         provider: "PostgreSQL".to_string(), 
            //         message: "PostgreSQL provider not compiled. Enable 'postgres' feature.".to_string(),
            //     })
            // },

            // DatabaseProvider::ScyllaDB => {
            //     tracing::info!("⚡ Initializing ScyllaDB task repository");
            //     // TODO: Implement ScyllaDB repository
            //     Self::create_scylladb_repository(config).await
            // },
        }
    }

    /// Create PostgreSQL repository (placeholder)
    #[cfg(feature = "postgres")]
    async fn create_postgres_repository(_config: &DatabaseConfig) -> Result<TaskRepositoryImpl, RepositoryError> {  // ← Concrete enum return type
        // For now, return error indicating not implemented
        Err(RepositoryError::Internal {
            message: "PostgreSQL repository not implemented yet. Use 'memory' provider for now.".to_string(),
        })
        
        // Future implementation:
        // let connection_string = config.connection_string()?.ok_or_else(|| {
        //     RepositoryError::ConnectionError {
        //         message: "PostgreSQL connection string required".to_string(),
        //     }
        // })?;
        // 
        // let pool = create_postgres_pool(&connection_string, config).await?;
        // Ok(TaskRepositoryImpl::new_postgres(pool))  // ← Use enum constructor
    }

    // /// Create ScyllaDB repository (placeholder)
    // async fn create_scylladb_repository(
    //     _config: &DatabaseConfig,
    // ) -> Result<TaskRepositoryImpl, RepositoryError> {  // ← Concrete enum return type
    //     Err(RepositoryError::Internal {
    //         message: "ScyllaDB repository not implemented yet. Use 'memory' provider for now.".to_string(),
    //     })
        
    //     // Future implementation:
    //     // let session_builder = SessionBuilder::new()
    //     //     .known_node(&config.connection_string()?)
    //     //     .build()
    //     //     .await?;
    //     // Ok(TaskRepositoryImpl::new_scylladb(session_builder))  // ← Use enum constructor
    // }

    /// Validate database configuration
    pub fn validate_config(config: &DatabaseConfig) -> Result<(), RepositoryError> {
        match config.provider {
            #[cfg(feature = "memory")]
            DatabaseProvider::InMemory => {
                // In-memory doesn't need connection string
                if config.connection_string.is_some() {
                    tracing::warn!("Connection string ignored for in-memory provider");
                }
                Ok(())
            },
            
            #[cfg(feature = "postgres")]
            DatabaseProvider::PostgreSQL => {
                // These providers need connection configuration
                if config.connection_string.is_none() {
                    // Check if environment variable is available
                    match config.connection_string() {
                        Ok(Some(_)) => Ok(()),
                        Ok(None) => Err(RepositoryError::ValidationError {
                            message: format!(
                                "Connection string required for {:?} provider. Set it in config or environment variable.",
                                config.provider
                            ),
                        }),
                        Err(e) => Err(RepositoryError::ValidationError {
                            message: format!("Configuration error: {}", e),
                        }),
                    }
                } else {
                    Ok(())
                }
            },
        }
    }

    /// Health check for the repository
    /// Tests basic repository functionality by calling count()
    pub async fn health_check(
        repository: &TaskRepositoryImpl,  // ← Concrete enum, no Arc wrapper
    ) -> Result<(), RepositoryError> {
        tracing::debug!("🏥 Performing repository health check");
        match repository {
            #[cfg(feature = "memory")]
            TaskRepositoryImpl::InMemory(repo) => {
                repo.test_connectivity().await?;
                tracing::info!("✅ In-memory repository health check passed");
                Ok(())
            },

            #[cfg(feature = "postgres")]
            TaskRepositoryImpl::Postgres(repo) => {
                repo.test_connectivity().await?;
                tracing::info!("✅ PostgreSQL repository health check passed");
                Ok(())
            }
        }
    }
}