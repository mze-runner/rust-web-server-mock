// src/infrastructure/repository_impl.rs

use crate::domain::{
    error::RepositoryError, repository::{Repository, TaskRepository, VisibilityScope}, task::{Task, TaskId}
};
#[cfg(feature = "memory")]
use crate::infrastructure::memory::InMemoryTaskRepository;

#[cfg(feature = "postgres")]
use crate::infrastructure::postgres::PostgresTaskRepository;

/// Concrete enum for TaskRepository implementations
/// This provides zero-cost dispatch while maintaining the clean async fn interface
#[derive(Debug, Clone)]
pub enum TaskRepositoryImpl {
    /// In-memory HashMap-based implementation
    #[cfg(feature = "memory")]
    InMemory(InMemoryTaskRepository),

    /// PostgreSQL implementation
    #[cfg(feature = "postgres")]
    Postgres(PostgresTaskRepository),

    // TODO: Add when implementing database providers
    // #[cfg(feature = "scylladb")]
    // ScyllaDB(ScyllaTaskRepository),
}

// Compile-time check to ensure at least one variant exists
#[cfg(not(any(feature = "memory", feature = "postgres")))]
compile_error!("At least one repository feature must be enabled: memory or postgres");

/// Implement the generic Repository trait for the enum
impl Repository<Task, TaskId> for TaskRepositoryImpl {
    async fn create(&self, task: Task) -> Result<Task, RepositoryError> {
        match self {
            #[cfg(feature = "memory")]
            Self::InMemory(repo) => repo.create(task).await,

            #[cfg(feature = "postgres")]
            Self::Postgres(repo) => repo.create(task).await,
            // Future implementations:
            // Self::Postgres(repo) => repo.create(task).await,
            // Self::ScyllaDB(repo) => repo.create(task).await,
            // Add this catch-all for when no variants exist:
        }
    }

    async fn list(&self, scope: &VisibilityScope) -> Result<Vec<Task>, RepositoryError> {
        match self {
            #[cfg(feature = "memory")]
            Self::InMemory(repo) => repo.list(scope).await,

            #[cfg(feature = "postgres")]
            Self::Postgres(repo) => repo.list(scope).await,
        }
    }

    async fn find_by_id(&self, scope: &VisibilityScope, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        match self {
            #[cfg(feature = "memory")]
            Self::InMemory(repo) => repo.find_by_id(scope, id).await,
            
            #[cfg(feature = "postgres")]
            Self::Postgres(repo) => repo.find_by_id(scope, id).await,
        }
    }

    async fn count(&self, scope: &VisibilityScope) -> Result<usize, RepositoryError> {
        match self {
            #[cfg(feature = "memory")]
            Self::InMemory(repo) => repo.count(scope).await,

            #[cfg(feature = "postgres")]
            Self::Postgres(repo) => repo.count(scope).await,
        }
    }
}

/// Implement the specialized TaskRepository trait for the enum
impl TaskRepository for TaskRepositoryImpl {
    // Currently empty since TaskRepository has no domain-specific methods yet
    // When domain-specific methods are added to TaskRepository trait, 
    // they will be implemented here by delegating to the concrete implementations
    
    // Future example:
    // async fn find_by_user_id(&self, user_id: &str) -> Result<Vec<Task>, RepositoryError> {
    //     match self {
    //         Self::InMemory(repo) => repo.find_by_user_id(user_id).await,
    //         Self::Postgres(repo) => repo.find_by_user_id(user_id).await,
    //         Self::ScyllaDB(repo) => repo.find_by_user_id(user_id).await,
    //     }
    // }
}

impl TaskRepositoryImpl {
    /// Create a new in-memory repository instance
    #[cfg(feature = "memory")]
    pub fn new_in_memory() -> Self {
        Self::InMemory(InMemoryTaskRepository::new())
    }
    
    #[cfg(feature = "postgres")]
    pub fn new_postgres() -> Self {
        Self::Postgres(PostgresTaskRepository::new())
    }
}