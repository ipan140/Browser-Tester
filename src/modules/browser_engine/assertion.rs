use thirtyfour::prelude::*;

use crate::core::error::{AppError, AppResult};

pub async fn assert_text(driver: &WebDriver, selector: &str, expected: &str) -> AppResult<()> {
    let elem = driver
        .find(By::Css(selector))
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
