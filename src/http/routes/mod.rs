use axum::{ Router };
use std::sync::Arc;
use crate::app::state::AppState;

pub mod examples;
pub mod tasks;
pub mod placeholder;

use axum::{
    routing::{ get },
};

/// Main router - nests all API routes under /api/v1
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .nest("/api/v1", api_v1_router())
        // .fallback(handler_404)
        .fallback(placeholder::handler_404)
}

/// All v1 API routes - health and providers
fn api_v1_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/healthz", get(ping))
        .nest("/tasks", tasks::router())
        .nest("/examples", examples::router())
        // .merge(example_router())
}

/// Provider routes - mounted at /providers
// pub fn example_router() -> Router<Arc<AppState>> {
//     Router::new()
//         .nest("/examples", examples::router())
//         // Future routes:
// }

// async fn handler_404(
//     ExtractTraceId(trace_id): ExtractTraceId,
// ) -> Result<impl IntoResponse, AppError> {
//     // Extract trace_id from request extensions BEFORE consuming the request
//     tracing::warn!(trace_id = %trace_id, "404 Not Found");

//     let problem = ProblemDetails::new(StatusCode::NOT_FOUND, "Not Found")
//         .with_code("not_found")
//         .with_detail("The requested resource was not found")
//         .with_trace_id(trace_id);

//     Ok((StatusCode::NOT_FOUND, Json(problem)))
// }

pub async fn ping() -> &'static str {
    "ok"
}