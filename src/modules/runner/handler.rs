use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{core::error::{AppResult, ErrorResponse}, core::state::AppState};
use super::{
    model::{BulkRunResult, RunStatus, TriggerBulkRequest, TriggerRunRequest},
    service,
};

#[utoipa::path(
    post,
    path = "/api/v1/runs",
    tag = "Runs",
    security(("bearer_auth" = [])),
    request_body = TriggerRunRequest,
    responses(
        (status = 202, description = "Test run triggered", body = RunStatus),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Scenario not found", body = ErrorResponse)
    )
)]
pub async fn trigger(
    State(state): State<AppState>,
    Json(payload): Json<TriggerRunRequest>,
) -> AppResult<(StatusCode, Json<RunStatus>)> {
    let status = service::trigger_run(state, payload.scenario_id).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

#[utoipa::path(
    post,
    path = "/api/v1/runs/bulk",
    tag = "Runs",
    security(("bearer_auth" = [])),
    request_body = TriggerBulkRequest,
    responses(
        (status = 202, description = "Bulk run triggered", body = BulkRunResult),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn trigger_bulk(
    State(state): State<AppState>,
    Json(payload): Json<TriggerBulkRequest>,
) -> AppResult<(StatusCode, Json<BulkRunResult>)> {
    let result = service::trigger_bulk(state, payload).await?;
    Ok((StatusCode::ACCEPTED, Json(result)))
}

/// Jalankan ulang scenario dari run yang gagal.
#[utoipa::path(
    post,
    path = "/api/v1/runs/{run_id}/retry",
    tag = "Runs",
    security(("bearer_auth" = [])),
    params(("run_id" = Uuid, Path, description = "Run ID yang akan diulang")),
    responses(
        (status = 202, description = "Retry triggered", body = RunStatus),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Run not found", body = ErrorResponse)
    )
)]
pub async fn retry(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<(StatusCode, Json<RunStatus>)> {
    let scenario_id: Uuid = sqlx::query_scalar("SELECT scenario_id FROM test_runs WHERE id = $1")
        .bind(run_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| crate::core::error::AppError::NotFound(format!("Run {run_id} not found")))?;

    let status = service::trigger_retry(state, scenario_id, run_id).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

#[utoipa::path(
    get,
    path = "/api/v1/runs/{run_id}/status",
    tag = "Runs",
    security(("bearer_auth" = [])),
    params(("run_id" = Uuid, Path, description = "Run ID")),
    responses(
        (status = 200, description = "Current run status", body = RunStatus),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Run status not found", body = ErrorResponse)
    )
)]
pub async fn status(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<Json<RunStatus>> {
    let status = service::get_run_status(&state, run_id).await?;
    Ok(Json(status))
}
