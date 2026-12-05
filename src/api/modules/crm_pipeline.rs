use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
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
        .route("/deals", post(create_deal))
        .route("/deals/{id}", delete(delete_deal))
        .route("/deals/{id}/stage", put(update_deal_stage))
        .route("/deals/{id}/activities", post(create_activity))
        .route("/activities/{id}/toggle", post(toggle_activity))
        .route("/deals/{id}/convert-invoice", post(convert_to_invoice))
        .route("/deals/{id}/close-paid", post(close_and_collect))
}

#[derive(Debug, Clone, Serialize)]
pub struct CrmDeal {
    pub id: String,
    pub deal_code: String,
    pub title: String,
    pub contact_id: Option<String>,
    pub contact_name: String,
    pub company_name: String,
    pub owner_name: String,
    pub stage: String,
    pub value_cents: i64,
    pub probability_pct: i64,
    pub weighted_cents: i64,
    pub expected_close_date: Option<String>,
    pub source: String,
    pub lost_reason: String,
    pub invoice_id: Option<String>,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrmActivity {
    pub id: String,
    pub deal_id: String,
    pub deal_title: String,
    pub activity_type: String,
    pub summary: String,
    pub due_date: Option<String>,
    pub completed: bool,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let deals = fetch_deals(conn)?;
            let activities = fetch_activities(conn)?;

            let open_deals: Vec<&CrmDeal> = deals
                .iter()
                .filter(|d| d.stage != "won" && d.stage != "lost")
                .collect();
            let won_deals: Vec<&CrmDeal> = deals.iter().filter(|d| d.stage == "won").collect();
            let lost_count = deals.iter().filter(|d| d.stage == "lost").count();

            let pipeline_value_cents: i64 = open_deals.iter().map(|d| d.value_cents).sum();
            let weighted_forecast_cents: i64 = open_deals.iter().map(|d| d.weighted_cents).sum();
            let won_revenue_cents: i64 = won_deals.iter().map(|d| d.value_cents).sum();
            let closed_total = won_deals.len() + lost_count;
            let win_rate_pct = if closed_total > 0 {
                ((won_deals.len() as f64 / closed_total as f64) * 100.0).round() as i64
            } else {
                0
            };
            let pending_activities = activities.iter().filter(|a| !a.completed).count();

            Ok(json!({
                "kpis": {
                    "open_deals": open_deals.len(),
                    "pipeline_value_cents": pipeline_value_cents,
                    "weighted_forecast_cents": weighted_forecast_cents,
                    "won_deals": won_deals.len(),
                    "won_revenue_cents": won_revenue_cents,
                    "win_rate_pct": win_rate_pct,
                    "pending_activities": pending_activities
                },
                "deals": deals,
                "activities": activities
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateDealRequest {
    title: String,
    contact_id: Option<String>,
    contact_name: Option<String>,
    company_name: Option<String>,
    owner_name: Option<String>,
    stage: Option<String>,
    value_cents: i64,
    probability_pct: Option<i64>,
    expected_close_date: Option<String>,
    source: Option<String>,
    notes: Option<String>,
}

async fn create_deal(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateDealRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Deal title is required."));
    }
    let stage = validate_stage(payload.stage.as_deref().unwrap_or("lead"))?;
    let prob = payload
        .probability_pct
        .unwrap_or_else(|| default_stage_prob(&stage))
        .clamp(0, 100);
    let value_cents = payload.value_cents.max(0);
    let owner = payload
        .owner_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();
    let expected_close = payload
        .expected_close_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let res = state
        .db
        .with_conn(move |conn| {
            let contact_id = payload
                .contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let contact_name = if let Some(ref cid) = contact_id {
                conn.query_row("SELECT name FROM contacts WHERE id = ?1", params![cid], |r| {
                    r.get::<_, String>(0)
                })
                .optional()?
                .unwrap_or_else(|| payload.contact_name.clone().unwrap_or_default())
            } else {
                payload.contact_name.unwrap_or_default().trim().to_string()
            };

            let id = Uuid::new_v4().to_string();
            let deal_code = super::gen_code("DEAL");
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO crm_deals (id, deal_code, title, contact_id, contact_name, company_name, owner_name,
                    stage, value_cents, probability_pct, expected_close_date, source, notes, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)",
                params![
                    id,
                    deal_code,
                    title,
                    contact_id,
                    contact_name,
                    payload.company_name.unwrap_or_default().trim(),
                    owner,
                    stage,
                    value_cents,
                    prob,
                    expected_close,
                    payload.source.as_deref().unwrap_or("Inbound").trim(),
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;
            Ok(json!({ "id": id, "deal_code": deal_code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct UpdateStageRequest {
    stage: String,
    probability_pct: Option<i64>,
    lost_reason: Option<String>,
}

async fn update_deal_stage(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStageRequest>,
) -> AppResult<Json<Value>> {
    let stage = validate_stage(&payload.stage)?;
    let prob = payload
        .probability_pct
        .unwrap_or_else(|| default_stage_prob(&stage))
        .clamp(0, 100);
    let lost_reason = payload.lost_reason.unwrap_or_default().trim().to_string();

    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE crm_deals SET stage = ?1, probability_pct = ?2, lost_reason = ?3, updated_at = ?4 WHERE id = ?5",
                params![stage, prob, lost_reason, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Deal not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

async fn delete_deal(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM crm_deals WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Deal not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateActivityRequest {
    activity_type: Option<String>,
    summary: String,
    due_date: Option<String>,
}

async fn create_activity(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(deal_id): Path<String>,
    Json(payload): Json<CreateActivityRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let summary = payload.summary.trim().to_string();
    if summary.is_empty() {
        return Err(AppError::bad_request("Activity summary is required."));
    }
    let atype = match payload.activity_type.as_deref().unwrap_or("call").trim() {
        "call" | "email" | "meeting" | "demo" | "note" => {
            payload.activity_type.as_deref().unwrap_or("call").trim().to_string()
        }
        _ => return Err(AppError::bad_request("Invalid activity type.")),
    };
    let due_date = payload
        .due_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let id = state
        .db
        .with_conn(move |conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM crm_deals WHERE id = ?1)",
                params![deal_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(AppError::not_found("Deal not found."));
            }
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO crm_activities (id, deal_id, activity_type, summary, due_date, completed, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7)",
                params![id, deal_id, atype, summary, due_date, user.id, Utc::now().to_rfc3339()],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn toggle_activity(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let completed = state
        .db
        .with_conn(move |conn| {
            let cur: Option<i64> = conn
                .query_row(
                    "SELECT completed FROM crm_activities WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;
            let cur = cur.ok_or_else(|| AppError::not_found("Activity not found."))?;
            let next = if cur == 0 { 1 } else { 0 };
            conn.execute(
                "UPDATE crm_activities SET completed = ?1 WHERE id = ?2",
                params![next, id],
            )?;
            Ok(next != 0)
        })
        .await?;
    Ok(Json(json!({ "completed": completed })))
}

async fn convert_to_invoice(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let inv = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let deal: Option<(String, String, Option<String>, String, String, i64, Option<String>)> = tx
                .query_row(
                    "SELECT deal_code, title, contact_id, contact_name, company_name, value_cents, invoice_id
                     FROM crm_deals WHERE id = ?1",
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
                        ))
                    },
                )
                .optional()?;
            let (code, title, contact_id, contact_name, company_name, value_cents, existing_inv) =
                deal.ok_or_else(|| AppError::not_found("Deal not found."))?;
            if existing_inv.is_some() {
                return Err(AppError::bad_request(
                    "Deal has already been converted to an invoice.",
                ));
            }
            if value_cents <= 0 {
                return Err(AppError::bad_request(
                    "Deal value must be greater than zero to create an invoice.",
                ));
            }

            let customer = if !company_name.is_empty() {
                company_name
            } else if !contact_name.is_empty() {
                contact_name
            } else {
                "Sales Prospect".to_string()
            };
            let today = Utc::now().date_naive();
            let issue = today.format("%Y-%m-%d").to_string();
            let due = (today + Duration::days(14)).format("%Y-%m-%d").to_string();

            let (inv_id, inv_no) = super::create_module_invoice(
                &tx,
                "crm_pipeline",
                contact_id.as_deref(),
                &customer,
                &issue,
                &due,
                &format!("{title} ({code})"),
                value_cents,
                &format!("Converted from Sales CRM Deal {code}"),
                Some(&user.id),
            )?;

            tx.execute(
                "UPDATE crm_deals SET stage = 'won', probability_pct = 100, invoice_id = ?1, updated_at = ?2 WHERE id = ?3",
                params![inv_id, Utc::now().to_rfc3339(), id],
            )?;
            tx.commit()?;
            Ok(json!({ "invoice_id": inv_id, "invoice_number": inv_no }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(inv)))
}

#[derive(Debug, Deserialize)]
struct ClosePaidRequest {
    payments: Vec<PaymentPart>,
    tx_date: Option<String>,
}

async fn close_and_collect(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ClosePaidRequest>,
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
            let deal: Option<(String, String, Option<String>, i64, String)> = tx
                .query_row(
                    "SELECT deal_code, title, contact_id, value_cents, stage FROM crm_deals WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let (code, title, contact_id, value_cents, stage) =
                deal.ok_or_else(|| AppError::not_found("Deal not found."))?;
            if stage == "won" {
                return Err(AppError::bad_request("Deal is already marked won."));
            }
            let (parts, summary, sum) =
                normalize_payment_parts(&payload.payments, if value_cents > 0 { Some(value_cents) } else { None })?;
            if sum <= 0 {
                return Err(AppError::bad_request("Payment must be greater than zero."));
            }

            tx.execute(
                "UPDATE crm_deals SET stage = 'won', probability_pct = 100, value_cents = ?1, updated_at = ?2 WHERE id = ?3",
                params![sum, Utc::now().to_rfc3339(), id],
            )?;
            record_split_transactions(
                &tx,
                "income",
                "crm_pipeline",
                "Sales Deal Closed",
                &format!("Deal won: {title} ({code})"),
                &tx_date,
                &code,
                contact_id.as_deref(),
                &parts,
                Some(&user.id),
            )?;
            tx.commit()?;
            Ok(json!({ "won": true, "payment_summary": summary, "amount_cents": sum }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_deals(conn: &Connection) -> AppResult<Vec<CrmDeal>> {
    let mut stmt = conn.prepare(
        "SELECT id, deal_code, title, contact_id, contact_name, company_name, owner_name, stage,
                value_cents, probability_pct, expected_close_date, source, lost_reason, invoice_id, notes, created_at
         FROM crm_deals ORDER BY updated_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let value: i64 = r.get(8)?;
        let prob: i64 = r.get(9)?;
        Ok(CrmDeal {
            id: r.get(0)?,
            deal_code: r.get(1)?,
            title: r.get(2)?,
            contact_id: r.get(3)?,
            contact_name: r.get(4)?,
            company_name: r.get(5)?,
            owner_name: r.get(6)?,
            stage: r.get(7)?,
            value_cents: value,
            probability_pct: prob,
            weighted_cents: ((value as f64) * (prob as f64 / 100.0)).round() as i64,
            expected_close_date: r.get(10)?,
            source: r.get(11)?,
            lost_reason: r.get(12)?,
            invoice_id: r.get(13)?,
            notes: r.get(14)?,
            created_at: r.get(15)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_activities(conn: &Connection) -> AppResult<Vec<CrmActivity>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.deal_id, d.title, a.activity_type, a.summary, a.due_date, a.completed, a.created_at
         FROM crm_activities a
         JOIN crm_deals d ON d.id = a.deal_id
         ORDER BY a.completed ASC, COALESCE(a.due_date, '9999-12-31') ASC, a.created_at DESC
         LIMIT 120",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(CrmActivity {
            id: r.get(0)?,
            deal_id: r.get(1)?,
            deal_title: r.get(2)?,
            activity_type: r.get(3)?,
            summary: r.get(4)?,
            due_date: r.get(5)?,
            completed: r.get::<_, i64>(6)? != 0,
            created_at: r.get(7)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn validate_stage(s: &str) -> AppResult<String> {
    match s.trim() {
        "lead" | "qualified" | "proposal" | "negotiation" | "won" | "lost" => {
            Ok(s.trim().to_string())
        }
        _ => Err(AppError::bad_request(
            "Stage must be lead, qualified, proposal, negotiation, won, or lost.",
        )),
    }
}

fn default_stage_prob(stage: &str) -> i64 {
    match stage {
        "lead" => 15,
        "qualified" => 35,
        "proposal" => 60,
        "negotiation" => 80,
        "won" => 100,
        "lost" => 0,
        _ => 20,
    }
}
