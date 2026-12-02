use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::{AdminUser, AuthUser, hash_password, verify_password};
use crate::db::seed;
use crate::error::{AppError, AppResult};
use crate::models::{ALL_MODULE_IDS, BusinessSettings, User};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_settings).put(update_settings))
        .route("/modules", put(update_modules))
        .route("/users", get(list_users).post(create_user))
        .route("/users/{id}", put(update_user).delete(delete_user))
        .route("/password", post(change_own_password))
        .route("/seed-demo", post(seed_demo_endpoint))
        .route("/export.json", get(export_workspace_json))
}

async fn get_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<BusinessSettings>> {
    let settings = state.db.with_conn(|conn| fetch_settings(conn)).await?;
    Ok(Json(settings))
}

#[derive(Debug, Deserialize)]
struct UpdateSettingsRequest {
    company_name: String,
    tagline: Option<String>,
    logo_data_url: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    tax_id: Option<String>,
    currency_code: Option<String>,
    currency_symbol: Option<String>,
    default_tax_rate: Option<f64>,
    invoice_prefix: Option<String>,
    payment_terms_days: Option<i64>,
    fiscal_year_start_month: Option<i64>,
}

async fn update_settings(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingsRequest>,
) -> AppResult<Json<BusinessSettings>> {
    let company_name = payload.company_name.trim().to_string();
    if company_name.is_empty() {
        return Err(AppError::bad_request("Company name is required."));
    }
    let validated_logo = match payload.logo_data_url.as_deref() {
        Some(raw) => Some(validate_logo_data_url(raw)?),
        None => None,
    };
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
    let invoice_prefix = payload
        .invoice_prefix
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("INV")
        .to_uppercase();
    let default_tax_rate = payload.default_tax_rate.unwrap_or(0.0).clamp(0.0, 100.0);
    let payment_terms_days = payload.payment_terms_days.unwrap_or(30).clamp(0, 365);
    let fiscal_year_start_month = payload.fiscal_year_start_month.unwrap_or(1).clamp(1, 12);

    let settings = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            if let Some(logo_data_url) = validated_logo {
                conn.execute(
                    "UPDATE settings
                     SET company_name = ?1, tagline = ?2, email = ?3, phone = ?4, address = ?5,
                         tax_id = ?6, currency_code = ?7, currency_symbol = ?8, default_tax_rate = ?9,
                         invoice_prefix = ?10, payment_terms_days = ?11, fiscal_year_start_month = ?12,
                         logo_data_url = ?13, updated_at = ?14
                     WHERE id = 1",
                    params![
                        company_name,
                        payload.tagline.unwrap_or_default().trim(),
                        payload.email.unwrap_or_default().trim(),
                        payload.phone.unwrap_or_default().trim(),
                        payload.address.unwrap_or_default().trim(),
                        payload.tax_id.unwrap_or_default().trim(),
                        currency_code,
                        currency_symbol,
                        default_tax_rate,
                        invoice_prefix,
                        payment_terms_days,
                        fiscal_year_start_month,
                        logo_data_url,
                        now
                    ],
                )?;
            } else {
                conn.execute(
                    "UPDATE settings
                     SET company_name = ?1, tagline = ?2, email = ?3, phone = ?4, address = ?5,
                         tax_id = ?6, currency_code = ?7, currency_symbol = ?8, default_tax_rate = ?9,
                         invoice_prefix = ?10, payment_terms_days = ?11, fiscal_year_start_month = ?12,
                         updated_at = ?13
                     WHERE id = 1",
                    params![
                        company_name,
                        payload.tagline.unwrap_or_default().trim(),
                        payload.email.unwrap_or_default().trim(),
                        payload.phone.unwrap_or_default().trim(),
                        payload.address.unwrap_or_default().trim(),
                        payload.tax_id.unwrap_or_default().trim(),
                        currency_code,
                        currency_symbol,
                        default_tax_rate,
                        invoice_prefix,
                        payment_terms_days,
                        fiscal_year_start_month,
                        now
                    ],
                )?;
            }
            fetch_settings(conn)
        })
        .await?;

    Ok(Json(settings))
}

