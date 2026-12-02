use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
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
        .route("/properties", post(create_property))
        .route("/properties/{id}/units", post(create_unit))
        .route("/units/{id}", delete(delete_unit))
        .route("/leases", post(create_lease))
        .route("/leases/{id}/collect-rent", post(collect_rent))
        .route("/leases/{id}/terminate", post(terminate_lease))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReUnit {
    pub id: String,
    pub property_id: String,
    pub unit_number: String,
    pub unit_type: String,
    pub floor: String,
    pub monthly_rent_cents: i64,
    pub is_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReProperty {
    pub id: String,
    pub name: String,
    pub property_type: String,
    pub location: String,
    pub description: String,
    pub total_units: usize,
    pub vacant_units: usize,
    pub from_rent_cents: i64,
    pub units: Vec<ReUnit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReLease {
    pub id: String,
    pub property_id: String,
    pub property_name: String,
    pub unit_id: String,
    pub unit_number: String,
    pub tenant_name: String,
    pub tenant_phone: String,
    pub tenant_email: String,
    pub monthly_rent_cents: i64,
    pub deposit_cents: i64,
    pub deposit_paid_cents: i64,
    pub start_date: String,
    pub end_date: String,
    pub paid_until: String,
    pub status: String,
    pub is_overdue: bool,
    pub is_expired: bool,
    pub arrears_cents: i64,
    pub deposit_refunded_cents: i64,
    pub deposit_retained_cents: i64,
    pub notes: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let properties = fetch_properties(conn)?;
            let leases = fetch_leases(conn)?;

            let total_units: usize = properties.iter().map(|p| p.total_units).sum();
            let vacant_units: usize = properties.iter().map(|p| p.vacant_units).sum();
            let active_leases: Vec<&ReLease> =
                leases.iter().filter(|l| l.status == "active").collect();
            let total_arrears_cents: i64 = active_leases.iter().map(|l| l.arrears_cents).sum();
            let deposits_held_cents: i64 = active_leases.iter().map(|l| l.deposit_paid_cents).sum();
            let overdue_count = active_leases.iter().filter(|l| l.is_overdue).count();

            Ok(json!({
                "kpis": {
                    "total_properties": properties.len(),
                    "total_units": total_units,
                    "vacant_units": vacant_units,
                    "active_leases": active_leases.len(),
                    "overdue_leases": overdue_count,
                    "total_arrears_cents": total_arrears_cents,
                    "deposits_held_cents": deposits_held_cents
                },
                "properties": properties,
                "leases": leases
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreatePropertyRequest {
    name: String,
    property_type: Option<String>,
    location: Option<String>,
    description: Option<String>,
}

async fn create_property(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePropertyRequest>,
) -> AppResult<(StatusCode, Json<ReProperty>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Property name is required."));
    }
    let property = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let ptype = payload
                .property_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Rental Building")
                .to_string();
            let loc = payload.location.unwrap_or_default().trim().to_string();
            let desc = payload.description.unwrap_or_default().trim().to_string();
            conn.execute(
                "INSERT INTO re_properties (id, name, property_type, location, description, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, name, ptype, loc, desc, Utc::now().to_rfc3339()],
            )?;
            Ok(ReProperty {
                id,
                name,
                property_type: ptype,
                location: loc,
                description: desc,
                total_units: 0,
                vacant_units: 0,
                from_rent_cents: 0,
                units: Vec::new(),
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(property)))
}

#[derive(Debug, Deserialize)]
struct CreateUnitRequest {
    unit_number: String,
    unit_type: Option<String>,
    floor: Option<String>,
    monthly_rent_cents: i64,
}

async fn create_unit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(property_id): Path<String>,
    Json(payload): Json<CreateUnitRequest>,
) -> AppResult<(StatusCode, Json<ReUnit>)> {
    let unit_number = payload.unit_number.trim().to_uppercase();
    if unit_number.is_empty() {
        return Err(AppError::bad_request("Unit number is required."));
    }
    let unit = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let utype = payload
                .unit_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1BR")
                .to_string();
            let floor = payload
                .floor
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Ground")
                .to_string();
            let rent = payload.monthly_rent_cents.max(0);
            conn.execute(
                "INSERT INTO re_units (id, property_id, unit_number, unit_type, floor, monthly_rent_cents, is_available, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
                params![id, property_id, unit_number, utype, floor, rent, Utc::now().to_rfc3339()],
            )?;
            Ok(ReUnit {
                id,
                property_id,
                unit_number,
                unit_type: utype,
                floor,
                monthly_rent_cents: rent,
                is_available: true,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(unit)))
}

async fn delete_unit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let avail: Option<i64> = conn
                .query_row(
                    "SELECT is_available FROM re_units WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;
            match avail {
                None => return Err(AppError::not_found("Unit not found.")),
                Some(0) => {
                    return Err(AppError::bad_request(
                        "Cannot delete an occupied unit. Terminate its lease first.",
                    ));
                }
                _ => {}
            }
            conn.execute("DELETE FROM re_units WHERE id = ?1", params![id])?;
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateLeaseRequest {
    unit_id: String,
    tenant_name: String,
    tenant_phone: Option<String>,
    tenant_email: Option<String>,
    monthly_rent_cents: i64,
    deposit_cents: Option<i64>,
    #[serde(default)]
    deposit_payments: Vec<PaymentPart>,
    start_date: String,
    end_date: String,
    notes: Option<String>,
}

async fn create_lease(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateLeaseRequest>,
) -> AppResult<(StatusCode, Json<ReLease>)> {
    let tenant_name = payload.tenant_name.trim().to_string();
    if tenant_name.is_empty() {
        return Err(AppError::bad_request("Tenant name is required."));
    }
    if payload.monthly_rent_cents <= 0 {
        return Err(AppError::bad_request(
            "Monthly rent must be greater than zero.",
        ));
    }
    NaiveDate::parse_from_str(&payload.start_date, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid start_date; expected YYYY-MM-DD."))?;
    NaiveDate::parse_from_str(&payload.end_date, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid end_date; expected YYYY-MM-DD."))?;

    let lease = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let unit_row: Option<(String, String, String, i64)> = tx
                .query_row(
                    "SELECT u.property_id, p.name, u.unit_number, u.is_available
                     FROM re_units u
                     JOIN re_properties p ON p.id = u.property_id
                     WHERE u.id = ?1",
                    params![payload.unit_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;

            let Some((property_id, property_name, unit_number, is_avail)) = unit_row else {
                return Err(AppError::not_found("Unit not found."));
            };
            if is_avail == 0 {
                return Err(AppError::conflict(format!(
                    "Unit {unit_number} is already leased."
                )));
            }

            let deposit_agreed = payload.deposit_cents.unwrap_or(payload.monthly_rent_cents).max(0);
            let (dep_parts, _, dep_paid) = normalize_payment_parts(&payload.deposit_payments, None)?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let id = Uuid::new_v4().to_string();

            tx.execute(
                "INSERT INTO re_leases (id, property_id, property_name, unit_id, unit_number,
                    tenant_name, tenant_phone, tenant_email, monthly_rent_cents, deposit_cents,
                    deposit_paid_cents, start_date, end_date, paid_until, status, notes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?12, 'active', ?14, ?15)",
                params![
                    id,
                    property_id,
                    property_name,
                    payload.unit_id,
                    unit_number,
                    tenant_name,
                    payload.tenant_phone.unwrap_or_default().trim(),
                    payload.tenant_email.unwrap_or_default().trim(),
                    payload.monthly_rent_cents,
                    deposit_agreed,
                    dep_paid,
                    payload.start_date,
                    payload.end_date,
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;

            tx.execute(
                "UPDATE re_units SET is_available = 0 WHERE id = ?1",
                params![payload.unit_id],
            )?;

            // Security deposit held is recorded in accounts (category: Tenant Security Deposit)
            if dep_paid > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "real_estate",
                    "Security Deposits Held",
                    &format!("Security deposit · {property_name} Unit {unit_number} ({tenant_name})"),
                    &today,
                    &unit_number,
                    None,
                    &dep_parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_lease_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load created lease"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(lease)))
}

#[derive(Debug, Deserialize)]
struct CollectRentRequest {
    amount_cents: i64,
    payments: Vec<PaymentPart>,
}

async fn collect_rent(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CollectRentRequest>,
) -> AppResult<Json<ReLease>> {
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request(
            "Rent amount must be greater than zero.",
        ));
    }

    let lease = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_lease_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Lease not found."))?;
            if existing.status != "active" {
                return Err(AppError::bad_request(
                    "Cannot collect rent on a terminated lease.",
                ));
            }

            let (parts, _, _) =
                normalize_payment_parts(&payload.payments, Some(payload.amount_cents))?;

            let current_paid_until = NaiveDate::parse_from_str(&existing.paid_until, "%Y-%m-%d")
                .unwrap_or_else(|_| Utc::now().date_naive());
            let new_paid_until = advance_paid_until(
                current_paid_until,
                payload.amount_cents,
                existing.monthly_rent_cents,
            );
            let new_paid_until_str = new_paid_until.format("%Y-%m-%d").to_string();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            tx.execute(
                "UPDATE re_leases SET paid_until = ?1 WHERE id = ?2",
                params![new_paid_until_str, id],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "real_estate",
                "Rental Income",
                &format!(
                    "Rent {} Unit {} ({}) — paid until {}",
                    existing.property_name,
                    existing.unit_number,
                    existing.tenant_name,
                    new_paid_until_str
                ),
                &today,
                &existing.unit_number,
                None,
                &parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            fetch_lease_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Lease not found."))
        })
        .await?;

    Ok(Json(lease))
}

#[derive(Debug, Deserialize)]
struct TerminateLeaseRequest {
    #[serde(default)]
    refund_payments: Vec<PaymentPart>,
}

async fn terminate_lease(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<TerminateLeaseRequest>,
) -> AppResult<Json<ReLease>> {
    let lease = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_lease_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Lease not found."))?;
            if existing.status != "active" {
                return Err(AppError::conflict("Lease is already terminated."));
            }

            let (refund_parts, _, refunded_cents) =
                normalize_payment_parts(&payload.refund_payments, None)?;
            if refunded_cents > existing.deposit_paid_cents {
                return Err(AppError::bad_request(
                    "Refunded deposit cannot exceed deposit actually held.",
                ));
            }
            let retained_cents = (existing.deposit_paid_cents - refunded_cents).max(0);
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            if refunded_cents > 0 {
                record_split_transactions(
                    &tx,
                    "expense",
                    "real_estate",
                    "Deposit Refunds",
                    &format!(
                        "Deposit refund · {} Unit {} ({})",
                        existing.property_name, existing.unit_number, existing.tenant_name
                    ),
                    &today,
                    &existing.unit_number,
                    None,
                    &refund_parts,
                    Some(&user.id),
                )?;
            }

            tx.execute(
                "UPDATE re_leases
                 SET status = 'terminated', deposit_refunded_cents = ?1, deposit_retained_cents = ?2, terminated_at = ?3
                 WHERE id = ?4",
                params![refunded_cents, retained_cents, now, id],
            )?;
            tx.execute(
                "UPDATE re_units SET is_available = 1 WHERE id = ?1",
                params![existing.unit_id],
            )?;

            tx.commit()?;
            fetch_lease_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Lease not found."))
        })
        .await?;

    Ok(Json(lease))
}

fn advance_paid_until(from: NaiveDate, amount_cents: i64, monthly_rent_cents: i64) -> NaiveDate {
    if monthly_rent_cents <= 0 {
        return from;
    }
    let whole_months = amount_cents / monthly_rent_cents;
    let rem_cents = amount_cents % monthly_rent_cents;
    let extra_days = ((rem_cents as f64 / monthly_rent_cents as f64) * 30.0).round() as i64;

    let mut year = from.year();
    let mut month = from.month() as i32 + whole_months as i32;
    while month > 12 {
        month -= 12;
        year += 1;
    }
    let day = from.day().min(28);
    let advanced = NaiveDate::from_ymd_opt(year, month as u32, day).unwrap_or(from);
    advanced + Duration::days(extra_days)
}

fn compute_arrears(paid_until: &str, monthly_rent_cents: i64, active: bool) -> (bool, i64) {
    if !active || monthly_rent_cents <= 0 {
        return (false, 0);
    }
    let today = Utc::now().date_naive();
    let Ok(pu) = NaiveDate::parse_from_str(paid_until, "%Y-%m-%d") else {
        return (false, 0);
    };
    if today <= pu {
        return (false, 0);
    }
    let days_overdue = (today - pu).num_days();
    let months_started = ((days_overdue - 1) / 30) + 1;
    (true, months_started * monthly_rent_cents)
}

fn fetch_properties(conn: &Connection) -> AppResult<Vec<ReProperty>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, property_type, location, description FROM re_properties ORDER BY name ASC",
    )?;
    let props: Vec<(String, String, String, String, String)> = stmt
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out = Vec::with_capacity(props.len());
    for (id, name, property_type, location, description) in props {
        let mut ustmt = conn.prepare(
            "SELECT id, property_id, unit_number, unit_type, floor, monthly_rent_cents, is_available
             FROM re_units
             WHERE property_id = ?1
             ORDER BY unit_number ASC",
        )?;
        let units: Vec<ReUnit> = ustmt
            .query_map(params![id], |r| {
                Ok(ReUnit {
                    id: r.get(0)?,
                    property_id: r.get(1)?,
                    unit_number: r.get(2)?,
                    unit_type: r.get(3)?,
                    floor: r.get(4)?,
                    monthly_rent_cents: r.get(5)?,
                    is_available: r.get::<_, i64>(6)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let total_units = units.len();
        let vacant_units = units.iter().filter(|u| u.is_available).count();
        let from_rent_cents = units
            .iter()
            .map(|u| u.monthly_rent_cents)
            .filter(|v| *v > 0)
            .min()
            .unwrap_or(0);

        out.push(ReProperty {
            id,
            name,
            property_type,
            location,
            description,
            total_units,
            vacant_units,
            from_rent_cents,
            units,
        });
    }
    Ok(out)
}

fn fetch_leases(conn: &Connection) -> AppResult<Vec<ReLease>> {
    let mut stmt = conn.prepare(
        "SELECT id, property_id, property_name, unit_id, unit_number, tenant_name, tenant_phone,
                tenant_email, monthly_rent_cents, deposit_cents, deposit_paid_cents, start_date,
                end_date, paid_until, status, deposit_refunded_cents, deposit_retained_cents, notes
         FROM re_leases
         ORDER BY CASE status WHEN 'active' THEN 0 ELSE 1 END ASC, paid_until ASC",
    )?;
    let rows = stmt.query_map([], map_lease_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_lease_by_id(conn: &Connection, id: &str) -> AppResult<Option<ReLease>> {
    let item = conn
        .query_row(
            "SELECT id, property_id, property_name, unit_id, unit_number, tenant_name, tenant_phone,
                    tenant_email, monthly_rent_cents, deposit_cents, deposit_paid_cents, start_date,
                    end_date, paid_until, status, deposit_refunded_cents, deposit_retained_cents, notes
             FROM re_leases
             WHERE id = ?1",
            params![id],
            map_lease_row,
        )
        .optional()?;
    Ok(item)
}

fn map_lease_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReLease> {
    let monthly_rent: i64 = row.get(8)?;
    let end_date: String = row.get(12)?;
    let paid_until: String = row.get(13)?;
    let status: String = row.get(14)?;
    let active = status == "active";
    let (is_overdue, arrears_cents) = compute_arrears(&paid_until, monthly_rent, active);
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let is_expired = active && end_date < today;

    Ok(ReLease {
        id: row.get(0)?,
        property_id: row.get(1)?,
        property_name: row.get(2)?,
        unit_id: row.get(3)?,
        unit_number: row.get(4)?,
        tenant_name: row.get(5)?,
        tenant_phone: row.get(6)?,
        tenant_email: row.get(7)?,
        monthly_rent_cents: monthly_rent,
        deposit_cents: row.get(9)?,
        deposit_paid_cents: row.get(10)?,
        start_date: row.get(11)?,
        end_date,
        paid_until,
        status,
        is_overdue,
        is_expired,
        arrears_cents,
        deposit_refunded_cents: row.get(15)?,
        deposit_retained_cents: row.get(16)?,
        notes: row.get(17)?,
    })
}
