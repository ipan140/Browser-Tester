use axum::{
    routing::{get},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/:id",
            get(handler::get_one)
                .put(handler::update)
                .delete(handler::remove),
        )
}
