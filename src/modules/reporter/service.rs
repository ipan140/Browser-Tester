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
