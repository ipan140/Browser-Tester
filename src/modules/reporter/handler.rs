use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::core::{
    error::{AppResult, ErrorResponse},
    pagination::PaginationQuery,
    state::AppState,
};
use super::{
    model::{FullRunReport, TestRunReport},
    service,
};

#[derive(Debug, Deserialize)]
pub struct ListReportsQuery {
    pub scenario_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub status: Option<String>,
    #[serde(flatten)]
    pub pagination: PaginationQuery,
}

#[utoipa::path(
    get,
    path = "/api/v1/reports",
    tag = "Reports",
    security(("bearer_auth" = [])),
    params(("scenario_id" = Option<Uuid>, Query, description = "Filter by scenario ID")),
    responses(
        (status = 200, description = "List test runs", body = [TestRunReport]),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListReportsQuery>,
) -> AppResult<Json<Vec<TestRunReport>>> {
    let runs = service::list_runs(
        &state.db,
        query.scenario_id,
        query.project_id,
        query.status,
        Some(query.pagination.page_num()),
        Some(query.pagination.limit_or(100)),
    )
    .await?;
    Ok(Json(runs))
}

#[utoipa::path(
    get,
    path = "/api/v1/reports/{run_id}",
    tag = "Reports",
    security(("bearer_auth" = [])),
    params(("run_id" = Uuid, Path, description = "Run ID")),
    responses(
        (status = 200, description = "Full run report with steps", body = FullRunReport),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Run not found", body = ErrorResponse)
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<Json<FullRunReport>> {
    let report = service::get_full_report(&state.db, run_id).await?;
    Ok(Json(report))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/{run_id}/export",
    tag = "Reports",
    security(("bearer_auth" = [])),
    params(("run_id" = Uuid, Path, description = "Run ID")),
    responses(
        (status = 200, description = "Report exported to JSON file"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Run not found", body = ErrorResponse)
    )
)]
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

#[utoipa::path(
    get,
    path = "/api/v1/reports/{run_id}/markdown",
    tag = "Reports",
    security(("bearer_auth" = [])),
    params(("run_id" = Uuid, Path, description = "Run ID")),
    responses(
        (status = 200, description = "Markdown report for bug tickets", body = String),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Run not found", body = ErrorResponse)
    )
)]
pub async fn export_markdown(
    State(state): State<AppState>,
    Path(run_id): Path<Uuid>,
) -> AppResult<String> {
    service::export_report_markdown(&state.db, run_id).await
}
