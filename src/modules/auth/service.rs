use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

use crate::{
    core::error::{AppError, AppResult},
    core::state::AppState,
};
use super::{
    model::{AuthResponse, Claims, LoginRequest, RegisterRequest},
    repository,
};

pub async fn register(state: &AppState, req: RegisterRequest) -> AppResult<AuthResponse> {
    if req.email.trim().is_empty() || req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Email is required and password must be at least 6 characters".into(),
        ));
    }

    if repository::find_by_email(&state.db, &req.email).await?.is_some() {
        return Err(AppError::BadRequest("Email already registered".into()));
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Failed to hash password: {e}"))?
        .to_string();

    let user = repository::create_user(&state.db, &req.email, &req.name, &password_hash).await?;
    let token = generate_jwt(user.id, &user.email, &state.config.jwt_secret)?;

    Ok(AuthResponse {
        token,
        user_id: user.id,
        email: user.email,
        name: user.name,
    })
}

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<AuthResponse> {
    let user = repository::find_by_email(&state.db, &req.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

    let password_hash = user
        .password_hash
        .as_deref()
        .ok_or_else(|| AppError::Unauthorized("Please sign in with Google".into()))?;

    let parsed_hash = PasswordHash::new(password_hash)
        .map_err(|e| anyhow::anyhow!("Invalid stored password hash: {e}"))?;

    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;

    let token = generate_jwt(user.id, &user.email, &state.config.jwt_secret)?;

    Ok(AuthResponse {
        token,
        user_id: user.id,
        email: user.email,
        name: user.name,
    })
}

pub fn verify_jwt(token: &str, secret: &str) -> AppResult<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized("Invalid or expired token".into()))?;

    Ok(data.claims)
}

fn generate_jwt(user_id: uuid::Uuid, email: &str, secret: &str) -> AppResult<String> {
    let exp = (Utc::now() + Duration::hours(24)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        email: email.to_string(),
        exp,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| anyhow::anyhow!("Failed to generate JWT: {e}"))?;

    Ok(token)
}

pub fn google_auth_url(state: &AppState) -> AppResult<String> {
    let client_id = state
        .config
        .google_client_id
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("GOOGLE_CLIENT_ID is not configured".into()))?;
    let redirect_uri = state
        .config
        .google_redirect_url
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("GOOGLE_REDIRECT_URL is not configured".into()))?;

    Ok(format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile",
        client_id, redirect_uri
    ))
}

pub async fn google_callback(state: &AppState, code: &str) -> AppResult<AuthResponse> {
    let client_id = state
        .config
        .google_client_id
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("GOOGLE_CLIENT_ID is not configured".into()))?;
    let client_secret = state
        .config
        .google_client_secret
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("GOOGLE_CLIENT_SECRET is not configured".into()))?;
    let redirect_uri = state
        .config
        .google_redirect_url
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("GOOGLE_REDIRECT_URL is not configured".into()))?;

    let http = reqwest::Client::new();
    let token_res: serde_json::Value = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("Google token request failed: {e}"))?
        .json()
        .await
        .map_err(|e| anyhow::anyhow!("Invalid Google token response: {e}"))?;

    let access_token = token_res["access_token"]
        .as_str()
        .ok_or_else(|| AppError::Unauthorized("Failed to obtain Google access token".into()))?;

    let user_info: serde_json::Value = http
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("Google userinfo request failed: {e}"))?
        .json()
        .await
        .map_err(|e| anyhow::anyhow!("Invalid Google userinfo response: {e}"))?;

    let email = user_info["email"]
        .as_str()
        .ok_or_else(|| AppError::Unauthorized("Google account has no email".into()))?;
    let name = user_info["name"].as_str().unwrap_or(email);

    let user = match repository::find_by_email(&state.db, email).await? {
        Some(existing) => existing,
        None => repository::create_oauth_user(&state.db, email, name).await?,
    };

    let token = generate_jwt(user.id, &user.email, &state.config.jwt_secret)?;
    Ok(AuthResponse {
        token,
        user_id: user.id,
        email: user.email,
        name: user.name,
    })
}
