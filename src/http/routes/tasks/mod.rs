use axum::{
    routing::{get, post, put, delete },
    Router,
    // response::IntoResponse,
    // http::StatusCode,
    // Json
    middleware
};

use std::sync::Arc;
use crate::{
    app::state::AppState,
    http::middleware::authenticate,
    http::routes::placeholder::{
        not_implemented_handler,
    },
};

pub mod handlers;

/// Router for Task Management API endpoints
/// All handlers are placeholders returning "Not Implemented"
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        // Core CRUD operations
        .route("/", post(handlers::create_task))
        .route("/", get(handlers::get_tasks))
        .route("/{id}", get(handlers::get_task_by_id))
        .route("/{id}", put(not_implemented_handler))
        .route("/{id}", delete(not_implemented_handler))
        .layer(middleware::from_fn(authenticate)) // Apply auth middleware
        
        // Task actions
        // .route("/:id/complete", post(not_implemented_handler))
        // .route("/:id/start", post(not_implemented_handler))
        
        // Future features (commented out for now)
        // .route("/:id/comments", get(get_task_comments_placeholder))
        // .route("/:id/comments", post(add_task_comment_placeholder))
}