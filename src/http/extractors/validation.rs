//! Request validation extractors using garde validation library

use axum::{
    extract::{FromRequest, Request},
    http::StatusCode,
    Json,
};
use garde::Validate;
use serde::de::DeserializeOwned;
use crate::http::{
    middleware::trace::TraceId,
    error::{ProblemDetails, FieldError},
};

/// Wraps a T that implements Deserialize + garde::Validate.
/// If validation fails, rejects the request with 400 and a JSON body.
pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Validate + Send,
    <T as Validate>::Context: Default,
{
    type Rejection = (StatusCode, Json<ProblemDetails>);

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Extract trace_id from request extensions BEFORE consuming the request
        let trace_id = req
            .extensions()
            .get::<TraceId>()
            .map(|t| t.0.clone());

        // Parse JSON first
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|_| {
                let mut problem = ProblemDetails::new(
                    StatusCode::BAD_REQUEST,
                    "Invalid JSON",
                )
                .with_code("invalid_json")
                .with_detail("Request body must be valid JSON");

                // Add trace_id if available
                if let Some(tid) = &trace_id {
                    problem = problem.with_trace_id(tid.clone());
                }

                (StatusCode::BAD_REQUEST, Json(problem))
            })?;

        // Run garde validation (stateless)
        if let Err(report) = value.validate() {
            tracing::debug!(?report, "Validation failed");
            let mut problem = validation_report_to_problem(&report);
            // Add trace_id if available
            if let Some(tid) = &trace_id {
                problem = problem.with_trace_id(tid.clone());
            }
            return Err((StatusCode::BAD_REQUEST, Json(problem)));
        }

        Ok(ValidatedJson(value))
    }
}

/// Convert garde::Report to ProblemDetails
fn validation_report_to_problem(report: &garde::Report) -> ProblemDetails {
    let mut errors = Vec::new();

    for (path, error) in report.iter() {
        errors.push(FieldError { 
            field: path.to_string(), 
            message: error.to_string() 
        });
    }

    // Fallback if no specific field errors
    if errors.is_empty() {
        errors.push(FieldError { 
            field: "_schema".to_string(), 
            message: report.to_string() 
        });
    }

    ProblemDetails::new(StatusCode::BAD_REQUEST, "Validation Failed")
        .with_code("validation_failed")
        .with_field_errors(errors)
}