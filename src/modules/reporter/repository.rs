use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::{StepResult, TestRunReport};

pub async fn list_runs(db: &PgPool, scenario_id: Option<Uuid>) -> AppResult<Vec<TestRunReport>> {
    let runs = match scenario_id {
        Some(sid) => {
            sqlx::query_as::<_, TestRunReport>(
                "SELECT id, scenario_id, status, started_at, finished_at, duration_ms, error_message, created_at FROM test_runs WHERE scenario_id = $1 ORDER BY created_at DESC",
            )
            .bind(sid)
            .fetch_all(db)
            .await?
        }
        None => {
            sqlx::query_as::<_, TestRunReport>(
                "SELECT id, scenario_id, status, started_at, finished_at, duration_ms, error_message, created_at FROM test_runs ORDER BY created_at DESC LIMIT 100",
            )
            .fetch_all(db)
            .await?
        }
    };

    Ok(runs)
}

pub async fn get_run(db: &PgPool, run_id: Uuid) -> AppResult<Option<TestRunReport>> {
    let run = sqlx::query_as::<_, TestRunReport>(
        "SELECT id, scenario_id, status, started_at, finished_at, duration_ms, error_message, created_at FROM test_runs WHERE id = $1",
    )
    .bind(run_id)
    .fetch_optional(db)
    .await?;

    Ok(run)
}

pub async fn get_step_results(db: &PgPool, run_id: Uuid) -> AppResult<Vec<StepResult>> {
    let steps = sqlx::query_as::<_, StepResult>(
        "SELECT id, run_id, step_index, action, status, duration_ms, error_message, screenshot_path, created_at FROM test_step_results WHERE run_id = $1 ORDER BY step_index ASC",
    )
    .bind(run_id)
    .fetch_all(db)
    .await?;

    Ok(steps)
}

pub async fn insert_step_result(
    db: &PgPool,
    run_id: Uuid,
    step_index: i32,
    action: &str,
    status: &str,
    duration_ms: i64,
    error_message: Option<&str>,
    screenshot_path: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO test_step_results (run_id, step_index, action, status, duration_ms, error_message, screenshot_path)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(run_id)
    .bind(step_index)
    .bind(action)
    .bind(status)
    .bind(duration_ms)
    .bind(error_message)
    .bind(screenshot_path)
    .execute(db)
    .await?;

    Ok(())
}
