
use axum::{
    extract::{ OriginalUri },
    http::{ StatusCode},
    response::IntoResponse,
    Json,
};
use serde_json::json;
// use std::collections::HashMap;
use crate::http::extractors::{ExtractTraceId, AuthenticatedUser};
use crate::domain::error::AppError;
use crate::{  
    http::error::{ ProblemDetails }
};

/// Generic placeholder handler for endpoints that are not yet implemented
/// Returns 501 Not Implemented with endpoint information
pub async fn not_implemented_handler(
    ExtractTraceId(trace_id): ExtractTraceId,
    AuthenticatedUser(user): AuthenticatedUser,
    OriginalUri(uri): OriginalUri, // capture the original URI
    // Path(path): Path<String>,
) -> impl IntoResponse {
    tracing::info!(
        trace_id = %trace_id,
        user_id = %user.id(),
        uri = %uri,
        "🚧 Placeholder handler called - endpoint not implemented"
    );
    // TODO: Implement actual endpoint logic
    // todo!("🚧 Placeholder handler called - endpoint not implemented");
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({
            "error": "Not Implemented",
            "message": "This endpoint is not yet implemented",
            "trace_id": trace_id,
            "authenticated_user": user.id(),
            "status": 501
        }))
    )
}


pub async fn handler_404(
    ExtractTraceId(trace_id): ExtractTraceId,
) -> Result<impl IntoResponse, AppError> {
    // Extract trace_id from request extensions BEFORE consuming the request
    tracing::warn!(trace_id = %trace_id, "404 Not Found");

    let problem = ProblemDetails::new(StatusCode::NOT_FOUND, "Not Found")
        .with_code("not_found")
        .with_detail("The requested resource was not found")
        .with_trace_id(trace_id);

    Ok((StatusCode::NOT_FOUND, Json(problem)))
}