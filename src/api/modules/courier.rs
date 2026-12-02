use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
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
        .route("/shipments", post(dispatch_shipment))
        .route("/shipments/{id}/transit", post(mark_in_transit))
        .route("/shipments/{id}/deliver", post(mark_delivered))
        .route("/shipments/{id}/return", post(mark_returned))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourierVehicle {
    pub id: String,
    pub plate_number: String,
    pub vehicle_type: String,
    pub driver_name: String,
    pub driver_phone: String,
    pub status: String,
    pub active_parcels: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourierShipment {
    pub id: String,
    pub tracking_id: String,
    pub sender_name: String,
    pub sender_phone: String,
    pub recipient_name: String,
    pub recipient_phone: String,
    pub origin: String,
    pub destination: String,
    pub package_desc: String,
    pub fee_cents: i64,
    pub payment_mode: String,
    pub payment_status: String,
    pub payments: Vec<PaymentPart>,
    pub delivery_status: String,
    pub vehicle_id: Option<String>,
    pub vehicle_plate: String,
    pub return_reason: String,
    pub notes: String,
    pub dispatched_at: String,
    pub delivered_at: Option<String>,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let vehicles = fetch_vehicles(conn)?;
            let shipments = fetch_shipments(conn, 60)?;

            let on_road: i64 = conn.query_row(
                "SELECT COUNT(*) FROM courier_shipments WHERE delivery_status IN ('dispatched', 'in_transit')",
                [],
                |r| r.get(0),
            )?;
            let delivered: i64 = conn.query_row(
                "SELECT COUNT(*) FROM courier_shipments WHERE delivery_status = 'delivered'",
                [],
                |r| r.get(0),
            )?;
            let cod_pending_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(fee_cents), 0) FROM courier_shipments WHERE payment_status = 'pending' AND delivery_status != 'returned'",
                [],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "on_road": on_road,
                    "delivered": delivered,
                    "cod_pending_cents": cod_pending_cents,
                    "active_vehicles": vehicles.iter().filter(|v| v.status == "active").count()
                },
                "vehicles": vehicles,
                "shipments": shipments
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateVehicleRequest {
    plate_number: String,
    vehicle_type: Option<String>,
    driver_name: String,
    driver_phone: Option<String>,
    status: Option<String>,
}

async fn create_vehicle(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateVehicleRequest>,
) -> AppResult<(StatusCode, Json<CourierVehicle>)> {
    let plate = payload.plate_number.trim().to_uppercase();
    let driver = payload.driver_name.trim().to_string();
    if plate.is_empty() || driver.is_empty() {
        return Err(AppError::bad_request(
            "Vehicle plate number and driver name are required.",
        ));
    }
    let status = payload
        .status
        .as_deref()
        .filter(|s| matches!(*s, "active" | "in_service" | "inactive"))
        .unwrap_or("active")
        .to_string();

    let vehicle = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO courier_vehicles (id, plate_number, vehicle_type, driver_name, driver_phone, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id,
                    plate,
                    payload
                        .vehicle_type
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("Van"),
                    driver,
                    payload.driver_phone.unwrap_or_default().trim(),
                    status,
                    now
                ],
            )?;
            Ok(CourierVehicle {
                id,
                plate_number: plate,
                vehicle_type: payload
                    .vehicle_type
                    .unwrap_or_else(|| "Van".to_string()),
                driver_name: driver,
                driver_phone: String::new(),
                status,
                active_parcels: 0,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(vehicle)))
}

