use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepExecutionLog {
    pub step_index: usize,
    pub action: String,
    pub status: String,
    pub duration_ms: u128,
    pub error_message: Option<String>,
    pub screenshot_path: Option<String>,
}
