use axum::{
    // body::Body,
    extract::Request,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

/// Wrapper type for trace_id that can be stored in request extensions
#[derive(Debug, Clone)]
pub struct TraceId(pub String);

/// Middleware to generate or extract trace_id from requests
/// 
/// This middleware:
/// 1. Checks for existing `x-trace-id` header
/// 2. Generates new UUID v4 if not present
/// 3. Stores TraceId in request extensions for later access
pub async fn trace_id(
    mut request: Request,
    next: Next,
) -> Response {
    // Try to extract trace_id from header, or generate new one
    let trace_id = request
        .headers()
        .get("x-trace-id")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    
    // Store trace_id in request extensions so handlers can access it
    request.extensions_mut().insert(TraceId(trace_id.clone()));
    
    // Log that we've added trace_id
    tracing::debug!(trace_id = %trace_id, "trace_id added to request");
    
    // Continue to next middleware/handler
    let mut response = next.run(request).await;
    
    // Add x-trace-id to response headers for client correlation
    response.headers_mut().insert(
        "x-trace-id",
        trace_id.parse().unwrap_or_else(|_| {
            tracing::warn!("Failed to parse trace_id as header value");
            "invalid".parse().unwrap()
        })
    );
    response
}