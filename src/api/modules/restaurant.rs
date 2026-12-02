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
use crate::api::modules::retail::{SaleLine, next_code};
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/tables", post(create_table))
        .route("/tables/{id}", delete(delete_table))
        .route("/menu", post(create_menu_item))
        .route("/menu/{id}/toggle", post(toggle_menu_item))
        .route("/menu/{id}", delete(delete_menu_item))
        .route("/orders", post(create_order))
        .route("/orders/{id}/advance", post(advance_order))
        .route("/orders/{id}/settle", post(settle_order))
        .route("/orders/{id}/cancel", post(cancel_order))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestaurantTable {
    pub id: String,
    pub label: String,
    pub seats: i64,
    pub zone: String,
    pub active_orders: i64,
    pub open_tab_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub price_cents: i64,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestaurantOrder {
    pub id: String,
    pub order_code: String,
    pub table_label: String,
    pub waiter_name: String,
    pub items: Vec<SaleLine>,
    pub total_cents: i64,
    pub order_status: String,
    pub payment_status: String,
    pub amount_paid_cents: i64,
    pub payments: Vec<PaymentPart>,
    pub paid_at: Option<String>,
    pub notes: String,
    pub order_date: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let menu = fetch_menu(conn)?;
            let tables = fetch_tables(conn)?;
            let orders = fetch_orders(conn, 60)?;
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let active_kitchen: i64 = conn.query_row(
                "SELECT COUNT(*) FROM restaurant_orders WHERE order_status IN ('received', 'preparing', 'ready')",
                [],
                |r| r.get(0),
            )?;
            let unpaid_tabs: i64 = conn.query_row(
                "SELECT COUNT(*) FROM restaurant_orders WHERE payment_status = 'open_tab' AND order_status != 'cancelled'",
                [],
                |r| r.get(0),
            )?;
            let unpaid_tabs_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(total_cents), 0) FROM restaurant_orders WHERE payment_status = 'open_tab' AND order_status != 'cancelled'",
                [],
                |r| r.get(0),
            )?;
            let today_sales_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(amount_paid_cents), 0) FROM restaurant_orders WHERE order_date = ?1 AND payment_status = 'paid'",
                params![today],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "active_kitchen": active_kitchen,
                    "unpaid_tabs": unpaid_tabs,
                    "unpaid_tabs_cents": unpaid_tabs_cents,
                    "today_sales_cents": today_sales_cents,
                    "tables_count": tables.len()
                },
                "tables": tables,
                "menu": menu,
                "orders": orders
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateMenuItemRequest {
    name: String,
    category: Option<String>,
    description: Option<String>,
    price_cents: i64,
    available: Option<bool>,
}

async fn create_menu_item(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateMenuItemRequest>,
) -> AppResult<(StatusCode, Json<MenuItem>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Dish name is required."));
    }
    let category = payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Mains")
        .to_string();
    let price_cents = payload.price_cents.max(0);
    let available = payload.available.unwrap_or(true);
    let description = payload.description.unwrap_or_default().trim().to_string();

    let item = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO menu_items (id, name, category, description, price_cents, available, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                params![
                    id,
                    name,
                    category,
                    description,
                    price_cents,
                    if available { 1 } else { 0 },
                    now
                ],
            )?;
            Ok(MenuItem {
                id,
                name,
                category,
                description,
                price_cents,
                available,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(item)))
}

async fn toggle_menu_item(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let avail = state
        .db
        .with_conn(move |conn| {
            let cur: Option<i64> = conn
                .query_row(
                    "SELECT available FROM menu_items WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(c) = cur else {
                return Err(AppError::not_found("Menu item not found."));
            };
            let next = if c == 0 { 1 } else { 0 };
            conn.execute(
                "UPDATE menu_items SET available = ?1, updated_at = ?2 WHERE id = ?3",
                params![next, Utc::now().to_rfc3339(), id],
            )?;
            Ok(next == 1)
        })
        .await?;

    Ok(Json(json!({ "available": avail })))
}

