use chrono::Utc;
use std::time::Instant;
use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    modules::{browser_engine, project, reporter, scenario},
    core::state::AppState,
};
use super::{cache, model::RunStatus, repository};

pub async fn trigger_run(state: AppState, scenario_id: Uuid) -> AppResult<RunStatus> {
    let scen = scenario::service::get_scenario(&state, scenario_id).await?;
    let proj = project::service::get_project(&state.db, scen.project_id).await?;

    let steps: Vec<scenario::model::TestStep> = serde_json::from_value(scen.steps.clone())
        .map_err(|e| AppError::BadRequest(format!("Invalid scenario steps: {e}")))?;

    let run_id = repository::create_run(&state.db, scenario_id).await?;
    let total_steps = steps.len();

    let initial_status = RunStatus {
        run_id,
        scenario_id,
        status: "running".to_string(),
        current_step: Some(0),
        total_steps,
        updated_at: Utc::now(),
    };
    let _ = cache::set_run_status(&state.redis, &initial_status).await;

    tokio::spawn(async move {
        let start = Instant::now();
        let result = browser_engine::service::execute_scenario(
            &state,
            run_id,
            &proj.base_url,
            &steps,
        )
        .await;

        let duration_ms = start.elapsed().as_millis() as i64;
        let (final_status, err_msg) = match result {
            Ok(step_logs) => {
                for log in step_logs {
                    let _ = reporter::repository::insert_step_result(
                        &state.db,
                        run_id,
                        log.step_index as i32,
                        &log.action,
                        &log.status,
                        log.duration_ms as i64,
                        log.error_message.as_deref(),
                        log.screenshot_path.as_deref(),
                    )
                    .await;
                }
                ("passed".to_string(), None)
            }
            Err(err) => ("failed".to_string(), Some(err.to_string())),
        };

        let _ = repository::finish_run(
            &state.db,
            run_id,
            &final_status,
            duration_ms,
            err_msg.as_deref(),
        )
        .await;

        let done_status = RunStatus {
            run_id,
            scenario_id,
            status: final_status.clone(),
            current_step: Some(total_steps),
            total_steps,
            updated_at: Utc::now(),
        };
        let _ = cache::set_run_status(&state.redis, &done_status).await;

        if final_status == "failed" {
            if let Some(webhook_url) = &state.config.webhook_url {
                let payload = serde_json::json!({
                    "event": "test_run_failed",
                    "run_id": run_id,
                    "scenario_id": scenario_id,
                    "duration_ms": duration_ms,
                    "error_message": err_msg,
                });
                let client = reqwest::Client::new();
                if let Err(e) = client.post(webhook_url).json(&payload).send().await {
                    tracing::warn!("Failed to send failure webhook: {e}");
                }
            }
        }
    });

    Ok(initial_status)
}

pub async fn get_run_status(state: &AppState, run_id: Uuid) -> AppResult<RunStatus> {
    if let Ok(Some(status)) = cache::get_run_status(&state.redis, run_id).await {
        return Ok(status);
    }

    let row = sqlx::query_as::<_, (Uuid, Uuid, String, chrono::DateTime<chrono::Utc>)>(
        "SELECT id, scenario_id, status, created_at FROM test_runs WHERE id = $1",
    )
    .bind(run_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Run status for {run_id} not found")))?;

    Ok(RunStatus {
        run_id: row.0,
        scenario_id: row.1,
        status: row.2,
        current_step: None,
        total_steps: 0,
        updated_at: row.3,
    })
}
