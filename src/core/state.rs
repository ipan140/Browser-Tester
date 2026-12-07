use deadpool_redis::Pool as RedisPool;
use sqlx::PgPool;
use std::sync::Arc;

use crate::core::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisPool,
    pub config: Arc<AppConfig>,
}

impl AppState {
    pub fn new(db: PgPool, redis: RedisPool, config: AppConfig) -> Self {
        Self {
            db,
            redis,
            config: Arc::new(config),
        }
    }
}
