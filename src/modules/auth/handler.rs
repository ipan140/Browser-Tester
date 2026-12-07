use axum::{extract::State, http::StatusCode, Json};

use crate::{error::AppResult, state::AppState};
use super::{
    model::{AuthResponse, LoginRequest, RegisterRequest},
    service,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthResponse>)> {
    let res = service::register(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let res = service::login(&state, payload).await?;
    Ok(Json(res))
}
