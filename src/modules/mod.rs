pub mod api_runner;
pub mod auth;
pub mod browser_engine;
pub mod project;
pub mod reporter;
pub mod runner;
pub mod scenario;
pub mod webhook;

use axum::{middleware, Router};

use crate::core::state::AppState;

pub fn router(state: AppState) -> Router<AppState> {
    let protected = Router::new()
        .route("/auth/profile", axum::routing::put(auth::handler::update_profile))
        .nest("/projects", project::route::router())
        .nest("/scenarios", scenario::route::router())
        .nest("/runs", runner::route::router())
        .nest("/reports", reporter::route::router())
        .nest("/api-test", api_runner::router())
        .nest("/webhooks", webhook::route::router())
        .route_layer(middleware::from_fn_with_state(
            state,
            auth::middleware::require_auth,
        ));

    Router::new()
        .nest("/auth", auth::route::router())
        .route("/public/reports/:run_id", axum::routing::get(reporter::handler::get_one))
        .merge(protected)
}
