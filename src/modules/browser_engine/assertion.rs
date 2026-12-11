use std::time::Duration;

use thirtyfour::prelude::*;

use crate::core::error::{AppError, AppResult};

/// Batas waktu menunggu elemen muncul sebelum assertion dianggap gagal.
/// Disamakan dengan `click`/`fill` supaya assertion tidak lebih galak
/// daripada aksi biasa — penyebab utama hasil flaky.
const ASSERT_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(250);

pub async fn assert_text(driver: &WebDriver, selector: &str, expected: &str) -> AppResult<()> {
    let elem = driver
        .query(By::Css(selector))
        .wait(ASSERT_TIMEOUT, POLL_INTERVAL)
        .first()
        .await
        .map_err(|e| AppError::Browser(format!("Element '{selector}' not found: {e}")))?;

    let actual = elem
        .text()
        .await
        .map_err(|e| AppError::Browser(format!("Failed to read text from '{selector}': {e}")))?;

    if !actual.contains(expected) {
        return Err(AppError::Browser(format!(
            "Text assertion failed on '{selector}': expected to contain '{expected}', got '{actual}'"
        )));
    }

    Ok(())
}

pub async fn assert_url(driver: &WebDriver, contains: &str) -> AppResult<()> {
    let current = driver
        .current_url()
        .await
        .map_err(|e| AppError::Browser(format!("Failed to get current URL: {e}")))?;

    let url_str = current.as_str();
    if !url_str.contains(contains) {
        return Err(AppError::Browser(format!(
            "URL assertion failed: expected to contain '{contains}', got '{url_str}'"
        )));
    }

    Ok(())
}

/// Elemen harus terlihat (bisa dipakai untuk memastikan halaman siap).
pub async fn assert_visible(driver: &WebDriver, selector: &str) -> AppResult<()> {
    let elem = driver
        .query(By::Css(selector))
        .wait(ASSERT_TIMEOUT, POLL_INTERVAL)
        .first()
        .await
        .map_err(|e| AppError::Browser(format!("Element '{selector}' not found: {e}")))?;

    let visible = elem
        .is_displayed()
        .await
        .map_err(|e| AppError::Browser(format!("Failed to check visibility of '{selector}': {e}")))?;

    if !visible {
        return Err(AppError::Browser(format!(
            "Visibility assertion failed: '{selector}' exists but is not visible"
        )));
    }
    Ok(())
}

/// Elemen harus TIDAK ada (mis. memastikan pesan error tidak muncul).
pub async fn assert_not_present(driver: &WebDriver, selector: &str) -> AppResult<()> {
    if let Ok(elem) = driver.find(By::Css(selector)).await {
        let visible = elem.is_displayed().await.unwrap_or(false);
        if visible {
            return Err(AppError::Browser(format!(
                "Negative assertion failed: '{selector}' should not be visible but was found"
            )));
        }
    }
    Ok(())
}

/// Bandingkan jumlah elemen dengan ekspektasi.
pub async fn assert_count(driver: &WebDriver, selector: &str, expected: usize) -> AppResult<()> {
    // Beri waktu singkat sampai jumlahnya stabil.
    let deadline = tokio::time::Instant::now() + ASSERT_TIMEOUT;
    let mut last = 0usize;
    loop {
        if let Ok(elems) = driver.find_all(By::Css(selector)).await {
            last = elems.len();
            if last == expected {
                return Ok(());
            }
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(AppError::Browser(format!(
                "Count assertion failed on '{selector}': expected {expected}, got {last}"
            )));
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

/// Bandingkan nilai atribut.
pub async fn assert_attribute(
    driver: &WebDriver,
    selector: &str,
    attribute: &str,
    expected: &str,
) -> AppResult<()> {
    let elem = driver
        .query(By::Css(selector))
        .wait(ASSERT_TIMEOUT, POLL_INTERVAL)
        .first()
        .await
        .map_err(|e| AppError::Browser(format!("Element '{selector}' not found: {e}")))?;

    let actual = elem
        .attr(attribute)
        .await
        .map_err(|e| AppError::Browser(format!("Failed to read attribute '{attribute}': {e}")))?
        .unwrap_or_default();

    if actual != expected {
        return Err(AppError::Browser(format!(
            "Attribute assertion failed on '{selector}': attribute '{attribute}' expected '{expected}', got '{actual}'"
        )));
    }
    Ok(())
}

/// Bandingkan nilai input (value), bukan teks.
pub async fn assert_value(driver: &WebDriver, selector: &str, expected: &str) -> AppResult<()> {
    let elem = driver
        .query(By::Css(selector))
        .wait(ASSERT_TIMEOUT, POLL_INTERVAL)
        .first()
        .await
        .map_err(|e| AppError::Browser(format!("Element '{selector}' not found: {e}")))?;

    let actual = elem
        .prop("value")
        .await
        .ok()
        .flatten()
        .unwrap_or_default();

    if actual != expected {
        return Err(AppError::Browser(format!(
            "Value assertion failed on '{selector}': expected '{expected}', got '{actual}'"
        )));
    }
    Ok(())
}