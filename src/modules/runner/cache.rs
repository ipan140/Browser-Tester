use deadpool_redis::Pool as RedisPool;
use redis::AsyncCommands;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::RunStatus;

fn status_key(run_id: Uuid) -> String {
    format!("run_status:{run_id}")
}

pub async fn set_run_status(redis: &RedisPool, status: &RunStatus) -> AppResult<()> {
    let mut conn = redis.get().await?;
    let json_str = serde_json::to_string(status)
        .map_err(|e| anyhow::anyhow!("Failed to serialize run status: {e}"))?;

    let _: () = conn
        .set_ex(status_key(status.run_id), json_str, 3600)
        .await
        .map_err(|e| anyhow::anyhow!("Redis set_ex error: {e}"))?;

    Ok(())
}

pub async fn get_run_status(redis: &RedisPool, run_id: Uuid) -> AppResult<Option<RunStatus>> {
    let mut conn = redis.get().await?;
    let data: Option<String> = conn
        .get(status_key(run_id))
        .await
        .map_err(|e| anyhow::anyhow!("Redis get error: {e}"))?;

    match data {
        Some(json_str) => {
            let status = serde_json::from_str(&json_str)
                .map_err(|e| anyhow::anyhow!("Failed to deserialize run status: {e}"))?;
            Ok(Some(status))
        }
        None => Ok(None),
    }
}
