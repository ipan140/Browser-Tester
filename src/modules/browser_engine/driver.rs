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

/// Script yang memasang penampung error di halaman.
///
/// `CheckErrors` membaca `window.__bt_errors`, jadi array itu harus benar-benar
/// dipasang di setiap dokumen. Navigasi (goto/click) menghapus state `window`,
/// sehingga script ini dipanggil ulang setelah navigasi.
const ERROR_COLLECTOR_SCRIPT: &str = r#"
(function () {
  if (window.__bt_errors && window.__bt_errors.__bt_installed) return 'already';
  window.__bt_errors = [];
  window.__bt_errors.__bt_installed = true;

  function push(msg) {
    try {
      if (window.__bt_errors.length < 200) window.__bt_errors.push(String(msg));
    } catch (_) {}
  }

  window.addEventListener('error', function (e) {
    var target = e && e.target;
    if (target && target.tagName && (target.tagName === 'IMG' || target.tagName === 'SCRIPT' || target.tagName === 'LINK')) {
      push('resource error: <' + target.tagName.toLowerCase() + '> ' + (target.src || target.href || ''));
      return;
    }
    push('js error: ' + (e && e.message ? e.message : 'unknown') +
      (e && e.filename ? ' @ ' + e.filename + ':' + (e.lineno || 0) : ''));
  }, true);

  window.addEventListener('unhandledrejection', function (e) {
    var r = e && e.reason;
    push('unhandled rejection: ' + (r && r.message ? r.message : String(r)));
  }, true);

  var origError = console.error;
  console.error = function () {
    var parts = [];
    for (var i = 0; i < arguments.length; i++) {
      var a = arguments[i];
      parts.push(a && a.message ? a.message : String(a));
    }
    push('console.error: ' + parts.join(' '));
    return origError.apply(console, arguments);
  };

  return 'installed';
})()
"#;

/// Pasang penampung error pada dokumen yang sedang aktif.
/// Idempoten: aman dipanggil berkali-kali.
pub async fn install_error_collector(driver: &WebDriver) -> AppResult<()> {
    driver
        .execute(ERROR_COLLECTOR_SCRIPT, Vec::new())
        .await
        .map_err(|e| AppError::Browser(format!("Failed to install error collector: {e}")))?;
    Ok(())
}

/// Pasang penampung error lewat CDP agar bertahan lintas navigasi.
///
/// `install_error_collector` hanya berlaku untuk dokumen saat ini; setiap
/// navigasi menghapus state `window`, sehingga error yang terjadi saat
/// halaman dimuat (sebelum script sempat dipasang) akan terlewat.
/// `Page.addScriptToEvaluateOnNewDocument` menjalankan script pada setiap
/// dokumen baru sebelum kode halaman berjalan — jadi tidak ada error yang lolos.
pub async fn install_error_collector_persistent(driver: &WebDriver) -> AppResult<()> {
    use thirtyfour::extensions::cdp::ChromeDevTools;

    let dev_tools = ChromeDevTools::new(driver.handle.clone());
    dev_tools
        .execute_cdp_with_params(
            "Page.addScriptToEvaluateOnNewDocument",
            serde_json::json!({ "source": ERROR_COLLECTOR_SCRIPT }),
        )
        .await
        .map_err(|e| {
            AppError::Browser(format!("Failed to install persistent error collector: {e}"))
        })?;
    Ok(())
}

/// Ambil error yang terkumpul di halaman. Kosong berarti tidak ada error.
pub async fn collect_page_errors(driver: &WebDriver) -> AppResult<Vec<String>> {
    let res = driver
        .execute(
            "return (window.__bt_errors && window.__bt_errors.length) ? window.__bt_errors : [];",
            Vec::new(),
        )
        .await
        .map_err(|e| AppError::Browser(format!("Failed to read page errors: {e}")))?;

    let value = res.json().clone();
    let mut out = Vec::new();
    if let Some(arr) = value.as_array() {
        for item in arr {
            if let Some(s) = item.as_str() {
                out.push(s.to_string());
            }
        }
    }
    Ok(out)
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
