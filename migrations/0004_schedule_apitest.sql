-- 0002: jadwal scenario + riwayat API test + audit kolom

-- ---------------------------------------------------------------
-- Jadwal otomatis per scenario
-- Sebelumnya dropdown jadwal di UI tidak tersimpan dan tidak pernah
-- dieksekusi. Kolom ini membuat jadwal benar-benar persisten.
-- ---------------------------------------------------------------
ALTER TABLE scenarios
    ADD COLUMN IF NOT EXISTS schedule_interval_ms BIGINT,
    ADD COLUMN IF NOT EXISTS schedule_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS next_run_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS last_run_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_scenarios_next_run_at
    ON scenarios (next_run_at)
    WHERE schedule_enabled = TRUE AND next_run_at IS NOT NULL;

-- ---------------------------------------------------------------
-- Riwayat API test
-- Sebelumnya hasil /api-test/run tidak disimpan sama sekali.
-- ---------------------------------------------------------------
CREATE TABLE IF NOT EXISTS api_test_runs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    method VARCHAR(16) NOT NULL,
    url TEXT NOT NULL,
    status_code INT,
    passed BOOLEAN NOT NULL DEFAULT FALSE,
    latency_ms BIGINT NOT NULL DEFAULT 0,
    request_headers JSONB,
    request_body JSONB,
    response_preview TEXT,
    -- Hasil cek security header
    hsts BOOLEAN NOT NULL DEFAULT FALSE,
    x_frame_options BOOLEAN NOT NULL DEFAULT FALSE,
    x_content_type_options BOOLEAN NOT NULL DEFAULT FALSE,
    stack_trace_leak BOOLEAN NOT NULL DEFAULT FALSE,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_api_test_runs_created_at
    ON api_test_runs (created_at DESC);

-- ---------------------------------------------------------------
-- Relasi run ke project (untuk re-run failed & filter per project)
-- ---------------------------------------------------------------
ALTER TABLE test_runs
    ADD COLUMN IF NOT EXISTS retry_of UUID REFERENCES test_runs(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS attempt INT NOT NULL DEFAULT 1;

CREATE INDEX IF NOT EXISTS idx_test_runs_created_at
    ON test_runs (created_at DESC);
