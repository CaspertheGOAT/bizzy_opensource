use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::modules::retail::{
    PosSale, SaleLine, fetch_sale_by_id, fetch_sales_by_module, next_code,
};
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
        .route("/sales", post(create_service_sale))
        .route("/appointments", post(create_appointment))
        .route("/appointments/{id}/status", post(update_appointment_status))
        .route("/appointments/{id}/complete", post(complete_and_charge))
        .route("/commissions/{id}/pay", post(pay_commission))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceAppointment {
    pub id: String,
    pub client_name: String,
    pub client_phone: String,
    pub service_product_id: Option<String>,
    pub service_name: String,
    pub price_cents: i64,
    pub staff_name: String,
    pub commission_rate: f64,
    pub scheduled_at: String,
    pub status: String,
    pub sale_id: Option<String>,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaffCommission {
    pub id: String,
    pub staff_name: String,
    pub module: String,
    pub sale_id: String,
    pub sale_amount_cents: i64,
    pub rate_pct: f64,
    pub commission_cents: i64,
    pub status: String,
    pub paid_at: Option<String>,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let sales = fetch_sales_by_module(conn, "service", 40)?;
            let appointments = fetch_appointments(conn, 50)?;
            let commissions = fetch_commissions(conn, 50)?;
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let today_sales_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(total_cents), 0) FROM pos_sales WHERE module = 'service' AND sale_date = ?1 AND returned = 0",
                params![today],
                |r| r.get(0),
            )?;
            let upcoming_appointments: i64 = conn.query_row(
                "SELECT COUNT(*) FROM service_appointments WHERE status IN ('pending', 'confirmed')",
                [],
                |r| r.get(0),
            )?;
            let pending_commissions_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(commission_cents), 0) FROM staff_commissions WHERE status = 'pending'",
                [],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "today_sales_cents": today_sales_cents,
                    "upcoming_appointments": upcoming_appointments,
                    "pending_commissions_cents": pending_commissions_cents,
                    "total_sales_count": sales.len()
                },
                "sales": sales,
                "appointments": appointments,
                "commissions": commissions
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateServiceSaleRequest {
    customer_name: Option<String>,
    served_by: String,
    commission_rate: Option<f64>,
    items: Vec<SaleLine>,
    discount_cents: Option<i64>,
    payments: Vec<PaymentPart>,
    notes: Option<String>,
}

async fn create_service_sale(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateServiceSaleRequest>,
) -> AppResult<(StatusCode, Json<PosSale>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Select at least one service to charge.",
        ));
    }

    let sale = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let served_by = payload.served_by.trim();
            let staff = if served_by.is_empty() {
                user.full_name.clone()
            } else {
                served_by.to_string()
            };
            let rate = payload.commission_rate.unwrap_or(10.0).clamp(0.0, 100.0);

            let mut subtotal = 0_i64;
            let mut lines = Vec::with_capacity(payload.items.len());
            for item in payload.items {
                let qty = item.quantity.max(1);
                let unit = item.unit_price_cents.max(0);
                let line_total = unit * qty;
                subtotal += line_total;
                lines.push(SaleLine {
                    product_id: item.product_id,
                    name: item.name,
                    variant: item.variant,
                    quantity: qty,
                    unit_price_cents: unit,
                    line_total_cents: line_total,
                });
            }

            let discount = payload.discount_cents.unwrap_or(0).clamp(0, subtotal);
            let total = subtotal - discount;
            let (payments, payment_summary, paid) =
                normalize_payment_parts(&payload.payments, Some(total))?;

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let sale_id = Uuid::new_v4().to_string();
            let sale_code = next_code(&tx, "pos_sales", "sale_code", "SRV")?;
            let customer_name = payload
                .customer_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Walk-in Client")
                .to_string();

            tx.execute(
                "INSERT INTO pos_sales (id, sale_code, module, contact_id, customer_name, subtotal_cents,
                    discount_cents, total_cents, amount_paid_cents, payment_status, payment_summary,
                    payments_json, items_json, served_by, returned, notes, sale_date, created_by, created_at)
                 VALUES (?1, ?2, 'service', NULL, ?3, ?4, ?5, ?6, ?7, 'paid', ?8, ?9, ?10, ?11, 0, ?12, ?13, ?14, ?15)",
                params![
                    sale_id,
                    sale_code,
                    customer_name,
                    subtotal,
                    discount,
                    total,
                    paid,
                    payment_summary,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    staff,
                    payload.notes.unwrap_or_default().trim(),
                    today,
                    user.id,
                    now
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "service",
                "Service Sales",
                &format!("Service {sale_code} · {customer_name} (by {staff})"),
                &today,
                &sale_code,
                None,
                &payments,
                Some(&user.id),
            )?;

            // Record automatic staff commission in the same transaction
            let comm_cents = ((total as f64) * (rate / 100.0)).round() as i64;
            if comm_cents > 0 {
                tx.execute(
                    "INSERT INTO staff_commissions (id, staff_name, module, sale_id, sale_amount_cents, rate_pct, commission_cents, status, created_at)
                     VALUES (?1, ?2, 'service', ?3, ?4, ?5, ?6, 'pending', ?7)",
                    params![
                        Uuid::new_v4().to_string(),
                        staff,
                        sale_id,
                        total,
                        rate,
                        comm_cents,
                        now
                    ],
                )?;
            }

            tx.commit()?;
            fetch_sale_by_id(conn, &sale_id)?
                .ok_or_else(|| AppError::internal("Failed to load service sale"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(sale)))
}

