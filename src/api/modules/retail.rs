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
use crate::api::money::{
    account_to_payment_method, normalize_account, normalize_payment_parts,
    record_split_transactions, weighted_moving_average_cost,
};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/sales", post(create_retail_sale))
        .route("/sales/{id}/return", post(return_retail_sale))
        .route("/purchase-orders", post(create_purchase_order))
        .route(
            "/purchase-orders/{id}/receive",
            post(receive_purchase_order),
        )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaleLine {
    pub product_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub variant: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    #[serde(default)]
    pub line_total_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosSale {
    pub id: String,
    pub sale_code: String,
    pub module: String,
    pub contact_id: Option<String>,
    pub customer_name: String,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub total_cents: i64,
    pub amount_paid_cents: i64,
    pub payment_status: String,
    pub payment_summary: String,
    pub payments: Vec<PaymentPart>,
    pub items: Vec<SaleLine>,
    pub served_by: String,
    pub returned: bool,
    pub returned_at: Option<String>,
    pub return_reason: String,
    pub notes: String,
    pub sale_date: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderItem {
    pub product_id: String,
    pub name: String,
    pub quantity: i64,
    pub unit_cost_cents: i64,
    #[serde(default)]
    pub line_total_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrder {
    pub id: String,
    pub po_code: String,
    pub supplier_id: Option<String>,
    pub supplier_name: String,
    pub status: String,
    pub items: Vec<PurchaseOrderItem>,
    pub total_cents: i64,
    pub paid_account: String,
    pub expected_date: Option<String>,
    pub received_at: Option<String>,
    pub notes: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let sales = fetch_sales_by_module(conn, "retail", 40)?;
            let purchase_orders = fetch_purchase_orders(conn, 25)?;
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let today_sales_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(total_cents), 0) FROM pos_sales WHERE module = 'retail' AND sale_date = ?1 AND returned = 0",
                params![today],
                |r| r.get(0),
            )?;
            let today_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM pos_sales WHERE module = 'retail' AND sale_date = ?1 AND returned = 0",
                params![today],
                |r| r.get(0),
            )?;
            let pending_pos: i64 = conn.query_row(
                "SELECT COUNT(*) FROM purchase_orders WHERE status = 'pending'",
                [],
                |r| r.get(0),
            )?;
            let low_stock = crate::api::products::fetch_low_stock_products(conn)?;

            Ok(json!({
                "kpis": {
                    "today_sales_cents": today_sales_cents,
                    "today_count": today_count,
                    "pending_purchase_orders": pending_pos,
                    "low_stock_count": low_stock.len()
                },
                "sales": sales,
                "purchase_orders": purchase_orders
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateRetailSaleRequest {
    contact_id: Option<String>,
    customer_name: Option<String>,
    items: Vec<SaleLine>,
    discount_cents: Option<i64>,
    payments: Vec<PaymentPart>,
    served_by: Option<String>,
    notes: Option<String>,
}

async fn create_retail_sale(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateRetailSaleRequest>,
) -> AppResult<(StatusCode, Json<PosSale>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Cart must contain at least one product.",
        ));
    }

    let sale = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let mut subtotal_cents = 0_i64;
            let mut normalized_items = Vec::with_capacity(payload.items.len());

            // Atomic stock validation and deduction for all lines
            for item in payload.items {
                if item.quantity <= 0 {
                    return Err(AppError::bad_request("Quantity must be greater than zero."));
                }
                let unit_price = item.unit_price_cents.max(0);
                let line_total = unit_price * item.quantity;
                subtotal_cents += line_total;

                if let Some(ref prod_id) = item.product_id {
                    let prod = crate::api::products::fetch_product_by_id(&tx, prod_id)?
                        .ok_or_else(|| AppError::not_found(format!("Product '{}' not found.", item.name)))?;
                    if prod.kind == "product" {
                        if prod.stock_qty < item.quantity {
                            return Err(AppError::bad_request(format!(
                                "Insufficient stock for '{}' (available: {}, requested: {}).",
                                prod.name, prod.stock_qty, item.quantity
                            )));
                        }
                        tx.execute(
                            "UPDATE products SET stock_qty = stock_qty - ?1, updated_at = ?2 WHERE id = ?3",
                            params![item.quantity, now, prod_id],
                        )?;
                    }
                }

                normalized_items.push(SaleLine {
                    product_id: item.product_id,
                    name: item.name,
                    variant: item.variant,
                    quantity: item.quantity,
                    unit_price_cents: unit_price,
                    line_total_cents: line_total,
                });
            }

            let discount_cents = payload.discount_cents.unwrap_or(0).clamp(0, subtotal_cents);
            let total_cents = subtotal_cents - discount_cents;
            let (payments, payment_summary, paid_cents) =
                normalize_payment_parts(&payload.payments, Some(total_cents))?;

            let customer_name = resolve_customer_name(&tx, payload.contact_id.as_deref(), payload.customer_name.as_deref())?;
            let sale_id = Uuid::new_v4().to_string();
            let sale_code = next_code(&tx, "pos_sales", "sale_code", "RTL")?;
            let served_by = payload
                .served_by
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&user.full_name)
                .to_string();

            let items_json = serde_json::to_string(&normalized_items).unwrap_or_else(|_| "[]".to_string());
            let payments_json = serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string());

            tx.execute(
                "INSERT INTO pos_sales (id, sale_code, module, contact_id, customer_name, subtotal_cents,
                    discount_cents, total_cents, amount_paid_cents, payment_status, payment_summary,
                    payments_json, items_json, served_by, returned, notes, sale_date, created_by, created_at)
                 VALUES (?1, ?2, 'retail', ?3, ?4, ?5, ?6, ?7, ?8, 'paid', ?9, ?10, ?11, ?12, 0, ?13, ?14, ?15, ?16)",
                params![
                    sale_id,
                    sale_code,
                    payload.contact_id,
                    customer_name,
                    subtotal_cents,
                    discount_cents,
                    total_cents,
                    paid_cents,
                    payment_summary,
                    payments_json,
                    items_json,
                    served_by,
                    payload.notes.unwrap_or_default().trim(),
                    today,
                    user.id,
                    now
                ],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "retail",
                "Retail PoS Sale",
                &format!("Retail Sale {sale_code} ({customer_name})"),
                &today,
                &sale_code,
                payload.contact_id.as_deref(),
                &payments,
                Some(&user.id),
            )?;

            tx.commit()?;
            fetch_sale_by_id(conn, &sale_id)?
                .ok_or_else(|| AppError::internal("Failed to load created retail sale"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(sale)))
}

