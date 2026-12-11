use deadpool_redis::Pool as RedisPool;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::core::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisPool,
    pub config: Arc<AppConfig>,
    /// Membatasi jumlah run browser yang berjalan bersamaan.
    ///
    /// Tiap run memakai satu sesi chromedriver (satu proses Chrome). Tanpa
    /// batas, 10 run bersamaan = 10 Chrome dan server bisa kehabisan RAM.
    pub run_slots: Arc<Semaphore>,
}

impl AppState {
    pub fn new(db: PgPool, redis: RedisPool, config: AppConfig) -> Self {
        let max_concurrent = std::env::var("MAX_CONCURRENT_RUNS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(3);

        Self {
            db,
            redis,
            config: Arc::new(config),
            run_slots: Arc::new(Semaphore::new(max_concurrent)),
        }
    }
}
