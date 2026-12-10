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
    WaitForSelector {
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
    AssertUrl {
        contains: String,
    },
    Screenshot {
        name: String,
    },
    CheckErrors,
    SetViewport {
        width: u32,
        height: u32,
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
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateScenarioRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub steps: Option<Vec<TestStep>>,
}