async fn list_users(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Vec<User>>> {
    let users = state
        .db
        .with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, email, full_name, role, active, created_at, updated_at
                 FROM users
                 ORDER BY created_at ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(User {
                    id: r.get(0)?,
                    email: r.get(1)?,
                    full_name: r.get(2)?,
                    role: r.get(3)?,
                    active: r.get::<_, i64>(4)? != 0,
                    created_at: r.get(5)?,
                    updated_at: r.get(6)?,
                })
            })?;
            let mut items = Vec::new();
            for r in rows {
                items.push(r?);
            }
            Ok(items)
        })
        .await?;

    Ok(Json(users))
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    email: String,
    full_name: String,
    role: Option<String>,
    password: String,
}

async fn create_user(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<(StatusCode, Json<User>)> {
    let email = payload.email.trim().to_lowercase();
    let full_name = payload.full_name.trim().to_string();
    if !email.contains('@') || full_name.is_empty() {
        return Err(AppError::bad_request(
            "Valid email and full name are required.",
        ));
    }
    let role = validate_role(payload.role.as_deref().unwrap_or("member"))?;
    let password_hash = hash_password(&payload.password)?;

    let user = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO users (id, email, full_name, role, password_hash, active, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)",
                params![id, email, full_name, role, password_hash, now],
            )?;
            Ok(User {
                id,
                email,
                full_name,
                role,
                active: true,
                created_at: now.clone(),
                updated_at: now,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(user)))
}

#[derive(Debug, Deserialize)]
struct UpdateUserRequest {
    full_name: String,
    role: String,
    active: bool,
    password: Option<String>,
}

async fn update_user(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> AppResult<Json<User>> {
    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::bad_request("Full name is required."));
    }
    let role = validate_role(&payload.role)?;
    if admin.id == id && (!payload.active || role != "admin") {
        return Err(AppError::bad_request(
            "You cannot deactivate or demote your own admin account.",
        ));
    }
    let new_hash = match payload.password.as_deref().filter(|p| !p.is_empty()) {
        Some(pw) => Some(hash_password(pw)?),
        None => None,
    };

    let user = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            let updated = if let Some(hash) = new_hash {
                conn.execute(
                    "UPDATE users SET full_name = ?1, role = ?2, active = ?3, password_hash = ?4, updated_at = ?5 WHERE id = ?6",
                    params![full_name, role, if payload.active { 1 } else { 0 }, hash, now, id],
                )?
            } else {
                conn.execute(
                    "UPDATE users SET full_name = ?1, role = ?2, active = ?3, updated_at = ?4 WHERE id = ?5",
                    params![full_name, role, if payload.active { 1 } else { 0 }, now, id],
                )?
            };
            if updated == 0 {
                return Err(AppError::not_found("User not found."));
            }
            if !payload.active {
                conn.execute("DELETE FROM sessions WHERE user_id = ?1", params![id])?;
            }
            let u = conn.query_row(
                "SELECT id, email, full_name, role, active, created_at, updated_at FROM users WHERE id = ?1",
                params![id],
                |r| {
                    Ok(User {
                        id: r.get(0)?,
                        email: r.get(1)?,
                        full_name: r.get(2)?,
                        role: r.get(3)?,
                        active: r.get::<_, i64>(4)? != 0,
                        created_at: r.get(5)?,
                        updated_at: r.get(6)?,
                    })
                },
            )?;
            Ok(u)
        })
        .await?;

    Ok(Json(user))
}

async fn delete_user(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    if admin.id == id {
        return Err(AppError::bad_request("You cannot delete your own account."));
    }
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM users WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("User not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct ChangePasswordRequest {
    current_password: String,
    new_password: String,
}

async fn change_own_password(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<ChangePasswordRequest>,
) -> AppResult<Json<Value>> {
    let new_hash = hash_password(&payload.new_password)?;
    let user_id = user.id;

    state
        .db
        .with_conn(move |conn| {
            let current_hash: String = conn.query_row(
                "SELECT password_hash FROM users WHERE id = ?1",
                params![user_id],
                |r| r.get(0),
            )?;
            if !verify_password(&payload.current_password, &current_hash) {
                return Err(AppError::unauthorized("Current password is incorrect."));
            }
            conn.execute(
                "UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3",
                params![new_hash, Utc::now().to_rfc3339(), user_id],
            )?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "updated": true })))
}

