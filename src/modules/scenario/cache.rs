use deadpool_redis::Pool as RedisPool;
use redis::AsyncCommands;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::Scenario;

fn cache_key(id: Uuid) -> String {
    format!("scenario:{id}")
}

pub async fn get_cached_scenario(
    redis: &RedisPool,
    id: Uuid,
) -> AppResult<Option<Scenario>> {
    let mut conn = redis.get().await?;
    let data: Option<String> = conn
        .get(cache_key(id))
        .await
        .map_err(|e| anyhow::anyhow!("Redis get error: {e}"))?;

    match data {
        Some(json_str) => {
            let scenario = serde_json::from_str(&json_str)
                .map_err(|e| anyhow::anyhow!("Cache deserialization error: {e}"))?;
            Ok(Some(scenario))
        }
        None => Ok(None),
    }
}

pub async fn set_cached_scenario(
    redis: &RedisPool,
    scenario: &Scenario,
    ttl_seconds: u64,
) -> AppResult<()> {
    let mut conn = redis.get().await?;
    let json_str = serde_json::to_string(scenario)
        .map_err(|e| anyhow::anyhow!("Cache serialization error: {e}"))?;

    let _: () = conn
        .set_ex(cache_key(scenario.id), json_str, ttl_seconds)
        .await
        .map_err(|e| anyhow::anyhow!("Redis set_ex error: {e}"))?;

    Ok(())
}

pub async fn invalidate_cached_scenario(redis: &RedisPool, id: Uuid) -> AppResult<()> {
    let mut conn = redis.get().await?;
    let _: () = conn
        .del(cache_key(id))
        .await
        .map_err(|e| anyhow::anyhow!("Redis del error: {e}"))?;
    Ok(())
}