#[derive(Debug, Deserialize)]
struct ReturnSaleRequest {
    refund_account: Option<String>,
    restock: Option<bool>,
    reason: Option<String>,
}

async fn return_retail_sale(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ReturnSaleRequest>,
) -> AppResult<Json<PosSale>> {
    let sale = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_sale_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Sale not found."))?;
            if existing.returned {
                return Err(AppError::conflict(
                    "This sale has already been returned and refunded.",
                ));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
            let restock = payload.restock.unwrap_or(true);
            let reason = payload.reason.unwrap_or_default().trim().to_string();

            // Restock returned items atomically
            if restock {
                for item in &existing.items {
                    if let Some(ref prod_id) = item.product_id {
                        tx.execute(
                            "UPDATE products SET stock_qty = stock_qty + ?1, updated_at = ?2 WHERE id = ?3 AND kind = 'product'",
                            params![item.quantity, now, prod_id],
                        )?;
                    }
                }
            }

            // Refund only what was actually paid
            if existing.amount_paid_cents > 0 {
                let default_acc = existing
                    .payments
                    .first()
                    .map(|p| p.account.as_str())
                    .unwrap_or("Cash");
                let refund_acc = normalize_account(
                    payload.refund_account.as_deref().unwrap_or(default_acc),
                )?;

                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Customer Refunds', ?2, ?3, ?4, ?5, ?6, ?7, '', ?8, ?9, NULL, 0, ?10, ?11, ?12, ?12)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Refund for {} ({})", existing.sale_code, existing.customer_name),
                        existing.amount_paid_cents,
                        today,
                        account_to_payment_method(&refund_acc),
                        refund_acc,
                        existing.module,
                        existing.sale_code,
                        existing.contact_id,
                        reason,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE pos_sales SET returned = 1, returned_at = ?1, return_reason = ?2 WHERE id = ?3",
                params![now, reason, id],
            )?;

            tx.commit()?;
            fetch_sale_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Sale not found."))
        })
        .await?;

    Ok(Json(sale))
}

