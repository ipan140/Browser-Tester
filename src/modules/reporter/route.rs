use axum::{
    routing::{get, post},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list))
        .route("/:run_id", get(handler::get_one))
        .route("/:run_id/export", post(handler::export_json))
        .route("/:run_id/markdown", get(handler::export_markdown))
}
