// src/infrastructure/memory.rs
#[cfg(feature = "memory")]
use std::{ collections::HashMap, sync::Arc };
use tokio::sync::RwLock;  // ← Use tokio's async RwLock
use chrono::Utc;
use crate::domain::{
    repository::{Repository, TaskRepository, VisibilityScope},  // ← Import both traits
    task::{Task, TaskId},
    error::RepositoryError,
};

/// In-memory implementation of TaskRepository using HashMap
#[derive(Debug, Clone)]
pub struct InMemoryTaskRepository {
    tasks: Arc<RwLock<HashMap<TaskId, Task>>>,  // ← Now async-safe
}

impl InMemoryTaskRepository {
    pub fn new() -> Self {
        tracing::info!("📝 Creating new in-memory task repository");
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Test repository availability (health check)
    /// 
    /// For in-memory, this always succeeds since there's no external dependency.
    /// Included for API consistency with other providers.
    pub async fn test_connectivity(&self) -> Result<(), RepositoryError> {
        // In-memory is always available
        Ok(())
    }
}

/// Implement the generic Repository trait
impl Repository<Task, TaskId> for InMemoryTaskRepository {
    async fn create(&self, mut task: Task) -> Result<Task, RepositoryError> {
        let mut tasks = self.tasks.write().await;  // ← .await instead of .unwrap()
        
        // Ensure the task has timestamps
        let now = Utc::now();
        task.created_at = now;
        task.updated_at = now;
        
        // Check if task already exists
        if tasks.contains_key(&task.id) {
            return Err(RepositoryError::Conflict {
                id: task.id.to_string(),
            });
        }
        
        tasks.insert(task.id, task.clone());
        
        tracing::debug!(task_id = %task.id, "Created task in memory");
        Ok(task)
    }

    async fn list(&self, scope: &VisibilityScope) -> Result<Vec<Task>, RepositoryError> {
        let tasks = self.tasks.read().await;  // ← .await instead of .unwrap()

        let user_tasks: Vec<Task> = tasks
            .values()
            .filter(|task| task.user_id == scope.user_id())
            .cloned()
            .collect();

        Ok(user_tasks)
    }

    async fn find_by_id(&self, scope: &VisibilityScope, id: TaskId) -> Result<Option<Task>, RepositoryError> {
        let tasks = self.tasks.read().await;

        match tasks.get(&id) {
            Some(task) if task.user_id == scope.user_id() => Ok(Some(task.clone())),
            _ => Ok(None)         
        }
    }

    async fn count(&self, scope: &VisibilityScope) -> Result<usize, RepositoryError> {
        let tasks = self.tasks.read().await;  // ← .await instead of .unwrap()

        let count = tasks
            .values()
            .filter(|task| task.user_id == scope.user_id())
            .count();
        Ok(count)
    }
}

/// Implement the specialized TaskRepository trait
impl TaskRepository for InMemoryTaskRepository {
    // Currently empty - domain-specific methods will be added here when needed
    // This implementation satisfies the trait requirement since TaskRepository
    // extends Repository<Task, TaskId> and we've implemented the base methods above
}