use axum::{
    routing::{delete, get, patch},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/{id}/default", patch(handler::set_default))
        .route("/{id}", delete(handler::delete).put(handler::update))
}
