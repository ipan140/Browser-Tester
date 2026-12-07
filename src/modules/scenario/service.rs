use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    core::state::AppState,
};
use super::{
    cache,
    model::{CreateScenarioRequest, Scenario, UpdateScenarioRequest},
    repository,
};

pub async fn list_scenarios(
    state: &AppState,
    project_id: Option<Uuid>,
) -> AppResult<Vec<Scenario>> {
    repository::list_scenarios(&state.db, project_id).await
}

pub async fn get_scenario(state: &AppState, id: Uuid) -> AppResult<Scenario> {
    if let Ok(Some(cached)) = cache::get_cached_scenario(&state.redis, id).await {
        return Ok(cached);
    }

    let scenario = repository::get_scenario(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Scenario {id} not found")))?;

    let _ = cache::set_cached_scenario(&state.redis, &scenario, 300).await;
    Ok(scenario)
}

pub async fn create_scenario(
    state: &AppState,
    req: CreateScenarioRequest,
) -> AppResult<Scenario> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("Scenario name cannot be empty".into()));
    }
    repository::create_scenario(&state.db, req).await
}

pub async fn update_scenario(
    state: &AppState,
    id: Uuid,
    req: UpdateScenarioRequest,
) -> AppResult<Scenario> {
    let scenario = repository::update_scenario(&state.db, id, req)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Scenario {id} not found")))?;

    let _ = cache::invalidate_cached_scenario(&state.redis, id).await;
    Ok(scenario)
}

pub async fn delete_scenario(state: &AppState, id: Uuid) -> AppResult<()> {
    let deleted = repository::delete_scenario(&state.db, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Scenario {id} not found")));
    }
    let _ = cache::invalidate_cached_scenario(&state.redis, id).await;
    Ok(())
}
