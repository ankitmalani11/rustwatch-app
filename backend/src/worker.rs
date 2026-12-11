use std::time::Duration;

use reqwest::Client;
use sqlx::PgPool;
use tokio::time::interval;
use tracing::{error, info};

use crate::models::Service;

pub async fn start_monitoring_worker(db: PgPool, check_interval: u64) {
    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("Failed to create HTTP client");

    let mut ticker = interval(Duration::from_secs(check_interval.max(1)));

    info!("RustWatch monitoring worker started");

    loop {
        ticker.tick().await;

        let services = sqlx::query_as::<_, Service>(
            r#"
            SELECT id, name, url, status,
                   last_response_ms, last_checked_at, created_at
            FROM monitored_services
            "#,
        )
        .fetch_all(&db)
        .await;

        let services = match services {
            Ok(services) => services,
            Err(err) => {
                error!("Unable to load services: {}", err);
                continue;
            }
        };

        for service in services {
            check_service(&db, &client, &service).await;
        }
    }
}

async fn check_service(db: &PgPool, client: &Client, service: &Service) {
    let started = std::time::Instant::now();

    let result = client.get(&service.url).send().await;

    let (success, status_code, response_ms) = match result {
        Ok(response) => {
            let code = response.status().as_u16() as i32;

            (
                response.status().is_success(),
                Some(code),
                Some(started.elapsed().as_millis() as i64),
            )
        }

        Err(err) => {
            error!("Monitoring failed for {}: {}", service.name, err);

            (false, None, None)
        }
    };

    let status = if success { "UP" } else { "DOWN" };

    let insert_result = sqlx::query(
        r#"
        INSERT INTO monitoring_checks
        (service_id, is_success, status_code, response_time_ms)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(service.id)
    .bind(success)
    .bind(status_code)
    .bind(response_ms)
    .execute(db)
    .await;

    if let Err(err) = insert_result {
        error!("Unable to save monitoring result: {}", err);
        return;
    }

    let update_result = sqlx::query(
        r#"
        UPDATE monitored_services
        SET status = $1,
            last_response_ms = $2,
            last_checked_at = NOW()
        WHERE id = $3
        "#,
    )
    .bind(status)
    .bind(response_ms)
    .bind(service.id)
    .execute(db)
    .await;

    if let Err(err) = update_result {
        error!("Unable to update service status: {}", err);
    } else {
        info!(
            "Service {} status: {} ({:?} ms)",
            service.name, status, response_ms
        );
    }
}

// Keeps the insert-error path non-fatal for the worker.
// fn continue_if_error_log_only() {}
