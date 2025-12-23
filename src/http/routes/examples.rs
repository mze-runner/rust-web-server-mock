use axum::{
    http::StatusCode, middleware, response::IntoResponse, routing::{ get, post }, Json, Router
};
use std::sync::Arc;
use crate::{ 
    app::state::AppState,
    domain::error::AppError,
};
use crate::http::{
    extractors::{ ValidatedJson, ExtractTraceId, AuthenticatedUser },
    schemas::requests::SignupRequest,
    middleware::{ authenticate }
};


// Router for /exampoles/* endpoints
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/1", post(example_post_echo))
        .route("/2", get(example_get_echo)) 
        .layer(middleware::from_fn(authenticate)) // Apply auth middleware
}

pub async fn example_post_echo(     
    // State(state): State<Arc<AppState>>, // access to the app state if needed
    ExtractTraceId(trace_id): ExtractTraceId,
    AuthenticatedUser(user): AuthenticatedUser, // Extract User directly
    ValidatedJson(req): ValidatedJson<SignupRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Log with trace_id
    tracing::info!(trace_id = %trace_id, email = %req.email.as_str(), "Signup request received");
    // Use user methods
    println!("🔒 Authenticated user: {}", user.id());
    
    // Print out the state
    // println!("📦 AppState:");
    // println!("   Settings: {:#?}", state.settings);
    // println!();
    // Log the validated credentials
    println!("✅ Signup request validated successfully!");
    println!("   Email: {}", req.email.as_str());
    println!("   Password: {} (length: {})", 
        req.password.as_str(), 
        req.password.as_str().len()
    );
    
    // Echo back the same data for debugging
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "message": "Validation successful - data echoed back",
            "email": req.email.as_str(),
            "password": req.password.as_str(),
        }))
    ))

}

pub async fn example_get_echo() -> Result<impl IntoResponse, AppError> {
    Ok((  // <- Add Ok( here
        StatusCode::OK,
        Json(serde_json::json!({
            "message": "GET request received at /examples/",
        }))
    ))  // <- Add closing ) here
}