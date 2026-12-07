use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::{CreateProjectRequest, Project, UpdateProjectRequest};

pub async fn list_projects(db: &PgPool) -> AppResult<Vec<Project>> {
    let projects = sqlx::query_as::<_, Project>(
        "SELECT id, name, base_url, env_vars, created_at, updated_at FROM projects ORDER BY created_at DESC",
    )
    .fetch_all(db)
    .await?;

    Ok(projects)
}

pub async fn get_project(db: &PgPool, id: Uuid) -> AppResult<Option<Project>> {
    let project = sqlx::query_as::<_, Project>(
        "SELECT id, name, base_url, env_vars, created_at, updated_at FROM projects WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(project)
}

pub async fn create_project(db: &PgPool, req: CreateProjectRequest) -> AppResult<Project> {
    let env_vars = req.env_vars.unwrap_or_else(|| serde_json::json!({}));
    let project = sqlx::query_as::<_, Project>(
        r#"
        INSERT INTO projects (name, base_url, env_vars)
        VALUES ($1, $2, $3)
        RETURNING id, name, base_url, env_vars, created_at, updated_at
        "#,
    )
    .bind(req.name)
    .bind(req.base_url)
    .bind(env_vars)
    .fetch_one(db)
    .await?;

    Ok(project)
}

pub async fn update_project(
    db: &PgPool,
    id: Uuid,
    req: UpdateProjectRequest,
) -> AppResult<Option<Project>> {
    let project = sqlx::query_as::<_, Project>(
        r#"
        UPDATE projects
        SET name = COALESCE($2, name),
            base_url = COALESCE($3, base_url),
            env_vars = COALESCE($4, env_vars),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, name, base_url, env_vars, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(req.name)
    .bind(req.base_url)
    .bind(req.env_vars)
    .fetch_optional(db)
    .await?;

    Ok(project)
}

pub async fn delete_project(db: &PgPool, id: Uuid) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
