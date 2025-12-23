//! Authentication extractors for protected routes

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use crate::domain::user::{User, OptionalUser};

/// Extractor for authenticated user information
/// 
/// This extractor retrieves the User stored by the auth middleware.
/// It will fail with 401 Unauthorized if no authenticated user is found.
/// 
/// # Example
/// ```rust
/// pub async fn protected_handler(
///     AuthenticatedUser(user): AuthenticatedUser,
/// ) -> impl IntoResponse {
///     format!("Hello, user {}", user.id())
/// }
/// ```
pub struct AuthenticatedUser(pub User);

impl<S> FromRequestParts<S> for AuthenticatedUser 
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract the User from request extensions (set by middleware)
        let user = parts
            .extensions
            .get::<User>()
            .ok_or_else(|| {
                tracing::error!("🔒 AuthenticatedUser extractor: No User found in request extensions");
                tracing::error!("🔒 This usually means the auth middleware was not applied to this route");
                StatusCode::UNAUTHORIZED
            })?;

        tracing::debug!(
            user_id = %user.id(),
            "🔒 AuthenticatedUser extractor: Successfully extracted user from request"
        );

        Ok(AuthenticatedUser(user.clone()))
    }
}

/// Optional authentication extractor
/// 
/// This extractor doesn't fail if no user context exists, making it useful
/// for endpoints that can work with or without authentication.
/// 
/// # Example
/// ```rust
/// pub async fn optional_handler(
///     OptionalAuth(maybe_user): OptionalAuth,
/// ) -> impl IntoResponse {
///     match maybe_user {
///         Some(user) => format!("Hello, {}", user.id()),
///         None => "Hello, anonymous user!".to_string(),
///     }
/// }
/// ```
pub struct OptionalAuth(pub OptionalUser);

impl<S> FromRequestParts<S> for OptionalAuth
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let user = parts.extensions.get::<User>();

        match user {
            Some(user) => {
                tracing::debug!(
                    user_id = %user.id(),
                    "🔒 OptionalAuth extractor: Found authenticated user"
                );
                Ok(OptionalAuth(Some(user.clone())))
            }
            None => {
                tracing::debug!("🔒 OptionalAuth extractor: No authentication found - continuing as anonymous");
                Ok(OptionalAuth(None))
            }
        }
    }
}