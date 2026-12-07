use axum::{
    routing::{get, post},
    Router,
};

use crate::core::state::AppState;
use super::handler;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route("/yaml", post(handler::import_yaml))
        .route(
            "/:id",
            get(handler::get_one)
                .put(handler::update)
                .delete(handler::remove),
        )
        .route("/:id/yaml", get(handler::export_yaml))
}
