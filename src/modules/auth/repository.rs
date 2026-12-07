use sqlx::PgPool;

use crate::core::error::AppResult;
use super::model::User;

pub async fn create_user(
    db: &PgPool,
    email: &str,
    name: &str,
    password_hash: &str,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, name, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, email, name, password_hash, created_at
        "#,
    )
    .bind(email)
    .bind(name)
    .bind(password_hash)
    .fetch_one(db)
    .await?;

    Ok(user)
}

pub async fn find_by_email(db: &PgPool, email: &str) -> AppResult<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, email, name, password_hash, created_at FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(db)
    .await?;

    Ok(user)
}

pub async fn create_oauth_user(db: &PgPool, email: &str, name: &str) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, name, password_hash)
        VALUES ($1, $2, NULL)
        RETURNING id, email, name, password_hash, created_at
        "#,
    )
    .bind(email)
    .bind(name)
    .fetch_one(db)
    .await?;

    Ok(user)
}
