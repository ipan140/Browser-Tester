use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::{StepResult, TestRunReport};

pub async fn list_runs(
    db: &PgPool,
    scenario_id: Option<Uuid>,
    project_id: Option<Uuid>,
    status: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
) -> AppResult<Vec<TestRunReport>> {
    let lim = limit.unwrap_or(100).clamp(1, 200);
    let pg = page.unwrap_or(1).max(1);
    let offset = (pg - 1) * lim;
    let status_clean = status.and_then(|s| {
        let t = s.trim().to_string();
        if t.is_empty() { None } else { Some(t) }
    });

    let runs = sqlx::query_as::<_, TestRunReport>(
        r#"
        SELECT tr.id, tr.scenario_id, tr.status, tr.started_at, tr.finished_at, tr.duration_ms, tr.error_message, tr.created_at
        FROM test_runs tr
        LEFT JOIN scenarios s ON s.id = tr.scenario_id
        WHERE ($1::uuid IS NULL OR tr.scenario_id = $1)
          AND ($2::uuid IS NULL OR s.project_id = $2)
          AND ($3::text IS NULL OR LOWER(tr.status) = LOWER($3))
        ORDER BY tr.created_at DESC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(scenario_id)
    .bind(project_id)
    .bind(status_clean)
    .bind(lim)
    .bind(offset)
    .fetch_all(db)
    .await?;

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
