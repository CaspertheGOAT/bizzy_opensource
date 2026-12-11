use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::{Invoice, InvoiceItem};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_invoices).post(create_invoice))
        .route(
            "/{id}",
            get(get_invoice).put(update_invoice).delete(delete_invoice),
        )
        .route("/{id}/status", post(change_invoice_status))
}

#[derive(Debug, Deserialize)]
struct InvoiceFilter {
    status: Option<String>,
    contact_id: Option<String>,
    q: Option<String>,
}

async fn list_invoices(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<InvoiceFilter>,
) -> AppResult<Json<Vec<Invoice>>> {
    let invoices = state
        .db
        .with_conn(move |conn| {
            sync_overdue_invoices(conn)?;

            let status = filter
                .status
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let contact_id = filter
                .contact_id
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let q_pattern = filter
                .q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!("%{}%", s.to_lowercase()));

            let mut stmt = conn.prepare(
                "SELECT id, invoice_number, contact_id, contact_name_snapshot, status,
                        issue_date, due_date, paid_date, subtotal_cents, discount_cents,
                        tax_rate, tax_cents, total_cents, notes, created_at, updated_at
                 FROM invoices
                 WHERE (?1 IS NULL OR status = ?1)
                   AND (?2 IS NULL OR contact_id = ?2)
                   AND (?3 IS NULL OR lower(invoice_number) LIKE ?3 OR lower(contact_name_snapshot) LIKE ?3)
                 ORDER BY issue_date DESC, created_at DESC",
            )?;

            let rows = stmt.query_map(params![status, contact_id, q_pattern], map_invoice_header)?;
            let mut invoices = Vec::new();
            for row in rows {
                let mut inv = row?;
                inv.items = fetch_invoice_items(conn, &inv.id)?;
                invoices.push(inv);
            }
            Ok(invoices)
        })
        .await?;

    Ok(Json(invoices))
}

