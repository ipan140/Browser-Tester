use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use super::{
    model::{CreateProjectRequest, Project, UpdateProjectRequest},
    repository,
};

pub async fn list_projects(db: &PgPool) -> AppResult<Vec<Project>> {
    repository::list_projects(db).await
}

pub async fn get_project(db: &PgPool, id: Uuid) -> AppResult<Project> {
    repository::get_project(db, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Project {id} not found")))
}

pub async fn create_project(db: &PgPool, req: CreateProjectRequest) -> AppResult<Project> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Project name cannot be empty".into()));
    }
    repository::create_project(db, req).await
}

pub async fn update_project(
    db: &PgPool,
    id: Uuid,
    req: UpdateProjectRequest,
) -> AppResult<Project> {
    repository::update_project(db, id, req)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Project {id} not found")))
}

pub async fn delete_project(db: &PgPool, id: Uuid) -> AppResult<()> {
    let deleted = repository::delete_project(db, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Project {id} not found")));
    }
    Ok(())
}
