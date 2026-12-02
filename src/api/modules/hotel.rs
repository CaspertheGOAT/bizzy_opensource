use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::modules::retail::next_code;
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/availability", get(check_availability))
        .route("/rooms", post(create_room))
        .route("/rooms/{id}/housekeeping", post(update_housekeeping))
        .route("/bookings", post(create_booking))
        .route("/bookings/{id}/check-in", post(check_in_booking))
        .route("/bookings/{id}/pay", post(add_booking_payment))
        .route("/bookings/{id}/check-out", post(check_out_booking))
        .route("/bookings/{id}/cancel", post(cancel_booking))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotelRoom {
    pub id: String,
    pub room_number: String,
    pub room_type: String,
    pub price_per_night_cents: i64,
    pub status: String,
    pub assigned_cleaner: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotelBooking {
    pub id: String,
    pub booking_code: String,
    pub room_id: String,
    pub room_number: String,
    pub room_type: String,
    pub price_per_night_cents: i64,
    pub guest_name: String,
    pub guest_phone: String,
    pub guest_email: String,
    pub check_in_date: String,
    pub check_out_date: String,
    pub nights: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    pub balance_cents: i64,
    pub payments: Vec<PaymentPart>,
    pub status: String,
    pub notes: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let rooms = fetch_rooms(conn)?;
            let bookings = fetch_bookings(conn, 60)?;
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let total_rooms = rooms.len() as i64;
            let occupied_rooms = rooms.iter().filter(|r| r.status == "occupied").count() as i64;
            let dirty_rooms = rooms
                .iter()
                .filter(|r| r.status == "requires_cleaning")
                .count() as i64;
            let occupancy_pct = if total_rooms > 0 {
                ((occupied_rooms as f64 / total_rooms as f64) * 100.0).round()
            } else {
                0.0
            };
            let arrivals_today: i64 = conn.query_row(
                "SELECT COUNT(*) FROM hotel_bookings WHERE check_in_date = ?1 AND status IN ('reserved', 'checked_in')",
                params![today],
                |r| r.get(0),
            )?;
            let departures_today: i64 = conn.query_row(
                "SELECT COUNT(*) FROM hotel_bookings WHERE check_out_date = ?1 AND status = 'checked_in'",
                params![today],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "total_rooms": total_rooms,
                    "occupied_rooms": occupied_rooms,
                    "occupancy_pct": occupancy_pct,
                    "requires_cleaning": dirty_rooms,
                    "arrivals_today": arrivals_today,
                    "departures_today": departures_today
                },
                "rooms": rooms,
                "bookings": bookings
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct AvailabilityQuery {
    check_in: String,
    check_out: String,
}

async fn check_availability(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<AvailabilityQuery>,
) -> AppResult<Json<Vec<HotelRoom>>> {
    let nights = validate_stay_dates(&q.check_in, &q.check_out)?;
    let _ = nights;
    let rooms = state
        .db
        .with_conn(move |conn| {
            let mut stmt = conn.prepare(
                "SELECT id, room_number, room_type, price_per_night_cents, status, assigned_cleaner, notes
                 FROM hotel_rooms r
                 WHERE r.status != 'maintenance'
                   AND NOT EXISTS (
                       SELECT 1 FROM hotel_bookings b
                       WHERE b.room_id = r.id
                         AND b.status IN ('reserved', 'checked_in')
                         AND b.check_in_date < ?2
                         AND b.check_out_date > ?1
                   )
                 ORDER BY r.room_number ASC",
            )?;
            let rows = stmt.query_map(params![q.check_in, q.check_out], map_room_row)?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
        .await?;
    Ok(Json(rooms))
}

#[derive(Debug, Deserialize)]
struct CreateRoomRequest {
    room_number: String,
    room_type: String,
    price_per_night_cents: i64,
    notes: Option<String>,
}

async fn create_room(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateRoomRequest>,
) -> AppResult<(StatusCode, Json<HotelRoom>)> {
    let room_number = payload.room_number.trim().to_uppercase();
    let room_type = payload.room_type.trim().to_string();
    if room_number.is_empty() || room_type.is_empty() {
        return Err(AppError::bad_request(
            "Room number and room type are required.",
        ));
    }
    let price = payload.price_per_night_cents.max(0);

    let room = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO hotel_rooms (id, room_number, room_type, price_per_night_cents, status, assigned_cleaner, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 'available', '', ?5, ?6, ?6)",
                params![
                    id,
                    room_number,
                    room_type,
                    price,
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;
            fetch_room_by_id(conn, &id)?.ok_or_else(|| AppError::internal("Failed to load room"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(room)))
}

#[derive(Debug, Deserialize)]
struct HousekeepingRequest {
    status: String, // available | requires_cleaning | maintenance
    assigned_cleaner: Option<String>,
}

async fn update_housekeeping(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<HousekeepingRequest>,
) -> AppResult<Json<HotelRoom>> {
    if !matches!(
        payload.status.as_str(),
        "available" | "requires_cleaning" | "maintenance"
    ) {
        return Err(AppError::bad_request(
            "Housekeeping status must be 'available', 'requires_cleaning', or 'maintenance'.",
        ));
    }

    let room = state
        .db
        .with_conn(move |conn| {
            let existing = fetch_room_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Room not found."))?;
            if existing.status == "occupied" {
                return Err(AppError::bad_request(
                    "Cannot change housekeeping status while a guest is checked in.",
                ));
            }
            let cleaner = if payload.status == "available" {
                String::new()
            } else {
                payload
                    .assigned_cleaner
                    .unwrap_or(existing.assigned_cleaner)
                    .trim()
                    .to_string()
            };
            conn.execute(
                "UPDATE hotel_rooms SET status = ?1, assigned_cleaner = ?2, updated_at = ?3 WHERE id = ?4",
                params![payload.status, cleaner, Utc::now().to_rfc3339(), id],
            )?;
            fetch_room_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Room not found."))
        })
        .await?;

    Ok(Json(room))
}

#[derive(Debug, Deserialize)]
struct CreateBookingRequest {
    room_id: String,
    guest_name: String,
    guest_phone: Option<String>,
    guest_email: Option<String>,
    check_in_date: String,
    check_out_date: String,
    #[serde(default)]
    check_in_now: bool,
    #[serde(default)]
    payments: Vec<PaymentPart>,
    notes: Option<String>,
}

async fn create_booking(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateBookingRequest>,
) -> AppResult<(StatusCode, Json<HotelBooking>)> {
    let guest_name = payload.guest_name.trim().to_string();
    if guest_name.is_empty() {
        return Err(AppError::bad_request("Guest name is required."));
    }
    let nights = validate_stay_dates(&payload.check_in_date, &payload.check_out_date)?;

    let booking = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let room = fetch_room_by_id(&tx, &payload.room_id)?
                .ok_or_else(|| AppError::not_found("Room not found."))?;
            if room.status == "maintenance" {
                return Err(AppError::bad_request("Room is currently under maintenance."));
            }
            if payload.check_in_now && room.status != "available" {
                return Err(AppError::bad_request(format!(
                    "Room {} is currently '{}' and cannot be checked in immediately.",
                    room.room_number, room.status
                )));
            }

            // Date-overlap check prevents double-booking any shared nights
            let overlap: i64 = tx.query_row(
                "SELECT COUNT(*) FROM hotel_bookings
                 WHERE room_id = ?1
                   AND status IN ('reserved', 'checked_in')
                   AND check_in_date < ?3
                   AND check_out_date > ?2",
                params![room.id, payload.check_in_date, payload.check_out_date],
                |r| r.get(0),
            )?;
            if overlap > 0 {
                return Err(AppError::conflict(format!(
                    "Room {} is already booked for overlapping dates.",
                    room.room_number
                )));
            }

            let total_cents = room.price_per_night_cents * nights;
            let (payments, _, paid_cents) = normalize_payment_parts(&payload.payments, None)?;
            if paid_cents > total_cents {
                return Err(AppError::bad_request("Payment exceeds total stay amount."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let id = Uuid::new_v4().to_string();
            let booking_code = next_code(&tx, "hotel_bookings", "booking_code", "HTL")?;
            let status = if payload.check_in_now {
                "checked_in"
            } else {
                "reserved"
            };

            tx.execute(
                "INSERT INTO hotel_bookings (id, booking_code, room_id, room_number, room_type,
                    price_per_night_cents, guest_name, guest_phone, guest_email, check_in_date,
                    check_out_date, nights, total_cents, amount_paid_cents, payments_json,
                    status, notes, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?19)",
                params![
                    id,
                    booking_code,
                    room.id,
                    room.room_number,
                    room.room_type,
                    room.price_per_night_cents,
                    guest_name,
                    payload.guest_phone.unwrap_or_default().trim(),
                    payload.guest_email.unwrap_or_default().trim(),
                    payload.check_in_date,
                    payload.check_out_date,
                    nights,
                    total_cents,
                    paid_cents,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    status,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            if payload.check_in_now {
                tx.execute(
                    "UPDATE hotel_rooms SET status = 'occupied', updated_at = ?1 WHERE id = ?2",
                    params![now, room.id],
                )?;
            }

            if paid_cents > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "hotel",
                    "Room Stay Revenue",
                    &format!("Booking {} · Room {} ({})", booking_code, room.room_number, guest_name),
                    &today,
                    &booking_code,
                    None,
                    &payments,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_booking_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load booking"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(booking)))
}

#[derive(Debug, Deserialize)]
struct BookingPaymentRequest {
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

async fn check_in_booking(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<BookingPaymentRequest>,
) -> AppResult<Json<HotelBooking>> {
    let booking = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_booking_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Booking not found."))?;
            if existing.status != "reserved" {
                return Err(AppError::bad_request(
                    "Only reserved bookings can be checked in.",
                ));
            }
            let room = fetch_room_by_id(&tx, &existing.room_id)?
                .ok_or_else(|| AppError::not_found("Room not found."))?;
            if room.status == "occupied" {
                return Err(AppError::conflict(
                    "Room is still occupied by a previous guest.",
                ));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let (new_parts, _, added_paid) = normalize_payment_parts(&payload.payments, None)?;
            if existing.amount_paid_cents + added_paid > existing.total_cents {
                return Err(AppError::bad_request(
                    "Payment exceeds remaining stay balance.",
                ));
            }

            let mut all_payments = existing.payments.clone();
            all_payments.extend(new_parts.clone());

            tx.execute(
                "UPDATE hotel_bookings
                 SET status = 'checked_in', amount_paid_cents = amount_paid_cents + ?1,
                     payments_json = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![
                    added_paid,
                    serde_json::to_string(&all_payments).unwrap_or_else(|_| "[]".to_string()),
                    now,
                    id
                ],
            )?;
            tx.execute(
                "UPDATE hotel_rooms SET status = 'occupied', updated_at = ?1 WHERE id = ?2",
                params![now, existing.room_id],
            )?;

            if added_paid > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "hotel",
                    "Room Stay Revenue",
                    &format!(
                        "Check-in payment {} · Room {}",
                        existing.booking_code, existing.room_number
                    ),
                    &today,
                    &existing.booking_code,
                    None,
                    &new_parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_booking_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Booking not found."))
        })
        .await?;

    Ok(Json(booking))
}

async fn add_booking_payment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<BookingPaymentRequest>,
) -> AppResult<Json<HotelBooking>> {
    let booking = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_booking_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Booking not found."))?;
            let (new_parts, _, added) = normalize_payment_parts(&payload.payments, None)?;
            if added <= 0 {
                return Err(AppError::bad_request(
                    "Payment amount must be greater than zero.",
                ));
            }
            if existing.amount_paid_cents + added > existing.total_cents {
                return Err(AppError::bad_request("Payment exceeds remaining balance."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let mut all_payments = existing.payments.clone();
            all_payments.extend(new_parts.clone());

            tx.execute(
                "UPDATE hotel_bookings
                 SET amount_paid_cents = amount_paid_cents + ?1, payments_json = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![
                    added,
                    serde_json::to_string(&all_payments).unwrap_or_else(|_| "[]".to_string()),
                    now,
                    id
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "hotel",
                "Room Stay Revenue",
                &format!(
                    "Stay balance {} · Room {} ({})",
                    existing.booking_code, existing.room_number, existing.guest_name
                ),
                &today,
                &existing.booking_code,
                None,
                &new_parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            fetch_booking_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Booking not found."))
        })
        .await?;

    Ok(Json(booking))
}

async fn check_out_booking(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<BookingPaymentRequest>,
) -> AppResult<Json<HotelBooking>> {
    let booking = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_booking_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Booking not found."))?;
            if existing.status != "checked_in" {
                return Err(AppError::bad_request("Only checked-in guests can check out."));
            }

            let remaining = (existing.total_cents - existing.amount_paid_cents).max(0);
            let (new_parts, _, added) = normalize_payment_parts(&payload.payments, None)?;
            if added < remaining {
                return Err(AppError::bad_request(format!(
                    "Outstanding stay balance ({:.2}) must be settled before checkout.",
                    remaining as f64 / 100.0
                )));
            }
            if added > remaining {
                return Err(AppError::bad_request("Checkout payment exceeds remaining balance."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let mut all_payments = existing.payments.clone();
            all_payments.extend(new_parts.clone());

            tx.execute(
                "UPDATE hotel_bookings
                 SET status = 'checked_out', amount_paid_cents = amount_paid_cents + ?1,
                     payments_json = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![
                    added,
                    serde_json::to_string(&all_payments).unwrap_or_else(|_| "[]".to_string()),
                    now,
                    id
                ],
            )?;

            // Send checked-out room automatically to housekeeping ("requires_cleaning")
            tx.execute(
                "UPDATE hotel_rooms SET status = 'requires_cleaning', updated_at = ?1 WHERE id = ?2",
                params![now, existing.room_id],
            )?;

            if added > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "hotel",
                    "Room Stay Revenue",
                    &format!("Checkout settlement {} · Room {}", existing.booking_code, existing.room_number),
                    &today,
                    &existing.booking_code,
                    None,
                    &new_parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_booking_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Booking not found."))
        })
        .await?;

    Ok(Json(booking))
}

#[derive(Debug, Deserialize)]
struct CancelBookingRequest {
    #[serde(default)]
    refund_payments: Vec<PaymentPart>,
}

async fn cancel_booking(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CancelBookingRequest>,
) -> AppResult<Json<HotelBooking>> {
    let booking = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_booking_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Booking not found."))?;
            if existing.status != "reserved" {
                return Err(AppError::bad_request(
                    "Only reserved bookings can be cancelled.",
                ));
            }
            let (refund_parts, _, refund_cents) =
                normalize_payment_parts(&payload.refund_payments, None)?;
            if refund_cents > existing.amount_paid_cents {
                return Err(AppError::bad_request(
                    "Refund cannot exceed the deposit already paid.",
                ));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            if refund_cents > 0 {
                record_split_transactions(
                    &tx,
                    "expense",
                    "hotel",
                    "Customer Refunds",
                    &format!("Cancelled reservation refund {}", existing.booking_code),
                    &today,
                    &existing.booking_code,
                    None,
                    &refund_parts,
                    Some(&user.id),
                )?;
            }

            tx.execute(
                "UPDATE hotel_bookings SET status = 'cancelled', updated_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;

            tx.commit()?;
            fetch_booking_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Booking not found."))
        })
        .await?;

    Ok(Json(booking))
}

fn validate_stay_dates(check_in: &str, check_out: &str) -> AppResult<i64> {
    let cin = NaiveDate::parse_from_str(check_in, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid check_in_date; expected YYYY-MM-DD."))?;
    let cout = NaiveDate::parse_from_str(check_out, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid check_out_date; expected YYYY-MM-DD."))?;
    let nights = (cout - cin).num_days();
    if nights <= 0 {
        return Err(AppError::bad_request(
            "Check-out date must be after check-in date.",
        ));
    }
    Ok(nights)
}

fn fetch_rooms(conn: &Connection) -> AppResult<Vec<HotelRoom>> {
    let mut stmt = conn.prepare(
        "SELECT id, room_number, room_type, price_per_night_cents, status, assigned_cleaner, notes
         FROM hotel_rooms
         ORDER BY room_number ASC",
    )?;
    let rows = stmt.query_map([], map_room_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_room_by_id(conn: &Connection, id: &str) -> AppResult<Option<HotelRoom>> {
    let room = conn
        .query_row(
            "SELECT id, room_number, room_type, price_per_night_cents, status, assigned_cleaner, notes
             FROM hotel_rooms
             WHERE id = ?1",
            params![id],
            map_room_row,
        )
        .optional()?;
    Ok(room)
}

fn map_room_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<HotelRoom> {
    Ok(HotelRoom {
        id: row.get(0)?,
        room_number: row.get(1)?,
        room_type: row.get(2)?,
        price_per_night_cents: row.get(3)?,
        status: row.get(4)?,
        assigned_cleaner: row.get(5)?,
        notes: row.get(6)?,
    })
}

fn fetch_bookings(conn: &Connection, limit: i64) -> AppResult<Vec<HotelBooking>> {
    let mut stmt = conn.prepare(
        "SELECT id, booking_code, room_id, room_number, room_type, price_per_night_cents,
                guest_name, guest_phone, guest_email, check_in_date, check_out_date, nights,
                total_cents, amount_paid_cents, payments_json, status, notes, created_at
         FROM hotel_bookings
         ORDER BY CASE status WHEN 'checked_in' THEN 0 WHEN 'reserved' THEN 1 ELSE 2 END ASC, check_in_date ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_booking_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_booking_by_id(conn: &Connection, id: &str) -> AppResult<Option<HotelBooking>> {
    let item = conn
        .query_row(
            "SELECT id, booking_code, room_id, room_number, room_type, price_per_night_cents,
                    guest_name, guest_phone, guest_email, check_in_date, check_out_date, nights,
                    total_cents, amount_paid_cents, payments_json, status, notes, created_at
             FROM hotel_bookings
             WHERE id = ?1",
            params![id],
            map_booking_row,
        )
        .optional()?;
    Ok(item)
}

fn map_booking_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<HotelBooking> {
    let total: i64 = row.get(12)?;
    let paid: i64 = row.get(13)?;
    let payments_raw: String = row.get(14)?;
    Ok(HotelBooking {
        id: row.get(0)?,
        booking_code: row.get(1)?,
        room_id: row.get(2)?,
        room_number: row.get(3)?,
        room_type: row.get(4)?,
        price_per_night_cents: row.get(5)?,
        guest_name: row.get(6)?,
        guest_phone: row.get(7)?,
        guest_email: row.get(8)?,
        check_in_date: row.get(9)?,
        check_out_date: row.get(10)?,
        nights: row.get(11)?,
        total_cents: total,
        amount_paid_cents: paid,
        balance_cents: (total - paid).max(0),
        payments: serde_json::from_str(&payments_raw).unwrap_or_default(),
        status: row.get(15)?,
        notes: row.get(16)?,
        created_at: row.get(17)?,
    })
}
