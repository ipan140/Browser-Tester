use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};
use super::{
    model::{CreateProjectRequest, Project, UpdateProjectRequest},
    service,
};

pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Project>>> {
    let projects = service::list_projects(&state.db).await?;
    Ok(Json(projects))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Project>> {
    let project = service::get_project(&state.db, id).await?;
    Ok(Json(project))
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateProjectRequest>,
) -> AppResult<(StatusCode, Json<Project>)> {
    let project = service::create_project(&state.db, payload).await?;
    Ok((StatusCode::CREATED, Json(project)))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateProjectRequest>,
) -> AppResult<Json<Project>> {
    let project = service::update_project(&state.db, id, payload).await?;
    Ok(Json(project))
}

pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service::delete_project(&state.db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