async fn seed_demo_endpoint(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let contact_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
            if contact_count > 0 {
                return Err(AppError::conflict(
                    "Workspace already contains business data. Demo data can only be loaded into an empty workspace.",
                ));
            }
            seed::seed_demo_data(conn, Some(&admin.id))?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "seeded": true })))
}

async fn export_workspace_json(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> AppResult<impl IntoResponse> {
    let payload = state
        .db
        .with_conn(|conn| {
            let settings = fetch_settings(conn)?;
            let contacts_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
            let products_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM products", [], |r| r.get(0))?;
            let invoices_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))?;
            let transactions_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))?;
            let tasks_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))?;

            let contacts = export_table_rows(
                conn,
                "SELECT id, kind, name, contact_person, email, phone, address, tax_id, status, notes, created_at FROM contacts",
            )?;
            let products = export_table_rows(
                conn,
                "SELECT id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents, stock_qty, reorder_level, active FROM products",
            )?;
            let invoices = export_table_rows(
                conn,
                "SELECT id, invoice_number, contact_id, contact_name_snapshot, status, issue_date, due_date, paid_date, subtotal_cents, discount_cents, tax_rate, tax_cents, total_cents, notes FROM invoices",
            )?;
            let transactions = export_table_rows(
                conn,
                "SELECT id, kind, category, description, amount_cents, tx_date, payment_method, reference, contact_id, invoice_id, tax_deductible, notes FROM transactions",
            )?;
            let tasks = export_table_rows(
                conn,
                "SELECT id, title, description, status, priority, due_date, assignee_id, contact_id FROM tasks",
            )?;

            Ok(json!({
                "exported_at": Utc::now().to_rfc3339(),
                "version": env!("CARGO_PKG_VERSION"),
                "summary": {
                    "contacts": contacts_count,
                    "products": products_count,
                    "invoices": invoices_count,
                    "transactions": transactions_count,
                    "tasks": tasks_count
                },
                "settings": settings,
                "contacts": contacts,
                "products": products,
                "invoices": invoices,
                "transactions": transactions,
                "tasks": tasks
            }))
        })
        .await?;

    let body = serde_json::to_string_pretty(&payload)
        .map_err(|e| AppError::internal(format!("JSON export failed: {e}")))?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"bizzy-backup.json\"",
            ),
        ],
        body,
    ))
}

fn export_table_rows(conn: &Connection, sql: &str) -> AppResult<Vec<Value>> {
    let mut stmt = conn.prepare(sql)?;
    let col_names: Vec<String> = stmt.column_names().into_iter().map(String::from).collect();
    let rows = stmt.query_map([], |row| {
        let mut obj = serde_json::Map::new();
        for (i, name) in col_names.iter().enumerate() {
            let val = match row.get_ref(i)? {
                rusqlite::types::ValueRef::Null => Value::Null,
                rusqlite::types::ValueRef::Integer(n) => json!(n),
                rusqlite::types::ValueRef::Real(f) => json!(f),
                rusqlite::types::ValueRef::Text(bytes) => {
                    json!(String::from_utf8_lossy(bytes).to_string())
                }
                rusqlite::types::ValueRef::Blob(bytes) => json!(hex::encode(bytes)),
            };
            obj.insert(name.clone(), val);
        }
        Ok(Value::Object(obj))
    })?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
struct UpdateModulesRequest {
    primary_module: String,
    enabled_modules: Vec<String>,
    #[serde(default)]
    seed_missing_demo: bool,
}

async fn update_modules(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateModulesRequest>,
) -> AppResult<Json<BusinessSettings>> {
    let (primary, enabled) = normalize_modules(&payload.primary_module, &payload.enabled_modules)?;
    let enabled_json = serde_json::to_string(&enabled)
        .map_err(|e| AppError::internal(format!("Failed to serialize modules: {e}")))?;

    let settings = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE settings SET primary_module = ?1, enabled_modules = ?2, updated_at = ?3 WHERE id = 1",
                params![primary, enabled_json, now],
            )?;
            if payload.seed_missing_demo {
                seed::seed_enabled_modules(conn, &enabled, Some(&admin.id))?;
            }
            fetch_settings(conn)
        })
        .await?;

    Ok(Json(settings))
}

