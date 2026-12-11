mod core;
mod modules;

use std::net::SocketAddr;

use axum::{response::Html, routing::get, Json, Router};
use deadpool_redis::{Config as RedisConfig, Runtime};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;

use crate::core::{config::AppConfig, docs::ApiDoc, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "browser_tester=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env()?;

    tracing::info!("Connecting to PostgreSQL...");
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    tracing::info!("Running database migrations...");
    sqlx::migrate!("./migrations").run(&db).await?;

    tracing::info!("Connecting to Redis...");
    let redis_cfg = RedisConfig::from_url(&config.redis_url);
    let redis = redis_cfg.create_pool(Some(Runtime::Tokio1))?;

    let artifacts_dir = config.artifacts_dir.clone();
    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port).parse()?;
    let state = AppState::new(db, redis, config);

    // Worker jadwal otomatis: memicu scenario yang sudah jatuh tempo.
    modules::scenario::scheduler::spawn(state.clone());

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/swagger-ui", get(swagger_ui))
        .nest("/api/v1", modules::router(state.clone()))
        .nest_service("/artifacts", ServeDir::new(artifacts_dir))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    tracing::info!("Listening on http://{}", addr);

    let chromedriver_bin = [
        "./chromedriver-win64/chromedriver.exe",
        "./chromedriver.exe",
        "chromedriver",
    ]
    .into_iter()
    .find(|p| !p.starts_with("./") || std::path::Path::new(p).exists())
    .unwrap_or("chromedriver");

    let mut chromedriver_child = match std::process::Command::new(chromedriver_bin)
        .arg("--port=9515")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(child) => {
            tracing::info!("Auto-started chromedriver on port 9515 (PID: {})", child.id());
            Some(child)
        }
        Err(e) => {
            tracing::warn!("Could not auto-start chromedriver on port 9515: {}", e);
            None
        }
    };

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    if let Some(mut child) = chromedriver_child.take() {
        let _ = child.kill();
    }

    Ok(())
}

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "browser_tester"
    }))
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

async fn swagger_ui() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>browser_tester API Docs</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.onload = () => {
      SwaggerUIBundle({ url: '/api-docs/openapi.json', dom_id: '#swagger-ui' });
    };
  </script>
</body>
</html>"#,
    )
}
