use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::{
    AuthUser, clear_session_cookie_header, create_session, delete_session, extract_session_token,
    hash_password, lookup_user_by_token, session_cookie_header, set_cookie_headers,
    verify_password,
};
use crate::db::seed;
use crate::error::{AppError, AppResult};
use crate::models::{BusinessSettings, User};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(auth_status))
        .route("/setup", post(initial_setup))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

async fn auth_status(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let token = extract_session_token(&headers);
    let result = state
        .db
        .with_conn(move |conn| {
            let user_count: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
            let current_user = match token {
                Some(ref t) => lookup_user_by_token(conn, t)?,
                None => None,
            };
            let settings = crate::api::settings::fetch_settings(conn)?;
            Ok((user_count == 0, current_user, settings))
        })
        .await?;

    Ok(Json(json!({
        "needs_setup": result.0,
        "authenticated": result.1.is_some(),
        "user": result.1,
        "settings": result.2
    })))
}

#[derive(Debug, Deserialize)]
struct SetupRequest {
    company_name: String,
    logo_data_url: Option<String>,
    currency_code: Option<String>,
    currency_symbol: Option<String>,
    default_tax_rate: Option<f64>,
    primary_module: Option<String>,
    enabled_modules: Option<Vec<String>>,
    full_name: String,
    email: String,
    password: String,
    #[serde(default)]
    load_demo_data: bool,
}

async fn initial_setup(
    State(state): State<AppState>,
    Json(payload): Json<SetupRequest>,
) -> AppResult<impl IntoResponse> {
    let email = payload.email.trim().to_lowercase();
    let full_name = payload.full_name.trim().to_string();
    let company_name = payload.company_name.trim().to_string();

    if company_name.is_empty() {
        return Err(AppError::bad_request("Company name is required."));
    }
    if full_name.is_empty() {
        return Err(AppError::bad_request(
            "Administrator full name is required.",
        ));
    }
    if !email.contains('@') || email.len() < 5 {
        return Err(AppError::bad_request(
            "Please provide a valid email address.",
        ));
    }
    let password_hash = hash_password(&payload.password)?;
    let logo_data_url = crate::api::settings::validate_logo_data_url(
        payload.logo_data_url.as_deref().unwrap_or(""),
    )?;

    let ttl = state.config.session_ttl_days;
    let secure = state.config.cookie_secure;

    let (user, settings, raw_token): (User, BusinessSettings, String) = state
        .db
        .with_conn(move |conn| {
            let existing: i64 =
                conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
            if existing > 0 {
                return Err(AppError::conflict(
                    "Workspace setup has already been completed. Please sign in instead.",
                ));
            }

            let now = Utc::now().to_rfc3339();
            let user_id = Uuid::new_v4().to_string();

            conn.execute(
                "INSERT INTO users (id, email, full_name, role, password_hash, active, created_at, updated_at)
                 VALUES (?1, ?2, ?3, 'admin', ?4, 1, ?5, ?5)",
                params![user_id, email, full_name, password_hash, now],
            )?;

            let currency_code = payload
                .currency_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("USD")
                .to_uppercase();
            let currency_symbol = payload
                .currency_symbol
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("$")
                .to_string();
            let default_tax_rate = payload.default_tax_rate.unwrap_or(0.0).clamp(0.0, 100.0);
            let raw_primary = payload
                .primary_module
                .as_deref()
                .unwrap_or("retail");
            let raw_enabled = payload
                .enabled_modules
                .clone()
                .unwrap_or_else(|| vec![raw_primary.to_string()]);
            let (primary_module, enabled_modules) =
                crate::api::settings::normalize_modules(raw_primary, &raw_enabled)?;
            let enabled_json = serde_json::to_string(&enabled_modules)
                .map_err(|e| AppError::internal(format!("Failed to serialize modules: {e}")))?;

            conn.execute(
                "UPDATE settings
                 SET company_name = ?1,
                     logo_data_url = ?2,
                     currency_code = ?3,
                     currency_symbol = ?4,
                     default_tax_rate = ?5,
                     primary_module = ?6,
                     enabled_modules = ?7,
                     updated_at = ?8
                 WHERE id = 1",
                params![
                    company_name,
                    logo_data_url,
                    currency_code,
                    currency_symbol,
                    default_tax_rate,
                    primary_module,
                    enabled_json,
                    now
                ],
            )?;

            if payload.load_demo_data {
                let contact_count: i64 =
                    conn.query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
                if contact_count == 0 {
                    seed::seed_demo_data(conn, Some(&user_id))?;
                }
                seed::seed_enabled_modules(conn, &enabled_modules, Some(&user_id))?;
            }

            let token = create_session(conn, &user_id, ttl)?;
            let settings = crate::api::settings::fetch_settings(conn)?;
            let user = User {
                id: user_id,
                email,
                full_name,
                role: "admin".to_string(),
                active: true,
                created_at: now.clone(),
                updated_at: now,
            };

            Ok((user, settings, token))
        })
        .await?;

    let headers = set_cookie_headers(session_cookie_header(&raw_token, ttl, secure));
    Ok((
        StatusCode::CREATED,
        headers,
        Json(json!({
            "user": user,
            "settings": settings,
            "token": raw_token
        })),
    ))
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    let email = payload.email.trim().to_lowercase();
    let password = payload.password;
    if email.is_empty() || password.is_empty() {
        return Err(AppError::bad_request("Email and password are required."));
    }

    let ttl = state.config.session_ttl_days;
    let secure = state.config.cookie_secure;

    let (user, settings, raw_token) = state
        .db
        .with_conn(move |conn| {
            let row: Option<(User, String)> = conn
                .query_row(
                    "SELECT id, email, full_name, role, active, created_at, updated_at, password_hash
                     FROM users
                     WHERE email = ?1",
                    params![email],
                    |r| {
                        Ok((
                            User {
                                id: r.get(0)?,
                                email: r.get(1)?,
                                full_name: r.get(2)?,
                                role: r.get(3)?,
                                active: r.get::<_, i64>(4)? != 0,
                                created_at: r.get(5)?,
                                updated_at: r.get(6)?,
                            },
                            r.get::<_, String>(7)?,
                        ))
                    },
                )
                .optional()?;

            let Some((user, hash)) = row else {
                return Err(AppError::unauthorized("Invalid email or password."));
            };

            if !user.active {
                return Err(AppError::forbidden(
                    "This account has been deactivated. Contact an administrator.",
                ));
            }

            if !verify_password(&password, &hash) {
                return Err(AppError::unauthorized("Invalid email or password."));
            }

            let token = create_session(conn, &user.id, ttl)?;
            let settings = crate::api::settings::fetch_settings(conn)?;
            Ok((user, settings, token))
        })
        .await?;

    let headers = set_cookie_headers(session_cookie_header(&raw_token, ttl, secure));
    Ok((
        StatusCode::OK,
        headers,
        Json(json!({
            "user": user,
            "settings": settings,
            "token": raw_token
        })),
    ))
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> AppResult<impl IntoResponse> {
    if let Some(token) = extract_session_token(&headers) {
        let _ = state
            .db
            .with_conn(move |conn| delete_session(conn, &token))
            .await;
    }

    let resp_headers = set_cookie_headers(clear_session_cookie_header(state.config.cookie_secure));
    Ok((StatusCode::OK, resp_headers, Json(json!({ "ok": true }))))
}

async fn me(AuthUser(user): AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let settings = state
        .db
        .with_conn(|conn| crate::api::settings::fetch_settings(conn))
        .await?;
    Ok(Json(json!({
        "user": user,
        "settings": settings
    })))
}