#[derive(Debug, Deserialize)]
struct CreatePoRequest {
    supplier_id: Option<String>,
    supplier_name: Option<String>,
    items: Vec<PurchaseOrderItem>,
    paid_account: Option<String>,
    expected_date: Option<String>,
    notes: Option<String>,
}

async fn create_purchase_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePoRequest>,
) -> AppResult<(StatusCode, Json<PurchaseOrder>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Purchase order must contain at least one product line.",
        ));
    }
    let paid_account = normalize_account(payload.paid_account.as_deref().unwrap_or("Bank"))?;

    let po = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            let id = Uuid::new_v4().to_string();
            let po_code = next_code(conn, "purchase_orders", "po_code", "PO")?;

            let mut total_cents = 0_i64;
            let mut items = Vec::with_capacity(payload.items.len());
            for item in payload.items {
                if item.quantity <= 0 {
                    return Err(AppError::bad_request("PO quantity must be greater than zero."));
                }
                let unit_cost = item.unit_cost_cents.max(0);
                let line_total = unit_cost * item.quantity;
                total_cents += line_total;
                items.push(PurchaseOrderItem {
                    product_id: item.product_id,
                    name: item.name,
                    quantity: item.quantity,
                    unit_cost_cents: unit_cost,
                    line_total_cents: line_total,
                });
            }

            let supplier_name = resolve_customer_name(
                conn,
                payload.supplier_id.as_deref(),
                payload.supplier_name.as_deref(),
            )?;
            let items_json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string());

            conn.execute(
                "INSERT INTO purchase_orders (id, po_code, supplier_id, supplier_name, status, items_json,
                    total_cents, paid_account, expected_date, notes, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, 'pending', ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    id,
                    po_code,
                    payload.supplier_id,
                    supplier_name,
                    items_json,
                    total_cents,
                    paid_account,
                    payload.expected_date,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            fetch_po_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load created purchase order"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(po)))
}

#[derive(Debug, Deserialize)]
struct ReceivePoRequest {
    paid_account: Option<String>,
}

async fn receive_purchase_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ReceivePoRequest>,
) -> AppResult<Json<PurchaseOrder>> {
    let po = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_po_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Purchase order not found."))?;
            if existing.status != "pending" {
                return Err(AppError::conflict(
                    "Only pending purchase orders can be received.",
                ));
            }

            let paid_account = normalize_account(
                payload
                    .paid_account
                    .as_deref()
                    .unwrap_or(&existing.paid_account),
            )?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            // Increment stock & compute weighted moving-average cost per product atomically
            for item in &existing.items {
                if let Some(prod) = crate::api::products::fetch_product_by_id(&tx, &item.product_id)? {
                    let new_cost = weighted_moving_average_cost(
                        prod.stock_qty as f64,
                        prod.unit_cost_cents,
                        item.quantity as f64,
                        item.unit_cost_cents,
                    );
                    tx.execute(
                        "UPDATE products
                         SET stock_qty = stock_qty + ?1, unit_cost_cents = ?2, updated_at = ?3
                         WHERE id = ?4",
                        params![item.quantity, new_cost, now, item.product_id],
                    )?;
                }
            }

            if existing.total_cents > 0 {
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Cost of Goods Sold', ?2, ?3, ?4, ?5, ?6, 'retail', '', ?7, ?8, NULL, 1, 'Received supplier purchase order', ?9, ?10, ?10)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Purchase Order {} ({})", existing.po_code, existing.supplier_name),
                        existing.total_cents,
                        today,
                        account_to_payment_method(&paid_account),
                        paid_account,
                        existing.po_code,
                        existing.supplier_id,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE purchase_orders SET status = 'received', paid_account = ?1, received_at = ?2 WHERE id = ?3",
                params![paid_account, now, id],
            )?;

            tx.commit()?;
            fetch_po_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Purchase order not found."))
        })
        .await?;

    Ok(Json(po))
}

