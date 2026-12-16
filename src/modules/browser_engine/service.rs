use std::collections::HashMap;
use std::time::{Duration, Instant};
use thirtyfour::prelude::*;
use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    modules::scenario::model::TestStep,
    core::state::AppState,
};
use super::{assertion, driver, model::StepExecutionLog};

/// Substitusi `{{KEY}}` pada teks dengan nilai dari `env_vars` project.
///
/// Memungkinkan step menulis `{{USER_LOGIN}}` alih-alih kredensial asli,
/// sehingga secret tetap di server dan scenario bisa dipakai lintas environment.
fn substitute(text: &str, vars: &HashMap<String, String>) -> String {
    if !text.contains("{{") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '{' && i + 1 < bytes.len() && bytes[i + 1] == '{' {
            if let Some(close) = (i + 2..bytes.len().saturating_sub(1))
                .find(|&j| bytes[j] == '}' && bytes[j + 1] == '}')
            {
                let key: String = bytes[i + 2..close].iter().collect();
                let trimmed = key.trim();
                if let Some(val) = vars.get(trimmed) {
                    out.push_str(val);
                } else {
                    // Variabel tidak dikenal: biarkan apa adanya agar terlihat di log.
                    out.push_str("{{");
                    out.push_str(trimmed);
                    out.push_str("}}");
                }
                i = close + 2;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn vars_from_env(env: &serde_json::Value) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(obj) = env.as_object() {
        for (k, v) in obj {
            let s = match v {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Null => String::new(),
                other => other.to_string(),
            };
            map.insert(k.clone(), s);
        }
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let uid = uuid::Uuid::new_v4().to_string();
    let short = &uid[..8];
    map.entry("uuid".to_string()).or_insert_with(|| uid.clone());
    map.entry("timestamp".to_string()).or_insert_with(|| ts.to_string());
    map.entry("random_email".to_string())
        .or_insert_with(|| format!("qa_{short}@example.com"));
    map.entry("random_name".to_string())
        .or_insert_with(|| format!("QA User {short}"));
    map
}

/// Terapkan substitusi `{{VAR}}` pada semua field string sebuah step.
fn substitute_step(step: &TestStep, vars: &HashMap<String, String>) -> TestStep {
    if vars.is_empty() {
        return step.clone();
    }
    let s = |v: &str| substitute(v, vars);

    match step {
        TestStep::Goto { path } => TestStep::Goto { path: s(path) },
        TestStep::Fill { selector, value } => TestStep::Fill {
            selector: s(selector),
            value: s(value),
        },
        TestStep::Click { selector } => TestStep::Click { selector: s(selector) },
        TestStep::Dblclick { selector } => TestStep::Dblclick { selector: s(selector) },
        TestStep::Hover { selector } => TestStep::Hover { selector: s(selector) },
        TestStep::SelectOption { selector, value } => TestStep::SelectOption {
            selector: s(selector),
            value: s(value),
        },
        TestStep::PressKey { selector, key } => TestStep::PressKey {
            selector: selector.as_ref().map(|v| s(v)),
            key: s(key),
        },
        TestStep::Scroll { y } => TestStep::Scroll { y: *y },
        TestStep::WaitForSelector { selector, timeout_ms } => TestStep::WaitForSelector {
            selector: s(selector),
            timeout_ms: *timeout_ms,
        },
        TestStep::WaitUntilMissing { selector, timeout_ms } => TestStep::WaitUntilMissing {
            selector: s(selector),
            timeout_ms: *timeout_ms,
        },
        TestStep::Wait { ms } => TestStep::Wait { ms: *ms },
        TestStep::AssertText { selector, expected } => TestStep::AssertText {
            selector: s(selector),
            expected: s(expected),
        },
        TestStep::AssertSee { text, selector } => TestStep::AssertSee {
            text: s(text),
            selector: selector.as_ref().map(|v| s(v)),
        },
        TestStep::AssertUrl { contains } => TestStep::AssertUrl { contains: s(contains) },
        TestStep::AssertPath { path } => TestStep::AssertPath { path: s(path) },
        TestStep::AssertVisible { selector } => TestStep::AssertVisible { selector: s(selector) },
        TestStep::AssertNotPresent { selector } => TestStep::AssertNotPresent {
            selector: s(selector),
        },
        TestStep::AssertCount { selector, expected } => TestStep::AssertCount {
            selector: s(selector),
            expected: *expected,
        },
        TestStep::AssertAttribute {
            selector,
            attribute,
            value,
        } => TestStep::AssertAttribute {
            selector: s(selector),
            attribute: s(attribute),
            value: s(value),
        },
        TestStep::AssertValue { selector, value } => TestStep::AssertValue {
            selector: s(selector),
            value: s(value),
        },
        TestStep::Screenshot { name } => TestStep::Screenshot { name: s(name) },
        TestStep::VisualCheck { name, threshold_pct } => TestStep::VisualCheck {
            name: s(name),
            threshold_pct: *threshold_pct,
        },
        TestStep::CheckErrors => TestStep::CheckErrors,
        TestStep::CheckA11y => TestStep::CheckA11y,
        TestStep::SetViewport { width, height } => TestStep::SetViewport {
            width: *width,
            height: *height,
        },
        TestStep::ExecuteJs { script } => TestStep::ExecuteJs { script: s(script) },
        TestStep::ApiRequest {
            method,
            url,
            expected_status,
        } => TestStep::ApiRequest {
            method: s(method),
            url: s(url),
            expected_status: *expected_status,
        },
    }
}

pub async fn execute_scenario_with_env(
    state: &AppState,
    run_id: Uuid,
    base_url: &str,
    steps: &[TestStep],
    env_vars: &serde_json::Value,
) -> AppResult<Vec<StepExecutionLog>> {
    let vars = vars_from_env(env_vars);
    // Substitusi variabel pada seluruh step sebelum dijalankan.
    let steps: Vec<TestStep> = steps
        .iter()
        .map(|s| substitute_step(s, &vars))
        .collect();
    let steps = &steps[..];

    let wd = driver::create_webdriver_session(&state.config.webdriver_url).await?;
    // Pasang collector lewat CDP agar bertahan lintas navigasi dan menangkap
    // error yang terjadi saat halaman dimuat (sebelum script apa pun jalan).
    if let Err(e) = driver::install_error_collector_persistent(&wd).await {
        tracing::warn!("Gagal memasang error collector persisten: {e}");
        // Fallback: setidaknya dokumen saat ini punya collector.
        let _ = driver::install_error_collector(&wd).await;
    }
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
            // Navigasi menghapus state window → pasang ulang penampung error.
            let _ = driver::install_error_collector(wd).await;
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
                .query(parse_selector(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Click '{selector}' not found: {e}")))?;
            elem.click()
                .await
                .map_err(|e| AppError::Browser(format!("Click '{selector}' failed: {e}")))?;
            // Click bisa memicu navigasi → pastikan penampung error terpasang lagi.
            tokio::time::sleep(Duration::from_millis(150)).await;
            let _ = driver::install_error_collector(wd).await;
            Ok(None)
        }
        TestStep::Dblclick { selector } => {
            let elem = wd
                .query(parse_selector(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Dblclick '{selector}' not found: {e}")))?;
            wd.action_chain()
                .double_click_element(&elem)
                .perform()
                .await
                .map_err(|e| AppError::Browser(format!("Dblclick '{selector}' failed: {e}")))?;
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = driver::install_error_collector(wd).await;
            Ok(None)
        }
        TestStep::Hover { selector } => {
            let elem = wd
                .query(parse_selector(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Hover '{selector}' not found: {e}")))?;
            wd.action_chain()
                .move_to_element_center(&elem)
                .perform()
                .await
                .map_err(|e| AppError::Browser(format!("Hover '{selector}' failed: {e}")))?;
            Ok(None)
        }
        TestStep::SelectOption { selector, value } => {
            let elem = wd
                .query(By::Css(selector))
                .wait(Duration::from_secs(10), Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Select '{selector}' not found: {e}")))?;
            elem.click()
                .await
                .map_err(|e| AppError::Browser(format!("Open select '{selector}' failed: {e}")))?;
            elem.send_keys(value)
                .await
                .map_err(|e| AppError::Browser(format!("Select '{selector}' = '{value}' failed: {e}")))?;
            Ok(None)
        }
        TestStep::PressKey { selector, key } => {
            match selector {
                Some(sel) if !sel.trim().is_empty() => {
                    let elem = wd
                        .query(By::Css(sel))
                        .wait(Duration::from_secs(10), Duration::from_millis(250))
                        .first()
                        .await
                        .map_err(|e| AppError::Browser(format!("PressKey '{sel}' not found: {e}")))?;
                    elem.send_keys(key)
                        .await
                        .map_err(|e| AppError::Browser(format!("PressKey '{sel}' failed: {e}")))?;
                }
                _ => {
                    // key_down menerima satu karakter; pakai karakter pertama.
                    let ch = key.chars().next().unwrap_or('\u{E007}');
                    wd.action_chain()
                        .key_down(ch)
                        .key_up(ch)
                        .perform()
                        .await
                        .map_err(|e| AppError::Browser(format!("PressKey '{key}' failed: {e}")))?;
                }
            }
            Ok(None)
        }
        TestStep::Scroll { y } => {
            wd.execute(
                &format!("window.scrollBy(0, {y}); return window.scrollY;"),
                Vec::new(),
            )
            .await
            .map_err(|e| AppError::Browser(format!("Scroll failed: {e}")))?;
            Ok(None)
        }
        TestStep::WaitForSelector {
            selector,
            timeout_ms,
        } => {
            let timeout = Duration::from_millis(timeout_ms.unwrap_or(10_000));
            wd.query(parse_selector(selector))
                .wait(timeout, Duration::from_millis(250))
                .first()
                .await
                .map_err(|e| AppError::Browser(format!("Wait for '{selector}' timed out: {e}")))?;
            Ok(None)
        }
        TestStep::WaitUntilMissing {
            selector,
            timeout_ms,
        } => {
            let max_ms = timeout_ms.unwrap_or(10_000);
            let deadline = tokio::time::Instant::now() + Duration::from_millis(max_ms);
            loop {
                let elems = wd.find_all(By::Css(selector)).await.unwrap_or_default();
                let mut any_visible = false;
                for el in elems {
                    if el.is_displayed().await.unwrap_or(false) {
                        any_visible = true;
                        break;
                    }
                }
                if !any_visible {
                    return Ok(None);
                }
                if tokio::time::Instant::now() >= deadline {
                    return Err(AppError::Browser(format!(
                        "Wait until missing '{selector}' timed out after {max_ms}ms"
                    )));
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        }
        TestStep::Wait { ms } => {
            tokio::time::sleep(Duration::from_millis(*ms)).await;
            Ok(None)
        }
        TestStep::AssertText { selector, expected } => {
            assertion::assert_text(wd, selector, expected).await?;
            Ok(None)
        }
        TestStep::AssertSee { text, selector } => {
            let sel = selector.as_deref().unwrap_or("body");
            assertion::assert_text(wd, sel, text).await?;
            Ok(None)
        }
        TestStep::AssertUrl { contains } => {
            assertion::assert_url(wd, contains).await?;
            Ok(None)
        }
        TestStep::AssertPath { path } => {
            assertion::assert_url(wd, path).await?;
            Ok(None)
        }
        TestStep::AssertVisible { selector } => {
            assertion::assert_visible(wd, selector).await?;
            Ok(None)
        }
        TestStep::AssertNotPresent { selector } => {
            assertion::assert_not_present(wd, selector).await?;
            Ok(None)
        }
        TestStep::AssertCount { selector, expected } => {
            assertion::assert_count(wd, selector, *expected).await?;
            Ok(None)
        }
        TestStep::AssertAttribute {
            selector,
            attribute,
            value,
        } => {
            assertion::assert_attribute(wd, selector, attribute, value).await?;
            Ok(None)
        }
        TestStep::AssertValue { selector, value } => {
            assertion::assert_value(wd, selector, value).await?;
            Ok(None)
        }
        TestStep::ExecuteJs { script } => {
            wd.execute(script, Vec::new())
                .await
                .map_err(|e| AppError::Browser(format!("Execute JS failed: {e}")))?;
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
        TestStep::VisualCheck { name, threshold_pct } => {
            let safe_name: String = name
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                .collect();
            let current_path = driver::capture_screenshot(
                wd,
                artifacts_dir,
                &format!("{run_id}_visual_{safe_name}"),
            )
            .await?;
            let baseline_path = format!("{}/baseline_{safe_name}.png", artifacts_dir.trim_end_matches('/'));
            if !std::path::Path::new(&baseline_path).exists() {
                let _ = std::fs::copy(&current_path, &baseline_path);
                return Ok(Some(current_path));
            }
            let base_bytes = std::fs::read(&baseline_path).unwrap_or_default();
            let curr_bytes = std::fs::read(&current_path).unwrap_or_default();
            let max_len = base_bytes.len().max(curr_bytes.len()).max(1);
            let min_len = base_bytes.len().min(curr_bytes.len());
            let mut diff_bytes = max_len - min_len;
            for i in 0..min_len {
                if base_bytes[i] != curr_bytes[i] {
                    diff_bytes += 1;
                }
            }
            let diff_pct = (diff_bytes as f64 / max_len as f64) * 100.0;
            let limit = threshold_pct.unwrap_or(5.0);
            if diff_pct > limit {
                return Err(AppError::Browser(format!(
                    "Visual regression '{name}': {diff_pct:.2}% diff exceeds threshold {limit:.2}% (baseline: {baseline_path}, current: {current_path})"
                )));
            }
            Ok(Some(current_path))
        }
        TestStep::CheckErrors => {
            // Pastikan collector terpasang (mis. halaman sudah ada sebelum step ini).
            let _ = driver::install_error_collector(wd).await;
            let errors = driver::collect_page_errors(wd).await?;
            if !errors.is_empty() {
                return Err(AppError::Browser(format!(
                    "Console errors detected ({}): {}",
                    errors.len(),
                    errors.join(" | ")
                )));
            }
            Ok(None)
        }
        TestStep::CheckA11y => {
            let script = r#"
                const issues = [];
                if (!document.title || !document.title.trim()) issues.push('Missing <title>');
                const imgs = Array.from(document.querySelectorAll('img'));
                const noAlt = imgs.filter(i => !i.hasAttribute('alt')).length;
                if (noAlt > 0) issues.push(`${noAlt} <img> missing alt attribute`);
                const btns = Array.from(document.querySelectorAll('button'));
                const emptyBtns = btns.filter(b => !b.innerText.trim() && !b.getAttribute('aria-label') && !b.getAttribute('title')).length;
                if (emptyBtns > 0) issues.push(`${emptyBtns} <button> without accessible label`);
                return issues;
            "#;
            let res = wd
                .execute(script, Vec::new())
                .await
                .map_err(|e| AppError::Browser(format!("A11y check failed: {e}")))?;
            let issues: Vec<String> = serde_json::from_value(res.json().clone()).unwrap_or_default();
            if !issues.is_empty() {
                return Err(AppError::Browser(format!(
                    "Accessibility issues ({}): {}",
                    issues.len(),
                    issues.join(" | ")
                )));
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

fn parse_selector(selector: &str) -> By {
    if let Some(txt) = selector.strip_prefix("text=") {
        let clean = txt.trim().trim_matches('\'').trim_matches('"');
        By::XPath(format!("//*[contains(normalize-space(text()), '{clean}')]"))
    } else if let Some((prefix, rest)) = selector.split_once(":has-text(") {
        let tag = if prefix.trim().is_empty() { "*" } else { prefix.trim() };
        let clean = rest.trim_end_matches(')').trim().trim_matches('\'').trim_matches('"');
        By::XPath(format!(
            "//{tag}[contains(normalize-space(.), '{clean}') and not(.//{tag}[contains(normalize-space(.), '{clean}')])]"
        ))
    } else {
        By::Css(selector.to_string())
    }
}

fn step_action_name(step: &TestStep) -> String {
    match step {
        TestStep::Goto { .. } => "goto".to_string(),
        TestStep::Fill { .. } => "fill".to_string(),
        TestStep::Click { .. } => "click".to_string(),
        TestStep::Dblclick { .. } => "dblclick".to_string(),
        TestStep::Hover { .. } => "hover".to_string(),
        TestStep::SelectOption { .. } => "select_option".to_string(),
        TestStep::PressKey { .. } => "press_key".to_string(),
        TestStep::Scroll { .. } => "scroll".to_string(),
        TestStep::WaitForSelector { .. } => "wait_for_selector".to_string(),
        TestStep::WaitUntilMissing { .. } => "wait_until_missing".to_string(),
        TestStep::Wait { .. } => "wait".to_string(),
        TestStep::AssertText { .. } => "assert_text".to_string(),
        TestStep::AssertSee { .. } => "assert_see".to_string(),
        TestStep::AssertUrl { .. } => "assert_url".to_string(),
        TestStep::AssertPath { .. } => "assert_path".to_string(),
        TestStep::AssertVisible { .. } => "assert_visible".to_string(),
        TestStep::AssertNotPresent { .. } => "assert_not_present".to_string(),
        TestStep::AssertCount { .. } => "assert_count".to_string(),
        TestStep::AssertAttribute { .. } => "assert_attribute".to_string(),
        TestStep::AssertValue { .. } => "assert_value".to_string(),
        TestStep::Screenshot { .. } => "screenshot".to_string(),
        TestStep::VisualCheck { .. } => "visual_check".to_string(),
        TestStep::CheckErrors => "check_errors".to_string(),
        TestStep::CheckA11y => "check_a11y".to_string(),
        TestStep::SetViewport { .. } => "set_viewport".to_string(),
        TestStep::ExecuteJs { .. } => "execute_js".to_string(),
        TestStep::ApiRequest { .. } => "api_request".to_string(),
    }
}
