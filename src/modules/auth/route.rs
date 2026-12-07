use axum::{
    routing::{get, post},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(handler::register))
        .route("/login", post(handler::login))
        .route("/google", get(handler::google_login))
        .route("/google/callback", get(handler::google_callback))
}
