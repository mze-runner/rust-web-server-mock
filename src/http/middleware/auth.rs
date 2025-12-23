use axum::{
    extract::Request,
    http::{HeaderMap },
    middleware::Next,
    response::Response,
};
use tracing;
use crate::domain::user::User;
use crate::http::middleware::trace::TraceId;
use crate::domain::error::AppError;

/// Custom authentication middleware that validates auth headers
/// Currently a placeholder that traces execution and considers auth successful
pub async fn authenticate(
    mut req: Request,
    next: Next,
) -> Result<Response, Response> {
    let trace_id = req
        .extensions()
        .get::<TraceId>()
        .map(|t| t.0.as_str())
        .unwrap_or("unknown");

    let headers = req.headers();
    
    // Extract Authorization header
    let auth_header = match extract_auth_header(headers) {
        Some(token) => token,
        None => {
            tracing::warn!(trace_id = %trace_id, "🔒 Auth middleware: No Authorization header found");
            return Err(AppError::Unauthorized("Missing Authorization header".to_string())
                .into_response_with_trace_id(trace_id)); // ← Return proper ProblemDetails
        }
    };
    
    // Placeholder validation - always successful for now
    //let user_id = validate_token_placeholder(&auth_header, &trace_id).await?;

    // Placeholder validation
    let user_id = match validate_token_placeholder(&auth_header, &trace_id).await {
        Ok(user_id) => user_id,
        Err(_) => {
            tracing::warn!(trace_id = %trace_id, "🔒 Auth middleware: Token validation failed");
            
            // Create proper ProblemDetails response
            let error = AppError::Unauthorized("Invalid authentication token".to_string());
            let response = error.into_response_with_trace_id(trace_id);
            return Err(response);  // ← Return Response, not StatusCode
        }
    };
    
    // Create domain User and store in request extensions
    let user = User::new(user_id, auth_header);
    
    tracing::info!(
        trace_id = %trace_id, 
        user_id = %user.id(),
        "🔒 Auth middleware: Authentication successful - proceeding to handler"
    );

    req.extensions_mut().insert(user);
    
    // Continue to the next middleware/handler
    Ok(next.run(req).await)
}

/// Extract Bearer token from Authorization header
fn extract_auth_header(headers: &HeaderMap) -> Option<String> {
    let auth_value = headers.get("authorization")?;
    let auth_str = auth_value.to_str().ok()?;
    
    if auth_str.starts_with("Bearer ") {
        Some(auth_str.strip_prefix("Bearer ")?.to_string())
    } else {
        None
    }
}

/// Placeholder token validation - always returns success
/// In real implementation, this would validate JWT/token against database/service
async fn validate_token_placeholder(token: &str, trace_id: &str) -> Result<String, AppError> {
    tracing::debug!(
        trace_id = %trace_id,
        token_preview = %&token[..std::cmp::min(token.len(), 10)],
        "🔒 Auth middleware: Validating token (placeholder)"
    );
    
    // Simulate some async work
    tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
    
    // Add some realistic validation scenarios for testing
    if token.is_empty() {
        return Err(AppError::Unauthorized("Empty token provided".to_string()));
    }
    
    if token == "invalid" {
        return Err(AppError::Unauthorized("Token validation failed".to_string()));
    }
    
    if token == "expired" {
        return Err(AppError::Unauthorized("Token has expired".to_string()));
    }

    // Extract user_id from token pattern (debug-friendly for testing)
    let user_id = if token.starts_with("test-token-") {
        // Extract user name from test tokens: "test-token-alice" → "user_alice"
        token
            .strip_prefix("test-token-")
            .map(|name| format!("user_{}", name))
            .unwrap_or_else(|| "user_unknown".to_string())
    } else if token.len() >= 8 {
        // Use first 8 chars for other tokens (readable in logs)
        format!("user_{}", &token[..8])
    } else {
        // Use full token for very short tokens
        format!("user_{}", token)
    };
    
    tracing::info!(
        trace_id = %trace_id,
        user_id = %user_id,
        "🔒 Auth middleware: Token validation successful (placeholder)"
    );
    
    Ok(user_id)
}

// Authentication context stored in request extensions
// #[derive(Clone, Debug)]
// pub struct AuthContext {
//     pub user_id: String,
//     pub token: String,
// }