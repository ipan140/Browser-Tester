use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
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
    model::{CreateScenarioRequest, Scenario, UpdateScenarioRequest},
    service,
};

#[derive(Debug, Deserialize)]
pub struct ListScenariosQuery {
    pub project_id: Option<Uuid>,
    #[serde(flatten)]
    pub pagination: PaginationQuery,
}

#[utoipa::path(
    get,
    path = "/api/v1/scenarios",
    tag = "Scenarios",
    security(("bearer_auth" = [])),
    params(("project_id" = Option<Uuid>, Query, description = "Filter by project ID")),
    responses(
        (status = 200, description = "List scenarios", body = [Scenario]),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListScenariosQuery>,
) -> AppResult<Json<Vec<Scenario>>> {
    let scenarios = service::list_scenarios(&state, query.project_id).await?;
    let start = query.pagination.offset_or(100).max(0) as usize;
    let limit = query.pagination.limit_or(100).max(1) as usize;
    let paged = scenarios.into_iter().skip(start).take(limit).collect();
    Ok(Json(paged))
}

#[utoipa::path(
    get,
    path = "/api/v1/scenarios/{id}",
    tag = "Scenarios",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Scenario ID")),
    responses(
        (status = 200, description = "Scenario found", body = Scenario),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Scenario not found", body = ErrorResponse)
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Scenario>> {
    let scenario = service::get_scenario(&state, id).await?;
    Ok(Json(scenario))
}

#[utoipa::path(
    post,
    path = "/api/v1/scenarios",
    tag = "Scenarios",
    security(("bearer_auth" = [])),
    request_body = CreateScenarioRequest,
    responses(
        (status = 201, description = "Scenario created", body = Scenario),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse)
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateScenarioRequest>,
) -> AppResult<(StatusCode, Json<Scenario>)> {
    let scenario = service::create_scenario(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(scenario)))
}

#[utoipa::path(
    put,
    path = "/api/v1/scenarios/{id}",
    tag = "Scenarios",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Scenario ID")),
    request_body = UpdateScenarioRequest,
    responses(
        (status = 200, description = "Scenario updated", body = Scenario),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Scenario not found", body = ErrorResponse)
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateScenarioRequest>,
) -> AppResult<Json<Scenario>> {
    let scenario = service::update_scenario(&state, id, payload).await?;
    Ok(Json(scenario))
}

#[utoipa::path(
    delete,
    path = "/api/v1/scenarios/{id}",
    tag = "Scenarios",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Scenario ID")),
    responses(
        (status = 204, description = "Scenario deleted"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Scenario not found", body = ErrorResponse)
    )
)]
pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service::delete_scenario(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn export_yaml(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<String> {
    let scenario = service::get_scenario(&state, id).await?;
    let yaml = serde_yaml::to_string(&scenario)
        .map_err(|e| crate::core::error::AppError::BadRequest(format!("YAML export error: {e}")))?;
    Ok(yaml)
}

pub async fn import_yaml(
    State(state): State<AppState>,
    body: String,
) -> AppResult<(StatusCode, Json<Scenario>)> {
    let req: CreateScenarioRequest = serde_yaml::from_str(&body)
        .map_err(|e| crate::core::error::AppError::BadRequest(format!("Invalid YAML: {e}")))?;
    let scenario = service::create_scenario(&state, req).await?;
    Ok((StatusCode::CREATED, Json(scenario)))
}
