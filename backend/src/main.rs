mod models;
mod routes;
mod worker;

use std::{env, time::Duration};

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;

use routes::{create_router, AppState};
use worker::start_monitoring_worker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()))
        .init();

    let database_url = env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await?;

    info!("Connected to PostgreSQL");

    sqlx::migrate!("./migrations").run(&pool).await?;

    info!("Database migrations completed");

    let interval = env::var("CHECK_INTERVAL_SECONDS")
        .unwrap_or_else(|_| "30".to_string())
        .parse::<u64>()?;

    let worker_pool = pool.clone();

    tokio::spawn(async move {
        start_monitoring_worker(worker_pool, interval).await;
    });

    let state = AppState { db: pool };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = create_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let host = env::var("BACKEND_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

    let port = env::var("BACKEND_PORT").unwrap_or_else(|_| "8080".to_string());

    let address = format!("{}:{}", host, port);

    let listener = TcpListener::bind(&address).await?;

    info!("RustWatch API running at http://{}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
