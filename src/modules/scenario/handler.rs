use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};
use super::{
    model::{CreateScenarioRequest, Scenario, UpdateScenarioRequest},
    service,
};

#[derive(Debug, Deserialize)]
pub struct ListScenariosQuery {
    pub project_id: Option<Uuid>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListScenariosQuery>,
) -> AppResult<Json<Vec<Scenario>>> {
    let scenarios = service::list_scenarios(&state, query.project_id).await?;
    Ok(Json(scenarios))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Scenario>> {
    let scenario = service::get_scenario(&state, id).await?;
    Ok(Json(scenario))
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateScenarioRequest>,
) -> AppResult<(StatusCode, Json<Scenario>)> {
    let scenario = service::create_scenario(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(scenario)))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateScenarioRequest>,
) -> AppResult<Json<Scenario>> {
    let scenario = service::update_scenario(&state, id, payload).await?;
    Ok(Json(scenario))
}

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
        .map_err(|e| crate::error::AppError::BadRequest(format!("YAML export error: {e}")))?;
    Ok(yaml)
}

pub async fn import_yaml(
    State(state): State<AppState>,
    body: String,
) -> AppResult<(StatusCode, Json<Scenario>)> {
    let req: CreateScenarioRequest = serde_yaml::from_str(&body)
        .map_err(|e| crate::error::AppError::BadRequest(format!("Invalid YAML: {e}")))?;
    let scenario = service::create_scenario(&state, req).await?;
    Ok((StatusCode::CREATED, Json(scenario)))
}
