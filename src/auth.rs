use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::FromRequestParts;
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use chrono::{Duration, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::error::{AppError, AppResult};
use crate::models::User;

pub const SESSION_COOKIE_NAME: &str = "bizzy_session";

pub fn hash_password(password: &str) -> AppResult<String> {
    if password.len() < 8 {
        return Err(AppError::bad_request(
            "Password must be at least 8 characters long.",
        ));
    }
    let mut salt_bytes = [0u8; 16];
    getrandom::fill(&mut salt_bytes)
        .map_err(|e| AppError::internal(format!("CSPRNG failed: {e}")))?;
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|e| AppError::internal(format!("Salt encoding failed: {e}")))?;
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::internal(format!("Password hashing failed: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn generate_session_token() -> AppResult<(String, String)> {
    let mut raw = [0u8; 32];
    getrandom::fill(&mut raw).map_err(|e| AppError::internal(format!("CSPRNG failed: {e}")))?;
    let token = hex::encode(raw);
    let hash = hash_session_token(&token);
    Ok((token, hash))
}

pub fn hash_session_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn create_session(conn: &Connection, user_id: &str, ttl_days: i64) -> AppResult<String> {
    let now = Utc::now();
    let expires_at = now + Duration::days(ttl_days.max(1));
    let (raw_token, token_hash) = generate_session_token()?;

    // Opportunistically prune expired sessions
    let _ = conn.execute(
        "DELETE FROM sessions WHERE expires_at <= ?1",
        params![now.to_rfc3339()],
    );

    conn.execute(
        "INSERT INTO sessions (token_hash, user_id, expires_at, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![token_hash, user_id, expires_at.to_rfc3339(), now.to_rfc3339()],
    )?;

    Ok(raw_token)
}

pub fn delete_session(conn: &Connection, raw_token: &str) -> AppResult<()> {
    let token_hash = hash_session_token(raw_token);
    conn.execute(
        "DELETE FROM sessions WHERE token_hash = ?1",
        params![token_hash],
    )?;
    Ok(())
}

pub fn session_cookie_header(token: &str, ttl_days: i64, secure: bool) -> HeaderValue {
    let max_age = ttl_days.max(1) * 86400;
    let secure_attr = if secure { "; Secure" } else { "" };
    let val = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure_attr}"
    );
    HeaderValue::from_str(&val).expect("valid cookie header")
}

pub fn clear_session_cookie_header(secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    let val =
        format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}");
    HeaderValue::from_str(&val).expect("valid cookie header")
}

pub fn set_cookie_headers(cookie: HeaderValue) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(SET_COOKIE, cookie);
    headers
}

pub fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    // Also support Bearer token for programmatic API access / CLI integration
    if let Some(auth_val) = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        && let Some(bearer) = auth_val.strip_prefix("Bearer ")
    {
        let trimmed = bearer.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    for cookie_hdr in headers.get_all(COOKIE) {
        if let Ok(cookie_str) = cookie_hdr.to_str() {
            for pair in cookie_str.split(';') {
                let mut parts = pair.trim().splitn(2, '=');
                if let (Some(k), Some(v)) = (parts.next(), parts.next())
                    && k == SESSION_COOKIE_NAME
                    && !v.is_empty()
                {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

pub fn lookup_user_by_token(conn: &Connection, raw_token: &str) -> AppResult<Option<User>> {
    let token_hash = hash_session_token(raw_token);
    let now = Utc::now().to_rfc3339();

    let user = conn
        .query_row(
            "SELECT u.id, u.email, u.full_name, u.role, u.active, u.created_at, u.updated_at
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ?1 AND s.expires_at > ?2 AND u.active = 1",
            params![token_hash, now],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    email: row.get(1)?,
                    full_name: row.get(2)?,
                    role: row.get(3)?,
                    active: row.get::<_, i64>(4)? != 0,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        )
        .optional()?;

    Ok(user)
}

#[derive(Debug, Clone)]
pub struct AuthUser(pub User);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = extract_session_token(&parts.headers) else {
            return Err(AppError::unauthorized("Authentication required."));
        };

        let user = state
            .db
            .with_conn(move |conn| lookup_user_by_token(conn, &token))
            .await?;

        match user {
            Some(u) => Ok(AuthUser(u)),
            None => Err(AppError::unauthorized("Session is invalid or has expired.")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub User);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let AuthUser(user) = AuthUser::from_request_parts(parts, state).await?;
        if user.role != "admin" {
            return Err(AppError::forbidden("Administrator privileges required."));
        }
        Ok(AdminUser(user))
    }
}
