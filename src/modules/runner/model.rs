use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerRunRequest {
    pub scenario_id: Uuid,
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
