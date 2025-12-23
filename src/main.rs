use servicez::config::Settings;
use servicez::app::startup::build_router;
use axum::Router;
use std::net::SocketAddr;


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Load settings
    let settings = Settings::load()?;

    // 2. Initialize basic tracing (console output for now)
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // 3. Build router with middleware
    let app: Router = build_router(&settings).await?;

    // 4. Build address
    let addr: SocketAddr = format!("{}:{}", settings.server.addr, settings.server.port).parse()?;

    tracing::info!(%addr, "Starting server");

    // 5. Start server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Listening on http://{}", listener.local_addr()?);
    
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Shutdown signal received");
}