pub fn normalize_modules(primary: &str, enabled: &[String]) -> AppResult<(String, Vec<String>)> {
    let primary_norm = primary.trim().to_lowercase();
    if !ALL_MODULE_IDS.contains(&primary_norm.as_str()) {
        return Err(AppError::bad_request(format!(
            "Invalid primary module '{primary}'. Valid modules: {}",
            ALL_MODULE_IDS.join(", ")
        )));
    }
    let mut out = vec![primary_norm.clone()];
    for m in enabled {
        let norm = m.trim().to_lowercase();
        if ALL_MODULE_IDS.contains(&norm.as_str()) && !out.contains(&norm) {
            out.push(norm);
        }
    }
    Ok((primary_norm, out))
}

pub fn validate_logo_data_url(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    const MAX_LOGO_BYTES: usize = 1_500_000;
    if trimmed.len() > MAX_LOGO_BYTES {
        return Err(AppError::bad_request(
            "Business logo is too large. Please upload an image under 1 MB.",
        ));
    }
    const ALLOWED_PREFIXES: &[&str] = &[
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/webp;base64,",
        "data:image/gif;base64,",
    ];
    let Some(prefix) = ALLOWED_PREFIXES.iter().find(|p| trimmed.starts_with(*p)) else {
        return Err(AppError::bad_request(
            "Business logo must be a PNG, JPEG, WebP, or GIF image.",
        ));
    };
    let b64 = &trimmed[prefix.len()..];
    if b64.is_empty()
        || !b64
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
    {
        return Err(AppError::bad_request(
            "Invalid image encoding for business logo.",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn fetch_settings(conn: &Connection) -> AppResult<BusinessSettings> {
    let settings = conn.query_row(
        "SELECT company_name, tagline, logo_data_url, email, phone, address, tax_id,
                currency_code, currency_symbol, default_tax_rate, invoice_prefix,
                payment_terms_days, fiscal_year_start_month, primary_module,
                enabled_modules, updated_at
         FROM settings
         WHERE id = 1",
        [],
        |r| {
            let primary_module: String = r.get(13)?;
            let enabled_raw: String = r.get(14)?;
            let mut enabled_modules: Vec<String> =
                serde_json::from_str(&enabled_raw).unwrap_or_else(|_| vec![primary_module.clone()]);
            if !enabled_modules.contains(&primary_module) {
                enabled_modules.insert(0, primary_module.clone());
            }
            Ok(BusinessSettings {
                company_name: r.get(0)?,
                tagline: r.get(1)?,
                logo_data_url: r.get(2)?,
                email: r.get(3)?,
                phone: r.get(4)?,
                address: r.get(5)?,
                tax_id: r.get(6)?,
                currency_code: r.get(7)?,
                currency_symbol: r.get(8)?,
                default_tax_rate: r.get(9)?,
                invoice_prefix: r.get(10)?,
                payment_terms_days: r.get(11)?,
                fiscal_year_start_month: r.get(12)?,
                primary_module,
                enabled_modules,
                updated_at: r.get(15)?,
            })
        },
    )?;
    Ok(settings)
}

fn validate_role(role: &str) -> AppResult<String> {
    match role {
        "admin" | "manager" | "member" => Ok(role.to_string()),
        _ => Err(AppError::bad_request(
            "Role must be 'admin', 'manager', or 'member'.",
        )),
    }
}