async fn delete_menu_item(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM menu_items WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Menu item not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateOrderRequest {
    table_label: Option<String>,
    waiter_name: Option<String>,
    items: Vec<SaleLine>,
    #[serde(default)]
    pay_now: bool,
    #[serde(default)]
    payments: Vec<PaymentPart>,
    notes: Option<String>,
}

async fn create_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> AppResult<(StatusCode, Json<RestaurantOrder>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Order must contain at least one dish.",
        ));
    }

    let order = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let mut total_cents = 0_i64;
            let mut lines = Vec::with_capacity(payload.items.len());
            for item in payload.items {
                if item.quantity <= 0 {
                    return Err(AppError::bad_request("Dish quantity must be at least 1."));
                }
                let unit_price = item.unit_price_cents.max(0);
                let line_total = unit_price * item.quantity;
                total_cents += line_total;
                lines.push(SaleLine {
                    product_id: item.product_id,
                    name: item.name,
                    variant: item.variant,
                    quantity: item.quantity,
                    unit_price_cents: unit_price,
                    line_total_cents: line_total,
                });
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let id = Uuid::new_v4().to_string();
            let order_code = next_code(&tx, "restaurant_orders", "order_code", "ORD")?;
            let table_label = payload
                .table_label
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Takeaway")
                .to_string();
            let waiter_name = payload
                .waiter_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&user.full_name)
                .to_string();

            let (payment_status, amount_paid, payments, paid_at) = if payload.pay_now {
                let (parts, _, paid) = normalize_payment_parts(&payload.payments, Some(total_cents))?;
                ("paid".to_string(), paid, parts, Some(now.clone()))
            } else {
                ("open_tab".to_string(), 0, Vec::new(), None)
            };

            tx.execute(
                "INSERT INTO restaurant_orders (id, order_code, table_label, waiter_name, items_json,
                    total_cents, order_status, payment_status, amount_paid_cents, payments_json,
                    paid_at, notes, order_date, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'received', ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?14)",
                params![
                    id,
                    order_code,
                    table_label,
                    waiter_name,
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    total_cents,
                    payment_status,
                    amount_paid,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    paid_at,
                    payload.notes.unwrap_or_default().trim(),
                    today,
                    user.id,
                    now
                ],
            )?;

            if payload.pay_now {
                record_split_transactions(
                    &tx,
                    "income",
                    "restaurant",
                    "Restaurant Sales",
                    &format!("Order {order_code} ({table_label})"),
                    &today,
                    &order_code,
                    None,
                    &payments,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load restaurant order"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(order)))
}

/// Forward-only kitchen board progression: received -> preparing -> ready -> served.
async fn advance_order(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<RestaurantOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let existing = fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Order not found."))?;
            let next_status = match existing.order_status.as_str() {
                "received" => "preparing",
                "preparing" => "ready",
                "ready" => "served",
                _ => {
                    return Err(AppError::bad_request("Order cannot be advanced further."));
                }
            };
            conn.execute(
                "UPDATE restaurant_orders SET order_status = ?1, updated_at = ?2 WHERE id = ?3",
                params![next_status, Utc::now().to_rfc3339(), id],
            )?;
            fetch_order_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Order not found."))
        })
        .await?;

    Ok(Json(order))
}

#[derive(Debug, Deserialize)]
struct SettleOrderRequest {
    payments: Vec<PaymentPart>,
}

/// Idempotent transactional tab settlement — prevents double charging.
async fn settle_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SettleOrderRequest>,
) -> AppResult<Json<RestaurantOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_order_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Order not found."))?;
            if existing.payment_status != "open_tab" {
                return Err(AppError::conflict(
                    "This order tab has already been settled or refunded.",
                ));
            }
            if existing.order_status == "cancelled" {
                return Err(AppError::bad_request("Cannot settle a cancelled order."));
            }

            let (payments, _, paid_cents) =
                normalize_payment_parts(&payload.payments, Some(existing.total_cents))?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            tx.execute(
                "UPDATE restaurant_orders
                 SET payment_status = 'paid', amount_paid_cents = ?1, payments_json = ?2,
                     paid_at = ?3, updated_at = ?3
                 WHERE id = ?4 AND payment_status = 'open_tab'",
                params![
                    paid_cents,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    now,
                    id
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "restaurant",
                "Restaurant Sales",
                &format!(
                    "Settled Tab {} ({})",
                    existing.order_code, existing.table_label
                ),
                &today,
                &existing.order_code,
                None,
                &payments,
                Some(&user.id),
            )?;

            tx.commit()?;
            fetch_order_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Order not found."))
        })
        .await?;

    Ok(Json(order))
}

