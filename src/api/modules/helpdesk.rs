use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/tickets", post(create_ticket))
        .route("/tickets/{id}", put(update_ticket).delete(delete_ticket))
        .route("/tickets/{id}/comments", post(add_comment))
        .route("/tickets/{id}/charge", post(charge_ticket))
}

#[derive(Debug, Clone, Serialize)]
pub struct HdComment {
    pub id: String,
    pub ticket_id: String,
    pub author_name: String,
    pub is_internal: bool,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HdTicket {
    pub id: String,
    pub ticket_code: String,
    pub subject: String,
    pub description: String,
    pub contact_id: Option<String>,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: String,
    pub category: String,
    pub priority: String,
    pub status: String,
    pub assignee_name: String,
    pub sla_due_at: Option<String>,
    pub sla_breached: bool,
    pub billable_cents: i64,
    pub amount_paid_cents: i64,
    pub payment_status: String,
    pub resolved_at: Option<String>,
    pub created_at: String,
    pub comments: Vec<HdComment>,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let tickets = fetch_tickets(conn)?;

            let open_count = tickets
                .iter()
                .filter(|t| matches!(t.status.as_str(), "open" | "in_progress" | "waiting"))
                .count();
            let urgent_count = tickets
                .iter()
                .filter(|t| {
                    matches!(t.status.as_str(), "open" | "in_progress" | "waiting")
                        && (t.priority == "urgent" || t.priority == "high")
                })
                .count();
            let sla_breached = tickets.iter().filter(|t| t.sla_breached).count();
            let resolved_count = tickets
                .iter()
                .filter(|t| t.status == "resolved" || t.status == "closed")
                .count();
            let billable_unpaid_cents: i64 = tickets
                .iter()
                .filter(|t| t.payment_status == "unpaid")
                .map(|t| (t.billable_cents - t.amount_paid_cents).max(0))
                .sum();
            let support_revenue_cents: i64 = tickets.iter().map(|t| t.amount_paid_cents).sum();

            Ok(json!({
                "kpis": {
                    "total_tickets": tickets.len(),
                    "open_tickets": open_count,
                    "urgent_high": urgent_count,
                    "sla_breached": sla_breached,
                    "resolved_tickets": resolved_count,
                    "billable_unpaid_cents": billable_unpaid_cents,
                    "support_revenue_cents": support_revenue_cents
                },
                "tickets": tickets
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateTicketRequest {
    subject: String,
    description: Option<String>,
    contact_id: Option<String>,
    customer_name: Option<String>,
    customer_phone: Option<String>,
    customer_email: Option<String>,
    category: Option<String>,
    priority: Option<String>,
    assignee_name: Option<String>,
    billable_cents: Option<i64>,
}

async fn create_ticket(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateTicketRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let subject = payload.subject.trim().to_string();
    if subject.is_empty() {
        return Err(AppError::bad_request("Ticket subject is required."));
    }
    let priority = validate_priority(payload.priority.as_deref().unwrap_or("medium"))?;
    let sla_hours = match priority.as_str() {
        "urgent" => 4,
        "high" => 12,
        "medium" => 24,
        _ => 72,
    };
    let sla_due_at = (Utc::now() + Duration::hours(sla_hours)).to_rfc3339();
    let billable_cents = payload.billable_cents.unwrap_or(0).max(0);
    let payment_status = if billable_cents > 0 { "unpaid" } else { "none" };
    let assignee = payload
        .assignee_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();

    let res = state
        .db
        .with_conn(move |conn| {
            let contact_id = payload
                .contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let customer_name = if let Some(ref cid) = contact_id {
                conn.query_row("SELECT name FROM contacts WHERE id = ?1", params![cid], |r| {
                    r.get::<_, String>(0)
                })
                .optional()?
                .unwrap_or_else(|| {
                    payload
                        .customer_name
                        .clone()
                        .unwrap_or_else(|| "Walk-in Customer".to_string())
                })
            } else {
                payload
                    .customer_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Walk-in Customer")
                    .to_string()
            };

            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("TKT");
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO hd_tickets (id, ticket_code, subject, description, contact_id, customer_name,
                    customer_phone, customer_email, category, priority, status, assignee_name,
                    sla_due_at, billable_cents, amount_paid_cents, payment_status, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'open', ?11, ?12, ?13, 0, ?14, ?15, ?16, ?16)",
                params![
                    id,
                    code,
                    subject,
                    payload.description.unwrap_or_default().trim(),
                    contact_id,
                    customer_name,
                    payload.customer_phone.unwrap_or_default().trim(),
                    payload.customer_email.unwrap_or_default().trim(),
                    payload.category.as_deref().unwrap_or("General Support").trim(),
                    priority,
                    assignee,
                    sla_due_at,
                    billable_cents,
                    payment_status,
                    user.id,
                    now
                ],
            )?;
            Ok(json!({ "id": id, "ticket_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct UpdateTicketRequest {
    status: Option<String>,
    priority: Option<String>,
    assignee_name: Option<String>,
    billable_cents: Option<i64>,
}

async fn update_ticket(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTicketRequest>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let cur: Option<(String, String, String, i64, i64, Option<String>)> = conn
                .query_row(
                    "SELECT status, priority, assignee_name, billable_cents, amount_paid_cents, resolved_at
                     FROM hd_tickets WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let (cur_st, cur_pr, cur_as, cur_bill, paid, cur_res) =
                cur.ok_or_else(|| AppError::not_found("Ticket not found."))?;

            let status = match payload.status.as_deref() {
                Some(s) => validate_status(s)?,
                None => cur_st,
            };
            let priority = match payload.priority.as_deref() {
                Some(p) => validate_priority(p)?,
                None => cur_pr,
            };
            let assignee = payload
                .assignee_name
                .as_deref()
                .map(str::trim)
                .map(ToString::to_string)
                .unwrap_or(cur_as);
            let billable = payload.billable_cents.unwrap_or(cur_bill).max(0);
            let pay_status = if billable == 0 {
                "none"
            } else if paid >= billable {
                "paid"
            } else {
                "unpaid"
            };
            let now = Utc::now().to_rfc3339();
            let resolved_at = if (status == "resolved" || status == "closed") && cur_res.is_none() {
                Some(now.clone())
            } else {
                cur_res
            };

            conn.execute(
                "UPDATE hd_tickets
                 SET status = ?1, priority = ?2, assignee_name = ?3, billable_cents = ?4,
                     payment_status = ?5, resolved_at = ?6, updated_at = ?7
                 WHERE id = ?8",
                params![status, priority, assignee, billable, pay_status, resolved_at, now, id],
            )?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "updated": true })))
}

async fn delete_ticket(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM hd_tickets WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Ticket not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct AddCommentRequest {
    body: String,
    #[serde(default)]
    is_internal: bool,
}

async fn add_comment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
    Json(payload): Json<AddCommentRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let body = payload.body.trim().to_string();
    if body.is_empty() {
        return Err(AppError::bad_request("Comment text is required."));
    }
    let id = state
        .db
        .with_conn(move |conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM hd_tickets WHERE id = ?1)",
                params![ticket_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(AppError::not_found("Ticket not found."));
            }
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO hd_comments (id, ticket_id, author_name, is_internal, body, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    id,
                    ticket_id,
                    user.full_name,
                    if payload.is_internal { 1 } else { 0 },
                    body,
                    now
                ],
            )?;
            conn.execute(
                "UPDATE hd_tickets SET updated_at = ?1 WHERE id = ?2",
                params![now, ticket_id],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Debug, Deserialize)]
struct ChargeTicketRequest {
    payments: Vec<PaymentPart>,
    tx_date: Option<String>,
}

async fn charge_ticket(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ChargeTicketRequest>,
) -> AppResult<Json<Value>> {
    let tx_date = payload
        .tx_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, Option<String>, i64, i64)> = tx
                .query_row(
                    "SELECT ticket_code, subject, contact_id, billable_cents, amount_paid_cents
                     FROM hd_tickets WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let (code, subject, contact_id, billable, paid) =
                row.ok_or_else(|| AppError::not_found("Ticket not found."))?;

            let (parts, summary, sum) = normalize_payment_parts(&payload.payments, None)?;
            if sum <= 0 {
                return Err(AppError::bad_request("Payment must be greater than zero."));
            }

            let new_paid = paid + sum;
            let new_billable = billable.max(new_paid);
            let pay_status = if new_paid >= new_billable {
                "paid"
            } else {
                "unpaid"
            };
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE hd_tickets
                 SET billable_cents = ?1, amount_paid_cents = ?2, payment_status = ?3, updated_at = ?4
                 WHERE id = ?5",
                params![new_billable, new_paid, pay_status, now, id],
            )?;
            record_split_transactions(
                &tx,
                "income",
                "helpdesk",
                "Support & Repair Fee",
                &format!("Ticket {code}: {subject}"),
                &tx_date,
                &code,
                contact_id.as_deref(),
                &parts,
                Some(&user.id),
            )?;
            tx.commit()?;
            Ok(json!({
                "paid_cents": new_paid,
                "payment_status": pay_status,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_tickets(conn: &Connection) -> AppResult<Vec<HdTicket>> {
    let now_iso = Utc::now().to_rfc3339();
    let mut c_stmt = conn.prepare(
        "SELECT id, ticket_id, author_name, is_internal, body, created_at
         FROM hd_comments ORDER BY created_at ASC",
    )?;
    let all_comments: Vec<HdComment> = c_stmt
        .query_map([], |r| {
            Ok(HdComment {
                id: r.get(0)?,
                ticket_id: r.get(1)?,
                author_name: r.get(2)?,
                is_internal: r.get::<_, i64>(3)? != 0,
                body: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, ticket_code, subject, description, contact_id, customer_name, customer_phone,
                customer_email, category, priority, status, assignee_name, sla_due_at,
                billable_cents, amount_paid_cents, payment_status, resolved_at, created_at
         FROM hd_tickets
         ORDER BY CASE status WHEN 'open' THEN 0 WHEN 'in_progress' THEN 1 WHEN 'waiting' THEN 2 WHEN 'resolved' THEN 3 ELSE 4 END ASC,
                  CASE priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END ASC,
                  created_at DESC
         LIMIT 150",
    )?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        let status: String = r.get(10)?;
        let sla_due_at: Option<String> = r.get(12)?;
        let sla_breached = matches!(status.as_str(), "open" | "in_progress" | "waiting")
            && sla_due_at
                .as_deref()
                .map(|d| d < now_iso.as_str())
                .unwrap_or(false);
        let comments: Vec<HdComment> = all_comments
            .iter()
            .filter(|c| c.ticket_id == id)
            .cloned()
            .collect();

        Ok(HdTicket {
            id,
            ticket_code: r.get(1)?,
            subject: r.get(2)?,
            description: r.get(3)?,
            contact_id: r.get(4)?,
            customer_name: r.get(5)?,
            customer_phone: r.get(6)?,
            customer_email: r.get(7)?,
            category: r.get(8)?,
            priority: r.get(9)?,
            status,
            assignee_name: r.get(11)?,
            sla_due_at,
            sla_breached,
            billable_cents: r.get(13)?,
            amount_paid_cents: r.get(14)?,
            payment_status: r.get(15)?,
            resolved_at: r.get(16)?,
            created_at: r.get(17)?,
            comments,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn validate_priority(s: &str) -> AppResult<String> {
    match s.trim() {
        "low" | "medium" | "high" | "urgent" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Priority must be low, medium, high, or urgent.",
        )),
    }
}

fn validate_status(s: &str) -> AppResult<String> {
    match s.trim() {
        "open" | "in_progress" | "waiting" | "resolved" | "closed" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Status must be open, in_progress, waiting, resolved, or closed.",
        )),
    }
}
