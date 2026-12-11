use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::AppResult;
use super::model::{CreateScenarioRequest, Scenario, UpdateScenarioRequest};

/// Kolom standar supaya SELECT konsisten dengan struct `Scenario`.
const SCENARIO_COLUMNS: &str = "id, project_id, name, description, steps, \
     schedule_interval_ms, schedule_enabled, next_run_at, last_run_at, created_at, updated_at";

pub async fn list_scenarios(db: &PgPool, project_id: Option<Uuid>) -> AppResult<Vec<Scenario>> {
    let scenarios = match project_id {
        Some(pid) => {
            sqlx::query_as::<_, Scenario>(&format!(
                "SELECT {SCENARIO_COLUMNS} FROM scenarios WHERE project_id = $1 ORDER BY created_at DESC"
            ))
            .bind(pid)
            .fetch_all(db)
            .await?
        }
        None => {
            sqlx::query_as::<_, Scenario>(&format!(
                "SELECT {SCENARIO_COLUMNS} FROM scenarios ORDER BY created_at DESC"
            ))
            .fetch_all(db)
            .await?
        }
    };

    Ok(scenarios)
}

pub async fn get_scenario(db: &PgPool, id: Uuid) -> AppResult<Option<Scenario>> {
    let scenario = sqlx::query_as::<_, Scenario>(&format!(
        "SELECT {SCENARIO_COLUMNS} FROM scenarios WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(scenario)
}

/// Hitung `next_run_at` dari interval. `None` bila jadwal tidak aktif.
fn next_run_for(interval_ms: Option<i64>, enabled: bool) -> Option<chrono::DateTime<chrono::Utc>> {
    match (interval_ms, enabled) {
        (Some(ms), true) if ms > 0 => {
            Some(chrono::Utc::now() + chrono::Duration::milliseconds(ms))
        }
        _ => None,
    }
}

pub async fn create_scenario(db: &PgPool, req: CreateScenarioRequest) -> AppResult<Scenario> {
    let steps_json = serde_json::to_value(&req.steps)
        .map_err(|e| anyhow::anyhow!("Failed to serialize steps: {e}"))?;

    let interval = req.schedule_interval_ms.filter(|ms| *ms > 0);
    let enabled = req.schedule_enabled.unwrap_or(false) && interval.is_some();
    let next_run = next_run_for(interval, enabled);

    let scenario = sqlx::query_as::<_, Scenario>(&format!(
        r#"
        INSERT INTO scenarios (project_id, name, description, steps,
                               schedule_interval_ms, schedule_enabled, next_run_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING {SCENARIO_COLUMNS}
        "#
    ))
    .bind(req.project_id)
    .bind(req.name)
    .bind(req.description)
    .bind(steps_json)
    .bind(interval)
    .bind(enabled)
    .bind(next_run)
    .fetch_one(db)
    .await?;

    Ok(scenario)
}

pub async fn update_scenario(
    db: &PgPool,
    id: Uuid,
    req: UpdateScenarioRequest,
) -> AppResult<Option<Scenario>> {
    let steps_json = req
        .steps
        .map(|s| serde_json::to_value(s))
        .transpose()
        .map_err(|e| anyhow::anyhow!("Failed to serialize steps: {e}"))?;

    // Jadwal: interval baru (bila dikirim), lalu aktif/nonaktif, lalu next_run_at
    // dihitung ulang supaya perubahan jadwal langsung berlaku.
    let interval = req.schedule_interval_ms.filter(|ms| *ms > 0);
    let enabled_req = req.schedule_enabled;
    let has_schedule_change = interval.is_some() || enabled_req.is_some();

    // Baca state sekarang untuk menghitung next_run_at gabungan.
    let current = if has_schedule_change {
        sqlx::query_as::<_, (Option<i64>, bool)>(
            "SELECT schedule_interval_ms, schedule_enabled FROM scenarios WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(db)
        .await?
    } else {
        None
    };

    let mut next_run: Option<chrono::DateTime<chrono::Utc>> = None;
    if let Some((cur_interval, cur_enabled)) = current {
        let final_interval = interval.or(cur_interval);
        let final_enabled = enabled_req.unwrap_or(cur_enabled) && final_interval.is_some();
        next_run = next_run_for(final_interval, final_enabled);
    }

    let scenario = sqlx::query_as::<_, Scenario>(&format!(
        r#"
        UPDATE scenarios
        SET name = COALESCE($2, name),
            description = COALESCE($3, description),
            steps = COALESCE($4, steps),
            schedule_interval_ms = CASE WHEN $5 THEN $6 ELSE schedule_interval_ms END,
            schedule_enabled = CASE WHEN $7 THEN COALESCE($8, schedule_enabled) ELSE schedule_enabled END,
            next_run_at = CASE WHEN $5 OR $7 THEN $9 ELSE next_run_at END,
            updated_at = NOW()
        WHERE id = $1
        RETURNING {SCENARIO_COLUMNS}
        "#
    ))
    .bind(id)
    .bind(req.name)
    .bind(req.description)
    .bind(steps_json)
    .bind(interval.is_some())
    .bind(interval)
    .bind(enabled_req.is_some())
    .bind(enabled_req)
    .bind(next_run)
    .fetch_optional(db)
    .await?;

    Ok(scenario)
}

pub async fn delete_scenario(db: &PgPool, id: Uuid) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM scenarios WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}

/// Scenario yang jadwalnya sudah jatuh tempo.
pub async fn due_scheduled_scenarios(db: &PgPool, limit: i64) -> AppResult<Vec<Uuid>> {
    let rows = sqlx::query_as::<_, (Uuid,)>(
        r#"
        SELECT id FROM scenarios
        WHERE schedule_enabled = TRUE
          AND schedule_interval_ms IS NOT NULL
          AND schedule_interval_ms > 0
          AND next_run_at IS NOT NULL
          AND next_run_at <= NOW()
        ORDER BY next_run_at ASC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// Geser jadwal berikutnya setelah run dipicu.
pub async fn advance_schedule(db: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE scenarios
        SET last_run_at = NOW(),
            next_run_at = CASE
                WHEN schedule_enabled = TRUE AND schedule_interval_ms IS NOT NULL AND schedule_interval_ms > 0
                THEN NOW() + (schedule_interval_ms || ' milliseconds')::interval
                ELSE NULL
            END
        WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(db)
    .await?;

    Ok(())
}