// tests/integration/common/setup.rs
use servicez::{
    app::state::AppState,
    config::{Settings, database::DatabaseProvider},
};
use axum::Router;
use std::sync::Arc;

/// Create test app state with in-memory database
pub async fn create_test_app_state() -> anyhow::Result<Arc<AppState>> {
    // Load base settings (this will read from Settings.local.toml if available)
    let mut settings = Settings::load()?;
    
    // Override with test-specific settings
    settings.database.provider = DatabaseProvider::InMemory;
    settings.database.connection_string = None;
    
    // Create app state
    let state = AppState::new(settings).await?;
    Ok(Arc::new(state))
}

/// Create test router with proper middleware and state
pub async fn create_test_router() -> anyhow::Result<Router> {
    let state = create_test_app_state().await?;
    
    // Use the same router setup as your main app but with test state
    let router = servicez::http::routes::router()
        .layer(axum::middleware::from_fn(servicez::http::middleware::trace_id))
        .with_state(state);
    
    Ok(router)
}
