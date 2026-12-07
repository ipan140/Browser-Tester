use std::path::Path;

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use super::{
    model::{FullRunReport, TestRunReport},
    repository,
};

pub async fn list_runs(db: &PgPool, scenario_id: Option<Uuid>) -> AppResult<Vec<TestRunReport>> {
    repository::list_runs(db, scenario_id).await
}

pub async fn get_full_report(db: &PgPool, run_id: Uuid) -> AppResult<FullRunReport> {
    let run = repository::get_run(db, run_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Test run {run_id} not found")))?;

    let steps = repository::get_step_results(db, run_id).await?;

    Ok(FullRunReport { run, steps })
}

pub async fn export_report_json(
    db: &PgPool,
    artifacts_dir: &str,
    run_id: Uuid,
) -> AppResult<String> {
    let report = get_full_report(db, run_id).await?;
    let reports_dir = Path::new(artifacts_dir).join("reports");
    tokio::fs::create_dir_all(&reports_dir)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to create reports dir: {e}"))?;

    let file_path = reports_dir.join(format!("{run_id}.json"));
    let json_content = serde_json::to_string_pretty(&report)
        .map_err(|e| anyhow::anyhow!("Failed to serialize report: {e}"))?;

    tokio::fs::write(&file_path, json_content)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to write report file: {e}"))?;

    Ok(file_path.to_string_lossy().to_string())
}
