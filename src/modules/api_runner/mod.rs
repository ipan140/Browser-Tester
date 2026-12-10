use std::collections::HashMap;
use std::time::Instant;

use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use crate::core::{error::AppResult, state::AppState};

#[derive(Debug, Deserialize)]
pub struct ApiTestRequest {
    pub method: String,
    pub url: String,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<serde_json::Value>,
    pub expected_status: Option<u16>,
}

#[derive(Debug, Serialize)]
pub struct SecurityCheck {
    pub hsts: bool,
    pub x_frame_options: bool,
    pub x_content_type_options: bool,
    pub stack_trace_leak: bool,
}

#[derive(Debug, Serialize)]
pub struct ApiTestResponse {
    pub status: u16,
    pub passed: bool,
    pub latency_ms: u128,
    pub security: SecurityCheck,
    pub body_preview: String,
}

#[derive(Debug, Deserialize)]
pub struct LoadTestRequest {
    pub url: String,
    pub requests: usize,
}

#[derive(Debug, Serialize)]
pub struct LoadTestResponse {
    pub total: usize,
    pub success_count: usize,
    pub failed_count: usize,
    pub avg_latency_ms: u128,
    pub min_latency_ms: u128,
    pub max_latency_ms: u128,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/run", post(run_api_test))
        .route("/load", post(run_load_test))
        .route("/import-swagger", post(import_swagger))
}

#[derive(Debug, Deserialize)]
pub struct ImportSwaggerRequest {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct SwaggerEndpoint {
    pub method: String,
    pub path: String,
    pub summary: Option<String>,
}

async fn import_swagger(
    Json(payload): Json<ImportSwaggerRequest>,
) -> AppResult<Json<Vec<SwaggerEndpoint>>> {
    let spec: serde_json::Value = reqwest::get(&payload.url)
        .await
        .map_err(|e| crate::core::error::AppError::Internal(anyhow::anyhow!("Failed to fetch OpenAPI spec: {e}")))?
        .json()
        .await
        .map_err(|e| crate::core::error::AppError::Internal(anyhow::anyhow!("Invalid OpenAPI JSON: {e}")))?;

    let mut endpoints = Vec::new();
    if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
        for (path, methods_val) in paths {
            if let Some(methods_obj) = methods_val.as_object() {
                for (method, op) in methods_obj {
                    let m = method.to_uppercase();
                    if matches!(m.as_str(), "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS" | "TRACE") {
                        let summary = op.get("summary").and_then(|s| s.as_str()).map(|s| s.to_string());
                        endpoints.push(SwaggerEndpoint {
                            method: m,
                            path: path.clone(),
                            summary,
                        });
                    }
                }
            }
        }
    }
    Ok(Json(endpoints))
}

async fn run_api_test(Json(payload): Json<ApiTestRequest>) -> AppResult<Json<ApiTestResponse>> {
    let client = reqwest::Client::new();
    let method: reqwest::Method = payload
        .method
        .to_uppercase()
        .parse()
        .unwrap_or(reqwest::Method::GET);

    let mut req = client.request(method, &payload.url);
    if let Some(hdrs) = payload.headers {
        for (k, v) in hdrs {
            req = req.header(&k, &v);
        }
    }
    if let Some(body) = payload.body {
        req = req.json(&body);
    }

    let start = Instant::now();
    let res = req
        .send()
        .await
        .map_err(|e| crate::core::error::AppError::Internal(anyhow::anyhow!("Request failed: {e}")))?;
    let latency_ms = start.elapsed().as_millis();
    let status = res.status().as_u16();
    let hdrs = res.headers().clone();
    let text = res.text().await.unwrap_or_default();

    let lower = text.to_lowercase();
    let stack_trace_leak = status >= 500
        && (lower.contains("stack trace")
            || lower.contains("panicked at")
            || lower.contains("backtrace"));

    let security = SecurityCheck {
        hsts: hdrs.contains_key("strict-transport-security"),
        x_frame_options: hdrs.contains_key("x-frame-options"),
        x_content_type_options: hdrs.contains_key("x-content-type-options"),
        stack_trace_leak,
    };

    let passed = payload.expected_status.map_or(status < 400, |exp| status == exp);

    Ok(Json(ApiTestResponse {
        status,
        passed,
        latency_ms,
        security,
        body_preview: text.chars().take(1000).collect(),
    }))
}

async fn run_load_test(Json(payload): Json<LoadTestRequest>) -> AppResult<Json<LoadTestResponse>> {
    let total = payload.requests.clamp(1, 500);
    let client = reqwest::Client::new();
    let mut handles = Vec::with_capacity(total);

    for _ in 0..total {
        let c = client.clone();
        let url = payload.url.clone();
        handles.push(tokio::spawn(async move {
            let start = Instant::now();
            let ok = c.get(&url).send().await.map(|r| r.status().is_success()).unwrap_or(false);
            (ok, start.elapsed().as_millis())
        }));
    }

    let mut success_count = 0usize;
    let mut failed_count = 0usize;
    let mut sum_ms = 0u128;
    let mut min_ms = u128::MAX;
    let mut max_ms = 0u128;

    for h in handles {
        if let Ok((ok, ms)) = h.await {
            if ok {
                success_count += 1;
            } else {
                failed_count += 1;
            }
            sum_ms += ms;
            if ms < min_ms {
                min_ms = ms;
            }
            if ms > max_ms {
                max_ms = ms;
            }
        } else {
            failed_count += 1;
        }
    }

    Ok(Json(LoadTestResponse {
        total,
        success_count,
        failed_count,
        avg_latency_ms: sum_ms / (total as u128),
        min_latency_ms: if min_ms == u128::MAX { 0 } else { min_ms },
        max_latency_ms: max_ms,
    }))
}
