use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;

pub async fn create_run(db: &PgPool, scenario_id: Uuid) -> AppResult<Uuid> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO test_runs (scenario_id, status, started_at) VALUES ($1, 'running', NOW()) RETURNING id",
    )
    .bind(scenario_id)
    .fetch_one(db)
    .await?;

    Ok(id)
}

/// Buat run yang menandai dirinya sebagai percobaan ulang dari run lain.
pub async fn create_retry_run(
    db: &PgPool,
    scenario_id: Uuid,
    retry_of: Uuid,
    attempt: i32,
) -> AppResult<Uuid> {
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO test_runs (scenario_id, status, started_at, retry_of, attempt)
        VALUES ($1, 'running', NOW(), $2, $3)
        RETURNING id
        "#,
    )
    .bind(scenario_id)
    .bind(retry_of)
    .bind(attempt)
    .fetch_one(db)
    .await?;

    Ok(id)
}

pub async fn finish_run(
    db: &PgPool,
    run_id: Uuid,
    status: &str,
    duration_ms: i64,
    error_message: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE test_runs
        SET status = $2,
            finished_at = NOW(),
            duration_ms = $3,
            error_message = $4
        WHERE id = $1
        "#,
    )
    .bind(run_id)
    .bind(status)
    .bind(duration_ms)
    .bind(error_message)
    .execute(db)
    .await?;

    Ok(())
}
