use chrono::Utc;
use std::time::Instant;
use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    core::state::AppState,
    modules::{browser_engine, project, reporter, scenario},
};
use super::{cache, model::RunStatus, repository};

/// Jumlah percobaan ulang otomatis ketika run gagal.
/// Memisahkan "flaky" dari bug nyata: run yang lolos di percobaan kedua
/// tetap dicatat sebagai passed, tapi `attempt` menunjukkan itu retry.
fn max_attempts() -> i32 {
    std::env::var("RUN_MAX_ATTEMPTS")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .filter(|v| *v >= 1)
        .unwrap_or(2)
}

pub async fn trigger_run(state: AppState, scenario_id: Uuid) -> AppResult<RunStatus> {
    trigger_run_inner(state, scenario_id, None, 1).await
}

/// Picu run sebagai percobaan ulang dari run yang gagal.
pub async fn trigger_retry(state: AppState, scenario_id: Uuid, retry_of: Uuid) -> AppResult<RunStatus> {
    trigger_run_inner(state, scenario_id, Some(retry_of), 2).await
}

async fn trigger_run_inner(
    state: AppState,
    scenario_id: Uuid,
    retry_of: Option<Uuid>,
    attempt: i32,
) -> AppResult<RunStatus> {
    let scen = scenario::service::get_scenario(&state, scenario_id).await?;
    // Pakai versi internal: runner butuh env_vars asli untuk substitusi variabel.
    let proj = project::service::get_project_internal(&state.db, scen.project_id).await?;

    let steps: Vec<scenario::model::TestStep> = serde_json::from_value(scen.steps.clone())
        .map_err(|e| AppError::BadRequest(format!("Invalid scenario steps: {e}")))?;

    if steps.is_empty() {
        return Err(AppError::BadRequest(
            "Scenario tidak punya step untuk dijalankan".into(),
        ));
    }

    let run_id = match retry_of {
        Some(prev) => repository::create_retry_run(&state.db, scenario_id, prev, attempt).await?,
        None => repository::create_run(&state.db, scenario_id).await?,
    };

    let total_steps = steps.len();

    let initial_status = RunStatus {
        run_id,
        scenario_id,
        status: "queued".to_string(),
        current_step: Some(0),
        total_steps,
        updated_at: Utc::now(),
    };
    let _ = cache::set_run_status(&state.redis, &initial_status).await;
    let base_status = initial_status.clone();

    tokio::spawn(async move {
        // Tunggu slot kosong sebelum membuka browser. Ini mencegah server
        // menjalankan puluhan Chrome sekaligus.
        let _permit = match state.run_slots.clone().acquire_owned().await {
            Ok(p) => p,
            Err(_) => {
                tracing::error!("Run slot semaphore ditutup; run {run_id} dibatalkan");
                return;
            }
        };

        let running = RunStatus {
            status: "running".to_string(),
            updated_at: Utc::now(),
            ..base_status.clone()
        };
        let _ = cache::set_run_status(&state.redis, &running).await;

        let attempts = max_attempts();
        let mut final_status = "failed".to_string();
        let mut err_msg: Option<String> = None;
        let mut total_duration = 0i64;
        let mut last_attempt = attempt;

        // Retry otomatis: ulangi seluruh skenario bila gagal.
        for current_attempt in attempt..=attempts.max(attempt) {
            last_attempt = current_attempt;
            let start = Instant::now();
            let result = browser_engine::service::execute_scenario_with_env(
                &state,
                run_id,
                &proj.base_url,
                &steps,
                &proj.env_vars,
            )
            .await;
            total_duration += start.elapsed().as_millis() as i64;

            match result {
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
                    final_status = "passed".to_string();
                    err_msg = None;
                    break;
                }
                Err(err) => {
                    err_msg = Some(err.to_string());
                    final_status = "failed".to_string();
                    if current_attempt < attempts {
                        tracing::warn!(
                            "Run {run_id} gagal pada percobaan {current_attempt}/{attempts}, mengulang: {err}"
                        );
                        let retrying = RunStatus {
                            status: "running".to_string(),
                            current_step: Some(0),
                            updated_at: Utc::now(),
                            ..base_status.clone()
                        };
                        let _ = cache::set_run_status(&state.redis, &retrying).await;
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    }
                }
            }
        }

        let _ = repository::finish_run(
            &state.db,
            run_id,
            &final_status,
            total_duration,
            err_msg.as_deref(),
        )
        .await;
        // Catat attempt terakhir yang benar-benar dipakai.
        let _ = sqlx::query("UPDATE test_runs SET attempt = $2 WHERE id = $1")
            .bind(run_id)
            .bind(last_attempt)
            .execute(&state.db)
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
                    "duration_ms": total_duration,
                    "attempt": last_attempt,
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

/// Jalankan banyak scenario sekaligus: seluruh project, daftar terpilih,
/// atau hanya yang run terakhirnya gagal.
pub async fn trigger_bulk(
    state: AppState,
    req: super::model::TriggerBulkRequest,
) -> AppResult<super::model::BulkRunResult> {
    use super::model::{BulkRunResult, BulkSkip};

    // Tentukan daftar scenario sasaran.
    let mut scenario_ids: Vec<Uuid> = match (&req.scenario_ids, req.project_id) {
        (Some(ids), _) if !ids.is_empty() => ids.clone(),
        (_, Some(pid)) => {
            let list = scenario::service::list_scenarios(&state, Some(pid)).await?;
            list.into_iter().map(|s| s.id).collect()
        }
        _ => {
            let list = scenario::service::list_scenarios(&state, None).await?;
            list.into_iter().map(|s| s.id).collect()
        }
    };

    // Saring hanya yang terakhir gagal bila diminta.
    if req.only_failed.unwrap_or(false) {
        let mut keep = Vec::new();
        for id in scenario_ids {
            let last_status: Option<String> = sqlx::query_scalar(
                r#"
                SELECT status FROM test_runs
                WHERE scenario_id = $1
                ORDER BY created_at DESC
                LIMIT 1
                "#,
            )
            .bind(id)
            .fetch_optional(&state.db)
            .await?;

            if last_status.as_deref() == Some("failed") {
                keep.push(id);
            }
        }
        scenario_ids = keep;
    }

    let mut triggered = Vec::new();
    let mut skipped = Vec::new();

    for id in scenario_ids {
        match trigger_run(state.clone(), id).await {
            Ok(status) => triggered.push(status),
            Err(e) => skipped.push(BulkSkip {
                scenario_id: id,
                reason: e.to_string(),
            }),
        }
    }

    Ok(BulkRunResult { triggered, skipped })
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