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
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/vehicles", post(create_vehicle))
        .route("/vehicles/{id}", delete(delete_vehicle))
        .route("/jobs", post(create_job))
        .route("/jobs/{id}/status", put(update_job_status))
        .route("/jobs/{id}/lines", post(add_job_line))
        .route("/jobs/{id}/pay", post(pay_job))
}

#[derive(Debug, Clone, Serialize)]
pub struct WsVehicle {
    pub id: String,
    pub plate_number: String,
    pub make: String,
    pub model: String,
    pub year: i64,
    pub color: String,
    pub vin: String,
    pub owner_name: String,
    pub owner_phone: String,
    pub mileage_km: i64,
    pub notes: String,
    pub job_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobLineItem {
    pub kind: String, // "part" | "labor"
    pub product_id: Option<String>,
    pub description: String,
    pub quantity: f64,
    pub unit_price_cents: i64,
    pub line_total_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct WsJobCard {
    pub id: String,
    pub job_code: String,
    pub vehicle_id: String,
    pub plate_number: String,
    pub vehicle_label: String,
    pub owner_name: String,
    pub owner_phone: String,
    pub mechanic_name: String,
    pub complaint: String,
    pub diagnosis: String,
    pub status: String,
    pub lines: Vec<JobLineItem>,
    pub parts_cents: i64,
    pub labor_cents: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    pub balance_cents: i64,
    pub payment_status: String,
    pub mileage_in: i64,
    pub created_at: String,
    pub delivered_at: Option<String>,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let jobs = fetch_jobs(conn)?;
            let vehicles = fetch_vehicles(conn, &jobs)?;

            let active_jobs = jobs.iter().filter(|j| j.status != "delivered").count();
            let ready_for_pickup = jobs.iter().filter(|j| j.status == "ready").count();
            let unpaid_balance_cents: i64 = jobs.iter().map(|j| j.balance_cents).sum();
            let total_revenue_cents: i64 = jobs.iter().map(|j| j.amount_paid_cents).sum();

            Ok(json!({
                "kpis": {
                    "total_vehicles": vehicles.len(),
                    "active_jobs": active_jobs,
                    "ready_for_pickup": ready_for_pickup,
                    "unpaid_balance_cents": unpaid_balance_cents,
                    "total_revenue_cents": total_revenue_cents
                },
                "vehicles": vehicles,
                "jobs": jobs
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateVehicleRequest {
    plate_number: String,
    make: String,
    model: String,
    year: Option<i64>,
    color: Option<String>,
    vin: Option<String>,
    owner_name: String,
    owner_phone: Option<String>,
    mileage_km: Option<i64>,
    notes: Option<String>,
}

async fn create_vehicle(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateVehicleRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let plate = payload.plate_number.trim().to_uppercase();
    let make = payload.make.trim().to_string();
    let model = payload.model.trim().to_string();
    let owner = payload.owner_name.trim().to_string();
    if plate.is_empty() || make.is_empty() || owner.is_empty() {
        return Err(AppError::bad_request(
            "Plate number, vehicle make, and owner name are required.",
        ));
    }

    let id = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO ws_vehicles (id, plate_number, make, model, year, color, vin, owner_name, owner_phone, mileage_km, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
                params![
                    id,
                    plate,
                    make,
                    model,
                    payload.year.unwrap_or(2020),
                    payload.color.unwrap_or_default().trim(),
                    payload.vin.unwrap_or_default().trim(),
                    owner,
                    payload.owner_phone.unwrap_or_default().trim(),
                    payload.mileage_km.unwrap_or(0).max(0),
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn delete_vehicle(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let jobs: i64 = conn.query_row(
                "SELECT COUNT(*) FROM ws_job_cards WHERE vehicle_id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            if jobs > 0 {
                return Err(AppError::bad_request(
                    "Cannot delete a vehicle with job card service history.",
                ));
            }
            let deleted = conn.execute("DELETE FROM ws_vehicles WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Vehicle not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateJobRequest {
    vehicle_id: String,
    mechanic_name: Option<String>,
    complaint: String,
    diagnosis: Option<String>,
    mileage_in: Option<i64>,
    initial_labor_cents: Option<i64>,
}

async fn create_job(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateJobRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let complaint = payload.complaint.trim().to_string();
    if complaint.is_empty() {
        return Err(AppError::bad_request("Customer complaint / work request is required."));
    }
    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let veh: Option<(String, String, String, i64, String, String, i64)> = tx
                .query_row(
                    "SELECT plate_number, make, model, year, owner_name, owner_phone, mileage_km
                     FROM ws_vehicles WHERE id = ?1",
                    params![payload.vehicle_id],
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
            let (plate, make, model, year, owner, phone, cur_km) =
                veh.ok_or_else(|| AppError::not_found("Vehicle not found."))?;
            let vehicle_label = format!("{year} {make} {model}").trim().to_string();
            let mileage_in = payload.mileage_in.unwrap_or(cur_km).max(0);
            if mileage_in > cur_km {
                tx.execute(
                    "UPDATE ws_vehicles SET mileage_km = ?1, updated_at = ?2 WHERE id = ?3",
                    params![mileage_in, Utc::now().to_rfc3339(), payload.vehicle_id],
                )?;
            }

            let labor_init = payload.initial_labor_cents.unwrap_or(0).max(0);
            let lines = if labor_init > 0 {
                vec![JobLineItem {
                    kind: "labor".to_string(),
                    product_id: None,
                    description: "Diagnostic & Inspection Fee".to_string(),
                    quantity: 1.0,
                    unit_price_cents: labor_init,
                    line_total_cents: labor_init,
                }]
            } else {
                Vec::new()
            };

            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("JOB");
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO ws_job_cards (id, job_code, vehicle_id, plate_number, vehicle_label, owner_name, owner_phone,
                    mechanic_name, complaint, diagnosis, status, lines_json, parts_cents, labor_cents, total_cents,
                    amount_paid_cents, payment_status, payments_json, mileage_in, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'checked_in', ?11, 0, ?12, ?12, 0, 'unpaid', '[]', ?13, ?14, ?15, ?15)",
                params![
                    id,
                    code,
                    payload.vehicle_id,
                    plate,
                    vehicle_label,
                    owner,
                    phone,
                    payload.mechanic_name.as_deref().unwrap_or(&user.full_name).trim(),
                    complaint,
                    payload.diagnosis.unwrap_or_default().trim(),
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    labor_init,
                    mileage_in,
                    user.id,
                    now
                ],
            )?;
            tx.commit()?;
            Ok(json!({ "id": id, "job_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct UpdateJobStatusRequest {
    status: String,
    diagnosis: Option<String>,
    mechanic_name: Option<String>,
}

async fn update_job_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateJobStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = match payload.status.trim() {
        "checked_in" | "diagnosing" | "in_bay" | "ready" | "delivered" => {
            payload.status.trim().to_string()
        }
        _ => {
            return Err(AppError::bad_request(
                "Job status must be checked_in, diagnosing, in_bay, ready, or delivered.",
            ));
        }
    };
    state
        .db
        .with_conn(move |conn| {
            let cur: Option<(String, String, Option<String>)> = conn
                .query_row(
                    "SELECT diagnosis, mechanic_name, delivered_at FROM ws_job_cards WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let (cur_diag, cur_mech, cur_deliv) =
                cur.ok_or_else(|| AppError::not_found("Job card not found."))?;
            let now = Utc::now().to_rfc3339();
            let delivered_at = if status == "delivered" && cur_deliv.is_none() {
                Some(now.clone())
            } else {
                cur_deliv
            };
            conn.execute(
                "UPDATE ws_job_cards SET status = ?1, diagnosis = ?2, mechanic_name = ?3, delivered_at = ?4, updated_at = ?5 WHERE id = ?6",
                params![
                    status,
                    payload.diagnosis.as_deref().map(str::trim).unwrap_or(&cur_diag),
                    payload.mechanic_name.as_deref().map(str::trim).unwrap_or(&cur_mech),
                    delivered_at,
                    now,
                    id
                ],
            )?;
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

#[derive(Debug, Deserialize)]
struct AddLineRequest {
    kind: String, // "part" | "labor"
    product_id: Option<String>,
    description: Option<String>,
    quantity: Option<f64>,
    unit_price_cents: Option<i64>,
}

async fn add_job_line(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AddLineRequest>,
) -> AppResult<Json<Value>> {
    let kind = match payload.kind.trim() {
        "part" | "labor" => payload.kind.trim().to_string(),
        _ => return Err(AppError::bad_request("Line kind must be 'part' or 'labor'.")),
    };
    let qty = payload.quantity.unwrap_or(1.0);
    if !qty.is_finite() || qty <= 0.0 {
        return Err(AppError::bad_request("Quantity must be greater than zero."));
    }

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let job: Option<(String, i64)> = tx
                .query_row(
                    "SELECT lines_json, amount_paid_cents FROM ws_job_cards WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (lines_raw, paid) = job.ok_or_else(|| AppError::not_found("Job card not found."))?;
            let mut lines: Vec<JobLineItem> = serde_json::from_str(&lines_raw).unwrap_or_default();

            let prod_id = payload
                .product_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);

            let (desc, unit_price) = if let Some(ref pid) = prod_id {
                let prod: Option<(String, i64, i64, String)> = tx
                    .query_row(
                        "SELECT name, unit_price_cents, stock_qty, kind FROM products WHERE id = ?1",
                        params![pid],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )
                    .optional()?;
                let (pname, pprice, stock, pkind) =
                    prod.ok_or_else(|| AppError::not_found("Inventory part not found."))?;
                let deduct = qty.ceil() as i64;
                if pkind == "product" {
                    if stock < deduct {
                        return Err(AppError::bad_request(format!(
                            "Insufficient stock for {pname}. Available: {stock}."
                        )));
                    }
                    tx.execute(
                        "UPDATE products SET stock_qty = stock_qty - ?1, updated_at = ?2 WHERE id = ?3",
                        params![deduct, Utc::now().to_rfc3339(), pid],
                    )?;
                }
                (
                    payload
                        .description
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&pname)
                        .to_string(),
                    payload.unit_price_cents.unwrap_or(pprice).max(0),
                )
            } else {
                let d = payload.description.unwrap_or_default().trim().to_string();
                if d.is_empty() {
                    return Err(AppError::bad_request("Line description is required."));
                }
                (d, payload.unit_price_cents.unwrap_or(0).max(0))
            };

            let line_total = ((unit_price as f64) * qty).round() as i64;
            lines.push(JobLineItem {
                kind,
                product_id: prod_id,
                description: desc,
                quantity: qty,
                unit_price_cents: unit_price,
                line_total_cents: line_total,
            });

            let parts_cents: i64 = lines
                .iter()
                .filter(|l| l.kind == "part")
                .map(|l| l.line_total_cents)
                .sum();
            let labor_cents: i64 = lines
                .iter()
                .filter(|l| l.kind == "labor")
                .map(|l| l.line_total_cents)
                .sum();
            let total_cents = parts_cents + labor_cents;
            let pay_st = if paid >= total_cents && total_cents > 0 {
                "paid"
            } else if paid > 0 {
                "partial"
            } else {
                "unpaid"
            };

            tx.execute(
                "UPDATE ws_job_cards
                 SET lines_json = ?1, parts_cents = ?2, labor_cents = ?3, total_cents = ?4,
                     payment_status = ?5, updated_at = ?6
                 WHERE id = ?7",
                params![
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    parts_cents,
                    labor_cents,
                    total_cents,
                    pay_st,
                    Utc::now().to_rfc3339(),
                    id
                ],
            )?;
            tx.commit()?;
            Ok(json!({
                "parts_cents": parts_cents,
                "labor_cents": labor_cents,
                "total_cents": total_cents
            }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct PayJobRequest {
    payments: Vec<PaymentPart>,
    #[serde(default)]
    mark_delivered: bool,
    tx_date: Option<String>,
}

async fn pay_job(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<PayJobRequest>,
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
            let job: Option<(String, String, String, i64, i64, String)> = tx
                .query_row(
                    "SELECT job_code, plate_number, owner_name, total_cents, amount_paid_cents, status
                     FROM ws_job_cards WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let (code, plate, owner, total, prev_paid, cur_status) =
                job.ok_or_else(|| AppError::not_found("Job card not found."))?;
            let (parts, summary, sum) = normalize_payment_parts(&payload.payments, None)?;
            if sum <= 0 {
                return Err(AppError::bad_request("Payment amount must be greater than zero."));
            }

            let new_paid = prev_paid + sum;
            let pay_st = if new_paid >= total {
                "paid"
            } else {
                "partial"
            };
            let now = Utc::now().to_rfc3339();
            let (next_status, delivered_at) = if payload.mark_delivered && pay_st == "paid" {
                ("delivered".to_string(), Some(now.clone()))
            } else {
                (cur_status, None)
            };

            tx.execute(
                "UPDATE ws_job_cards
                 SET amount_paid_cents = ?1, payment_status = ?2, status = ?3,
                     delivered_at = COALESCE(delivered_at, ?4), updated_at = ?5
                 WHERE id = ?6",
                params![new_paid, pay_st, next_status, delivered_at, now, id],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "workshop",
                "Auto Workshop",
                &format!("Job {code} ({plate} · {owner})"),
                &tx_date,
                &code,
                None,
                &parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            Ok(json!({
                "paid_cents": new_paid,
                "payment_status": pay_st,
                "status": next_status,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_vehicles(conn: &Connection, jobs: &[WsJobCard]) -> AppResult<Vec<WsVehicle>> {
    let mut stmt = conn.prepare(
        "SELECT id, plate_number, make, model, year, color, vin, owner_name, owner_phone, mileage_km, notes
         FROM ws_vehicles ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        Ok(WsVehicle {
            job_count: jobs.iter().filter(|j| j.vehicle_id == id).count(),
            id,
            plate_number: r.get(1)?,
            make: r.get(2)?,
            model: r.get(3)?,
            year: r.get(4)?,
            color: r.get(5)?,
            vin: r.get(6)?,
            owner_name: r.get(7)?,
            owner_phone: r.get(8)?,
            mileage_km: r.get(9)?,
            notes: r.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_jobs(conn: &Connection) -> AppResult<Vec<WsJobCard>> {
    let mut stmt = conn.prepare(
        "SELECT id, job_code, vehicle_id, plate_number, vehicle_label, owner_name, owner_phone,
                mechanic_name, complaint, diagnosis, status, lines_json, parts_cents, labor_cents,
                total_cents, amount_paid_cents, payment_status, mileage_in, created_at, delivered_at
         FROM ws_job_cards
         ORDER BY CASE status WHEN 'delivered' THEN 1 ELSE 0 END ASC, created_at DESC
         LIMIT 150",
    )?;
    let rows = stmt.query_map([], |r| {
        let lines_raw: String = r.get(11)?;
        let total: i64 = r.get(14)?;
        let paid: i64 = r.get(15)?;
        Ok(WsJobCard {
            id: r.get(0)?,
            job_code: r.get(1)?,
            vehicle_id: r.get(2)?,
            plate_number: r.get(3)?,
            vehicle_label: r.get(4)?,
            owner_name: r.get(5)?,
            owner_phone: r.get(6)?,
            mechanic_name: r.get(7)?,
            complaint: r.get(8)?,
            diagnosis: r.get(9)?,
            status: r.get(10)?,
            lines: serde_json::from_str(&lines_raw).unwrap_or_default(),
            parts_cents: r.get(12)?,
            labor_cents: r.get(13)?,
            total_cents: total,
            amount_paid_cents: paid,
            balance_cents: (total - paid).max(0),
            payment_status: r.get(16)?,
            mileage_in: r.get(17)?,
            created_at: r.get(18)?,
            delivered_at: r.get(19)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
