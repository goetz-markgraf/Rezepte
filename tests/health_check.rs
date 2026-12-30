use std::net::SocketAddr;
use tempfile::NamedTempFile;

#[tokio::test]
async fn health_check_returns_ok() {
    // Given: Die App läuft auf einem zufälligen Port
    let addr = spawn_app().await;

    // When: GET /health aufgerufen wird
    let client = reqwest::Client::new();
    let response = client
        .get(format!("http://{}/health", addr))
        .send()
        .await
        .expect("Failed to execute request");

    // Then: HTTP 200 und Body "OK"
    assert!(response.status().is_success());
    let body = response.text().await.expect("Failed to read body");
    assert_eq!(body, "OK");
}

async fn spawn_app() -> SocketAddr {
    // Create a temporary database file
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let db_url = format!("sqlite:{}", temp_file.path().to_str().unwrap());

    // Use port 0 to let OS assign a random port
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind to random port");
    let addr = listener.local_addr().unwrap();

    // Create database pool
    let db_pool = rezepte::db::create_pool(&db_url)
        .await
        .expect("Failed to create database pool");

    // Create router
    let mut config = rezepte::config::Config::from_env();
    config.app_base_path.clear();
    let app = rezepte::routes::create_router(db_pool, config);

    // Spawn server
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("Server failed");
    });

    addr
}
