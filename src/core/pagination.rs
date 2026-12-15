use serde::{Deserialize, Serialize};

/// Reusable server-side pagination query parameters (`?page=1&limit=20`).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct PaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

/// Standard paginated response wrapper (`{ data: [...], totalCount: N, page, limit }`).
#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    #[serde(rename = "totalCount")]
    pub total_count: usize,
    pub page: i64,
    pub limit: i64,
}

impl PaginationQuery {
    pub fn limit_or(&self, default_limit: i64) -> i64 {
        self.limit.unwrap_or(default_limit).clamp(1, 200)
    }

    pub fn page_num(&self) -> i64 {
        self.page.unwrap_or(1).max(1)
    }

    pub fn offset_or(&self, default_limit: i64) -> i64 {
        (self.page_num() - 1) * self.limit_or(default_limit)
    }
}
