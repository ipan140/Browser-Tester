use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::{
    core::error::ErrorResponse,
    modules::{
        auth::{
            handler as auth_handler,
            model::{AuthResponse, LoginRequest, RegisterRequest},
        },
        project::{
            handler as project_handler,
            model::{CreateProjectRequest, Project, UpdateProjectRequest},
        },
        reporter::{
            handler as reporter_handler,
            model::{FullRunReport, StepResult, TestRunReport},
        },
        runner::{
            handler as runner_handler,
            model::{RunStatus, TriggerRunRequest},
        },
        scenario::{
            handler as scenario_handler,
            model::{CreateScenarioRequest, Scenario, TestStep, UpdateScenarioRequest},
        },
    },
};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "browser_tester API",
        version = "0.1.0",
        description = "Automated Browser Testing & Synthetic Monitoring API (Rust + Axum + thirtyfour)"
    ),
    paths(
        auth_handler::register,
        auth_handler::login,
        auth_handler::google_login,
        auth_handler::google_callback,
        project_handler::list,
        project_handler::get_one,
        project_handler::create,
        project_handler::update,
        project_handler::remove,
        scenario_handler::list,
        scenario_handler::get_one,
        scenario_handler::create,
        scenario_handler::update,
        scenario_handler::remove,
        runner_handler::trigger,
        runner_handler::status,
        reporter_handler::list,
        reporter_handler::get_one,
        reporter_handler::export_json,
        reporter_handler::export_markdown,
    ),
    components(
        schemas(
            ErrorResponse,
            RegisterRequest,
            LoginRequest,
            AuthResponse,
            Project,
            CreateProjectRequest,
            UpdateProjectRequest,
            Scenario,
            TestStep,
            CreateScenarioRequest,
            UpdateScenarioRequest,
            TriggerRunRequest,
            RunStatus,
            TestRunReport,
            StepResult,
            FullRunReport,
        )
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
