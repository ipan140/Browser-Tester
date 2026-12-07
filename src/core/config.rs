use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub webdriver_url: String,
    pub artifacts_dir: String,
    pub jwt_secret: String,
    pub webhook_url: Option<String>,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub google_redirect_url: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, anyhow::Error> {
        let _ = dotenvy::dotenv();

        Ok(Self {
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            app_port: env::var("APP_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()?,
            database_url: env::var("DATABASE_URL")?,
            redis_url: env::var("REDIS_URL")?,
            webdriver_url: env::var("WEBDRIVER_URL")
                .unwrap_or_else(|_| "http://localhost:9515".to_string()),
            artifacts_dir: env::var("ARTIFACTS_DIR")
                .unwrap_or_else(|_| "./artifacts".to_string()),
            jwt_secret: env::var("JWT_SECRET")?,
            webhook_url: env::var("WEBHOOK_URL")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            google_client_id: env::var("GOOGLE_CLIENT_ID")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            google_client_secret: env::var("GOOGLE_CLIENT_SECRET")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            google_redirect_url: env::var("GOOGLE_REDIRECT_URL")
                .ok()
                .filter(|s| !s.trim().is_empty()),
        })
    }
}
