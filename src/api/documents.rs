use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::{AdminUser, AuthUser};
use crate::error::{AppError, AppResult};
use crate::models::{ALL_DOC_TYPES, DocumentTemplate};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/templates", get(list_templates).post(create_template))
        .route(
            "/templates/{id}",
            get(get_template)
                .put(update_template)
                .delete(delete_template),
        )
        .route("/templates/{id}/activate", post(activate_template))
        .route("/templates/{id}/duplicate", post(duplicate_template))
}

#[derive(Debug, Deserialize)]
struct ListTemplatesQuery {
    doc_type: Option<String>,
}

async fn list_templates(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<ListTemplatesQuery>,
) -> AppResult<Json<Vec<DocumentTemplate>>> {
    let doc_type_filter = match query.doc_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(dt) => Some(validate_doc_type(dt)?),
        None => None,
    };

    let templates = state
        .db
        .with_conn(move |conn| fetch_templates(conn, doc_type_filter.as_deref()))
        .await?;

    Ok(Json(templates))
}

async fn get_template(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<DocumentTemplate>> {
    let tpl = state
        .db
        .with_conn(move |conn| fetch_template_by_id(conn, &id))
        .await?;
    Ok(Json(tpl))
}

#[derive(Debug, Deserialize)]
pub struct UpsertTemplateRequest {
    pub doc_type: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub preset_key: String,
    #[serde(default = "default_paper_size")]
    pub paper_size: String,
    #[serde(default = "default_width_mm")]
    pub width_mm: f64,
    #[serde(default = "default_height_mm")]
    pub height_mm: f64,
    #[serde(default = "default_orientation")]
    pub orientation: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_layout_json")]
    pub layout: Value,
}

fn default_paper_size() -> String {
    "A4".to_string()
}

fn default_width_mm() -> f64 {
    210.0
}

fn default_height_mm() -> f64 {
    297.0
}

fn default_orientation() -> String {
    "portrait".to_string()
}

fn default_layout_json() -> Value {
    json!({})
}

async fn create_template(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertTemplateRequest>,
) -> AppResult<(StatusCode, Json<DocumentTemplate>)> {
    let validated = validate_upsert_request(payload)?;

    let tpl = state
        .db
        .with_conn(move |conn| {
            insert_template_conn(conn, validated, Some(&admin.id))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(tpl)))
}

async fn update_template(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertTemplateRequest>,
) -> AppResult<Json<DocumentTemplate>> {
    let validated = validate_upsert_request(payload)?;

    let tpl = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing_exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM document_templates WHERE id = ?1)",
                params![id],
                |r| r.get(0),
            )?;
            if !existing_exists {
                return Err(AppError::not_found("Document template not found."));
            }
            if validated.is_default {
                tx.execute(
                    "UPDATE document_templates SET is_default = 0 WHERE doc_type = ?1 AND id != ?2",
                    params![validated.doc_type, id],
                )?;
            }
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE document_templates
                 SET doc_type = ?1, name = ?2, description = ?3, preset_key = ?4,
                     paper_size = ?5, width_mm = ?6, height_mm = ?7, orientation = ?8,
                     is_default = ?9, layout_json = ?10, updated_at = ?11
                 WHERE id = ?12",
                params![
                    validated.doc_type,
                    validated.name,
                    validated.description,
                    validated.preset_key,
                    validated.paper_size,
                    validated.width_mm,
                    validated.height_mm,
                    validated.orientation,
                    if validated.is_default { 1 } else { 0 },
                    validated.layout_json,
                    now,
                    id,
                ],
            )?;
            tx.commit()?;
            fetch_template_by_id(conn, &id)
        })
        .await?;

    Ok(Json(tpl))
}

async fn activate_template(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<DocumentTemplate>> {
    let tpl = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let doc_type: String = tx
                .query_row(
                    "SELECT doc_type FROM document_templates WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .map_err(|_| AppError::not_found("Document template not found."))?;
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE document_templates SET is_default = 0 WHERE doc_type = ?1",
                params![doc_type],
            )?;
            tx.execute(
                "UPDATE document_templates SET is_default = 1, updated_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;
            tx.commit()?;
            fetch_template_by_id(conn, &id)
        })
        .await?;

    Ok(Json(tpl))
}

