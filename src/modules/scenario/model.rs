use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Scenario {
    pub id: Uuid,
    pub project_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub steps: serde_json::Value,
    /// Interval jadwal dalam milidetik. `None` = manual.
    pub schedule_interval_ms: Option<i64>,
    /// Jadwal hanya berjalan bila ini `true`.
    pub schedule_enabled: bool,
    pub next_run_at: Option<DateTime<Utc>>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum TestStep {
    Goto {
        path: String,
    },
    Fill {
        selector: String,
        value: String,
    },
    Click {
        selector: String,
    },
    Dblclick {
        selector: String,
    },
    Hover {
        selector: String,
    },
    SelectOption {
        selector: String,
        value: String,
    },
    PressKey {
        selector: Option<String>,
        key: String,
    },
    Scroll {
        /// Piksel; negatif berarti ke atas.
        y: i32,
    },
    #[serde(alias = "wait_for")]
    WaitForSelector {
        selector: String,
        timeout_ms: Option<u64>,
    },
    WaitUntilMissing {
        selector: String,
        timeout_ms: Option<u64>,
    },
    Wait {
        ms: u64,
    },
    AssertText {
        selector: String,
        expected: String,
    },
    AssertSee {
        text: String,
        selector: Option<String>,
    },
    AssertUrl {
        contains: String,
    },
    AssertPath {
        path: String,
    },
    AssertVisible {
        selector: String,
    },
    AssertNotPresent {
        selector: String,
    },
    AssertCount {
        selector: String,
        expected: usize,
    },
    AssertAttribute {
        selector: String,
        attribute: String,
        value: String,
    },
    AssertValue {
        selector: String,
        value: String,
    },
    Screenshot {
        name: String,
    },
    VisualCheck {
        name: String,
        threshold_pct: Option<f64>,
    },
    CheckErrors,
    CheckA11y,
    SetViewport {
        width: u32,
        height: u32,
    },
    /// Jalankan JavaScript di halaman dan kembalikan hasilnya ke log.
    ExecuteJs {
        script: String,
    },
    ApiRequest {
        method: String,
        url: String,
        expected_status: Option<u16>,
    },
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateScenarioRequest {
    pub project_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<TestStep>,
    /// Interval jadwal (ms). Kosong / 0 = manual.
    pub schedule_interval_ms: Option<i64>,
    /// Aktifkan jadwal otomatis.
    pub schedule_enabled: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateScenarioRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub steps: Option<Vec<TestStep>>,
    pub schedule_interval_ms: Option<i64>,
    pub schedule_enabled: Option<bool>,
}
