use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Service {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub status: String,
    pub last_response_ms: Option<i64>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateService {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct MonitoringCheck {
    pub id: i64,
    pub service_id: i64,
    pub is_success: bool,
    pub status_code: Option<i32>,
    pub response_time_ms: Option<i64>,
    pub checked_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct VersionResponse {
    pub app: String,
    pub version: String,
}
