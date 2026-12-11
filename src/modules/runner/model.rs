use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerRunRequest {
    pub scenario_id: Uuid,
}

/// Jalankan beberapa scenario sekaligus (mis. semua scenario dalam project).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerBulkRequest {
    /// Jalankan semua scenario milik project ini.
    pub project_id: Option<Uuid>,
    /// Atau pilih scenario tertentu.
    pub scenario_ids: Option<Vec<Uuid>>,
    /// Hanya jalankan scenario yang run terakhirnya gagal.
    pub only_failed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkRunResult {
    pub triggered: Vec<RunStatus>,
    pub skipped: Vec<BulkSkip>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkSkip {
    pub scenario_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RunStatus {
    pub run_id: Uuid,
    pub scenario_id: Uuid,
    pub status: String,
    pub current_step: Option<usize>,
    pub total_steps: usize,
    pub updated_at: DateTime<Utc>,
}
