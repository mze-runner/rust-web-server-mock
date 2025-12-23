use serde::{Deserialize, Serialize};

/// Domain model representing an authenticated user
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub user_id: String,
    pub token: String,
    // Future fields can be added here:
    // pub email: Option<String>,
    // pub roles: Vec<String>,
    // pub permissions: Vec<String>,
    // pub created_at: DateTime<Utc>,
}

impl User {
    /// Create a new user instance
    pub fn new(user_id: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            token: token.into(),
        }
    }

    /// Get user ID as string slice
    pub fn id(&self) -> &str {
        &self.user_id
    }

    /// Get token as string slice  
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Check if user has a specific role (placeholder for future implementation)
    pub fn has_role(&self, _role: &str) -> bool {
        // Placeholder - always returns true for now
        tracing::debug!(
            user_id = %self.user_id,
            role = %_role,
            "🔒 User role check (placeholder - always true)"
        );
        true
    }
}

/// Type alias for optional authenticated user
pub type OptionalUser = Option<User>;