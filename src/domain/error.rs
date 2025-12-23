use thiserror::Error;

/// Domain-level application errors
#[derive(Error, Debug)]
pub enum AppError {
    // --- 400 Bad Request ---
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    
    #[error("Validation failed: {field}")]
    ValidationFailed {
        field: String,
        message: String,
    },  
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    // --- 401 Unauthorized ---
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    // --- 404 Not Found (TODO) ---
    // TODO: Add when implementing user lookup
    #[error("Resource not found: {resource_type}")]
    NotFound { resource_type: String },
    
    // --- 409 Conflict ---
    #[error("Conflict: {0}")]
    Conflict(String),
    
    // --- 500 Internal Server Error ---
    #[error("Internal server error: {0}")]
    InternalServerError(String),
    
    // --- 501 Not Implemented ---
    #[error("Feature not implemented: {0}")]
    NotImplemented(String),
    
    // TODO: Infrastructure errors (when adding persistence)
    // #[error("Repository error: {0}")]
    // Repository(String),
}

impl AppError {
    /// Convenience constructor for internal errors
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::InternalServerError(msg.into())
    }
    
    /// Convenience constructor for not implemented features
    pub fn not_implemented(feature: impl Into<String>) -> Self {
        Self::NotImplemented(feature.into())
    }
    
    // TODO: Add convenience constructors when implementing:
    // pub fn user_not_found() -> Self { ... }
    // pub fn user_exists(email: &str) -> Self { ... }
    // pub fn invalid_credentials() -> Self { ... }
}

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("Entity not found: {id}")]
    NotFound { id: String },
    
    #[error("Database connection error: {message}")]
    ConnectionError { message: String },
    
    #[error("Validation error: {message}")]
    ValidationError { message: String },
    
    #[error("Conflict: Entity already exists with id: {id}")]
    Conflict { id: String },
    
    #[error("Query error: {message}")]
    QueryError { message: String },
    
    #[error("Internal error: {message}")]
    Internal { message: String },

    // Add to domain/error.rs:
    #[error("Unsupported database provider: {provider}. {message}")]
    UnsupportedProvider {
        provider: String,
        message: String,
    },
}

// Convert repository errors to domain errors
impl From<RepositoryError> for AppError {
    fn from(err: RepositoryError) -> Self {
        match err {
            RepositoryError::NotFound { id } => AppError::NotFound { 
                resource_type: format!("Entity with id: {}", id) 
            },
            RepositoryError::ValidationError { message } => AppError::BadRequest(message),
            RepositoryError::Conflict { id } => AppError::Conflict(
                format!("Entity already exists with id: {}", id)
            ),
            RepositoryError::ConnectionError { message } => AppError::InternalServerError(
                format!("Database connection error: {}", message)
            ),
            RepositoryError::QueryError { message } => AppError::InternalServerError(
                format!("Database query error: {}", message)
            ),
            RepositoryError::Internal { message } => AppError::InternalServerError(message),
            RepositoryError::UnsupportedProvider { provider, message } => AppError::InternalServerError(
                format!("Unsupported database provider: {}. {}", provider, message)
            ),
        }
    }
}