async fn get_invoice(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Invoice>> {
    let invoice = state
        .db
        .with_conn(move |conn| {
            sync_overdue_invoices(conn)?;
            fetch_invoice_by_id(conn, &id)
        })
        .await?
        .ok_or_else(|| AppError::not_found("Invoice not found."))?;
    Ok(Json(invoice))
}

#[derive(Debug, Deserialize)]
struct InvoiceLineInput {
    product_id: Option<String>,
    description: String,
    quantity: f64,
    unit_price_cents: i64,
}

#[derive(Debug, Deserialize)]
struct UpsertInvoiceRequest {
    invoice_number: Option<String>,
    contact_id: Option<String>,
    contact_name: Option<String>,
    status: Option<String>,
    issue_date: String,
    due_date: String,
    paid_date: Option<String>,
    discount_cents: Option<i64>,
    tax_rate: Option<f64>,
    notes: Option<String>,
    items: Vec<InvoiceLineInput>,
}

async fn create_invoice(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertInvoiceRequest>,
) -> AppResult<(StatusCode, Json<Invoice>)> {
    validate_invoice_payload(&payload)?;
    let status = validate_status(payload.status.as_deref().unwrap_or("draft"))?;

    let invoice = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let now = Utc::now().to_rfc3339();
            let id = Uuid::new_v4().to_string();

            let invoice_number = match payload
                .invoice_number
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                Some(num) => num.to_uppercase(),
                None => next_invoice_number(&tx)?,
            };

            let contact_id = payload
                .contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);

            let contact_name = resolve_contact_name(
                &tx,
                contact_id.as_deref(),
                payload.contact_name.as_deref(),
            )?;

            let tax_rate = match payload.tax_rate {
                Some(r) => r.clamp(0.0, 100.0),
                None => tx.query_row(
                    "SELECT default_tax_rate FROM settings WHERE id = 1",
                    [],
                    |r| r.get::<_, f64>(0),
                )?,
            };

            let (subtotal_cents, discount_cents, tax_cents, total_cents, computed_items) =
                compute_totals(&payload.items, payload.discount_cents.unwrap_or(0), tax_rate);

            let paid_date = if status == "paid" {
                Some(resolve_paid_date(payload.paid_date.as_deref())?)
            } else {
                None
            };

            tx.execute(
                "INSERT INTO invoices (id, invoice_number, contact_id, contact_name_snapshot, status,
                    issue_date, due_date, paid_date, subtotal_cents, discount_cents, tax_rate, tax_cents,
                    total_cents, notes, stock_deducted, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, 0, ?15, ?16, ?16)",
                params![
                    id,
                    invoice_number,
                    contact_id,
                    contact_name,
                    status,
                    payload.issue_date,
                    payload.due_date,
                    paid_date,
                    subtotal_cents,
                    discount_cents,
                    tax_rate,
                    tax_cents,
                    total_cents,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            insert_invoice_items(&tx, &id, &computed_items)?;

            if status == "paid" {
                sync_paid_side_effects(
                    &tx,
                    &id,
                    &invoice_number,
                    contact_id.as_deref(),
                    &contact_name,
                    total_cents,
                    paid_date.as_deref().unwrap_or(&payload.issue_date),
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            sync_overdue_invoices(conn)?;
            fetch_invoice_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load created invoice"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(invoice)))
}

async fn update_invoice(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertInvoiceRequest>,
) -> AppResult<Json<Invoice>> {
    validate_invoice_payload(&payload)?;

    let invoice = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_invoice_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Invoice not found."))?;

            let status = match payload.status.as_deref() {
                Some(s) => validate_status(s)?,
                None => existing.status.clone(),
            };

            let invoice_number = payload
                .invoice_number
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_uppercase)
                .unwrap_or_else(|| existing.invoice_number.clone());

            let contact_id = payload
                .contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);

            let contact_name =
                resolve_contact_name(&tx, contact_id.as_deref(), payload.contact_name.as_deref())?;

            let tax_rate = payload
                .tax_rate
                .unwrap_or(existing.tax_rate)
                .clamp(0.0, 100.0);
            let (subtotal_cents, discount_cents, tax_cents, total_cents, computed_items) =
                compute_totals(
                    &payload.items,
                    payload.discount_cents.unwrap_or(0),
                    tax_rate,
                );

            let paid_date = if status == "paid" {
                Some(resolve_paid_date(
                    payload
                        .paid_date
                        .as_deref()
                        .or(existing.paid_date.as_deref()),
                )?)
            } else {
                None
            };

            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE invoices
                 SET invoice_number = ?1, contact_id = ?2, contact_name_snapshot = ?3, status = ?4,
                     issue_date = ?5, due_date = ?6, paid_date = ?7, subtotal_cents = ?8,
                     discount_cents = ?9, tax_rate = ?10, tax_cents = ?11, total_cents = ?12,
                     notes = ?13, updated_at = ?14
                 WHERE id = ?15",
                params![
                    invoice_number,
                    contact_id,
                    contact_name,
                    status,
                    payload.issue_date,
                    payload.due_date,
                    paid_date,
                    subtotal_cents,
                    discount_cents,
                    tax_rate,
                    tax_cents,
                    total_cents,
                    payload.notes.unwrap_or_default().trim(),
                    now,
                    id
                ],
            )?;

            tx.execute(
                "DELETE FROM invoice_items WHERE invoice_id = ?1",
                params![id],
            )?;
            insert_invoice_items(&tx, &id, &computed_items)?;

            if status == "paid" {
                sync_paid_side_effects(
                    &tx,
                    &id,
                    &invoice_number,
                    contact_id.as_deref(),
                    &contact_name,
                    total_cents,
                    paid_date.as_deref().unwrap_or(&payload.issue_date),
                    Some(&user.id),
                )?;
            } else {
                tx.execute(
                    "DELETE FROM transactions WHERE invoice_id = ?1",
                    params![id],
                )?;
                if status == "cancelled" {
                    restore_stock_if_deducted(&tx, &id)?;
                }
            }

            tx.commit()?;
            sync_overdue_invoices(conn)?;
            fetch_invoice_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Invoice not found."))
        })
        .await?;

    Ok(Json(invoice))
}