async fn duplicate_template(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<(StatusCode, Json<DocumentTemplate>)> {
    let tpl = state
        .db
        .with_conn(move |conn| {
            let src = fetch_template_by_id(conn, &id)?;
            let new_id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            let new_name = format!("{} (Copy)", src.name);
            let layout_json = serde_json::to_string(&src.layout)
                .map_err(|e| AppError::internal(format!("Failed to serialize template: {e}")))?;
            conn.execute(
                "INSERT INTO document_templates (
                    id, doc_type, name, description, preset_key, paper_size, width_mm, height_mm,
                    orientation, is_default, layout_json, created_by, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, ?12, ?12)",
                params![
                    new_id,
                    src.doc_type,
                    new_name,
                    src.description,
                    src.preset_key,
                    src.paper_size,
                    src.width_mm,
                    src.height_mm,
                    src.orientation,
                    layout_json,
                    admin.id,
                    now,
                ],
            )?;
            fetch_template_by_id(conn, &new_id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(tpl)))
}

async fn delete_template(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute(
                "DELETE FROM document_templates WHERE id = ?1",
                params![id],
            )?;
            if deleted == 0 {
                return Err(AppError::not_found("Document template not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub struct ValidatedTemplate {
    pub doc_type: String,
    pub name: String,
    pub description: String,
    pub preset_key: String,
    pub paper_size: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub orientation: String,
    pub is_default: bool,
    pub layout_json: String,
}

pub fn validate_upsert_request(payload: UpsertTemplateRequest) -> AppResult<ValidatedTemplate> {
    let doc_type = validate_doc_type(&payload.doc_type)?;
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Template name is required."));
    }
    if name.len() > 120 {
        return Err(AppError::bad_request(
            "Template name must be 120 characters or fewer.",
        ));
    }
    let orientation = match payload.orientation.trim().to_lowercase().as_str() {
        "portrait" => "portrait".to_string(),
        "landscape" => "landscape".to_string(),
        _ => {
            return Err(AppError::bad_request(
                "Orientation must be 'portrait' or 'landscape'.",
            ));
        }
    };
    if !payload.width_mm.is_finite() || payload.width_mm < 35.0 || payload.width_mm > 600.0 {
        return Err(AppError::bad_request(
            "Page width must be between 35 mm and 600 mm.",
        ));
    }
    if !payload.height_mm.is_finite() || payload.height_mm < 35.0 || payload.height_mm > 2000.0 {
        return Err(AppError::bad_request(
            "Page height must be between 35 mm and 2000 mm.",
        ));
    }
    let paper_size = payload
        .paper_size
        .trim()
        .chars()
        .take(40)
        .collect::<String>();
    let paper_size = if paper_size.is_empty() {
        "custom".to_string()
    } else {
        paper_size
    };
    let layout_json = serde_json::to_string(&payload.layout)
        .map_err(|e| AppError::bad_request(format!("Invalid layout JSON: {e}")))?;
    if layout_json.len() > 512_000 {
        return Err(AppError::bad_request(
            "Document template layout exceeds maximum size (500 KB).",
        ));
    }

    Ok(ValidatedTemplate {
        doc_type,
        name,
        description: payload.description.trim().chars().take(280).collect(),
        preset_key: payload.preset_key.trim().chars().take(80).collect(),
        paper_size,
        width_mm: (payload.width_mm * 10.0).round() / 10.0,
        height_mm: (payload.height_mm * 10.0).round() / 10.0,
        orientation,
        is_default: payload.is_default,
        layout_json,
    })
}

pub fn insert_template_conn(
    conn: &mut Connection,
    validated: ValidatedTemplate,
    created_by: Option<&str>,
) -> AppResult<DocumentTemplate> {
    let tx = conn.transaction()?;
    if validated.is_default {
        tx.execute(
            "UPDATE document_templates SET is_default = 0 WHERE doc_type = ?1",
            params![validated.doc_type],
        )?;
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    tx.execute(
        "INSERT INTO document_templates (
            id, doc_type, name, description, preset_key, paper_size, width_mm, height_mm,
            orientation, is_default, layout_json, created_by, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
        params![
            id,
            validated.doc_type,
            validated.name,
            validated.description,
            validated.preset_key,
            validated.paper_size,
            validated.width_mm,
            validated.height_mm,
            validated.orientation,
            if validated.is_default { 1 } else { 0 },
            validated.layout_json,
            created_by,
            now,
        ],
    )?;
    tx.commit()?;
    fetch_template_by_id(conn, &id)
}

pub fn fetch_templates(
    conn: &Connection,
    doc_type: Option<&str>,
) -> AppResult<Vec<DocumentTemplate>> {
    let mut items = Vec::new();
    if let Some(dt) = doc_type {
        let mut stmt = conn.prepare(
            "SELECT id, doc_type, name, description, preset_key, paper_size, width_mm, height_mm,
                    orientation, is_default, layout_json, created_by, created_at, updated_at
             FROM document_templates
             WHERE doc_type = ?1
             ORDER BY is_default DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map(params![dt], map_template_row)?;
        for r in rows {
            items.push(r?);
        }
    } else {
        let mut stmt = conn.prepare(
            "SELECT id, doc_type, name, description, preset_key, paper_size, width_mm, height_mm,
                    orientation, is_default, layout_json, created_by, created_at, updated_at
             FROM document_templates
             ORDER BY doc_type ASC, is_default DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], map_template_row)?;
        for r in rows {
            items.push(r?);
        }
    }
    Ok(items)
}

pub fn fetch_template_by_id(conn: &Connection, id: &str) -> AppResult<DocumentTemplate> {
    conn.query_row(
        "SELECT id, doc_type, name, description, preset_key, paper_size, width_mm, height_mm,
                orientation, is_default, layout_json, created_by, created_at, updated_at
         FROM document_templates
         WHERE id = ?1",
        params![id],
        map_template_row,
    )
    .map_err(|_| AppError::not_found("Document template not found."))
}

fn map_template_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DocumentTemplate> {
    let layout_raw: String = r.get(10)?;
    let layout: Value = serde_json::from_str(&layout_raw).unwrap_or_else(|_| json!({}));
    Ok(DocumentTemplate {
        id: r.get(0)?,
        doc_type: r.get(1)?,
        name: r.get(2)?,
        description: r.get(3)?,
        preset_key: r.get(4)?,
        paper_size: r.get(5)?,
        width_mm: r.get(6)?,
        height_mm: r.get(7)?,
        orientation: r.get(8)?,
        is_default: r.get::<_, i64>(9)? != 0,
        layout,
        created_by: r.get(11)?,
        created_at: r.get(12)?,
        updated_at: r.get(13)?,
    })
}

pub fn validate_doc_type(raw: &str) -> AppResult<String> {
    let norm = raw.trim().to_lowercase();
    if ALL_DOC_TYPES.contains(&norm.as_str()) {
        Ok(norm)
    } else {
        Err(AppError::bad_request(format!(
            "Invalid document type '{raw}'. Allowed: {}",
            ALL_DOC_TYPES.join(", ")
        )))
    }
}
