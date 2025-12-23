use axum::{
    // routing::{get, post, put, delete},
    // Router,
    extract::{State, Path},
    response::IntoResponse,
    http::StatusCode,
    Json
};
use std::sync::Arc;
use crate::{
    app::state::AppState,
    domain::{
        task::Task,
        repository::{ Repository, VisibilityScope }
    },
    domain::error::AppError,
    http::schemas::requests::{ CreateTaskRequest },
    http::extractors::{ ValidatedJson, ExtractTraceId, AuthenticatedUser }
};


/// POST /api/v1/tasks - Create new task
pub async fn create_task(
    State(state): State<Arc<AppState>>,  // ← Add State parameter
    ExtractTraceId(trace_id): ExtractTraceId,
    AuthenticatedUser(user): AuthenticatedUser, // Extract User directly
    ValidatedJson(req): ValidatedJson<CreateTaskRequest>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!("🚧 CREATE TASK endpoint called");
    tracing::info!(
        trace_id = %trace_id, 
        user_id = %user.id(), 
        title = %req.title.as_str(),
        "🔨 Creating new task"
    );

    // Create task using the domain model
    let task = Task::new(req.title.as_str().to_string(), user.id().to_string());

    // Add description if provided
    let task = if let Some(description) = req.description.as_str() {
        task.with_description(description.to_string())
    } else {
        task
    };
        // Add due date if provided
    let task = if let Some(due_date) = req.due_date.as_datetime() {
        task.with_due_date(due_date)
    } else {
        task
    };

    // Use the repository to create the task
    let created_task = state.task_repository().create(task).await?;

    tracing::info!(
        task_id = %created_task.id,
        trace_id = %trace_id,
        "✅ Task created successfully"
    );

    Ok((StatusCode::CREATED, Json(created_task)))
}


pub async fn get_tasks(
    State(state): State<Arc<AppState>>,
    ExtractTraceId(trace_id): ExtractTraceId,
    AuthenticatedUser(user): AuthenticatedUser,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!("📋 GET TASKS endpoint called");
    tracing::info!(
        trace_id = %trace_id,
        user_id = %user.id(),
        "🔍 Fetching tasks for user"
    );

    let scope = VisibilityScope::for_user(user.id());

    // For now, just return count since we don't have find_all method yet
    let list = state.task_repository().list(&scope).await?;

    tracing::info!(
        count = list.len(),
        trace_id = %trace_id,
        "✅ Tasks retrieved successfully"
    );

    Ok((StatusCode::OK, Json(list)))
}

/// GET /api/v1/tasks/{id} - Get task by ID (placeholder for future implementation)
pub async fn get_task_by_id(
    State(state): State<Arc<AppState>>,
    ExtractTraceId(trace_id): ExtractTraceId,
    AuthenticatedUser(user): AuthenticatedUser,
    Path(task_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!("🔍 GET TASK BY ID endpoint called");
    tracing::info!(
        trace_id = %trace_id,
        user_id = %user.id(),
        task_id = %task_id,
        "🔎 Fetching task by ID"
    );
    let scope = VisibilityScope::for_user(user.id());
    dbg!(&scope);
    // TODO: Implement find_by_id method in repository
    // For now, return a placeholder response
    let count = state.task_repository().count(&scope).await?;
    
    let response = serde_json::json!({
        "message": "Get task by ID endpoint working",
        "requested_task_id": task_id,
        "total_tasks": count,
        "user_id": user.id(),
        "trace_id": trace_id,
        "note": "TODO: Implement find_by_id in repository"
    });

    tracing::info!(
        task_id = %task_id,
        trace_id = %trace_id,
        "✅ Task lookup completed (placeholder)"
    );

    Ok((StatusCode::OK, Json(response)))
}