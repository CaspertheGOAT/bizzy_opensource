use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::Contact;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_contacts).post(create_contact))
        .route(
            "/{id}",
            get(get_contact).put(update_contact).delete(delete_contact),
        )
}

#[derive(Debug, Deserialize)]
struct ContactFilter {
    kind: Option<String>,
    status: Option<String>,
    q: Option<String>,
}

async fn list_contacts(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ContactFilter>,
) -> AppResult<Json<Vec<Contact>>> {
    let contacts = state
        .db
        .with_conn(move |conn| {
            let q_pattern = filter
                .q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!("%{}%", s.to_lowercase()));
            let kind = filter
                .kind
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let status = filter
                .status
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);

            let mut stmt = conn.prepare(
                "SELECT
                    c.id, c.kind, c.name, c.contact_person, c.email, c.phone, c.address, c.tax_id,
                    c.status, c.notes, c.credit_limit_cents, c.created_at, c.updated_at,
                    COALESCE((SELECT SUM(total_cents) FROM invoices WHERE contact_id = c.id AND status != 'cancelled'), 0)
                      + COALESCE((SELECT SUM(total_cents) FROM pos_sales WHERE contact_id = c.id AND returned = 0), 0) AS total_invoiced,
                    COALESCE((SELECT SUM(total_cents) FROM invoices WHERE contact_id = c.id AND status IN ('sent', 'overdue')), 0)
                      + COALESCE((SELECT SUM(total_cents - amount_paid_cents) FROM pos_sales WHERE contact_id = c.id AND returned = 0 AND payment_status != 'paid'), 0) AS outstanding
                 FROM contacts c
                 WHERE (?1 IS NULL OR c.kind = ?1 OR (c.kind = 'both' AND ?1 IN ('customer', 'supplier')))
                   AND (?2 IS NULL OR c.status = ?2)
                   AND (?3 IS NULL OR lower(c.name) LIKE ?3 OR lower(c.contact_person) LIKE ?3 OR lower(c.email) LIKE ?3)
                 ORDER BY c.name COLLATE NOCASE ASC",
            )?;

            let rows = stmt.query_map(params![kind, status, q_pattern], map_contact_row)?;
            let mut items = Vec::new();
            for row in rows {
                items.push(row?);
            }
            Ok(items)
        })
        .await?;

    Ok(Json(contacts))
}

async fn get_contact(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Contact>> {
    let contact = state
        .db
        .with_conn(move |conn| fetch_contact_by_id(conn, &id))
        .await?
        .ok_or_else(|| AppError::not_found("Contact not found."))?;
    Ok(Json(contact))
}

#[derive(Debug, Deserialize)]
struct UpsertContactRequest {
    kind: Option<String>,
    name: String,
    contact_person: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    tax_id: Option<String>,
    status: Option<String>,
    notes: Option<String>,
    credit_limit_cents: Option<i64>,
}

async fn create_contact(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertContactRequest>,
) -> AppResult<(StatusCode, Json<Contact>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Contact name is required."));
    }
    let kind = validate_kind(payload.kind.as_deref().unwrap_or("customer"))?;
    let status = validate_status(payload.status.as_deref().unwrap_or("active"))?;
    let credit_limit_cents = payload.credit_limit_cents.unwrap_or(0).max(0);

    let contact = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO contacts (id, kind, name, contact_person, email, phone, address, tax_id, status, notes, credit_limit_cents, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
                params![
                    id,
                    kind,
                    name,
                    payload.contact_person.unwrap_or_default().trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.phone.unwrap_or_default().trim(),
                    payload.address.unwrap_or_default().trim(),
                    payload.tax_id.unwrap_or_default().trim(),
                    status,
                    payload.notes.unwrap_or_default().trim(),
                    credit_limit_cents,
                    now
                ],
            )?;
            fetch_contact_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to fetch created contact"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(contact)))
}

async fn update_contact(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertContactRequest>,
) -> AppResult<Json<Contact>> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Contact name is required."));
    }
    let kind = validate_kind(payload.kind.as_deref().unwrap_or("customer"))?;
    let status = validate_status(payload.status.as_deref().unwrap_or("active"))?;
    let credit_limit_cents = payload.credit_limit_cents.unwrap_or(0).max(0);

    let contact = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            let updated = conn.execute(
                "UPDATE contacts
                 SET kind = ?1, name = ?2, contact_person = ?3, email = ?4, phone = ?5,
                     address = ?6, tax_id = ?7, status = ?8, notes = ?9, credit_limit_cents = ?10,
                     updated_at = ?11
                 WHERE id = ?12",
                params![
                    kind,
                    name,
                    payload.contact_person.unwrap_or_default().trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.phone.unwrap_or_default().trim(),
                    payload.address.unwrap_or_default().trim(),
                    payload.tax_id.unwrap_or_default().trim(),
                    status,
                    payload.notes.unwrap_or_default().trim(),
                    credit_limit_cents,
                    now,
                    id
                ],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Contact not found."));
            }
            fetch_contact_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Contact not found."))
        })
        .await?;

    Ok(Json(contact))
}

async fn delete_contact(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM contacts WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Contact not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub fn fetch_contact_by_id(conn: &Connection, id: &str) -> AppResult<Option<Contact>> {
    let contact = conn
        .query_row(
            "SELECT
                c.id, c.kind, c.name, c.contact_person, c.email, c.phone, c.address, c.tax_id,
                c.status, c.notes, c.credit_limit_cents, c.created_at, c.updated_at,
                COALESCE((SELECT SUM(total_cents) FROM invoices WHERE contact_id = c.id AND status != 'cancelled'), 0)
                  + COALESCE((SELECT SUM(total_cents) FROM pos_sales WHERE contact_id = c.id AND returned = 0), 0) AS total_invoiced,
                COALESCE((SELECT SUM(total_cents) FROM invoices WHERE contact_id = c.id AND status IN ('sent', 'overdue')), 0)
                  + COALESCE((SELECT SUM(total_cents - amount_paid_cents) FROM pos_sales WHERE contact_id = c.id AND returned = 0 AND payment_status != 'paid'), 0) AS outstanding
             FROM contacts c
             WHERE c.id = ?1",
            params![id],
            map_contact_row,
        )
        .optional()?;
    Ok(contact)
}

fn map_contact_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Contact> {
    Ok(Contact {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        contact_person: row.get(3)?,
        email: row.get(4)?,
        phone: row.get(5)?,
        address: row.get(6)?,
        tax_id: row.get(7)?,
        status: row.get(8)?,
        notes: row.get(9)?,
        credit_limit_cents: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
        total_invoiced_cents: row.get(13)?,
        outstanding_cents: row.get(14)?,
    })
}

fn validate_kind(kind: &str) -> AppResult<String> {
    match kind {
        "customer" | "supplier" | "both" => Ok(kind.to_string()),
        _ => Err(AppError::bad_request(
            "Contact kind must be 'customer', 'supplier', or 'both'.",
        )),
    }
}

fn validate_status(status: &str) -> AppResult<String> {
    match status {
        "active" | "lead" | "inactive" => Ok(status.to_string()),
        _ => Err(AppError::bad_request(
            "Contact status must be 'active', 'lead', or 'inactive'.",
        )),
    }
}
