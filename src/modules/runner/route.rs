use axum::{
    routing::{get, post},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(handler::trigger))
        .route("/bulk", post(handler::trigger_bulk))
        .route("/:run_id/retry", post(handler::retry))
        .route("/:run_id/status", get(handler::status))
}
