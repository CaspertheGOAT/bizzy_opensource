use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::{Datelike, Duration, NaiveDate, Utc};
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
        .route("/plans", post(create_plan))
        .route("/plans/{id}", delete(delete_plan))
        .route("/members", post(create_member))
        .route("/members/{id}/renew", post(renew_member))
        .route("/members/{id}/status", put(update_member_status))
}

#[derive(Debug, Clone, Serialize)]
pub struct SubPlan {
    pub id: String,
    pub name: String,
    pub billing_cycle: String,
    pub price_cents: i64,
    pub grace_days: i64,
    pub description: String,
    pub active: bool,
    pub member_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubMember {
    pub id: String,
    pub member_code: String,
    pub plan_id: String,
    pub plan_name: String,
    pub billing_cycle: String,
    pub price_cents: i64,
    pub contact_id: Option<String>,
    pub member_name: String,
    pub phone: String,
    pub email: String,
    pub status: String,
    pub start_date: String,
    pub next_billing_date: String,
    pub last_paid_date: Option<String>,
    pub total_paid_cents: i64,
    pub is_overdue: bool,
    pub in_grace: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubPayment {
    pub id: String,
    pub member_id: String,
    pub member_name: String,
    pub plan_name: String,
    pub amount_cents: i64,
    pub periods_paid: i64,
    pub payment_summary: String,
    pub paid_date: String,
    pub new_next_billing_date: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let members = fetch_members(conn)?;
            let plans = fetch_plans(conn, &members)?;
            let payments = fetch_payments(conn)?;

            let active_members: Vec<&SubMember> =
                members.iter().filter(|m| m.status == "active").collect();
            let overdue_count = active_members.iter().filter(|m| m.is_overdue).count();
            let mrr_cents: i64 = active_members
                .iter()
                .map(|m| normalize_to_mrr(m.price_cents, &m.billing_cycle))
                .sum();
            let total_collected_cents: i64 = payments.iter().map(|p| p.amount_cents).sum();

            Ok(json!({
                "kpis": {
                    "total_plans": plans.len(),
                    "active_members": active_members.len(),
                    "mrr_cents": mrr_cents,
                    "overdue_members": overdue_count,
                    "paused_or_cancelled": members.len() - active_members.len(),
                    "total_collected_cents": total_collected_cents
                },
                "plans": plans,
                "members": members,
                "payments": payments
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreatePlanRequest {
    name: String,
    billing_cycle: Option<String>,
    price_cents: i64,
    grace_days: Option<i64>,
    description: Option<String>,
}

async fn create_plan(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePlanRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Plan name is required."));
    }
    let cycle = validate_cycle(payload.billing_cycle.as_deref().unwrap_or("monthly"))?;
    let price_cents = payload.price_cents.max(0);
    let grace_days = payload.grace_days.unwrap_or(5).clamp(0, 60);

    let id = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO sub_plans (id, name, billing_cycle, price_cents, grace_days, description, active, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
                params![
                    id,
                    name,
                    cycle,
                    price_cents,
                    grace_days,
                    payload.description.unwrap_or_default().trim(),
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn delete_plan(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let active_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sub_members WHERE plan_id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            if active_count > 0 {
                return Err(AppError::bad_request(
                    "Cannot delete a plan that still has enrolled members.",
                ));
            }
            let deleted = conn.execute("DELETE FROM sub_plans WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Plan not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateMemberRequest {
    plan_id: String,
    contact_id: Option<String>,
    member_name: String,
    phone: Option<String>,
    email: Option<String>,
    start_date: Option<String>,
    notes: Option<String>,
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

async fn create_member(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateMemberRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let member_name = payload.member_name.trim().to_string();
    if member_name.is_empty() {
        return Err(AppError::bad_request("Member name is required."));
    }
    let start_str = payload
        .start_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let start_date = NaiveDate::parse_from_str(&start_str, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid start_date (expected YYYY-MM-DD)."))?;

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let plan: Option<(String, String, i64)> = tx
                .query_row(
                    "SELECT name, billing_cycle, price_cents FROM sub_plans WHERE id = ?1",
                    params![payload.plan_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let (plan_name, cycle, price_cents) =
                plan.ok_or_else(|| AppError::not_found("Subscription plan not found."))?;

            let (parts, summary, paid_sum) = normalize_payment_parts(&payload.payments, None)?;
            let next_billing = if paid_sum > 0 {
                advance_cycle(start_date, &cycle, 1)
            } else {
                start_date
            };
            let next_billing_str = next_billing.format("%Y-%m-%d").to_string();
            let last_paid = if paid_sum > 0 {
                Some(start_str.clone())
            } else {
                None
            };

            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("SUB");
            let now = Utc::now().to_rfc3339();
            let contact_id = payload
                .contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);

            tx.execute(
                "INSERT INTO sub_members (id, member_code, plan_id, plan_name, billing_cycle, price_cents,
                    contact_id, member_name, phone, email, status, start_date, next_billing_date,
                    last_paid_date, total_paid_cents, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'active', ?11, ?12, ?13, ?14, ?15, ?16, ?16)",
                params![
                    id,
                    code,
                    payload.plan_id,
                    plan_name,
                    cycle,
                    price_cents,
                    contact_id,
                    member_name,
                    payload.phone.unwrap_or_default().trim(),
                    payload.email.unwrap_or_default().trim(),
                    start_str,
                    next_billing_str,
                    last_paid,
                    paid_sum,
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;

            if paid_sum > 0 {
                let payments_json = serde_json::to_string(&parts).unwrap_or_else(|_| "[]".to_string());
                tx.execute(
                    "INSERT INTO sub_payments (id, member_id, member_name, plan_name, amount_cents, periods_paid, payment_summary, payments_json, paid_date, new_next_billing_date, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        Uuid::new_v4().to_string(),
                        id,
                        member_name,
                        plan_name,
                        paid_sum,
                        summary,
                        payments_json,
                        start_str,
                        next_billing_str,
                        now
                    ],
                )?;
                record_split_transactions(
                    &tx,
                    "income",
                    "subscriptions",
                    "Subscription Revenue",
                    &format!("New subscription: {member_name} ({plan_name})"),
                    &start_str,
                    &code,
                    contact_id.as_deref(),
                    &parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            Ok(json!({
                "id": id,
                "member_code": code,
                "next_billing_date": next_billing_str
            }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct RenewRequest {
    periods: Option<i64>,
    payments: Vec<PaymentPart>,
    paid_date: Option<String>,
}

async fn renew_member(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<RenewRequest>,
) -> AppResult<Json<Value>> {
    let periods = payload.periods.unwrap_or(1).clamp(1, 24);
    let paid_date = payload
        .paid_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, String, String, i64, String, Option<String>, i64)> = tx
                .query_row(
                    "SELECT member_code, member_name, plan_name, billing_cycle, price_cents, next_billing_date, contact_id, total_paid_cents
                     FROM sub_members WHERE id = ?1",
                    params![id],
                    |r| {
                        Ok((
                            r.get(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            r.get(3)?,
                            r.get(4)?,
                            r.get(5)?,
                            r.get(6)?,
                            r.get(7)?,
                        ))
                    },
                )
                .optional()?;
            let (code, member_name, plan_name, cycle, price_cents, next_billing_str, contact_id, prev_paid) =
                row.ok_or_else(|| AppError::not_found("Subscriber not found."))?;

            let expected = price_cents * periods;
            let (parts, summary, paid_sum) =
                normalize_payment_parts(&payload.payments, if expected > 0 { Some(expected) } else { None })?;
            if paid_sum <= 0 {
                return Err(AppError::bad_request("Renewal payment must be greater than zero."));
            }

            let today = Utc::now().date_naive();
            let current_next = NaiveDate::parse_from_str(&next_billing_str, "%Y-%m-%d").unwrap_or(today);
            let base_date = if current_next < today { today } else { current_next };
            let new_next = advance_cycle(base_date, &cycle, periods)
                .format("%Y-%m-%d")
                .to_string();
            let now = Utc::now().to_rfc3339();
            let payments_json = serde_json::to_string(&parts).unwrap_or_else(|_| "[]".to_string());

            tx.execute(
                "UPDATE sub_members
                 SET status = 'active', next_billing_date = ?1, last_paid_date = ?2,
                     total_paid_cents = ?3, updated_at = ?4
                 WHERE id = ?5",
                params![new_next, paid_date, prev_paid + paid_sum, now, id],
            )?;

            tx.execute(
                "INSERT INTO sub_payments (id, member_id, member_name, plan_name, amount_cents, periods_paid, payment_summary, payments_json, paid_date, new_next_billing_date, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    Uuid::new_v4().to_string(),
                    id,
                    member_name,
                    plan_name,
                    paid_sum,
                    periods,
                    summary,
                    payments_json,
                    paid_date,
                    new_next,
                    now
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "subscriptions",
                "Subscription Renewal",
                &format!("Renewal ({periods}x {cycle}): {member_name} — {plan_name}"),
                &paid_date,
                &code,
                contact_id.as_deref(),
                &parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            Ok(json!({
                "renewed": true,
                "new_next_billing_date": new_next,
                "amount_cents": paid_sum,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct MemberStatusRequest {
    status: String,
}

async fn update_member_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<MemberStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = match payload.status.trim() {
        "active" | "paused" | "cancelled" => payload.status.trim().to_string(),
        _ => return Err(AppError::bad_request("Status must be active, paused, or cancelled.")),
    };
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE sub_members SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Subscriber not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

fn fetch_plans(conn: &Connection, members: &[SubMember]) -> AppResult<Vec<SubPlan>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, billing_cycle, price_cents, grace_days, description, active
         FROM sub_plans ORDER BY price_cents ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        Ok(SubPlan {
            member_count: members
                .iter()
                .filter(|m| m.plan_id == id && m.status == "active")
                .count(),
            id,
            name: r.get(1)?,
            billing_cycle: r.get(2)?,
            price_cents: r.get(3)?,
            grace_days: r.get(4)?,
            description: r.get(5)?,
            active: r.get::<_, i64>(6)? != 0,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_members(conn: &Connection) -> AppResult<Vec<SubMember>> {
    let today = Utc::now().date_naive();
    let mut stmt = conn.prepare(
        "SELECT m.id, m.member_code, m.plan_id, m.plan_name, m.billing_cycle, m.price_cents,
                m.contact_id, m.member_name, m.phone, m.email, m.status, m.start_date,
                m.next_billing_date, m.last_paid_date, m.total_paid_cents, m.notes,
                COALESCE(p.grace_days, 5)
         FROM sub_members m
         LEFT JOIN sub_plans p ON p.id = m.plan_id
         ORDER BY m.status ASC, m.next_billing_date ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let status: String = r.get(10)?;
        let next_str: String = r.get(12)?;
        let grace_days: i64 = r.get(16)?;
        let next_dt = NaiveDate::parse_from_str(&next_str, "%Y-%m-%d").unwrap_or(today);
        let grace_end = next_dt + Duration::days(grace_days);
        let is_overdue = status == "active" && today > grace_end;
        let in_grace = status == "active" && today > next_dt && today <= grace_end;

        Ok(SubMember {
            id: r.get(0)?,
            member_code: r.get(1)?,
            plan_id: r.get(2)?,
            plan_name: r.get(3)?,
            billing_cycle: r.get(4)?,
            price_cents: r.get(5)?,
            contact_id: r.get(6)?,
            member_name: r.get(7)?,
            phone: r.get(8)?,
            email: r.get(9)?,
            status,
            start_date: r.get(11)?,
            next_billing_date: next_str,
            last_paid_date: r.get(13)?,
            total_paid_cents: r.get(14)?,
            is_overdue,
            in_grace,
            notes: r.get(15)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_payments(conn: &Connection) -> AppResult<Vec<SubPayment>> {
    let mut stmt = conn.prepare(
        "SELECT id, member_id, member_name, plan_name, amount_cents, periods_paid, payment_summary, paid_date, new_next_billing_date, created_at
         FROM sub_payments ORDER BY paid_date DESC, created_at DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(SubPayment {
            id: r.get(0)?,
            member_id: r.get(1)?,
            member_name: r.get(2)?,
            plan_name: r.get(3)?,
            amount_cents: r.get(4)?,
            periods_paid: r.get(5)?,
            payment_summary: r.get(6)?,
            paid_date: r.get(7)?,
            new_next_billing_date: r.get(8)?,
            created_at: r.get(9)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn validate_cycle(s: &str) -> AppResult<String> {
    match s.trim() {
        "weekly" | "monthly" | "quarterly" | "yearly" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Billing cycle must be weekly, monthly, quarterly, or yearly.",
        )),
    }
}

fn normalize_to_mrr(price_cents: i64, cycle: &str) -> i64 {
    match cycle {
        "weekly" => ((price_cents as f64) * 52.0 / 12.0).round() as i64,
        "quarterly" => ((price_cents as f64) / 3.0).round() as i64,
        "yearly" => ((price_cents as f64) / 12.0).round() as i64,
        _ => price_cents,
    }
}

fn advance_cycle(date: NaiveDate, cycle: &str, periods: i64) -> NaiveDate {
    match cycle {
        "weekly" => date + Duration::days(7 * periods),
        "quarterly" => add_months(date, (3 * periods) as i32),
        "yearly" => add_months(date, (12 * periods) as i32),
        _ => add_months(date, periods as i32),
    }
}

fn add_months(date: NaiveDate, months: i32) -> NaiveDate {
    let total_m = (date.year() * 12 + (date.month() as i32 - 1)) + months;
    let year = total_m.div_euclid(12);
    let month = (total_m.rem_euclid(12) + 1) as u32;
    let max_day = days_in_month(year, month);
    NaiveDate::from_ymd_opt(year, month, date.day().min(max_day)).unwrap_or(date)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|d| d.pred_opt()).map(|d| d.day()).unwrap_or(28)
}
