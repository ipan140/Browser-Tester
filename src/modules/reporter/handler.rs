use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};
use super::{
    model::{FullRunReport, TestRunReport},
    service,
};

#[derive(Debug, Deserialize)]
pub struct ListReportsQuery {
    pub scenario_id: Option<Uuid>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListReportsQuery>,
) -> AppResult<Json<Vec<TestRunReport>>> {
    let runs = service::list_runs(&state.db, query.scenario_id).await?;
    Ok(Json(runs))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<Json<FullRunReport>> {
    let report = service::get_full_report(&state.db, run_id).await?;
    Ok(Json(report))
}

pub async fn export_json(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let path = service::export_report_json(&state.db, &state.config.artifacts_dir, run_id).await?;
    Ok(Json(serde_json::json!({
        "run_id": run_id,
        "report_path": path
    })))
}
