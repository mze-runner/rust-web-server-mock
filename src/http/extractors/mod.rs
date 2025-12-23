//! HTTP extractors for request data validation and processing
//! 
//! This module provides custom extractors that implement FromRequest/FromRequestParts
//! to extract and validate data from HTTP requests in a type-safe manner.

pub mod validation;
pub mod auth;
pub mod trace;

// Re-export all extractors for easy importing
pub use validation::ValidatedJson;
pub use auth::{AuthenticatedUser, OptionalAuth};
pub use trace::ExtractTraceId;