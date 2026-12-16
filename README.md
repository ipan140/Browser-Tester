# Browser Tester – Backend API (Rust + Axum)

Backend API dan engine eksekusi pengujian otomatis untuk **Testron Studio**, dibangun menggunakan **Rust**, **Axum**, **SQLx (PostgreSQL)**, **Redis**, dan **Thirtyfour (WebDriver)**.

---

## Fitur Utama

- **Auth & Profile**: Registrasi, login JWT, update profil, serta dukungan Google OAuth.
- **Projects & Scenarios**: Manajemen project (`env_vars` + variabel dinamis `{{random_email}}`, `{{random_name}}`, `{{uuid}}`, `{{timestamp}}`) dan skenario pengujian JSON/YAML beserta penjadwalan otomatis (Cron).
- **Browser Engine (`thirtyfour`)**: Eksekusi langkah browser headless, `dblclick`, Smart Wait (`wait_for`, `wait_until_missing`), Dusk-style assertions (`assert_see`, `assert_path`), `check_errors` (Console & JS Error Catcher), dan `check_a11y` (Accessibility Check).
- **API & Load Testing**: Importer OpenAPI/Swagger (`openapi.json`), pengujian endpoint HTTP langsung, Security Header Check, dan Load/Stress Testing paralel.
- **Reports & Pagination**: Penyimpanan hasil run, detail step, screenshot artefak, filter server-side (`status`, `project_id`, `scenario_id`), serta helper `PaginationQuery` & `PaginatedResponse`.
- **Webhooks**: Manajemen daftar Webhook & Issue Tracker (CRUD + set *Default*) di PostgreSQL.

---

## Struktur Folder

```text
browser_tester/
├── migrations/
│   ├── 0001_init_schema.sql
│   ├── 0002_users_table.sql
│   ├── 0003_users_oauth.sql
│   ├── 0004_schedule_apitest.sql
│   ├── 0005_api_history_scope.sql
│   └── 0007_webhooks.sql
├── artifacts/                       # Penyimpanan screenshot hasil eksekusi tes
├── reports/                         # Folder output laporan sementara (.gitkeep)
├── src/
│   ├── main.rs                      # Entry point server Axum, DB pool, Redis & Cron scheduler
│   ├── core/
│   │   ├── config.rs                # Konfigurasi environment (.env)
│   │   ├── docs.rs                  # Dokumentasi OpenAPI / Swagger UI (/docs)
│   │   ├── error.rs                 # Penanganan error terpusat (AppError, AppResult)
│   │   ├── mod.rs
│   │   ├── pagination.rs            # Helper reusable PaginationQuery & PaginatedResponse
│   │   └── state.rs                 # AppState (PgPool, Redis, WebDriver config)
│   └── modules/
│       ├── mod.rs                   # Router utama (/api/v1/*) & auth middleware
│       ├── api_runner/
│       │   └── mod.rs               # API Tester, Security Header Check, Load Test & Swagger Importer
│       ├── auth/
│       │   ├── handler.rs
│       │   ├── middleware.rs
│       │   ├── mod.rs
│       │   ├── model.rs
│       │   ├── repository.rs
│       │   ├── route.rs
│       │   └── service.rs
│       ├── browser_engine/
│       │   ├── assertion.rs         # Assert text, URL, visible, count, attribute, value
│       │   ├── driver.rs            # Inisialisasi WebDriver & error collector
│       │   ├── mod.rs
│       │   ├── model.rs
│       │   └── service.rs           # Eksekutor step (click, dblclick, fill, wait_for, check_errors, check_a11y)
│       ├── project/
│       │   ├── handler.rs
│       │   ├── mod.rs
│       │   ├── model.rs
│       │   ├── repository.rs
│       │   ├── route.rs
│       │   └── service.rs
│       ├── reporter/
│       │   ├── handler.rs
│       │   ├── mod.rs
│       │   ├── model.rs
│       │   ├── repository.rs
│       │   ├── route.rs
│       │   └── service.rs
│       ├── runner/
│       │   ├── cache.rs             # Redis cache status run
│       │   ├── handler.rs
│       │   ├── mod.rs
│       │   ├── model.rs
│       │   ├── repository.rs
│       │   ├── route.rs
│       │   └── service.rs
│       ├── scenario/
│       │   ├── cache.rs             # Redis cache daftar scenario
│       │   ├── handler.rs
│       │   ├── mod.rs
│       │   ├── model.rs             # Definisi TestStep & request DTO
│       │   ├── repository.rs
│       │   ├── route.rs
│       │   ├── scheduler.rs         # Background Cron scheduler
│       │   └── service.rs
│       └── webhook/
│           ├── handler.rs           # CRUD Webhooks & set Default
│           ├── mod.rs
│           └── route.rs
├── Cargo.toml
└── docker-compose.yml
```

---

## Quick Start

Pastikan **PostgreSQL**, **Redis**, dan **ChromeDriver / WebDriver** sudah berjalan, lalu jalankan:

```bash
cargo run
```

Server berjalan di `http://localhost:3000` (Swagger UI tersedia di `/docs`).
