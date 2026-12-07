pub mod browser_engine;
pub mod project;
pub mod reporter;
pub mod runner;
pub mod scenario;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/projects", project::route::router())
        .nest("/scenarios", scenario::route::router())
        .nest("/runs", runner::route::router())
        .nest("/reports", reporter::route::router())
}