#[derive(Debug, Deserialize)]
struct ChangeStatusRequest {
    status: String,
    paid_date: Option<String>,
}

async fn change_invoice_status(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ChangeStatusRequest>,
) -> AppResult<Json<Invoice>> {
    let new_status = validate_status(&payload.status)?;
    let paid_date_input = payload.paid_date;

    let invoice = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_invoice_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Invoice not found."))?;

            let now = Utc::now().to_rfc3339();
            let paid_date = if new_status == "paid" {
                Some(resolve_paid_date(paid_date_input.as_deref())?)
            } else {
                None
            };

            tx.execute(
                "UPDATE invoices SET status = ?1, paid_date = ?2, updated_at = ?3 WHERE id = ?4",
                params![new_status, paid_date, now, id],
            )?;

            if new_status == "paid" {
                sync_paid_side_effects(
                    &tx,
                    &id,
                    &existing.invoice_number,
                    existing.contact_id.as_deref(),
                    &existing.contact_name,
                    existing.total_cents,
                    paid_date.as_deref().unwrap_or(&existing.issue_date),
                    Some(&user.id),
                )?;
            } else {
                tx.execute(
                    "DELETE FROM transactions WHERE invoice_id = ?1",
                    params![id],
                )?;
                if new_status == "cancelled" {
                    restore_stock_if_deducted(&tx, &id)?;
                }
            }

            tx.commit()?;
            sync_overdue_invoices(conn)?;
            fetch_invoice_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Invoice not found."))
        })
        .await?;

    Ok(Json(invoice))
}

async fn delete_invoice(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "DELETE FROM transactions WHERE invoice_id = ?1",
                params![id],
            )?;
            let deleted = tx.execute("DELETE FROM invoices WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Invoice not found."));
            }
            tx.commit()?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub fn sync_overdue_invoices(conn: &Connection) -> AppResult<()> {
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE invoices
         SET status = 'overdue', updated_at = ?1
         WHERE status = 'sent' AND due_date < ?2",
        params![now, today],
    )?;
    Ok(())
}

pub fn fetch_overdue_and_due_soon(conn: &Connection, limit: i64) -> AppResult<Vec<Invoice>> {
    let mut stmt = conn.prepare(
        "SELECT id, invoice_number, contact_id, contact_name_snapshot, status,
                issue_date, due_date, paid_date, subtotal_cents, discount_cents,
                tax_rate, tax_cents, total_cents, notes, created_at, updated_at
         FROM invoices
         WHERE status IN ('overdue', 'sent')
         ORDER BY CASE WHEN status = 'overdue' THEN 0 ELSE 1 END ASC, due_date ASC
         LIMIT ?1",
    )?;

    let rows = stmt.query_map(params![limit], map_invoice_header)?;
    let mut invoices = Vec::new();
    for r in rows {
        let mut inv = r?;
        inv.items = fetch_invoice_items(conn, &inv.id)?;
        invoices.push(inv);
    }
    Ok(invoices)
}

#[allow(clippy::too_many_arguments)]
fn sync_paid_side_effects(
    conn: &Connection,
    invoice_id: &str,
    invoice_number: &str,
    contact_id: Option<&str>,
    contact_name: &str,
    total_cents: i64,
    paid_date: &str,
    user_id: Option<&str>,
) -> AppResult<()> {
    let _ = sync_paid_side_effects_with_account(
        conn,
        invoice_id,
        invoice_number,
        contact_id,
        contact_name,
        total_cents,
        paid_date,
        "Bank",
        "bank_transfer",
        "",
        invoice_number,
        "Auto-recorded from invoice payment",
        user_id,
    )?;
    Ok(())
}

