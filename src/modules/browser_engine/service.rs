use std::time::{Duration, Instant};
use thirtyfour::prelude::*;
use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    modules::scenario::model::TestStep,
    core::state::AppState,
};
use super::{assertion, driver, model::StepExecutionLog};

pub async fn execute_scenario(
    state: &AppState,
    run_id: Uuid,
    base_url: &str,
    steps: &[TestStep],
) -> AppResult<Vec<StepExecutionLog>> {
    let wd = driver::create_webdriver_session(&state.config.webdriver_url).await?;
    let mut logs = Vec::with_capacity(steps.len());

    for (idx, step) in steps.iter().enumerate() {
        let step_start = Instant::now();
        let action_name = step_action_name(step);

        let step_res = execute_single_step(&wd, &state.config.artifacts_dir, run_id, idx, base_url, step).await;
        let duration_ms = step_start.elapsed().as_millis();

        match step_res {
            Ok(screenshot_path) => {
                logs.push(StepExecutionLog {
                    step_index: idx,
                    action: action_name,
                    status: "passed".to_string(),
                    duration_ms,
                    error_message: None,
                    screenshot_path,
                });
                if let Ok(Some(mut st)) =
                    crate::modules::runner::cache::get_run_status(&state.redis, run_id).await
                {
                    st.current_step = Some(idx + 1);
                    st.updated_at = chrono::Utc::now();
                    let _ = crate::modules::runner::cache::set_run_status(&state.redis, &st).await;
                }
            }
            Err(err) => {
                let fail_shot = driver::capture_screenshot(
                    &wd,
                    &state.config.artifacts_dir,
                    &format!("{run_id}_step_{idx}_failed"),
                )
                .await
                .ok();

                logs.push(StepExecutionLog {
                    step_index: idx,
                    action: action_name,
                    status: "failed".to_string(),
                    duration_ms,
                    error_message: Some(err.to_string()),
                    screenshot_path: fail_shot,
                });

                let _ = wd.quit().await;
                return Err(err);
            }
        }
    }

    let _ = wd.quit().await;
    Ok(logs)
}

async fn execute_single_step(
    wd: &WebDriver,
    artifacts_dir: &str,
    run_id: Uuid,
    idx: usize,
    base_url: &str,
    step: &TestStep,
) -> AppResult<Option<String>> {
    match step {
        TestStep::Goto { path } => {
            let url = if path.starts_with("http://") || path.starts_with("https://") {
                path.clone()
            } else {
                format!("{}{}", base_url.trim_end_matches('/'), path)
            };
            wd.goto(&url)
                .await
                .map_err(|e| AppError::Browser(format!("Goto '{url}' failed: {e}")))?;
            Ok(None)
        }
        TestStep::Fill { selector, value } => {
            let elem = wd
                .query(By::Css(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Fill '{selector}' not found: {e}")))?;
            elem.send_keys(value)
                .await
                .map_err(|e| AppError::Browser(format!("Fill '{selector}' failed: {e}")))?;
            Ok(None)
        }
        TestStep::Click { selector } => {
            let elem = wd
                .query(By::Css(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Click '{selector}' not found: {e}")))?;
            elem.click()
                .await
                .map_err(|e| AppError::Browser(format!("Click '{selector}' failed: {e}")))?;
            Ok(None)
        }
        TestStep::WaitForSelector {
            selector,
            timeout_ms,
        } => {
            let timeout = Duration::from_millis(timeout_ms.unwrap_or(10_000));
            wd.query(By::Css(selector))
                .wait(timeout, Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Wait for '{selector}' timed out: {e}")))?;
            Ok(None)
        }
        TestStep::Wait { ms } => {
            tokio::time::sleep(Duration::from_millis(*ms)).await;
            Ok(None)
        }
        TestStep::AssertText { selector, expected } => {
            assertion::assert_text(wd, selector, expected).await?;
            Ok(None)
        }
        TestStep::AssertUrl { contains } => {
            assertion::assert_url(wd, contains).await?;
            Ok(None)
        }
        TestStep::Screenshot { name } => {
            let path = driver::capture_screenshot(
                wd,
                artifacts_dir,
                &format!("{run_id}_step_{idx}_{name}"),
            )
            .await?;
            Ok(Some(path))
        }
        TestStep::CheckErrors => {
            let res = wd
                .execute(
                    "return (window.__bt_errors && window.__bt_errors.length) ? window.__bt_errors.join('; ') : '';",
                    vec![],
                )
                .await
                .map_err(|e| AppError::Browser(format!("Failed to check console errors: {e}")))?;
            let err_str = res.json().as_str().unwrap_or("").to_string();
            if !err_str.is_empty() {
                return Err(AppError::Browser(format!("Console errors detected: {err_str}")));
            }
            Ok(None)
        }
        TestStep::SetViewport { width, height } => {
            wd.set_window_rect(0, 0, *width, *height)
                .await
                .map_err(|e| AppError::Browser(format!("Failed to set viewport {width}x{height}: {e}")))?;
            Ok(None)
        }
        TestStep::ApiRequest {
            method,
            url,
            expected_status,
        } => {
            let client = reqwest::Client::new();
            let m: reqwest::Method = method.to_uppercase().parse().unwrap_or(reqwest::Method::GET);
            let res = client
                .request(m, url)
                .send()
                .await
                .map_err(|e| AppError::Browser(format!("API request {method} {url} failed: {e}")))?;
            let status = res.status().as_u16();
            if let Some(exp) = expected_status {
                if status != *exp {
                    return Err(AppError::Browser(format!(
                        "API {method} {url} returned {status}, expected {exp}"
                    )));
                }
            } else if status >= 400 {
                return Err(AppError::Browser(format!(
                    "API {method} {url} returned error status {status}"
                )));
            }
            Ok(None)
        }
    }
}

fn step_action_name(step: &TestStep) -> String {
    match step {
        TestStep::Goto { .. } => "goto".to_string(),
        TestStep::Fill { .. } => "fill".to_string(),
        TestStep::Click { .. } => "click".to_string(),
        TestStep::WaitForSelector { .. } => "wait_for_selector".to_string(),
        TestStep::Wait { .. } => "wait".to_string(),
        TestStep::AssertText { .. } => "assert_text".to_string(),
        TestStep::AssertUrl { .. } => "assert_url".to_string(),
        TestStep::Screenshot { .. } => "screenshot".to_string(),
        TestStep::CheckErrors => "check_errors".to_string(),
        TestStep::SetViewport { .. } => "set_viewport".to_string(),
        TestStep::ApiRequest { .. } => "api_request".to_string(),
    }
}
