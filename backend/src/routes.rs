use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};

use serde_json::{json, Value};
use sqlx::PgPool;

use crate::models::{CreateService, MonitoringCheck, Service, VersionResponse};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/api/version", get(version))
        .route("/api/services", get(list_services).post(create_service))
        .route("/api/services/{id}/checks", get(service_checks))
        .with_state(state)
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "application": "RustWatch"
    }))
}

async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        app: "RustWatch".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

async fn list_services(State(state): State<AppState>) -> Result<Json<Vec<Service>>, StatusCode> {
    let services = sqlx::query_as::<_, Service>(
        r#"
        SELECT id, name, url, status,
               last_response_ms, last_checked_at, created_at
        FROM monitored_services
        ORDER BY id DESC
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(services))
}

async fn create_service(
    State(state): State<AppState>,
    Json(payload): Json<CreateService>,
) -> Result<(StatusCode, Json<Service>), StatusCode> {
    let name = payload.name.trim();
    let url = payload.url.trim();

    if name.is_empty()
        || name.len() > 150
        || !(url.starts_with("http://") || url.starts_with("https://"))
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let service = sqlx::query_as::<_, Service>(
        r#"
        INSERT INTO monitored_services (name, url)
        VALUES ($1, $2)
        RETURNING id, name, url, status,
                  last_response_ms, last_checked_at, created_at
        "#,
    )
    .bind(name)
    .bind(url)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(service)))
}

async fn service_checks(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<MonitoringCheck>>, StatusCode> {
    let checks = sqlx::query_as::<_, MonitoringCheck>(
        r#"
        SELECT id, service_id, is_success,
               status_code, response_time_ms, checked_at
        FROM monitoring_checks
        WHERE service_id = $1
        ORDER BY checked_at DESC
        LIMIT 50
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(checks))
}
