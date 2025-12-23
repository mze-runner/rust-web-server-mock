use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use crate::domain::error::AppError;

/// RFC 7807 Problem Details (minimal MVP version)
#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    /// URI reference that identifies the problem type
    #[serde(rename = "type")]
    pub type_uri: String,
    
    /// Short, human-readable summary
    pub title: String,
    
    /// HTTP status code
    pub status: u16,
    
    /// Human-readable explanation (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    
    /// Stable machine-readable error code (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    
    /// Field-level validation errors (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldError>>,
    
    // TODO: Add when implementing trace_id middleware
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    
    // TODO: Add when implementing request tracking
    // #[serde(skip_serializing_if = "Option::is_none")]
    // pub instance: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl ProblemDetails {
    /// Create a new ProblemDetails with required fields
    pub fn new(status: StatusCode, title: impl Into<String>) -> Self {
        Self {
            type_uri: "about:blank".to_string(),
            title: title.into(),
            status: status.as_u16(),
            detail: None,
            code: None,
            errors: None,
            trace_id: None,
        }
    }
    
    /// Builder: add detail message
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    
    /// Builder: add error code
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }
    
    /// Builder: add field-level errors
    pub fn with_field_errors(mut self, errors: Vec<FieldError>) -> Self {
        self.errors = Some(errors);
        self
    }
    
    // TODO: Add when implementing trace_id
    pub fn with_trace_id(mut self, trace_id: impl Into<String>) -> Self {
        self.trace_id = Some(trace_id.into());
        self
    }
}

impl IntoResponse for ProblemDetails {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        
        (
            status,
            [("content-type", "application/problem+json")],
            Json(self),
        )
        .into_response()
    }
}

/// Convert AppError to ProblemDetails with appropriate HTTP status
impl From<AppError> for ProblemDetails {
    fn from(err: AppError) -> Self {
        match err {
            // --- 400 Bad Request ---
            AppError::InvalidInput(msg) => {
                ProblemDetails::new(StatusCode::BAD_REQUEST, "Invalid Input")
                    .with_code("invalid_input")
                    .with_detail(msg)
            }
            
            AppError::ValidationFailed { field, message } => {
                ProblemDetails::new(StatusCode::BAD_REQUEST, "Validation Failed")
                    .with_code("validation_failed")
                    .with_field_errors(vec![FieldError { field, message }])
            }
            
            AppError::BadRequest(msg) => {
                ProblemDetails::new(StatusCode::BAD_REQUEST, "Bad Request")
                    .with_code("bad_request")
                    .with_detail(msg)
            }
            // --- 401 Unauthorized ---
            AppError::Unauthorized(msg) => {
                ProblemDetails::new(StatusCode::UNAUTHORIZED, "Unauthorized")
                    .with_code("unauthorized")
                    .with_detail(msg)
            }
            // --- 404 Not Found ---
            AppError::NotFound { resource_type } => {
                ProblemDetails::new(StatusCode::NOT_FOUND, "Not Found")
                    .with_code("not_found")
                    .with_detail(format!("Resource not found: {}", resource_type))
            }

            // --- 409 Conflict ---
            AppError::Conflict(msg) => {
                ProblemDetails::new(StatusCode::CONFLICT, "Conflict")
                    .with_code("conflict")
                    .with_detail(msg)
            }

            // --- 500 Internal Server Error ---
            AppError::InternalServerError(msg) => {
                // Log the actual error internally
                tracing::error!(error = %msg, "Internal server error");
                
                // Return generic message to client (don't leak internals)
                ProblemDetails::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error"
                )
                .with_code("internal_error")
                .with_detail("An unexpected error occurred. Please try again later.")
            }
            
            // --- 501 Not Implemented ---
            AppError::NotImplemented(feature) => {
                ProblemDetails::new(StatusCode::NOT_IMPLEMENTED, "Not Implemented")
                    .with_code("not_implemented")
                    .with_detail(format!("Feature not yet implemented: {}", feature))
            }
        }
    }
}

/// Implement IntoResponse for AppError so handlers can return Result<T, AppError>
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let problem: ProblemDetails = self.into();
        problem.into_response()
    }
}

/// Helper method to convert AppError to Response with trace_id
impl AppError {
    /// Convert AppError to HTTP Response with trace_id included in ProblemDetails
    /// # Example
    /// ```
    /// return Err(AppError::InternalServerError("DB error".to_string())
    ///     .into_response_with_trace_id(trace_id));
    /// ```
    pub fn into_response_with_trace_id(self, trace_id: impl Into<String>) -> Response {
        let mut problem: ProblemDetails = self.into();
        problem = problem.with_trace_id(trace_id);
        problem.into_response()
    }
}