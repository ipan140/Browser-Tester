use std::time::Duration;

use crate::core::state::AppState;
use crate::modules::{runner, scenario};

/// Seberapa sering worker memeriksa jadwal yang jatuh tempo.
const TICK: Duration = Duration::from_secs(60);
/// Batas scenario yang dipicu per putaran, supaya tidak menumpuk.
const BATCH: i64 = 10;

/// Worker jadwal otomatis.
///
/// Sebelum ini, dropdown "Jadwal Otomatis" di UI tidak pernah dieksekusi.
/// Worker ini memeriksa `next_run_at` tiap menit dan memicu run untuk
/// scenario yang sudah jatuh tempo, lalu menggeser jadwal berikutnya.
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        tracing::info!("Scheduler jadwal scenario aktif (tick {}s)", TICK.as_secs());
        // Beri waktu aplikasi selesai start sebelum putaran pertama.
        tokio::time::sleep(Duration::from_secs(15)).await;

        loop {
            match scenario::repository::due_scheduled_scenarios(&state.db, BATCH).await {
                Ok(ids) if ids.is_empty() => {}
                Ok(ids) => {
                    tracing::info!("Scheduler: {} scenario jatuh tempo", ids.len());
                    for id in ids {
                        // Geser jadwal lebih dulu agar tidak dobel bila run lambat.
                        if let Err(e) = scenario::repository::advance_schedule(&state.db, id).await {
                            tracing::warn!("Gagal menggeser jadwal scenario {id}: {e}");
                            continue;
                        }
                        // Invalidasi cache supaya status terbaru terbaca.
                        let _ = scenario::cache::invalidate_cached_scenario(&state.redis, id).await;

                        match runner::service::trigger_run(state.clone(), id).await {
                            Ok(status) => tracing::info!(
                                "Scheduler memicu run {} untuk scenario {}",
                                status.run_id,
                                id
                            ),
                            Err(e) => tracing::warn!("Scheduler gagal menjalankan scenario {id}: {e}"),
                        }
                    }
                }
                Err(e) => tracing::warn!("Scheduler gagal membaca jadwal: {e}"),
            }

            tokio::time::sleep(TICK).await;
        }
    });
}