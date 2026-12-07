use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};

use crate::{
    error::{AppError, AppResult},
    state::AppState,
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

    let parsed_hash = PasswordHash::new(&user.password_hash)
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
