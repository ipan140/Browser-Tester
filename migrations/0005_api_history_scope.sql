-- 0005: pisahkan riwayat API test per API (origin)
--
-- Sebelumnya `api_test_runs` global: membuka collection localhost:7011 tetap
-- menampilkan riwayat request ke localhost:3000. Kolom `base_origin` membuat
-- riwayat bisa disaring sesuai API yang sedang dibuka.

ALTER TABLE api_test_runs
    ADD COLUMN IF NOT EXISTS base_origin TEXT;

-- Isi origin untuk baris lama dari kolom url, supaya data historis tetap
-- terklasifikasi dan tidak menumpuk di grup "tanpa origin".
UPDATE api_test_runs
SET base_origin = substring(url from '^(?:[a-zA-Z][a-zA-Z0-9+.-]*://)?[^/]+')
WHERE base_origin IS NULL;

CREATE INDEX IF NOT EXISTS idx_api_test_runs_base_origin
    ON api_test_runs (base_origin, created_at DESC);