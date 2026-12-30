use anyhow::Result;

mod config;
mod db;
mod emoji;
mod error;
mod markdown;
mod models;
mod routes;
mod templates;
mod vision;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = config::Config::from_env();
    config.validate()?;
    let address = format!("{}:{}", config.host, config.port);

    // Create database pool
    let db_pool = db::create_pool(&config.database_url).await?;

    // Create router
    let app = routes::create_router(db_pool, config);

    // Start server
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!("Server running on http://{}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
