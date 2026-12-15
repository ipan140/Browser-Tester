use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::core::{error::AppResult, state::AppState};

#[derive(Debug, Serialize, FromRow)]
pub struct Webhook {
    pub id: Uuid,
    pub name: String,
    pub platform: String,
    pub url: String,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateWebhookRequest {
    pub name: String,
    pub platform: String,
    pub url: String,
}

pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Webhook>>> {
    let items = sqlx::query_as::<_, Webhook>(
        "SELECT id, name, platform, url, is_default, created_at FROM webhooks ORDER BY created_at ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(items))
}

pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateWebhookRequest>,
) -> AppResult<(StatusCode, Json<Webhook>)> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM webhooks")
        .fetch_one(&state.db)
        .await?;
    let is_default = count.0 == 0;
    let id = Uuid::new_v4();

    let item = sqlx::query_as::<_, Webhook>(
        "INSERT INTO webhooks (id, name, platform, url, is_default) VALUES ($1, $2, $3, $4, $5) RETURNING id, name, platform, url, is_default, created_at",
    )
    .bind(id)
    .bind(body.name.trim())
    .bind(body.platform.trim())
    .bind(body.url.trim())
    .bind(is_default)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

pub async fn set_default(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    sqlx::query("UPDATE webhooks SET is_default = FALSE")
        .execute(&state.db)
        .await?;
    sqlx::query("UPDATE webhooks SET is_default = TRUE WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<CreateWebhookRequest>,
) -> AppResult<Json<Webhook>> {
    let item = sqlx::query_as::<_, Webhook>(
        "UPDATE webhooks SET name = $2, platform = $3, url = $4 WHERE id = $1 RETURNING id, name, platform, url, is_default, created_at",
    )
    .bind(id)
    .bind(body.name.trim())
    .bind(body.platform.trim())
    .bind(body.url.trim())
    .fetch_one(&state.db)
    .await?;

    Ok(Json(item))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    sqlx::query("DELETE FROM webhooks WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