async fn delete_vehicle(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted =
                conn.execute("DELETE FROM courier_vehicles WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Vehicle not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct DispatchShipmentRequest {
    sender_name: String,
    sender_phone: Option<String>,
    recipient_name: String,
    recipient_phone: Option<String>,
    origin: String,
    destination: String,
    package_desc: String,
    fee_cents: i64,
    payment_mode: String, // prepaid | pay_on_delivery
    #[serde(default)]
    payments: Vec<PaymentPart>,
    vehicle_id: Option<String>,
    notes: Option<String>,
}

async fn dispatch_shipment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<DispatchShipmentRequest>,
) -> AppResult<(StatusCode, Json<CourierShipment>)> {
    if payload.sender_name.trim().is_empty()
        || payload.recipient_name.trim().is_empty()
        || payload.origin.trim().is_empty()
        || payload.destination.trim().is_empty()
        || payload.package_desc.trim().is_empty()
    {
        return Err(AppError::bad_request(
            "Sender, recipient, origin, destination, and package description are required.",
        ));
    }
    if payload.fee_cents <= 0 {
        return Err(AppError::bad_request(
            "Delivery fee must be greater than zero.",
        ));
    }
    if !matches!(payload.payment_mode.as_str(), "prepaid" | "pay_on_delivery") {
        return Err(AppError::bad_request(
            "payment_mode must be 'prepaid' or 'pay_on_delivery'.",
        ));
    }

    let shipment = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let id = Uuid::new_v4().to_string();
            let tracking_id = next_tracking_id(&tx)?;

            let (vehicle_id, vehicle_plate) = resolve_vehicle(&tx, payload.vehicle_id.as_deref())?;
            let delivery_status = if vehicle_id.is_some() {
                "in_transit"
            } else {
                "dispatched"
            };

            let (payment_status, payments) = if payload.payment_mode == "prepaid" {
                let (parts, _, _) =
                    normalize_payment_parts(&payload.payments, Some(payload.fee_cents))?;
                ("paid".to_string(), parts)
            } else {
                ("pending".to_string(), Vec::new())
            };

            tx.execute(
                "INSERT INTO courier_shipments (id, tracking_id, sender_name, sender_phone,
                    recipient_name, recipient_phone, origin, destination, package_desc, fee_cents,
                    payment_mode, payment_status, payments_json, delivery_status, vehicle_id,
                    vehicle_plate, return_reason, notes, dispatched_at, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, '', ?17, ?18, ?19, ?20)",
                params![
                    id,
                    tracking_id,
                    payload.sender_name.trim(),
                    payload.sender_phone.unwrap_or_default().trim(),
                    payload.recipient_name.trim(),
                    payload.recipient_phone.unwrap_or_default().trim(),
                    payload.origin.trim(),
                    payload.destination.trim(),
                    payload.package_desc.trim(),
                    payload.fee_cents,
                    payload.payment_mode,
                    payment_status,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    delivery_status,
                    vehicle_id,
                    vehicle_plate,
                    payload.notes.unwrap_or_default().trim(),
                    today,
                    user.id,
                    now
                ],
            )?;

            if payload.payment_mode == "prepaid" {
                record_split_transactions(
                    &tx,
                    "income",
                    "courier",
                    "Courier Fees",
                    &format!("Prepaid parcel {tracking_id} ({} -> {})", payload.origin.trim(), payload.destination.trim()),
                    &today,
                    &tracking_id,
                    None,
                    &payments,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_shipment_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load shipment"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(shipment)))
}

#[derive(Debug, Deserialize)]
struct TransitRequest {
    vehicle_id: Option<String>,
}

async fn mark_in_transit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<TransitRequest>,
) -> AppResult<Json<CourierShipment>> {
    let shipment = state
        .db
        .with_conn(move |conn| {
            let existing = fetch_shipment_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Shipment not found."))?;
            if existing.delivery_status != "dispatched" {
                return Err(AppError::bad_request(
                    "Only dispatched parcels can move to in transit.",
                ));
            }
            let (vid, plate) = resolve_vehicle(conn, payload.vehicle_id.as_deref())?;
            conn.execute(
                "UPDATE courier_shipments SET delivery_status = 'in_transit', vehicle_id = COALESCE(?1, vehicle_id), vehicle_plate = CASE WHEN ?2 != '' THEN ?2 ELSE vehicle_plate END WHERE id = ?3",
                params![vid, plate, id],
            )?;
            fetch_shipment_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Shipment not found."))
        })
        .await?;

    Ok(Json(shipment))
}

#[derive(Debug, Deserialize)]
struct DeliverRequest {
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

/// Atomic delivery + pay-on-delivery collection — refuses double collection.
async fn mark_delivered(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<DeliverRequest>,
) -> AppResult<Json<CourierShipment>> {
    let shipment = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_shipment_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Shipment not found."))?;
            if existing.delivery_status == "delivered" || existing.delivery_status == "returned" {
                return Err(AppError::conflict("Parcel has already been delivered or returned."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            if existing.payment_status == "pending" {
                let (parts, _, _) =
                    normalize_payment_parts(&payload.payments, Some(existing.fee_cents))?;
                tx.execute(
                    "UPDATE courier_shipments
                     SET delivery_status = 'delivered', payment_status = 'paid', payments_json = ?1, delivered_at = ?2
                     WHERE id = ?3 AND delivery_status IN ('dispatched', 'in_transit')",
                    params![
                        serde_json::to_string(&parts).unwrap_or_else(|_| "[]".to_string()),
                        now,
                        id
                    ],
                )?;
                record_split_transactions(
                    &tx,
                    "income",
                    "courier",
                    "Courier Fees (COD)",
                    &format!("COD delivery {} ({} -> {})", existing.tracking_id, existing.origin, existing.destination),
                    &today,
                    &existing.tracking_id,
                    None,
                    &parts,
                    Some(&user.id),
                )?;
            } else {
                tx.execute(
                    "UPDATE courier_shipments
                     SET delivery_status = 'delivered', delivered_at = ?1
                     WHERE id = ?2 AND delivery_status IN ('dispatched', 'in_transit')",
                    params![now, id],
                )?;
            }

            tx.commit()?;
            fetch_shipment_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Shipment not found."))
        })
        .await?;

    Ok(Json(shipment))
}

#[derive(Debug, Deserialize)]
struct ReturnShipmentRequest {
    reason: String,
}

async fn mark_returned(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ReturnShipmentRequest>,
) -> AppResult<Json<CourierShipment>> {
    let reason = payload.reason.trim().to_string();
    if reason.is_empty() {
        return Err(AppError::bad_request("Return reason is required."));
    }
    let shipment = state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE courier_shipments SET delivery_status = 'returned', return_reason = ?1 WHERE id = ?2 AND delivery_status IN ('dispatched', 'in_transit')",
                params![reason, id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found(
                    "Active shipment not found or already closed.",
                ));
            }
            fetch_shipment_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Shipment not found."))
        })
        .await?;

    Ok(Json(shipment))
}