/// Marks an invoice as paid and records/updates its linked income transaction on the specified
/// money account (`Mpesa` or `Bank`), deducting physical stock once. Returns the transaction ID.
#[allow(clippy::too_many_arguments)]
pub fn settle_invoice_from_gateway(
    conn: &Connection,
    invoice_id: &str,
    paid_date: &str,
    account: &str,
    payment_method: &str,
    mpesa_code: &str,
    reference: &str,
    notes: &str,
    user_id: Option<&str>,
) -> AppResult<Option<String>> {
    let Some(existing) = fetch_invoice_by_id(conn, invoice_id)? else {
        return Ok(None);
    };
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE invoices SET status = 'paid', paid_date = ?1, updated_at = ?2 WHERE id = ?3",
        params![paid_date, now, invoice_id],
    )?;
    let tx_id = sync_paid_side_effects_with_account(
        conn,
        invoice_id,
        &existing.invoice_number,
        existing.contact_id.as_deref(),
        &existing.contact_name,
        existing.total_cents,
        paid_date,
        account,
        payment_method,
        mpesa_code,
        reference,
        notes,
        user_id,
    )?;
    Ok(Some(tx_id))
}

#[allow(clippy::too_many_arguments)]
fn sync_paid_side_effects_with_account(
    conn: &Connection,
    invoice_id: &str,
    invoice_number: &str,
    contact_id: Option<&str>,
    contact_name: &str,
    total_cents: i64,
    paid_date: &str,
    account: &str,
    payment_method: &str,
    mpesa_code: &str,
    reference: &str,
    notes: &str,
    user_id: Option<&str>,
) -> AppResult<String> {
    let now = Utc::now().to_rfc3339();
    let description = if contact_name.is_empty() {
        format!("Payment for {invoice_number}")
    } else {
        format!("Payment for {invoice_number} ({contact_name})")
    };

    let existing_tx_id: Option<String> = conn
        .query_row(
            "SELECT id FROM transactions WHERE invoice_id = ?1",
            params![invoice_id],
            |r| r.get(0),
        )
        .optional()?;

    let tx_id = if let Some(tx_id) = existing_tx_id {
        conn.execute(
            "UPDATE transactions
             SET description = ?1, amount_cents = ?2, tx_date = ?3, reference = ?4,
                 contact_id = ?5, account = ?6, payment_method = ?7, mpesa_code = ?8,
                 notes = ?9, updated_at = ?10
             WHERE id = ?11",
            params![
                description,
                total_cents,
                paid_date,
                reference,
                contact_id,
                account,
                payment_method,
                mpesa_code,
                notes,
                now,
                tx_id
            ],
        )?;
        tx_id
    } else {
        let new_id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                tax_deductible, notes, created_by, created_at, updated_at)
             VALUES (?1, 'income', 'Invoice Payment', ?2, ?3, ?4, ?5, ?6, 'general', ?7, ?8, ?9, ?10, 0,
                ?11, ?12, ?13, ?13)",
            params![
                new_id,
                description,
                total_cents,
                paid_date,
                payment_method,
                account,
                mpesa_code,
                reference,
                contact_id,
                invoice_id,
                notes,
                user_id,
                now
            ],
        )?;
        new_id
    };

    // Deduct stock once for physical product items
    let stock_deducted: i64 = conn.query_row(
        "SELECT stock_deducted FROM invoices WHERE id = ?1",
        params![invoice_id],
        |r| r.get(0),
    )?;

    if stock_deducted == 0 {
        let items = fetch_invoice_items(conn, invoice_id)?;
        for item in items {
            if let Some(prod_id) = item.product_id {
                let qty_delta = item.quantity.round().max(0.0) as i64;
                conn.execute(
                    "UPDATE products
                     SET stock_qty = MAX(0, stock_qty - ?1), updated_at = ?2
                     WHERE id = ?3 AND kind = 'product'",
                    params![qty_delta, now, prod_id],
                )?;
            }
        }
        conn.execute(
            "UPDATE invoices SET stock_deducted = 1 WHERE id = ?1",
            params![invoice_id],
        )?;
    }

    Ok(tx_id)
}

