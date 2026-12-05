use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{
    account_to_payment_method, normalize_account, normalize_payment_parts,
    record_split_transactions,
};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/events", post(create_event))
        .route("/events/{id}", delete(delete_event))
        .route("/events/{id}/status", put(update_event_status))
        .route("/events/{id}/tiers", post(create_tier))
        .route("/events/{id}/sell-tickets", post(sell_tickets))
        .route("/tickets/check-in", post(check_in_ticket))
        .route("/events/{id}/expenses", post(create_expense))
}

#[derive(Debug, Clone, Serialize)]
pub struct EvTier {
    pub id: String,
    pub event_id: String,
    pub name: String,
    pub price_cents: i64,
    pub capacity: i64,
    pub sold_count: i64,
    pub remaining: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvEvent {
    pub id: String,
    pub event_code: String,
    pub title: String,
    pub venue: String,
    pub event_date: String,
    pub start_time: String,
    pub capacity: i64,
    pub status: String,
    pub description: String,
    pub tickets_sold: i64,
    pub checked_in_count: i64,
    pub revenue_cents: i64,
    pub expense_cents: i64,
    pub net_profit_cents: i64,
    pub tiers: Vec<EvTier>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvTicket {
    pub id: String,
    pub ticket_code: String,
    pub event_id: String,
    pub event_title: String,
    pub tier_id: String,
    pub tier_name: String,
    pub attendee_name: String,
    pub attendee_phone: String,
    pub attendee_email: String,
    pub quantity: i64,
    pub total_cents: i64,
    pub payment_summary: String,
    pub checked_in: bool,
    pub checked_in_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EvExpense {
    pub id: String,
    pub event_id: String,
    pub event_title: String,
    pub category: String,
    pub vendor_name: String,
    pub description: String,
    pub amount_cents: i64,
    pub account: String,
    pub expense_date: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let tiers = fetch_tiers(conn)?;
            let tickets = fetch_tickets(conn)?;
            let expenses = fetch_expenses(conn)?;
            let events = fetch_events(conn, &tiers, &tickets, &expenses)?;

            let active_events = events
                .iter()
                .filter(|e| matches!(e.status.as_str(), "on_sale" | "live" | "draft"))
                .count();
            let total_tickets_sold: i64 = tickets.iter().map(|t| t.quantity).sum();
            let total_checked_in: i64 = tickets
                .iter()
                .filter(|t| t.checked_in)
                .map(|t| t.quantity)
                .sum();
            let gross_revenue_cents: i64 = tickets.iter().map(|t| t.total_cents).sum();
            let total_expenses_cents: i64 = expenses.iter().map(|e| e.amount_cents).sum();

            Ok(json!({
                "kpis": {
                    "total_events": events.len(),
                    "active_events": active_events,
                    "tickets_sold": total_tickets_sold,
                    "checked_in": total_checked_in,
                    "gross_revenue_cents": gross_revenue_cents,
                    "total_expenses_cents": total_expenses_cents,
                    "net_profit_cents": gross_revenue_cents - total_expenses_cents
                },
                "events": events,
                "tickets": tickets,
                "expenses": expenses
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateEventRequest {
    title: String,
    venue: Option<String>,
    event_date: String,
    start_time: Option<String>,
    capacity: Option<i64>,
    status: Option<String>,
    description: Option<String>,
    default_tier_price_cents: Option<i64>,
}

async fn create_event(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateEventRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Event title is required."));
    }
    let status = validate_event_status(payload.status.as_deref().unwrap_or("on_sale"))?;
    let capacity = payload.capacity.unwrap_or(100).max(1);

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("EVT");
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO ev_events (id, event_code, title, venue, event_date, start_time, capacity, status, description, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
                params![
                    id,
                    code,
                    title,
                    payload.venue.unwrap_or_default().trim(),
                    payload.event_date.trim(),
                    payload.start_time.as_deref().unwrap_or("18:00").trim(),
                    capacity,
                    status,
                    payload.description.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            if let Some(price) = payload.default_tier_price_cents
                && price >= 0
            {
                tx.execute(
                    "INSERT INTO ev_tiers (id, event_id, name, price_cents, capacity, sold_count, created_at)
                     VALUES (?1, ?2, 'General Admission', ?3, ?4, 0, ?5)",
                    params![Uuid::new_v4().to_string(), id, price, capacity, now],
                )?;
            }

            tx.commit()?;
            Ok(json!({ "id": id, "event_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct EventStatusRequest {
    status: String,
}

async fn update_event_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<EventStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = validate_event_status(&payload.status)?;
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE ev_events SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Event not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

async fn delete_event(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM ev_events WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Event not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateTierRequest {
    name: String,
    price_cents: i64,
    capacity: i64,
}

async fn create_tier(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
    Json(payload): Json<CreateTierRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Ticket tier name is required."));
    }
    if payload.capacity <= 0 {
        return Err(AppError::bad_request("Tier capacity must be greater than zero."));
    }
    let id = state
        .db
        .with_conn(move |conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM ev_events WHERE id = ?1)",
                params![event_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(AppError::not_found("Event not found."));
            }
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO ev_tiers (id, event_id, name, price_cents, capacity, sold_count, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                params![
                    id,
                    event_id,
                    name,
                    payload.price_cents.max(0),
                    payload.capacity,
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Debug, Deserialize)]
struct SellTicketsRequest {
    tier_id: String,
    attendee_name: String,
    attendee_phone: Option<String>,
    attendee_email: Option<String>,
    quantity: i64,
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

async fn sell_tickets(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
    Json(payload): Json<SellTicketsRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let attendee_name = payload.attendee_name.trim().to_string();
    if attendee_name.is_empty() {
        return Err(AppError::bad_request("Attendee name is required."));
    }
    if payload.quantity <= 0 {
        return Err(AppError::bad_request("Ticket quantity must be at least 1."));
    }
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let event: Option<(String, String, i64, String)> = tx
                .query_row(
                    "SELECT event_code, title, capacity, status FROM ev_events WHERE id = ?1",
                    params![event_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let (_, event_title, event_cap, status) =
                event.ok_or_else(|| AppError::not_found("Event not found."))?;
            if status == "cancelled" || status == "completed" {
                return Err(AppError::bad_request(
                    "Ticket sales are closed for this event.",
                ));
            }

            let tier: Option<(String, i64, i64, i64)> = tx
                .query_row(
                    "SELECT name, price_cents, capacity, sold_count FROM ev_tiers WHERE id = ?1 AND event_id = ?2",
                    params![payload.tier_id, event_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let (tier_name, price_cents, tier_cap, tier_sold) =
                tier.ok_or_else(|| AppError::not_found("Ticket tier not found for this event."))?;
            if tier_sold + payload.quantity > tier_cap {
                return Err(AppError::bad_request(format!(
                    "Only {} ticket(s) remaining in {tier_name} tier.",
                    (tier_cap - tier_sold).max(0)
                )));
            }
            let event_sold: i64 = tx.query_row(
                "SELECT COALESCE(SUM(quantity), 0) FROM ev_tickets WHERE event_id = ?1",
                params![event_id],
                |r| r.get(0),
            )?;
            if event_sold + payload.quantity > event_cap {
                return Err(AppError::bad_request(
                    "Order exceeds remaining overall venue capacity.",
                ));
            }

            let total_cents = price_cents * payload.quantity;
            let (parts, summary, _) = normalize_payment_parts(
                &payload.payments,
                if total_cents > 0 {
                    Some(total_cents)
                } else {
                    None
                },
            )?;

            let id = Uuid::new_v4().to_string();
            let ticket_code = super::gen_code("BZY-EVT");
            let now = Utc::now().to_rfc3339();
            let payments_json = serde_json::to_string(&parts).unwrap_or_else(|_| "[]".to_string());

            tx.execute(
                "UPDATE ev_tiers SET sold_count = sold_count + ?1 WHERE id = ?2",
                params![payload.quantity, payload.tier_id],
            )?;
            tx.execute(
                "INSERT INTO ev_tickets (id, ticket_code, event_id, event_title, tier_id, tier_name,
                    attendee_name, attendee_phone, attendee_email, quantity, total_cents,
                    payment_summary, payments_json, checked_in, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, ?14)",
                params![
                    id,
                    ticket_code,
                    event_id,
                    event_title,
                    payload.tier_id,
                    tier_name,
                    attendee_name,
                    payload.attendee_phone.unwrap_or_default().trim(),
                    payload.attendee_email.unwrap_or_default().trim(),
                    payload.quantity,
                    total_cents,
                    summary,
                    payments_json,
                    now
                ],
            )?;

            if total_cents > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "events",
                    "Event Ticket Sales",
                    &format!("{event_title} — {tier_name} x{} ({attendee_name})", payload.quantity),
                    &today,
                    &ticket_code,
                    None,
                    &parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            Ok(json!({
                "id": id,
                "ticket_code": ticket_code,
                "event_title": event_title,
                "tier_name": tier_name,
                "attendee_name": attendee_name,
                "quantity": payload.quantity,
                "total_cents": total_cents,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct CheckInRequest {
    ticket_code: String,
}

async fn check_in_ticket(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CheckInRequest>,
) -> AppResult<Json<Value>> {
    let code = payload.ticket_code.trim().to_uppercase();
    if code.is_empty() {
        return Err(AppError::bad_request("Ticket code is required."));
    }
    let res = state
        .db
        .with_conn(move |conn| {
            let row: Option<(String, String, String, String, i64, i64)> = conn
                .query_row(
                    "SELECT id, event_title, tier_name, attendee_name, quantity, checked_in
                     FROM ev_tickets WHERE upper(ticket_code) = ?1 OR id = ?1",
                    params![code],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let (id, event_title, tier_name, attendee_name, qty, checked_in) =
                row.ok_or_else(|| AppError::not_found("Ticket code not found."))?;
            if checked_in != 0 {
                return Err(AppError::bad_request(format!(
                    "Ticket for {attendee_name} has already been checked in!"
                )));
            }
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE ev_tickets SET checked_in = 1, checked_in_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;
            Ok(json!({
                "checked_in": true,
                "event_title": event_title,
                "tier_name": tier_name,
                "attendee_name": attendee_name,
                "quantity": qty
            }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct CreateEventExpenseRequest {
    category: Option<String>,
    vendor_name: Option<String>,
    description: String,
    amount_cents: i64,
    account: Option<String>,
    expense_date: Option<String>,
}

async fn create_expense(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
    Json(payload): Json<CreateEventExpenseRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let description = payload.description.trim().to_string();
    if description.is_empty() {
        return Err(AppError::bad_request("Expense description is required."));
    }
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request("Expense amount must be greater than zero."));
    }
    let account = normalize_account(payload.account.as_deref().unwrap_or("Bank"))?;
    let category = payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Event Vendor")
        .to_string();
    let expense_date = payload
        .expense_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let ev: Option<(String, String)> = tx
                .query_row(
                    "SELECT event_code, title FROM ev_events WHERE id = ?1",
                    params![event_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (ev_code, ev_title) = ev.ok_or_else(|| AppError::not_found("Event not found."))?;
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO ev_expenses (id, event_id, category, vendor_name, description, amount_cents, account, expense_date, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    event_id,
                    category,
                    payload.vendor_name.unwrap_or_default().trim(),
                    description,
                    payload.amount_cents,
                    account,
                    expense_date,
                    user.id,
                    now
                ],
            )?;
            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                    payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                    tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'expense', ?2, ?3, ?4, ?5, ?6, ?7, 'events', '', ?8, NULL, NULL, 1, '', ?9, ?10, ?10)",
                params![
                    Uuid::new_v4().to_string(),
                    category,
                    format!("{ev_title}: {description}"),
                    payload.amount_cents,
                    expense_date,
                    account_to_payment_method(&account),
                    account,
                    ev_code,
                    user.id,
                    now
                ],
            )?;
            tx.commit()?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

fn fetch_tiers(conn: &Connection) -> AppResult<Vec<EvTier>> {
    let mut stmt = conn.prepare(
        "SELECT id, event_id, name, price_cents, capacity, sold_count FROM ev_tiers ORDER BY price_cents ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let cap: i64 = r.get(4)?;
        let sold: i64 = r.get(5)?;
        Ok(EvTier {
            id: r.get(0)?,
            event_id: r.get(1)?,
            name: r.get(2)?,
            price_cents: r.get(3)?,
            capacity: cap,
            sold_count: sold,
            remaining: (cap - sold).max(0),
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_tickets(conn: &Connection) -> AppResult<Vec<EvTicket>> {
    let mut stmt = conn.prepare(
        "SELECT id, ticket_code, event_id, event_title, tier_id, tier_name, attendee_name,
                attendee_phone, attendee_email, quantity, total_cents, payment_summary,
                checked_in, checked_in_at, created_at
         FROM ev_tickets ORDER BY created_at DESC LIMIT 200",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(EvTicket {
            id: r.get(0)?,
            ticket_code: r.get(1)?,
            event_id: r.get(2)?,
            event_title: r.get(3)?,
            tier_id: r.get(4)?,
            tier_name: r.get(5)?,
            attendee_name: r.get(6)?,
            attendee_phone: r.get(7)?,
            attendee_email: r.get(8)?,
            quantity: r.get(9)?,
            total_cents: r.get(10)?,
            payment_summary: r.get(11)?,
            checked_in: r.get::<_, i64>(12)? != 0,
            checked_in_at: r.get(13)?,
            created_at: r.get(14)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_expenses(conn: &Connection) -> AppResult<Vec<EvExpense>> {
    let mut stmt = conn.prepare(
        "SELECT x.id, x.event_id, e.title, x.category, x.vendor_name, x.description, x.amount_cents, x.account, x.expense_date
         FROM ev_expenses x
         JOIN ev_events e ON e.id = x.event_id
         ORDER BY x.expense_date DESC, x.created_at DESC LIMIT 120",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(EvExpense {
            id: r.get(0)?,
            event_id: r.get(1)?,
            event_title: r.get(2)?,
            category: r.get(3)?,
            vendor_name: r.get(4)?,
            description: r.get(5)?,
            amount_cents: r.get(6)?,
            account: r.get(7)?,
            expense_date: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_events(
    conn: &Connection,
    tiers: &[EvTier],
    tickets: &[EvTicket],
    expenses: &[EvExpense],
) -> AppResult<Vec<EvEvent>> {
    let mut stmt = conn.prepare(
        "SELECT id, event_code, title, venue, event_date, start_time, capacity, status, description
         FROM ev_events ORDER BY event_date ASC, created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        let ev_tiers: Vec<EvTier> = tiers.iter().filter(|t| t.event_id == id).cloned().collect();
        let ev_tickets: Vec<&EvTicket> = tickets.iter().filter(|t| t.event_id == id).collect();
        let tickets_sold: i64 = ev_tickets.iter().map(|t| t.quantity).sum();
        let checked_in_count: i64 = ev_tickets
            .iter()
            .filter(|t| t.checked_in)
            .map(|t| t.quantity)
            .sum();
        let revenue_cents: i64 = ev_tickets.iter().map(|t| t.total_cents).sum();
        let expense_cents: i64 = expenses
            .iter()
            .filter(|x| x.event_id == id)
            .map(|x| x.amount_cents)
            .sum();

        Ok(EvEvent {
            id,
            event_code: r.get(1)?,
            title: r.get(2)?,
            venue: r.get(3)?,
            event_date: r.get(4)?,
            start_time: r.get(5)?,
            capacity: r.get(6)?,
            status: r.get(7)?,
            description: r.get(8)?,
            tickets_sold,
            checked_in_count,
            revenue_cents,
            expense_cents,
            net_profit_cents: revenue_cents - expense_cents,
            tiers: ev_tiers,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn validate_event_status(s: &str) -> AppResult<String> {
    match s.trim() {
        "draft" | "on_sale" | "live" | "completed" | "cancelled" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Event status must be draft, on_sale, live, completed, or cancelled.",
        )),
    }
}
