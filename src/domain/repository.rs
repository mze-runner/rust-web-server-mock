use crate::domain::{
    task::{Task, TaskId },
    error::RepositoryError,
};

/// Security context for data access operations
/// 
/// Encapsulates "who can see what" - ensures all query operations
/// are performed within a security boundary. This is a core security
/// primitive that prevents accidental data leakage across users.
/// 
/// # Security Model
/// - **User Isolation**: Each user can only access their own data
/// - **Compiler Enforced**: Cannot query without providing scope
/// - **Future Extensions**: Can support multi-tenancy, organizations, sharing
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibilityScope {
    /// User ID requesting the data access
    user_id: String,
    
    // Future extensions (uncomment when needed):
    // /// Additional user IDs for shared resource access
    // shared_with: Vec<String>,
    // 
    // /// Access level for role-based permissions
    // access_level: AccessLevel,
}

impl VisibilityScope {
    /// Create a visibility scope for a specific user
    /// 
    /// This is the primary way to create a scope - from an authenticated user.
    /// The user_id becomes the security boundary for all subsequent queries.
    pub fn for_user(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
    
    /// Get the user ID from this scope
    pub fn user_id(&self) -> &str {
        &self.user_id
    }
}

/// Generic repository trait for all entities - defines core operations
/// This trait provides base CRUD operations that all repositories must implement
pub trait Repository<T, ID>: Send + Sync 
where
    T: Send + Sync,
    ID: Send + Sync,
{
    /// Create a new entity
    /// 
    /// No scope required - the entity itself contains user_id/ownership info.
    /// The caller is responsible for setting the correct user_id on the entity
    /// before calling create.
    #[allow(async_fn_in_trait)]  // We use concrete enums, not trait objects
    async fn create(&self, entity: T) -> Result<T, RepositoryError>;
    
    /// Count entities within the visibility scope
    /// 
    /// Returns count of entities accessible to the user defined by the scope.
    /// Useful for pagination, health checks, and user-specific metrics.
    /// 
    /// # Security
    /// Only counts entities belonging to the user in the scope.
    #[allow(async_fn_in_trait)]  // We use concrete enums, not trait objects
    async fn count(&self, scope: &VisibilityScope) -> Result<usize, RepositoryError>;
    
    /// List all entities within the visibility scope
    /// 
    /// Returns all entities accessible to the user defined by the scope.
    /// For large datasets, consider adding pagination parameters.
    /// 
    /// # Security
    /// Only returns entities belonging to the user in the scope.
    /// Different users calling this method will see different results.
    #[allow(async_fn_in_trait)]  // We use concrete enums, not trait objects
    async fn list(&self, scope: &VisibilityScope) -> Result<Vec<T>, RepositoryError>;

    /// Find a single entity by ID within the visibility scope
    /// 
    /// Returns the entity if:
    /// 1. It exists with the given ID
    /// 2. It belongs to the user defined by the scope
    /// 
    /// Returns `None` if entity doesn't exist OR doesn't belong to the user.
    /// This prevents information leakage (can't distinguish "doesn't exist" 
    /// from "exists but not yours").
    /// 
    /// # Security
    /// Even if you know an entity's ID, you cannot access it unless it
    /// belongs to your user. This prevents unauthorized access via ID guessing.
    #[allow(async_fn_in_trait)]  // We use concrete enums, not trait objects
    async fn find_by_id(&self, scope: &VisibilityScope, id: ID) -> Result<Option<T>, RepositoryError>;
    // TODO: Add more core operations when needed
    // async fn find_by_id(&self, id: ID) -> Result<Option<T>, RepositoryError>;
    // async fn update(&self, id: ID, entity: T) -> Result<T, RepositoryError>;
    // async fn delete(&self, id: ID) -> Result<bool, RepositoryError>;
    // async fn list(&self, offset: usize, limit: usize) -> Result<Vec<T>, RepositoryError>;
}

/// Task-specific repository operations
/// Extends the generic Repository<Task, TaskId> with domain-specific methods
pub trait TaskRepository: Repository<Task, TaskId> {
    // TODO: Add task-specific methods when needed
    // async fn find_by_user_id(&self, user_id: &str) -> Result<Vec<Task>, RepositoryError>;
    // async fn find_overdue(&self) -> Result<Vec<Task>, RepositoryError>;
    // async fn find_by_status(&self, status: TaskStatus) -> Result<Vec<Task>, RepositoryError>;
}