use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::{CreateScenarioRequest, Scenario, UpdateScenarioRequest};

pub async fn list_scenarios(db: &PgPool, project_id: Option<Uuid>) -> AppResult<Vec<Scenario>> {
    let scenarios = match project_id {
        Some(pid) => {
            sqlx::query_as::<_, Scenario>(
                "SELECT id, project_id, name, description, steps, created_at, updated_at FROM scenarios WHERE project_id = $1 ORDER BY created_at DESC",
            )
            .bind(pid)
            .fetch_all(db)
            .await?
        }
        None => {
            sqlx::query_as::<_, Scenario>(
                "SELECT id, project_id, name, description, steps, created_at, updated_at FROM scenarios ORDER BY created_at DESC",
            )
            .fetch_all(db)
            .await?
        }
    };

    Ok(scenarios)
}

pub async fn get_scenario(db: &PgPool, id: Uuid) -> AppResult<Option<Scenario>> {
    let scenario = sqlx::query_as::<_, Scenario>(
        "SELECT id, project_id, name, description, steps, created_at, updated_at FROM scenarios WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(scenario)
}

pub async fn create_scenario(db: &PgPool, req: CreateScenarioRequest) -> AppResult<Scenario> {
    let steps_json = serde_json::to_value(&req.steps)
        .map_err(|e| anyhow::anyhow!("Failed to serialize steps: {e}"))?;

    let scenario = sqlx::query_as::<_, Scenario>(
        r#"
        INSERT INTO scenarios (project_id, name, description, steps)
        VALUES ($1, $2, $3, $4)
        RETURNING id, project_id, name, description, steps, created_at, updated_at
        "#,
    )
    .bind(req.project_id)
    .bind(req.name)
    .bind(req.description)
    .bind(steps_json)
    .fetch_one(db)
    .await?;

    Ok(scenario)
}

pub async fn update_scenario(
    db: &PgPool,
    id: Uuid,
    req: UpdateScenarioRequest,
) -> AppResult<Option<Scenario>> {
    let steps_json = req
        .steps
        .map(|s| serde_json::to_value(s))
        .transpose()
        .map_err(|e| anyhow::anyhow!("Failed to serialize steps: {e}"))?;

    let scenario = sqlx::query_as::<_, Scenario>(
        r#"
        UPDATE scenarios
        SET name = COALESCE($2, name),
            description = COALESCE($3, description),
            steps = COALESCE($4, steps),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, project_id, name, description, steps, created_at, updated_at
        "#,
    )
    .bind(id)
    .bind(req.name)
    .bind(req.description)
    .bind(steps_json)
    .fetch_optional(db)
    .await?;

    Ok(scenario)
}

pub async fn delete_scenario(db: &PgPool, id: Uuid) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM scenarios WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
