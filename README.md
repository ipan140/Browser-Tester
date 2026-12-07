# browser_tester

Aplikasi automated browser testing berbasis **Rust + Axum**, **SQLx (PostgreSQL)**, **Redis**, dan **thirtyfour (W3C WebDriver)**.

## Fitur Utama
- **Project Management** (`/api/v1/projects`): Mengelola proyek, `base_url`, dan environment variables.
- **Scenario Management** (`/api/v1/scenarios`): Mendefinisikan skenario uji (`goto`, `fill`, `click`, `wait_for_selector`, `assert_text`, `assert_url`, `screenshot`) dengan caching Redis.
- **Test Runner** (`/api/v1/runs`): Menjalankan skenario secara asynchronous di background dan memantau status eksekusi secara real-time.
- **Browser Engine**: Kontrol browser via WebDriver (`thirtyfour`) dengan auto-wait dan tangkapan screenshot otomatis saat step gagal.
- **Reporter** (`/api/v1/reports`): Menyimpan dan menampilkan hasil eksekusi per langkah beserta path screenshot.

## Menjalankan dengan Docker Compose
```bash
docker compose up --build
```

## Menjalankan Secara Lokal
1. Pastikan PostgreSQL, Redis, dan `chromedriver` (port `9515`) sudah berjalan.
2. Jalankan migrasi `migrations/0001_init_schema.sql` ke database `browser_tester`.
3. Jalankan server:
```bash
cargo run
```
Server akan berjalan di `http://localhost:3000` (endpoint `/health`).
