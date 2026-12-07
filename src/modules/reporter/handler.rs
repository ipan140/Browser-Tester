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