#[derive(Debug, Deserialize)]
struct CreateAppointmentRequest {
    client_name: String,
    client_phone: Option<String>,
    service_product_id: Option<String>,
    service_name: String,
    price_cents: i64,
    staff_name: Option<String>,
    commission_rate: Option<f64>,
    scheduled_at: String,
    notes: Option<String>,
}

async fn create_appointment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAppointmentRequest>,
) -> AppResult<(StatusCode, Json<ServiceAppointment>)> {
    let client_name = payload.client_name.trim().to_string();
    let service_name = payload.service_name.trim().to_string();
    if client_name.is_empty() || service_name.is_empty() {
        return Err(AppError::bad_request(
            "Client name and service name are required.",
        ));
    }
    let staff_name = payload
        .staff_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();
    let commission_rate = payload.commission_rate.unwrap_or(10.0).clamp(0.0, 100.0);

    let appt = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO service_appointments (id, client_name, client_phone, service_product_id,
                    service_name, price_cents, staff_name, commission_rate, scheduled_at, status,
                    notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'confirmed', ?10, ?11, ?11)",
                params![
                    id,
                    client_name,
                    payload.client_phone.unwrap_or_default().trim(),
                    payload.service_product_id,
                    service_name,
                    payload.price_cents.max(0),
                    staff_name,
                    commission_rate,
                    payload.scheduled_at.trim(),
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;
            fetch_appointment_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load created appointment"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(appt)))
}

#[derive(Debug, Deserialize)]
struct UpdateAppointmentStatusRequest {
    status: String,
}

async fn update_appointment_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateAppointmentStatusRequest>,
) -> AppResult<Json<ServiceAppointment>> {
    if !matches!(
        payload.status.as_str(),
        "pending" | "confirmed" | "no_show" | "cancelled"
    ) {
        return Err(AppError::bad_request(
            "Status must be pending, confirmed, no_show, or cancelled.",
        ));
    }
    let appt = state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE service_appointments SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status != 'completed'",
                params![payload.status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found(
                    "Appointment not found or already completed.",
                ));
            }
            fetch_appointment_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Appointment not found."))
        })
        .await?;

    Ok(Json(appt))
}

#[derive(Debug, Deserialize)]
struct CompleteChargeRequest {
    payments: Vec<PaymentPart>,
    staff_name: Option<String>,
}

/// Complete & Charge: converts an appointment into a paid service sale + commission in one transaction.
async fn complete_and_charge(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CompleteChargeRequest>,
) -> AppResult<Json<Value>> {
    let result = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let appt = fetch_appointment_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Appointment not found."))?;
            if appt.status == "completed" {
                return Err(AppError::conflict("Appointment is already completed and charged."));
            }

            let (payments, payment_summary, paid) =
                normalize_payment_parts(&payload.payments, Some(appt.price_cents))?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let sale_id = Uuid::new_v4().to_string();
            let sale_code = next_code(&tx, "pos_sales", "sale_code", "SRV")?;
            let staff = payload
                .staff_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&appt.staff_name)
                .to_string();

            let lines = vec![SaleLine {
                product_id: appt.service_product_id.clone(),
                name: appt.service_name.clone(),
                variant: String::new(),
                quantity: 1,
                unit_price_cents: appt.price_cents,
                line_total_cents: appt.price_cents,
            }];

            tx.execute(
                "INSERT INTO pos_sales (id, sale_code, module, contact_id, customer_name, subtotal_cents,
                    discount_cents, total_cents, amount_paid_cents, payment_status, payment_summary,
                    payments_json, items_json, served_by, returned, notes, sale_date, created_by, created_at)
                 VALUES (?1, ?2, 'service', NULL, ?3, ?4, 0, ?4, ?5, 'paid', ?6, ?7, ?8, ?9, 0, 'Completed appointment', ?10, ?11, ?12)",
                params![
                    sale_id,
                    sale_code,
                    appt.client_name,
                    appt.price_cents,
                    paid,
                    payment_summary,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    staff,
                    today,
                    user.id,
                    now
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "service",
                "Service Sales",
                &format!("Appointment {sale_code} · {} ({})", appt.service_name, appt.client_name),
                &today,
                &sale_code,
                None,
                &payments,
                Some(&user.id),
            )?;

            let comm_cents = ((appt.price_cents as f64) * (appt.commission_rate / 100.0)).round() as i64;
            if comm_cents > 0 {
                tx.execute(
                    "INSERT INTO staff_commissions (id, staff_name, module, sale_id, sale_amount_cents, rate_pct, commission_cents, status, created_at)
                     VALUES (?1, ?2, 'service', ?3, ?4, ?5, ?6, 'pending', ?7)",
                    params![
                        Uuid::new_v4().to_string(),
                        staff,
                        sale_id,
                        appt.price_cents,
                        appt.commission_rate,
                        comm_cents,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE service_appointments SET status = 'completed', sale_id = ?1, staff_name = ?2, updated_at = ?3 WHERE id = ?4",
                params![sale_id, staff, now, id],
            )?;

            tx.commit()?;
            let updated = fetch_appointment_by_id(conn, &id)?;
            let sale = fetch_sale_by_id(conn, &sale_id)?;
            Ok(json!({ "appointment": updated, "sale": sale }))
        })
        .await?;

    Ok(Json(result))
}

