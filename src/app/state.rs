use std::sync::Arc;
use crate::{
    config::Settings,
    infrastructure::{RepositoryFactory, TaskRepositoryImpl},  // ← Add imports
};

#[derive(Clone, Debug)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub task_repository: TaskRepositoryImpl,  // ← Add repository field
}

impl AppState {
    pub async fn new(settings: Settings) -> anyhow::Result<Self> {  // ← Make async
        tracing::info!("🏗️ Initializing application state");

        // Validate database configuration first
        RepositoryFactory::validate_config(&settings.database)?;

        // Create task repository based on configuration
        let task_repository = RepositoryFactory::create_task_repository(&settings.database).await?;

        // Perform health check on the repository
        RepositoryFactory::health_check(&task_repository).await?;

        tracing::info!("✅ Application state initialized successfully");

        Ok(Self {
            settings: Arc::new(settings),
            task_repository,
        })
    }

        /// Get a reference to the settings
    pub fn settings(&self) -> &Settings {
        &self.settings
    }
    
    /// Get a reference to the task repository
    pub fn task_repository(&self) -> &TaskRepositoryImpl {
        &self.task_repository
    }
}