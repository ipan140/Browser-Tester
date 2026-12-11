use std::collections::HashMap;
use std::time::Instant;

use axum::{
    extract::{Query, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::core::{
    error::{AppError, AppResult},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct ApiTestRequest {
    pub method: String,
    pub url: String,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<serde_json::Value>,
    pub expected_status: Option<u16>,
    /// Simpan hasil ke riwayat. Default true.
    pub persist: Option<bool>,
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
    pub id: Option<Uuid>,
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
    /// Method HTTP; default GET.
    pub method: Option<String>,
    pub headers: Option<HashMap<String, String>>,
    pub body: Option<serde_json::Value>,
    /// Batasi jumlah request paralel sekaligus.
    pub concurrency: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct LoadTestResponse {
    pub total: usize,
    pub success_count: usize,
    pub failed_count: usize,
    pub avg_latency_ms: u128,
    pub min_latency_ms: u128,
    pub max_latency_ms: u128,
    /// Persentil — lebih informatif daripada rata-rata untuk latency.
    pub p50_latency_ms: u128,
    pub p95_latency_ms: u128,
    pub p99_latency_ms: u128,
    pub requests_per_sec: f64,
    pub duration_ms: u128,
}

/// Baris riwayat API test.
#[derive(Debug, Serialize, FromRow)]
pub struct ApiTestRun {
    pub id: Uuid,
    pub method: String,
    pub url: String,
    /// Origin API pemilik request ini (mis. `http://localhost:7011`).
    /// Dipakai untuk menyaring riwayat sesuai collection yang sedang dibuka.
    pub base_origin: Option<String>,
    pub status_code: Option<i32>,
    pub passed: bool,
    pub latency_ms: i64,
    pub request_headers: Option<serde_json::Value>,
    pub request_body: Option<serde_json::Value>,
    pub response_preview: Option<String>,
    pub hsts: bool,
    pub x_frame_options: bool,
    pub x_content_type_options: bool,
    pub stack_trace_leak: bool,
    pub error_message: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    pub limit: Option<i64>,
    /// Saring riwayat berdasarkan origin API (mis. `http://localhost:7011`).
    pub origin: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/run", post(run_api_test))
        .route("/load", post(run_load_test))
        .route("/import-swagger", post(import_swagger))
        .route("/history", get(list_history))
        .route("/history", axum::routing::delete(clear_history))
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
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to fetch OpenAPI spec: {e}")))?
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Invalid OpenAPI JSON: {e}")))?;

    let mut endpoints = Vec::new();
    if let Some(paths) = spec.get("paths").and_then(|p| p.as_object()) {
        for (path, methods_val) in paths {
            if let Some(methods_obj) = methods_val.as_object() {
                for (method, op) in methods_obj {
                    let m = method.to_uppercase();
                    if matches!(
                        m.as_str(),
                        "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS" | "TRACE"
                    ) {
                        let summary = op
                            .get("summary")
                            .and_then(|s| s.as_str())
                            .map(|s| s.to_string());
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

fn parse_method(raw: &str) -> reqwest::Method {
    raw.to_uppercase()
        .parse()
        .unwrap_or(reqwest::Method::GET)
}

async fn run_api_test(
    State(state): State<AppState>,
    Json(payload): Json<ApiTestRequest>,
) -> AppResult<Json<ApiTestResponse>> {
    let client = reqwest::Client::new();
    let method = parse_method(&payload.method);

    let mut req = client.request(method.clone(), &payload.url);
    if let Some(hdrs) = &payload.headers {
        for (k, v) in hdrs {
            req = req.header(k, v);
        }
    }
    if let Some(body) = &payload.body {
        req = req.json(body);
    }

    let start = Instant::now();
    let res = req.send().await;
    let latency_ms = start.elapsed().as_millis();

    // Kegagalan jaringan juga dicatat supaya riwayatnya lengkap.
    let (status, security, body_preview, error_message, passed) = match res {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let hdrs = resp.headers().clone();
            let text = resp.text().await.unwrap_or_default();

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
            (
                status,
                security,
                text.chars().take(1000).collect::<String>(),
                None,
                passed,
            )
        }
        Err(e) => (
            0u16,
            SecurityCheck {
                hsts: false,
                x_frame_options: false,
                x_content_type_options: false,
                stack_trace_leak: false,
            },
            String::new(),
            Some(e.to_string()),
            false,
        ),
    };

    // Simpan ke riwayat (default aktif).
    let mut saved_id: Option<Uuid> = None;
    if payload.persist.unwrap_or(true) {
        let headers_json = payload
            .headers
            .as_ref()
            .map(|h| serde_json::to_value(h).unwrap_or(serde_json::Value::Null));

        let inserted = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO api_test_runs
              (method, url, base_origin, status_code, passed, latency_ms, request_headers, request_body,
               response_preview, hsts, x_frame_options, x_content_type_options, stack_trace_leak, error_message)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)
            RETURNING id
            "#,
        )
        .bind(method.as_str())
        .bind(&payload.url)
        .bind(origin_of(&payload.url))
        .bind(status as i32)
        .bind(passed)
        .bind(latency_ms as i64)
        .bind(headers_json)
        .bind(&payload.body)
        .bind(&body_preview)
        .bind(security.hsts)
        .bind(security.x_frame_options)
        .bind(security.x_content_type_options)
        .bind(security.stack_trace_leak)
        .bind(&error_message)
        .fetch_one(&state.db)
        .await;

        match inserted {
            Ok(id) => saved_id = Some(id),
            Err(e) => tracing::warn!("Gagal menyimpan riwayat API test: {e}"),
        }
    }

    if let Some(err) = &error_message {
        return Err(AppError::Internal(anyhow::anyhow!(
            "Request failed: {err}"
        )));
    }

    Ok(Json(ApiTestResponse {
        id: saved_id,
        status,
        passed,
        latency_ms,
        security,
        body_preview,
    }))
}

/// Origin (skema + host + port) dari sebuah URL, untuk mengelompokkan riwayat.
/// `None` bila URL tidak bisa diurai.
fn origin_of(url: &str) -> Option<String> {
    reqwest::Url::parse(url)
        .ok()
        .map(|u| u.origin().ascii_serialization())
}

async fn list_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<Vec<ApiTestRun>>> {
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let origin = q.origin.as_deref().filter(|s| !s.trim().is_empty());

    let rows = sqlx::query_as::<_, ApiTestRun>(
        r#"
        SELECT id, method, url, base_origin, status_code, passed, latency_ms,
               request_headers, request_body, response_preview,
               hsts, x_frame_options, x_content_type_options, stack_trace_leak,
               error_message, created_at
        FROM api_test_runs
        WHERE ($1::text IS NULL OR base_origin = $1)
        ORDER BY created_at DESC
        LIMIT $2
        "#,
    )
    .bind(origin)
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rows))
}

async fn clear_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<serde_json::Value>> {
    // Sama seperti list: bila `origin` diberikan, hapus hanya riwayat API itu.
    // Tanpa `origin` (mis. tombol "Hapus Riwayat" di luar collection), semua dihapus.
    let origin = q.origin.as_deref().map(str::trim).filter(|s| !s.is_empty());

    let res = sqlx::query("DELETE FROM api_test_runs WHERE ($1::text IS NULL OR base_origin = $1)")
        .bind(origin)
        .execute(&state.db)
        .await?;
    Ok(Json(serde_json::json!({
        "deleted": res.rows_affected(),
        "origin": origin
    })))
}

fn percentile(sorted: &[u128], p: f64) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

async fn run_load_test(
    Json(payload): Json<LoadTestRequest>,
) -> AppResult<Json<LoadTestResponse>> {
    let total = payload.requests.clamp(1, 500);
    // Default: semua paralel, tapi bisa dibatasi.
    let concurrency = payload.concurrency.unwrap_or(total).clamp(1, total);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to build client: {e}")))?;

    let method = parse_method(payload.method.as_deref().unwrap_or("GET"));
    let headers = payload.headers.clone().unwrap_or_default();
    let body = payload.body.clone();

    let overall_start = Instant::now();
    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(concurrency));
    let mut handles = Vec::with_capacity(total);

    for _ in 0..total {
        let c = client.clone();
        let url = payload.url.clone();
        let m = method.clone();
        let hdrs = headers.clone();
        let b = body.clone();
        let sem = semaphore.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire_owned().await.ok()?;
            let start = Instant::now();
            let mut req = c.request(m, &url);
            for (k, v) in &hdrs {
                req = req.header(k, v);
            }
            if let Some(body) = &b {
                req = req.json(body);
            }
            let ok = req.send().await.map(|r| r.status().is_success()).unwrap_or(false);
            Some((ok, start.elapsed().as_millis()))
        }));
    }

    let mut latencies: Vec<u128> = Vec::with_capacity(total);
    let mut success_count = 0usize;
    let mut failed_count = 0usize;

    for h in handles {
        match h.await {
            Ok(Some((ok, ms))) => {
                if ok {
                    success_count += 1;
                } else {
                    failed_count += 1;
                }
                latencies.push(ms);
            }
            _ => failed_count += 1,
        }
    }

    let duration_ms = overall_start.elapsed().as_millis();
    latencies.sort_unstable();

    let sum: u128 = latencies.iter().sum();
    let avg = if latencies.is_empty() {
        0
    } else {
        sum / latencies.len() as u128
    };
    let min = latencies.first().copied().unwrap_or(0);
    let max = latencies.last().copied().unwrap_or(0);

    let rps = if duration_ms > 0 {
        (total as f64) / (duration_ms as f64 / 1000.0)
    } else {
        0.0
    };

    Ok(Json(LoadTestResponse {
        total,
        success_count,
        failed_count,
        avg_latency_ms: avg,
        min_latency_ms: min,
        max_latency_ms: max,
        p50_latency_ms: percentile(&latencies, 0.50),
        p95_latency_ms: percentile(&latencies, 0.95),
        p99_latency_ms: percentile(&latencies, 0.99),
        requests_per_sec: (rps * 100.0).round() / 100.0,
        duration_ms,
    }))
}