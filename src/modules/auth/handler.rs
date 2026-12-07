use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Redirect,
    Json,
};

use crate::{core::error::{AppResult, ErrorResponse}, core::state::AppState};
use super::{
    model::{AuthResponse, GoogleCallbackQuery, LoginRequest, RegisterRequest},
    service,
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = AuthResponse),
        (status = 400, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthResponse>)> {
    let res = service::register(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let res = service::login(&state, payload).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/google",
    tag = "Auth",
    responses(
        (status = 307, description = "Redirect to Google OAuth consent screen"),
        (status = 400, description = "Google OAuth not configured", body = ErrorResponse)
    )
)]
pub async fn google_login(State(state): State<AppState>) -> AppResult<Redirect> {
    let url = service::google_auth_url(&state)?;
    Ok(Redirect::temporary(&url))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/google/callback",
    tag = "Auth",
    params(("code" = String, Query, description = "Google OAuth authorization code")),
    responses(
        (status = 200, description = "Google login successful", body = AuthResponse),
        (status = 401, description = "Google OAuth failed", body = ErrorResponse)
    )
)]
pub async fn google_callback(
    State(state): State<AppState>,
    Query(query): Query<GoogleCallbackQuery>,
) -> AppResult<Json<AuthResponse>> {
    let res = service::google_callback(&state, &query.code).await?;
    Ok(Json(res))
}
