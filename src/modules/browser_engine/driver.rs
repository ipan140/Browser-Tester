use std::path::Path;
use thirtyfour::prelude::*;

use crate::core::error::{AppError, AppResult};

pub async fn create_webdriver_session(webdriver_url: &str) -> AppResult<WebDriver> {
    let mut caps = DesiredCapabilities::chrome();
    if std::env::var("HEADLESS").as_deref() == Ok("true") {
        caps.add_arg("--headless=new")
            .map_err(|e| AppError::Browser(format!("Failed to add chrome arg: {e}")))?;
    } else {
        caps.add_arg("--start-maximized")
            .map_err(|e| AppError::Browser(format!("Failed to add chrome arg: {e}")))?;
        caps.add_arg("--auto-open-devtools-for-tabs")
            .map_err(|e| AppError::Browser(format!("Failed to add chrome arg: {e}")))?;
    }
    caps.add_arg("--no-sandbox")
        .map_err(|e| AppError::Browser(format!("Failed to add chrome arg: {e}")))?;
    caps.add_arg("--disable-dev-shm-usage")
        .map_err(|e| AppError::Browser(format!("Failed to add chrome arg: {e}")))?;

    let driver = WebDriver::new(webdriver_url, caps)
        .await
        .map_err(|e| AppError::Browser(format!("Failed to connect to WebDriver: {e}")))?;

    Ok(driver)
}

pub async fn capture_screenshot(
    driver: &WebDriver,
    artifacts_dir: &str,
    filename: &str,
) -> AppResult<String> {
    let screenshots_dir = Path::new(artifacts_dir).join("screenshots");
    tokio::fs::create_dir_all(&screenshots_dir)
        .await
        .map_err(|e| AppError::Browser(format!("Failed to create screenshots dir: {e}")))?;

    let file_path = screenshots_dir.join(format!("{filename}.png"));
    driver
        .screenshot(&file_path)
        .await
        .map_err(|e| AppError::Browser(format!("Failed to capture screenshot: {e}")))?;

    Ok(file_path.to_string_lossy().to_string())
}