async fn cancel_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<RestaurantOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_order_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Order not found."))?;
            if existing.order_status == "cancelled" {
                return Err(AppError::conflict("Order is already cancelled."));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let next_pay_status = if existing.payment_status == "paid" && existing.amount_paid_cents > 0 {
                // Refund to original payment accounts atomically
                record_split_transactions(
                    &tx,
                    "expense",
                    "restaurant",
                    "Customer Refunds",
                    &format!("Cancelled & refunded order {}", existing.order_code),
                    &today,
                    &existing.order_code,
                    None,
                    &existing.payments,
                    Some(&user.id),
                )?;
                "refunded"
            } else {
                "open_tab"
            };

            tx.execute(
                "UPDATE restaurant_orders SET order_status = 'cancelled', payment_status = ?1, updated_at = ?2 WHERE id = ?3",
                params![next_pay_status, now, id],
            )?;

            tx.commit()?;
            fetch_order_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Order not found."))
        })
        .await?;

    Ok(Json(order))
}

#[derive(Debug, Deserialize)]
struct CreateTableRequest {
    label: String,
    seats: Option<i64>,
    zone: Option<String>,
}

async fn create_table(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateTableRequest>,
) -> AppResult<(StatusCode, Json<RestaurantTable>)> {
    let label = payload.label.trim().to_string();
    if label.is_empty() {
        return Err(AppError::bad_request("Table label is required."));
    }
    let seats = payload.seats.unwrap_or(4).max(1);
    let zone = payload
        .zone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Main Dining")
        .to_string();

    let table = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO restaurant_tables (id, label, seats, zone, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, label, seats, zone, Utc::now().to_rfc3339()],
            )?;
            Ok(RestaurantTable {
                id,
                label,
                seats,
                zone,
                active_orders: 0,
                open_tab_cents: 0,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(table)))
}

async fn delete_table(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted =
                conn.execute("DELETE FROM restaurant_tables WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Table not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

fn fetch_tables(conn: &Connection) -> AppResult<Vec<RestaurantTable>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.label, t.seats, t.zone,
                (SELECT COUNT(*) FROM restaurant_orders o
                 WHERE LOWER(o.table_label) = LOWER(t.label)
                   AND o.order_status IN ('received', 'preparing', 'ready')) AS active_orders,
                (SELECT COALESCE(SUM(o.total_cents), 0) FROM restaurant_orders o
                 WHERE LOWER(o.table_label) = LOWER(t.label)
                   AND o.payment_status = 'open_tab'
                   AND o.order_status != 'cancelled') AS open_tab_cents
         FROM restaurant_tables t
         ORDER BY t.zone ASC, t.label ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(RestaurantTable {
            id: r.get(0)?,
            label: r.get(1)?,
            seats: r.get(2)?,
            zone: r.get(3)?,
            active_orders: r.get(4)?,
            open_tab_cents: r.get(5)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_menu(conn: &Connection) -> AppResult<Vec<MenuItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, category, description, price_cents, available
         FROM menu_items
         ORDER BY category ASC, name ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(MenuItem {
            id: r.get(0)?,
            name: r.get(1)?,
            category: r.get(2)?,
            description: r.get(3)?,
            price_cents: r.get(4)?,
            available: r.get::<_, i64>(5)? != 0,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_orders(conn: &Connection, limit: i64) -> AppResult<Vec<RestaurantOrder>> {
    let mut stmt = conn.prepare(
        "SELECT id, order_code, table_label, waiter_name, items_json, total_cents,
                order_status, payment_status, amount_paid_cents, payments_json, paid_at,
                notes, order_date, created_at
         FROM restaurant_orders
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_order_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_order_by_id(conn: &Connection, id: &str) -> AppResult<Option<RestaurantOrder>> {
    let item = conn
        .query_row(
            "SELECT id, order_code, table_label, waiter_name, items_json, total_cents,
                    order_status, payment_status, amount_paid_cents, payments_json, paid_at,
                    notes, order_date, created_at
             FROM restaurant_orders
             WHERE id = ?1",
            params![id],
            map_order_row,
        )
        .optional()?;
    Ok(item)
}

fn map_order_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RestaurantOrder> {
    let items_raw: String = row.get(4)?;
    let payments_raw: String = row.get(9)?;
    Ok(RestaurantOrder {
        id: row.get(0)?,
        order_code: row.get(1)?,
        table_label: row.get(2)?,
        waiter_name: row.get(3)?,
        items: serde_json::from_str(&items_raw).unwrap_or_default(),
        total_cents: row.get(5)?,
        order_status: row.get(6)?,
        payment_status: row.get(7)?,
        amount_paid_cents: row.get(8)?,
        payments: serde_json::from_str(&payments_raw).unwrap_or_default(),
        paid_at: row.get(10)?,
        notes: row.get(11)?,
        order_date: row.get(12)?,
        created_at: row.get(13)?,
    })
}
