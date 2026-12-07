use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};
use super::{
    model::{RunStatus, TriggerRunRequest},
    service,
};

pub async fn trigger(
    State(state): State<AppState>,
    Json(payload): Json<TriggerRunRequest>,
) -> AppResult<(StatusCode, Json<RunStatus>)> {
    let status = service::trigger_run(state, payload.scenario_id).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

pub async fn status(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<Json<RunStatus>> {
    let status = service::get_run_status(&state, run_id).await?;
    Ok(Json(status))
}