#[derive(Debug, Deserialize)]
struct PayCommissionRequest {
    account: Option<String>,
}

async fn pay_commission(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<PayCommissionRequest>,
) -> AppResult<Json<Value>> {
    let acc = normalize_account(payload.account.as_deref().unwrap_or("Mpesa"))?;
    state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, i64, String)> = tx
                .query_row(
                    "SELECT staff_name, commission_cents, status FROM staff_commissions WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((staff_name, amt, status)) = row else {
                return Err(AppError::not_found("Commission not found."));
            };
            if status == "paid" {
                return Err(AppError::conflict("Commission has already been paid."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            tx.execute(
                "UPDATE staff_commissions SET status = 'paid', paid_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;

            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                    payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                    tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'expense', 'Staff Commissions', ?2, ?3, ?4, ?5, ?6, 'service', '', '', NULL, NULL, 1, 'Commission payout', ?7, ?8, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    format!("Commission payout · {staff_name}"),
                    amt,
                    today,
                    account_to_payment_method(&acc),
                    acc,
                    user.id,
                    now
                ],
            )?;

            tx.commit()?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "paid": true })))
}

fn fetch_appointments(conn: &Connection, limit: i64) -> AppResult<Vec<ServiceAppointment>> {
    let mut stmt = conn.prepare(
        "SELECT id, client_name, client_phone, service_product_id, service_name, price_cents,
                staff_name, commission_rate, scheduled_at, status, sale_id, notes, created_at
         FROM service_appointments
         ORDER BY CASE status WHEN 'confirmed' THEN 0 WHEN 'pending' THEN 1 ELSE 2 END ASC, scheduled_at ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_appt_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_appointment_by_id(conn: &Connection, id: &str) -> AppResult<Option<ServiceAppointment>> {
    let item = conn
        .query_row(
            "SELECT id, client_name, client_phone, service_product_id, service_name, price_cents,
                    staff_name, commission_rate, scheduled_at, status, sale_id, notes, created_at
             FROM service_appointments
             WHERE id = ?1",
            params![id],
            map_appt_row,
        )
        .optional()?;
    Ok(item)
}

fn map_appt_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ServiceAppointment> {
    Ok(ServiceAppointment {
        id: row.get(0)?,
        client_name: row.get(1)?,
        client_phone: row.get(2)?,
        service_product_id: row.get(3)?,
        service_name: row.get(4)?,
        price_cents: row.get(5)?,
        staff_name: row.get(6)?,
        commission_rate: row.get(7)?,
        scheduled_at: row.get(8)?,
        status: row.get(9)?,
        sale_id: row.get(10)?,
        notes: row.get(11)?,
        created_at: row.get(12)?,
    })
}

fn fetch_commissions(conn: &Connection, limit: i64) -> AppResult<Vec<StaffCommission>> {
    let mut stmt = conn.prepare(
        "SELECT id, staff_name, module, sale_id, sale_amount_cents, rate_pct, commission_cents,
                status, paid_at, created_at
         FROM staff_commissions
         ORDER BY CASE status WHEN 'pending' THEN 0 ELSE 1 END ASC, created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(StaffCommission {
            id: r.get(0)?,
            staff_name: r.get(1)?,
            module: r.get(2)?,
            sale_id: r.get(3)?,
            sale_amount_cents: r.get(4)?,
            rate_pct: r.get(5)?,
            commission_cents: r.get(6)?,
            status: r.get(7)?,
            paid_at: r.get(8)?,
            created_at: r.get(9)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