pub fn fetch_sales_by_module(
    conn: &Connection,
    module: &str,
    limit: i64,
) -> AppResult<Vec<PosSale>> {
    let mut stmt = conn.prepare(
        "SELECT id, sale_code, module, contact_id, customer_name, subtotal_cents, discount_cents,
                total_cents, amount_paid_cents, payment_status, payment_summary, payments_json,
                items_json, served_by, returned, returned_at, return_reason, notes, sale_date, created_at
         FROM pos_sales
         WHERE module = ?1
         ORDER BY created_at DESC
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![module, limit], map_sale_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub fn fetch_sale_by_id(conn: &Connection, id: &str) -> AppResult<Option<PosSale>> {
    let sale = conn
        .query_row(
            "SELECT id, sale_code, module, contact_id, customer_name, subtotal_cents, discount_cents,
                    total_cents, amount_paid_cents, payment_status, payment_summary, payments_json,
                    items_json, served_by, returned, returned_at, return_reason, notes, sale_date, created_at
             FROM pos_sales
             WHERE id = ?1",
            params![id],
            map_sale_row,
        )
        .optional()?;
    Ok(sale)
}

fn map_sale_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PosSale> {
    let payments_raw: String = row.get(11)?;
    let items_raw: String = row.get(12)?;
    Ok(PosSale {
        id: row.get(0)?,
        sale_code: row.get(1)?,
        module: row.get(2)?,
        contact_id: row.get(3)?,
        customer_name: row.get(4)?,
        subtotal_cents: row.get(5)?,
        discount_cents: row.get(6)?,
        total_cents: row.get(7)?,
        amount_paid_cents: row.get(8)?,
        payment_status: row.get(9)?,
        payment_summary: row.get(10)?,
        payments: serde_json::from_str(&payments_raw).unwrap_or_default(),
        items: serde_json::from_str(&items_raw).unwrap_or_default(),
        served_by: row.get(13)?,
        returned: row.get::<_, i64>(14)? != 0,
        returned_at: row.get(15)?,
        return_reason: row.get(16)?,
        notes: row.get(17)?,
        sale_date: row.get(18)?,
        created_at: row.get(19)?,
    })
}

fn fetch_purchase_orders(conn: &Connection, limit: i64) -> AppResult<Vec<PurchaseOrder>> {
    let mut stmt = conn.prepare(
        "SELECT id, po_code, supplier_id, supplier_name, status, items_json, total_cents,
                paid_account, expected_date, received_at, notes, created_at
         FROM purchase_orders
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_po_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_po_by_id(conn: &Connection, id: &str) -> AppResult<Option<PurchaseOrder>> {
    let po = conn
        .query_row(
            "SELECT id, po_code, supplier_id, supplier_name, status, items_json, total_cents,
                    paid_account, expected_date, received_at, notes, created_at
             FROM purchase_orders
             WHERE id = ?1",
            params![id],
            map_po_row,
        )
        .optional()?;
    Ok(po)
}

fn map_po_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PurchaseOrder> {
    let items_raw: String = row.get(5)?;
    Ok(PurchaseOrder {
        id: row.get(0)?,
        po_code: row.get(1)?,
        supplier_id: row.get(2)?,
        supplier_name: row.get(3)?,
        status: row.get(4)?,
        items: serde_json::from_str(&items_raw).unwrap_or_default(),
        total_cents: row.get(6)?,
        paid_account: row.get(7)?,
        expected_date: row.get(8)?,
        received_at: row.get(9)?,
        notes: row.get(10)?,
        created_at: row.get(11)?,
    })
}

pub fn resolve_customer_name(
    conn: &Connection,
    contact_id: Option<&str>,
    fallback: Option<&str>,
) -> AppResult<String> {
    if let Some(cid) = contact_id.filter(|s| !s.trim().is_empty())
        && let Some(name) = conn
            .query_row(
                "SELECT name FROM contacts WHERE id = ?1",
                params![cid],
                |r| r.get::<_, String>(0),
            )
            .optional()?
    {
        return Ok(name);
    }
    Ok(fallback
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Walk-in Customer")
        .to_string())
}

pub fn next_code(conn: &Connection, table: &str, col: &str, prefix: &str) -> AppResult<String> {
    let date_tag = Utc::now().format("%y%m%d").to_string();
    let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
    let mut seq = count + 1001;
    loop {
        let code = format!("{prefix}-{date_tag}-{seq:04}");
        let exists: bool = conn.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE {col} = ?1)"),
            params![code],
            |r| r.get(0),
        )?;
        if !exists {
            return Ok(code);
        }
        seq += 1;
    }
}
