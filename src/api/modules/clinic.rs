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
        .route("/patients", post(create_patient))
        .route("/patients/{id}", delete(delete_patient))
        .route("/batches", post(create_batch))
        .route("/visits", post(create_visit))
        .route("/visits/{id}/notes", put(update_visit_notes))
        .route("/visits/{id}/dispense", post(dispense_batch))
        .route("/visits/{id}/pay", post(pay_visit))
}

#[derive(Debug, Clone, Serialize)]
pub struct ClinicPatient {
    pub id: String,
    pub patient_code: String,
    pub full_name: String,
    pub phone: String,
    pub email: String,
    pub date_of_birth: String,
    pub gender: String,
    pub blood_group: String,
    pub allergies: String,
    pub insurance_provider: String,
    pub insurance_number: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PharmacyBatch {
    pub id: String,
    pub product_id: Option<String>,
    pub product_name: String,
    pub batch_no: String,
    pub expiry_date: String,
    pub qty_remaining: i64,
    pub unit_cost_cents: i64,
    pub unit_price_cents: i64,
    pub is_expired: bool,
    pub expiring_soon: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DispensedItem {
    pub batch_id: String,
    pub product_name: String,
    pub batch_no: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub line_total_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClinicVisit {
    pub id: String,
    pub visit_code: String,
    pub patient_id: String,
    pub patient_name: String,
    pub doctor_name: String,
    pub visit_date: String,
    pub chief_complaint: String,
    pub diagnosis: String,
    pub prescription_notes: String,
    pub consultation_fee_cents: i64,
    pub pharmacy_total_cents: i64,
    pub total_cents: i64,
    pub insurance_covered_cents: i64,
    pub amount_paid_cents: i64,
    pub balance_cents: i64,
    pub payment_status: String,
    pub status: String,
    pub items: Vec<DispensedItem>,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let patients = fetch_patients(conn)?;
            let batches = fetch_batches(conn)?;
            let visits = fetch_visits(conn)?;

            let visits_today = visits.iter().filter(|v| v.visit_date == today).count();
            let active_visits = visits.iter().filter(|v| v.status != "completed").count();
            let expiring_or_expired = batches
                .iter()
                .filter(|b| b.qty_remaining > 0 && (b.is_expired || b.expiring_soon))
                .count();
            let unpaid_balance_cents: i64 = visits.iter().map(|v| v.balance_cents).sum();
            let revenue_collected_cents: i64 = visits.iter().map(|v| v.amount_paid_cents).sum();

            Ok(json!({
                "kpis": {
                    "total_patients": patients.len(),
                    "visits_today": visits_today,
                    "active_visits": active_visits,
                    "expiring_batches": expiring_or_expired,
                    "unpaid_balance_cents": unpaid_balance_cents,
                    "revenue_collected_cents": revenue_collected_cents
                },
                "patients": patients,
                "batches": batches,
                "visits": visits
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreatePatientRequest {
    full_name: String,
    phone: Option<String>,
    email: Option<String>,
    date_of_birth: Option<String>,
    gender: Option<String>,
    blood_group: Option<String>,
    allergies: Option<String>,
    insurance_provider: Option<String>,
    insurance_number: Option<String>,
    notes: Option<String>,
}

async fn create_patient(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePatientRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::bad_request("Patient full name is required."));
    }
    let res = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("PAT");
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO clinic_patients (id, patient_code, full_name, phone, email, date_of_birth, gender, blood_group, allergies, insurance_provider, insurance_number, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
                params![
                    id,
                    code,
                    full_name,
                    payload.phone.unwrap_or_default().trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.date_of_birth.unwrap_or_default().trim(),
                    payload.gender.unwrap_or_default().trim(),
                    payload.blood_group.unwrap_or_default().trim(),
                    payload.allergies.unwrap_or_default().trim(),
                    payload.insurance_provider.unwrap_or_default().trim(),
                    payload.insurance_number.unwrap_or_default().trim(),
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;
            Ok(json!({ "id": id, "patient_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

async fn delete_patient(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let visits: i64 = conn.query_row(
                "SELECT COUNT(*) FROM clinic_visits WHERE patient_id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            if visits > 0 {
                return Err(AppError::bad_request(
                    "Cannot delete patient with existing clinical visit records.",
                ));
            }
            let deleted = conn.execute("DELETE FROM clinic_patients WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Patient not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateBatchRequest {
    product_id: Option<String>,
    product_name: String,
    batch_no: String,
    expiry_date: String,
    qty_remaining: i64,
    unit_cost_cents: Option<i64>,
    unit_price_cents: i64,
}

async fn create_batch(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateBatchRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let product_name = payload.product_name.trim().to_string();
    let batch_no = payload.batch_no.trim().to_uppercase();
    let expiry_date = payload.expiry_date.trim().to_string();
    if product_name.is_empty() || batch_no.is_empty() || expiry_date.is_empty() {
        return Err(AppError::bad_request(
            "Medicine name, batch number, and expiry date are required.",
        ));
    }
    if payload.qty_remaining <= 0 {
        return Err(AppError::bad_request("Batch quantity must be greater than zero."));
    }

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let id = Uuid::new_v4().to_string();
            let prod_id = payload
                .product_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            tx.execute(
                "INSERT INTO pharmacy_batches (id, product_id, product_name, batch_no, expiry_date, qty_remaining, unit_cost_cents, unit_price_cents, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    prod_id,
                    product_name,
                    batch_no,
                    expiry_date,
                    payload.qty_remaining,
                    payload.unit_cost_cents.unwrap_or(0).max(0),
                    payload.unit_price_cents.max(0),
                    Utc::now().to_rfc3339()
                ],
            )?;
            if let Some(ref pid) = prod_id {
                tx.execute(
                    "UPDATE products SET stock_qty = stock_qty + ?1, updated_at = ?2 WHERE id = ?3",
                    params![payload.qty_remaining, Utc::now().to_rfc3339(), pid],
                )?;
            }
            tx.commit()?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Debug, Deserialize)]
struct CreateVisitRequest {
    patient_id: String,
    doctor_name: Option<String>,
    visit_date: Option<String>,
    chief_complaint: Option<String>,
    diagnosis: Option<String>,
    prescription_notes: Option<String>,
    consultation_fee_cents: Option<i64>,
}

async fn create_visit(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateVisitRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let visit_date = payload
        .visit_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let consult_fee = payload.consultation_fee_cents.unwrap_or(0).max(0);
    let doctor = payload
        .doctor_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();

    let res = state
        .db
        .with_conn(move |conn| {
            let patient_name: Option<String> = conn
                .query_row(
                    "SELECT full_name FROM clinic_patients WHERE id = ?1",
                    params![payload.patient_id],
                    |r| r.get(0),
                )
                .optional()?;
            let patient_name =
                patient_name.ok_or_else(|| AppError::not_found("Patient not found."))?;
            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("VST");
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO clinic_visits (id, visit_code, patient_id, patient_name, doctor_name, visit_date,
                    chief_complaint, diagnosis, prescription_notes, consultation_fee_cents, pharmacy_total_cents,
                    total_cents, insurance_covered_cents, amount_paid_cents, payment_status, status, items_json,
                    created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0, ?10, 0, 0, 'unpaid', 'in_consultation', '[]', ?11, ?12, ?12)",
                params![
                    id,
                    code,
                    payload.patient_id,
                    patient_name,
                    doctor,
                    visit_date,
                    payload.chief_complaint.unwrap_or_default().trim(),
                    payload.diagnosis.unwrap_or_default().trim(),
                    payload.prescription_notes.unwrap_or_default().trim(),
                    consult_fee,
                    user.id,
                    now
                ],
            )?;
            Ok(json!({ "id": id, "visit_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct UpdateVisitNotesRequest {
    diagnosis: Option<String>,
    prescription_notes: Option<String>,
    status: Option<String>,
}

async fn update_visit_notes(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateVisitNotesRequest>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let cur: Option<(String, String, String)> = conn
                .query_row(
                    "SELECT diagnosis, prescription_notes, status FROM clinic_visits WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let (cur_d, cur_rx, cur_st) =
                cur.ok_or_else(|| AppError::not_found("Clinical visit not found."))?;
            let status = match payload.status.as_deref() {
                Some("waiting") | Some("in_consultation") | Some("dispensing")
                | Some("completed") => payload.status.unwrap(),
                Some(_) => return Err(AppError::bad_request("Invalid visit status.")),
                None => cur_st,
            };
            conn.execute(
                "UPDATE clinic_visits SET diagnosis = ?1, prescription_notes = ?2, status = ?3, updated_at = ?4 WHERE id = ?5",
                params![
                    payload.diagnosis.as_deref().map(str::trim).unwrap_or(&cur_d),
                    payload.prescription_notes.as_deref().map(str::trim).unwrap_or(&cur_rx),
                    status,
                    Utc::now().to_rfc3339(),
                    id
                ],
            )?;
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

#[derive(Debug, Deserialize)]
struct DispenseRequest {
    batch_id: String,
    quantity: i64,
}

async fn dispense_batch(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(visit_id): Path<String>,
    Json(payload): Json<DispenseRequest>,
) -> AppResult<Json<Value>> {
    if payload.quantity <= 0 {
        return Err(AppError::bad_request("Dispense quantity must be positive."));
    }
    let today_str = Utc::now().date_naive().format("%Y-%m-%d").to_string();

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let visit: Option<(i64, i64, i64, i64, String)> = tx
                .query_row(
                    "SELECT consultation_fee_cents, pharmacy_total_cents, insurance_covered_cents, amount_paid_cents, items_json
                     FROM clinic_visits WHERE id = ?1",
                    params![visit_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let (consult, pharm_total, ins_cov, paid, items_raw) =
                visit.ok_or_else(|| AppError::not_found("Clinical visit not found."))?;

            let batch: Option<(Option<String>, String, String, String, i64, i64)> = tx
                .query_row(
                    "SELECT product_id, product_name, batch_no, expiry_date, qty_remaining, unit_price_cents
                     FROM pharmacy_batches WHERE id = ?1",
                    params![payload.batch_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let (prod_id, prod_name, batch_no, expiry_date, qty_rem, unit_price) =
                batch.ok_or_else(|| AppError::not_found("Pharmacy batch not found."))?;

            if expiry_date < today_str {
                return Err(AppError::bad_request(format!(
                    "Cannot dispense expired batch {batch_no} (expired {expiry_date})."
                )));
            }
            if qty_rem < payload.quantity {
                return Err(AppError::bad_request(format!(
                    "Insufficient stock in batch {batch_no}. Available: {qty_rem}."
                )));
            }

            tx.execute(
                "UPDATE pharmacy_batches SET qty_remaining = qty_remaining - ?1 WHERE id = ?2",
                params![payload.quantity, payload.batch_id],
            )?;
            if let Some(ref pid) = prod_id {
                tx.execute(
                    "UPDATE products SET stock_qty = MAX(0, stock_qty - ?1), updated_at = ?2 WHERE id = ?3",
                    params![payload.quantity, Utc::now().to_rfc3339(), pid],
                )?;
            }

            let mut items: Vec<DispensedItem> =
                serde_json::from_str(&items_raw).unwrap_or_default();
            let line_total = unit_price * payload.quantity;
            items.push(DispensedItem {
                batch_id: payload.batch_id,
                product_name: prod_name,
                batch_no,
                quantity: payload.quantity,
                unit_price_cents: unit_price,
                line_total_cents: line_total,
            });
            let new_pharm = pharm_total + line_total;
            let new_total = consult + new_pharm;
            let pay_st = if paid + ins_cov >= new_total && new_total > 0 {
                "paid"
            } else if paid > 0 {
                "partial"
            } else {
                "unpaid"
            };

            tx.execute(
                "UPDATE clinic_visits
                 SET pharmacy_total_cents = ?1, total_cents = ?2, payment_status = ?3,
                     status = CASE WHEN status = 'completed' THEN 'completed' ELSE 'dispensing' END,
                     items_json = ?4, updated_at = ?5
                 WHERE id = ?6",
                params![
                    new_pharm,
                    new_total,
                    pay_st,
                    serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string()),
                    Utc::now().to_rfc3339(),
                    visit_id
                ],
            )?;

            tx.commit()?;
            Ok(json!({ "total_cents": new_total, "pharmacy_total_cents": new_pharm }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct PayVisitRequest {
    payments: Vec<PaymentPart>,
    insurance_covered_cents: Option<i64>,
    #[serde(default = "default_true")]
    mark_completed: bool,
    tx_date: Option<String>,
}

fn default_true() -> bool {
    true
}

async fn pay_visit(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<PayVisitRequest>,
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
            let visit: Option<(String, String, i64, i64, i64)> = tx
                .query_row(
                    "SELECT visit_code, patient_name, total_cents, insurance_covered_cents, amount_paid_cents
                     FROM clinic_visits WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let (code, patient_name, total_cents, prev_ins, prev_paid) =
                visit.ok_or_else(|| AppError::not_found("Clinical visit not found."))?;

            let add_ins = payload.insurance_covered_cents.unwrap_or(0).max(0);
            let (parts, summary, paid_sum) = normalize_payment_parts(&payload.payments, None)?;
            if paid_sum <= 0 && add_ins <= 0 {
                return Err(AppError::bad_request(
                    "Enter a payment amount or insurance coverage.",
                ));
            }
            let new_ins = prev_ins + add_ins;
            let new_paid = prev_paid + paid_sum;
            let pay_status = if new_paid + new_ins >= total_cents {
                "paid"
            } else if new_paid + new_ins > 0 {
                "partial"
            } else {
                "unpaid"
            };
            let new_status = if payload.mark_completed && pay_status == "paid" {
                "completed"
            } else {
                "dispensing"
            };

            tx.execute(
                "UPDATE clinic_visits
                 SET insurance_covered_cents = ?1, amount_paid_cents = ?2, payment_status = ?3,
                     status = ?4, updated_at = ?5
                 WHERE id = ?6",
                params![new_ins, new_paid, pay_status, new_status, Utc::now().to_rfc3339(), id],
            )?;

            if paid_sum > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "clinic",
                    "Clinic & Pharmacy",
                    &format!("Patient visit {code}: {patient_name}"),
                    &tx_date,
                    &code,
                    None,
                    &parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            Ok(json!({
                "paid_cents": new_paid,
                "insurance_covered_cents": new_ins,
                "payment_status": pay_status,
                "status": new_status,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_patients(conn: &Connection) -> AppResult<Vec<ClinicPatient>> {
    let mut stmt = conn.prepare(
        "SELECT id, patient_code, full_name, phone, email, date_of_birth, gender, blood_group,
                allergies, insurance_provider, insurance_number, notes, created_at
         FROM clinic_patients ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ClinicPatient {
            id: r.get(0)?,
            patient_code: r.get(1)?,
            full_name: r.get(2)?,
            phone: r.get(3)?,
            email: r.get(4)?,
            date_of_birth: r.get(5)?,
            gender: r.get(6)?,
            blood_group: r.get(7)?,
            allergies: r.get(8)?,
            insurance_provider: r.get(9)?,
            insurance_number: r.get(10)?,
            notes: r.get(11)?,
            created_at: r.get(12)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_batches(conn: &Connection) -> AppResult<Vec<PharmacyBatch>> {
    let today = Utc::now().date_naive();
    let today_str = today.format("%Y-%m-%d").to_string();
    let soon_str = (today + Duration::days(60)).format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT id, product_id, product_name, batch_no, expiry_date, qty_remaining, unit_cost_cents, unit_price_cents
         FROM pharmacy_batches ORDER BY expiry_date ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let exp: String = r.get(4)?;
        let is_expired = exp < today_str;
        let expiring_soon = !is_expired && exp <= soon_str;
        Ok(PharmacyBatch {
            id: r.get(0)?,
            product_id: r.get(1)?,
            product_name: r.get(2)?,
            batch_no: r.get(3)?,
            expiry_date: exp,
            qty_remaining: r.get(5)?,
            unit_cost_cents: r.get(6)?,
            unit_price_cents: r.get(7)?,
            is_expired,
            expiring_soon,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_visits(conn: &Connection) -> AppResult<Vec<ClinicVisit>> {
    let mut stmt = conn.prepare(
        "SELECT id, visit_code, patient_id, patient_name, doctor_name, visit_date, chief_complaint,
                diagnosis, prescription_notes, consultation_fee_cents, pharmacy_total_cents,
                total_cents, insurance_covered_cents, amount_paid_cents, payment_status, status,
                items_json, created_at
         FROM clinic_visits ORDER BY visit_date DESC, created_at DESC LIMIT 120",
    )?;
    let rows = stmt.query_map([], |r| {
        let total: i64 = r.get(11)?;
        let ins: i64 = r.get(12)?;
        let paid: i64 = r.get(13)?;
        let items_raw: String = r.get(16)?;
        Ok(ClinicVisit {
            id: r.get(0)?,
            visit_code: r.get(1)?,
            patient_id: r.get(2)?,
            patient_name: r.get(3)?,
            doctor_name: r.get(4)?,
            visit_date: r.get(5)?,
            chief_complaint: r.get(6)?,
            diagnosis: r.get(7)?,
            prescription_notes: r.get(8)?,
            consultation_fee_cents: r.get(9)?,
            pharmacy_total_cents: r.get(10)?,
            total_cents: total,
            insurance_covered_cents: ins,
            amount_paid_cents: paid,
            balance_cents: (total - ins - paid).max(0),
            payment_status: r.get(14)?,
            status: r.get(15)?,
            items: serde_json::from_str(&items_raw).unwrap_or_default(),
            created_at: r.get(17)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
