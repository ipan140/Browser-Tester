# browser_tester

Aplikasi **Automated Browser Testing & Synthetic Monitoring** berbasis **Rust + Axum**, **SQLx (PostgreSQL)**, **Redis**, dan **thirtyfour (W3C WebDriver)**.

---

## Arsitektur & Design Pattern

Proyek ini menggunakan pendekatan **Modular / Domain-Driven Design (Bounded Contexts)** yang dipadukan dengan **Layered Architecture** di dalam setiap modul:

- **Presentation Layer** (`route.rs` & `handler.rs`): Menangani routing Axum, ekstraksi request HTTP/JSON/YAML, dan dokumentasi OpenAPI (`utoipa`).
- **Business Logic / Orchestration Layer** (`service.rs`): Mengelola aturan bisnis, validasi, caching, dan orkestrasi eksekusi tes asynchronous.
- **Data Access Layer** (`repository.rs` & `cache.rs`): Mengenkapsulasi query PostgreSQL (SQLx) dan cache Redis (`deadpool-redis`).
- **Domain Model** (`model.rs`): Definisi struct, DTO, dan enum `TestStep`.

---

## Struktur Proyek

```text
browser_tester/
├── Cargo.toml                  # Dependensi & build profile (release ukuran kecil)
├── .env                        # Konfigurasi DB, Redis, WebDriver, JWT, & Webhook
├── docker-compose.yml          # Stack PostgreSQL, Redis, Chrome (Selenium), & App
├── Dockerfile                  # Multi-stage build image Rust
├── migrations/                 # Skema database SQLx (otomatis jalan saat startup)
│   ├── 0001_init_schema.sql
│   └── 0002_users_table.sql
├── artifacts/                  # Penyimpanan lokal hasil uji
│   ├── screenshots/            # Screenshot otomatis saat step gagal
│   └── reports/                # Ekspor laporan JSON
└── src/
    ├── main.rs                 # Entry point, auto-migrate, Swagger UI, & Axum server
    ├── config.rs               # Environment config loader
    ├── docs.rs                 # Konfigurasi OpenAPI / Swagger UI
    ├── error.rs                # Global AppError -> HTTP Status & JSON ErrorResponse
    ├── state.rs                # Shared AppState (PgPool, RedisPool, AppConfig)
    └── modules/
        ├── mod.rs              # Registrasi router & proteksi JWT middleware
        ├── auth/               # Registrasi, Login (Argon2 + JWT), & Auth Middleware
        ├── project/            # Manajemen proyek & base_url
        ├── scenario/           # Manajemen skenario uji (JSON/YAML) + Redis cache
        ├── runner/             # Eksekusi tes async, status real-time, & failure webhook
        ├── browser_engine/     # Kontrol browser via WebDriver (thirtyfour) & auto-wait
        └── reporter/           # Laporan hasil run, ekspor JSON, & ekspor Markdown
```

---

## Fitur Utama

- **JWT Authentication** (`/api/v1/auth/register`, `/api/v1/auth/login`): Proteksi seluruh endpoint API dengan Bearer Token.
- **Swagger UI** (`/swagger-ui`): Dokumentasi interaktif OpenAPI 3.1 lengkap dengan schema request/response dan error.
- **Project & Scenario Management**: Mendukung definisi langkah deklaratif (`goto`, `fill`, `click`, `wait_for_selector`, `assert_text`, `assert_url`, `screenshot`) dalam format **JSON** maupun **YAML**.
- **Async Test Runner & Webhook**: Menjalankan tes di background, melacak progres real-time di Redis, dan mengirim notifikasi otomatis ke `WEBHOOK_URL` (Jira, Discord, Slack, n8n, dll.) saat tes `failed`.
- **Reporter & Evidence**: Screenshot otomatis saat gagal, ekspor laporan **JSON** ke disk, dan ekspor **Markdown** (`/api/v1/reports/:run_id/markdown`) untuk tiket bug.

---

## Cara Menjalankan

### 1. Menggunakan Docker Compose
```bash
docker compose up --build
```

### 2. Menjalankan Secara Lokal
1. Pastikan **PostgreSQL**, **Redis** (opsional untuk cache), dan **ChromeDriver** (port `9515`) sudah berjalan.
2. Buat database `browser_tester` di PostgreSQL dan sesuaikan `.env`.
3. Jalankan server (migrasi tabel berjalan otomatis saat startup):
```bash
cargo run
```

Server aktif di `http://localhost:3000`:
- **Health Check**: `http://localhost:3000/health`
- **Swagger UI**: `http://localhost:3000/swagger-ui`
