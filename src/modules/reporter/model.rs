use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct TestRunReport {
    pub id: Uuid,
    pub scenario_id: Uuid,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct StepResult {
    pub id: Uuid,
    pub run_id: Uuid,
    pub step_index: i32,
    pub action: String,
    pub status: String,
    pub duration_ms: i64,
    pub error_message: Option<String>,
    pub screenshot_path: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FullRunReport {
    pub run: TestRunReport,
    pub steps: Vec<StepResult>,
}
