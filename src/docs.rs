use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::modules::auth::model::{AuthResponse, LoginRequest, RegisterRequest};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "browser_tester API",
        version = "0.1.0",
        description = "Automated Browser Testing & Synthetic Monitoring API (Rust + Axum + thirtyfour)"
    ),
    components(
        schemas(RegisterRequest, LoginRequest, AuthResponse)
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "Auth", description = "User registration & JWT login"),
        (name = "Projects", description = "Manage test projects & base URLs"),
        (name = "Scenarios", description = "Manage test scenarios (JSON/YAML)"),
        (name = "Runs", description = "Trigger & monitor test executions"),
        (name = "Reports", description = "View & export test run reports")
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
