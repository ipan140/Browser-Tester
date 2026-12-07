use axum::{
    routing::{get, post},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(handler::trigger))
        .route("/:run_id/status", get(handler::status))
}