fn restore_stock_if_deducted(conn: &Connection, invoice_id: &str) -> AppResult<()> {
    let stock_deducted: i64 = conn.query_row(
        "SELECT stock_deducted FROM invoices WHERE id = ?1",
        params![invoice_id],
        |r| r.get(0),
    )?;
    if stock_deducted == 1 {
        let now = Utc::now().to_rfc3339();
        let items = fetch_invoice_items(conn, invoice_id)?;
        for item in items {
            if let Some(prod_id) = item.product_id {
                let qty_delta = item.quantity.round().max(0.0) as i64;
                conn.execute(
                    "UPDATE products
                     SET stock_qty = stock_qty + ?1, updated_at = ?2
                     WHERE id = ?3 AND kind = 'product'",
                    params![qty_delta, now, prod_id],
                )?;
            }
        }
        conn.execute(
            "UPDATE invoices SET stock_deducted = 0 WHERE id = ?1",
            params![invoice_id],
        )?;
    }
    Ok(())
}

struct ComputedItem {
    product_id: Option<String>,
    description: String,
    quantity: f64,
    unit_price_cents: i64,
    line_total_cents: i64,
}

fn compute_totals(
    items: &[InvoiceLineInput],
    discount_cents: i64,
    tax_rate: f64,
) -> (i64, i64, i64, i64, Vec<ComputedItem>) {
    let mut subtotal_cents: i64 = 0;
    let mut computed = Vec::with_capacity(items.len());

    for item in items {
        let qty = item.quantity.max(0.01);
        let unit = item.unit_price_cents.max(0);
        let line_total = (unit as f64 * qty).round() as i64;
        subtotal_cents += line_total;
        computed.push(ComputedItem {
            product_id: item
                .product_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            description: item.description.trim().to_string(),
            quantity: qty,
            unit_price_cents: unit,
            line_total_cents: line_total,
        });
    }

    let discount = discount_cents.clamp(0, subtotal_cents);
    let taxable = (subtotal_cents - discount).max(0);
    let tax_cents = (taxable as f64 * (tax_rate / 100.0)).round() as i64;
    let total_cents = taxable + tax_cents;

    (subtotal_cents, discount, tax_cents, total_cents, computed)
}

fn insert_invoice_items(
    conn: &Connection,
    invoice_id: &str,
    items: &[ComputedItem],
) -> AppResult<()> {
    for (idx, item) in items.iter().enumerate() {
        conn.execute(
            "INSERT INTO invoice_items (id, invoice_id, product_id, description, quantity, unit_price_cents, line_total_cents, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                Uuid::new_v4().to_string(),
                invoice_id,
                item.product_id,
                item.description,
                item.quantity,
                item.unit_price_cents,
                item.line_total_cents,
                idx as i64
            ],
        )?;
    }
    Ok(())
}

fn resolve_contact_name(
    conn: &Connection,
    contact_id: Option<&str>,
    fallback: Option<&str>,
) -> AppResult<String> {
    if let Some(cid) = contact_id
        && let Some(name) = conn
            .query_row(
                "SELECT name FROM contacts WHERE id = ?1",
                params![cid],
                |r| r.get::<_, String>(0),
            )
            .optional()?
    {
        return Ok(name);
    }
    Ok(fallback.unwrap_or("Walk-in Customer").trim().to_string())
}

fn next_invoice_number(conn: &Connection) -> AppResult<String> {
    let prefix: String = conn.query_row(
        "SELECT invoice_prefix FROM settings WHERE id = 1",
        [],
        |r| r.get(0),
    )?;
    let prefix = if prefix.trim().is_empty() {
        "INV".to_string()
    } else {
        prefix.trim().to_uppercase()
    };
    let year = Utc::now().year();
    let base = format!("{prefix}-{year}-");
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))?;
    let mut seq = count + 1001;
    loop {
        let candidate = format!("{base}{seq:04}");
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM invoices WHERE invoice_number = ?1)",
            params![candidate],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(candidate);
        }
        seq += 1;
    }
}