fn next_tracking_id(conn: &Connection) -> AppResult<String> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM courier_shipments", [], |r| r.get(0))?;
    let mut seq = count + 10001;
    loop {
        let tid = format!("BZY-COU-{seq:05}");
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM courier_shipments WHERE tracking_id = ?1)",
            params![tid],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(tid);
        }
        seq += 1;
    }
}

fn resolve_vehicle(
    conn: &Connection,
    vehicle_id: Option<&str>,
) -> AppResult<(Option<String>, String)> {
    if let Some(vid) = vehicle_id.map(str::trim).filter(|s| !s.is_empty())
        && let Some(plate) = conn
            .query_row(
                "SELECT plate_number FROM courier_vehicles WHERE id = ?1",
                params![vid],
                |r| r.get::<_, String>(0),
            )
            .optional()?
    {
        return Ok((Some(vid.to_string()), plate));
    }
    Ok((None, String::new()))
}

fn fetch_vehicles(conn: &Connection) -> AppResult<Vec<CourierVehicle>> {
    let mut stmt = conn.prepare(
        "SELECT v.id, v.plate_number, v.vehicle_type, v.driver_name, v.driver_phone, v.status,
                (SELECT COUNT(*) FROM courier_shipments s WHERE s.vehicle_id = v.id AND s.delivery_status IN ('dispatched', 'in_transit'))
         FROM courier_vehicles v
         ORDER BY v.plate_number ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(CourierVehicle {
            id: r.get(0)?,
            plate_number: r.get(1)?,
            vehicle_type: r.get(2)?,
            driver_name: r.get(3)?,
            driver_phone: r.get(4)?,
            status: r.get(5)?,
            active_parcels: r.get(6)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_shipments(conn: &Connection, limit: i64) -> AppResult<Vec<CourierShipment>> {
    let mut stmt = conn.prepare(
        "SELECT id, tracking_id, sender_name, sender_phone, recipient_name, recipient_phone,
                origin, destination, package_desc, fee_cents, payment_mode, payment_status,
                payments_json, delivery_status, vehicle_id, vehicle_plate, return_reason, notes,
                dispatched_at, delivered_at
         FROM courier_shipments
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_shipment_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_shipment_by_id(conn: &Connection, id: &str) -> AppResult<Option<CourierShipment>> {
    let item = conn
        .query_row(
            "SELECT id, tracking_id, sender_name, sender_phone, recipient_name, recipient_phone,
                    origin, destination, package_desc, fee_cents, payment_mode, payment_status,
                    payments_json, delivery_status, vehicle_id, vehicle_plate, return_reason, notes,
                    dispatched_at, delivered_at
             FROM courier_shipments
             WHERE id = ?1",
            params![id],
            map_shipment_row,
        )
        .optional()?;
    Ok(item)
}

fn map_shipment_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CourierShipment> {
    let payments_raw: String = row.get(12)?;
    Ok(CourierShipment {
        id: row.get(0)?,
        tracking_id: row.get(1)?,
        sender_name: row.get(2)?,
        sender_phone: row.get(3)?,
        recipient_name: row.get(4)?,
        recipient_phone: row.get(5)?,
        origin: row.get(6)?,
        destination: row.get(7)?,
        package_desc: row.get(8)?,
        fee_cents: row.get(9)?,
        payment_mode: row.get(10)?,
        payment_status: row.get(11)?,
        payments: serde_json::from_str(&payments_raw).unwrap_or_default(),
        delivery_status: row.get(13)?,
        vehicle_id: row.get(14)?,
        vehicle_plate: row.get(15)?,
        return_reason: row.get(16)?,
        notes: row.get(17)?,
        dispatched_at: row.get(18)?,
        delivered_at: row.get(19)?,
    })
}
