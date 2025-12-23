use axum::{Router};
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
// use tower_http::{cors::CorsLayer, trace::TraceLayer};
use crate::{app::state::AppState, config::Settings, http};
use std::sync::Arc;

pub async fn build_router(settings: &Settings) -> anyhow::Result<Router> {
    let state = Arc::new(AppState::new(settings.clone()).await?);

    let middleware_stack = ServiceBuilder::new()
    .layer(TraceLayer::new_for_http())
    .layer(CorsLayer::permissive());

    let router = Router::new()
    .merge(http::routes::router())
    .layer(middleware_stack)
    // trace_id middleware applied last (runs first)
    .layer(axum::middleware::from_fn(http::middleware::trace_id))
    .with_state(state);
    
    Ok(router)
}