fn fetch_invoice_by_id(conn: &Connection, id: &str) -> AppResult<Option<Invoice>> {
    let header = conn
        .query_row(
            "SELECT id, invoice_number, contact_id, contact_name_snapshot, status,
                    issue_date, due_date, paid_date, subtotal_cents, discount_cents,
                    tax_rate, tax_cents, total_cents, notes, created_at, updated_at
             FROM invoices
             WHERE id = ?1",
            params![id],
            map_invoice_header,
        )
        .optional()?;

    match header {
        Some(mut inv) => {
            inv.items = fetch_invoice_items(conn, &inv.id)?;
            Ok(Some(inv))
        }
        None => Ok(None),
    }
}

fn fetch_invoice_items(conn: &Connection, invoice_id: &str) -> AppResult<Vec<InvoiceItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, invoice_id, product_id, description, quantity, unit_price_cents, line_total_cents, sort_order
         FROM invoice_items
         WHERE invoice_id = ?1
         ORDER BY sort_order ASC",
    )?;

    let rows = stmt.query_map(params![invoice_id], |r| {
        Ok(InvoiceItem {
            id: r.get(0)?,
            invoice_id: r.get(1)?,
            product_id: r.get(2)?,
            description: r.get(3)?,
            quantity: r.get(4)?,
            unit_price_cents: r.get(5)?,
            line_total_cents: r.get(6)?,
            sort_order: r.get(7)?,
        })
    })?;

    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

fn map_invoice_header(row: &rusqlite::Row<'_>) -> rusqlite::Result<Invoice> {
    Ok(Invoice {
        id: row.get(0)?,
        invoice_number: row.get(1)?,
        contact_id: row.get(2)?,
        contact_name: row.get(3)?,
        status: row.get(4)?,
        issue_date: row.get(5)?,
        due_date: row.get(6)?,
        paid_date: row.get(7)?,
        subtotal_cents: row.get(8)?,
        discount_cents: row.get(9)?,
        tax_rate: row.get(10)?,
        tax_cents: row.get(11)?,
        total_cents: row.get(12)?,
        notes: row.get(13)?,
        items: Vec::new(),
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

fn validate_invoice_payload(payload: &UpsertInvoiceRequest) -> AppResult<()> {
    validate_date(&payload.issue_date, "issue_date")?;
    validate_date(&payload.due_date, "due_date")?;
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "An invoice must contain at least one line item.",
        ));
    }
    for item in &payload.items {
        if item.description.trim().is_empty() {
            return Err(AppError::bad_request(
                "Each invoice line item must have a description.",
            ));
        }
        if item.quantity <= 0.0 || !item.quantity.is_finite() {
            return Err(AppError::bad_request(
                "Line item quantity must be greater than zero.",
            ));
        }
        if item.unit_price_cents < 0 {
            return Err(AppError::bad_request(
                "Line item unit price cannot be negative.",
            ));
        }
    }
    Ok(())
}

fn resolve_paid_date(date: Option<&str>) -> AppResult<String> {
    match date.map(str::trim).filter(|s| !s.is_empty()) {
        Some(d) => {
            validate_date(d, "paid_date")?;
            Ok(d.to_string())
        }
        None => Ok(Utc::now().date_naive().format("%Y-%m-%d").to_string()),
    }
}

fn validate_date(s: &str, field: &str) -> AppResult<()> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| AppError::bad_request(format!("Invalid {field}; expected YYYY-MM-DD.")))
}

fn validate_status(status: &str) -> AppResult<String> {
    match status {
        "draft" | "sent" | "paid" | "overdue" | "cancelled" => Ok(status.to_string()),
        _ => Err(AppError::bad_request(
            "Status must be one of: draft, sent, paid, overdue, cancelled.",
        )),
    }
}
