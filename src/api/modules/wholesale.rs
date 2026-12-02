use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::modules::retail::{
    PosSale, SaleLine, fetch_sale_by_id, fetch_sales_by_module, next_code, resolve_customer_name,
};
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::{PaymentPart, PriceBreak};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/sales", post(create_wholesale_sale))
        .route("/quotations", post(create_quotation))
        .route("/quotations/{id}/convert", post(convert_quotation))
        .route("/quotations/{id}/cancel", post(cancel_quotation))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WholesaleLineInput {
    pub product_id: Option<String>,
    pub name: String,
    pub quantity_units: i64,
    #[serde(default = "default_one")]
    pub pack_size: i64,
    #[serde(default)]
    pub pack_name: String,
    pub custom_unit_price_cents: Option<i64>,
}

fn default_one() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quotation {
    pub id: String,
    pub quote_no: String,
    pub contact_id: Option<String>,
    pub customer_name: String,
    pub items: Vec<SaleLine>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub total_cents: i64,
    pub status: String,
    pub valid_until: String,
    pub converted_sale_id: Option<String>,
    pub notes: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let sales = fetch_sales_by_module(conn, "wholesale", 35)?;
            let quotations = fetch_quotations(conn, 30)?;
            let open_quotes: i64 = conn.query_row(
                "SELECT COUNT(*) FROM quotations WHERE status = 'open'",
                [],
                |r| r.get(0),
            )?;
            let credit_outstanding_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(total_cents - amount_paid_cents), 0)
                 FROM pos_sales
                 WHERE module = 'wholesale' AND returned = 0 AND payment_status != 'paid'",
                [],
                |r| r.get(0),
            )?;
            let total_wholesale_cents: i64 = conn.query_row(
                "SELECT COALESCE(SUM(total_cents), 0) FROM pos_sales WHERE module = 'wholesale' AND returned = 0",
                [],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "total_wholesale_cents": total_wholesale_cents,
                    "credit_outstanding_cents": credit_outstanding_cents,
                    "open_quotations": open_quotes,
                    "sales_count": sales.len()
                },
                "sales": sales,
                "quotations": quotations
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateWholesaleSaleRequest {
    contact_id: Option<String>,
    customer_name: Option<String>,
    items: Vec<WholesaleLineInput>,
    discount_cents: Option<i64>,
    #[serde(default)]
    on_credit: bool,
    #[serde(default)]
    payments: Vec<PaymentPart>,
    quote_id: Option<String>,
    notes: Option<String>,
}

async fn create_wholesale_sale(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateWholesaleSaleRequest>,
) -> AppResult<(StatusCode, Json<PosSale>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Bulk order must have at least one line.",
        ));
    }

    let sale = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let (lines, subtotal_cents) = price_wholesale_lines(&tx, &payload.items)?;
            let discount_cents = payload.discount_cents.unwrap_or(0).clamp(0, subtotal_cents);
            let total_cents = subtotal_cents - discount_cents;

            // Enforce trade customer & credit limit when selling on credit
            let (payments, payment_summary, paid_cents, payment_status) = if payload.on_credit {
                let cid = payload.contact_id.as_deref().filter(|s| !s.is_empty()).ok_or_else(|| {
                    AppError::bad_request("Select a trade customer to sell on credit.")
                })?;
                let customer = crate::api::contacts::fetch_contact_by_id(&tx, cid)?
                    .ok_or_else(|| AppError::not_found("Trade customer not found."))?;
                let (parts, summary, deposit_paid) = normalize_payment_parts(&payload.payments, None)?;
                if deposit_paid > total_cents {
                    return Err(AppError::bad_request(
                        "Deposit paid cannot exceed total order amount.",
                    ));
                }
                let new_balance = customer.outstanding_cents + (total_cents - deposit_paid);
                if customer.credit_limit_cents > 0 && new_balance > customer.credit_limit_cents {
                    return Err(AppError::bad_request(format!(
                        "Order exceeds {}'s credit limit ({:.2}). Projected balance: {:.2}.",
                        customer.name,
                        customer.credit_limit_cents as f64 / 100.0,
                        new_balance as f64 / 100.0
                    )));
                }
                let status = if deposit_paid == 0 {
                    "unpaid"
                } else if deposit_paid < total_cents {
                    "partial"
                } else {
                    "paid"
                };
                (parts, if deposit_paid == 0 { "On Credit".to_string() } else { format!("Credit ({summary} deposit)") }, deposit_paid, status.to_string())
            } else {
                let (parts, summary, paid) = normalize_payment_parts(&payload.payments, Some(total_cents))?;
                (parts, summary, paid, "paid".to_string())
            };

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            // Deduct stock atomically
            for line in &lines {
                if let Some(ref prod_id) = line.product_id {
                    let prod = crate::api::products::fetch_product_by_id(&tx, prod_id)?
                        .ok_or_else(|| AppError::not_found(format!("Product '{}' not found.", line.name)))?;
                    if prod.kind == "product" {
                        if prod.stock_qty < line.quantity {
                            return Err(AppError::bad_request(format!(
                                "Insufficient stock for '{}' (available: {}, requested: {}).",
                                prod.name, prod.stock_qty, line.quantity
                            )));
                        }
                        tx.execute(
                            "UPDATE products SET stock_qty = stock_qty - ?1, updated_at = ?2 WHERE id = ?3",
                            params![line.quantity, now, prod_id],
                        )?;
                    }
                }
            }

            let customer_name = resolve_customer_name(
                &tx,
                payload.contact_id.as_deref(),
                payload.customer_name.as_deref(),
            )?;
            let sale_id = Uuid::new_v4().to_string();
            let sale_code = next_code(&tx, "pos_sales", "sale_code", "WHL")?;

            tx.execute(
                "INSERT INTO pos_sales (id, sale_code, module, contact_id, customer_name, subtotal_cents,
                    discount_cents, total_cents, amount_paid_cents, payment_status, payment_summary,
                    payments_json, items_json, served_by, returned, quote_id, notes, sale_date, created_by, created_at)
                 VALUES (?1, ?2, 'wholesale', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, ?14, ?15, ?16, ?17, ?18)",
                params![
                    sale_id,
                    sale_code,
                    payload.contact_id,
                    customer_name,
                    subtotal_cents,
                    discount_cents,
                    total_cents,
                    paid_cents,
                    payment_status,
                    payment_summary,
                    serde_json::to_string(&payments).unwrap_or_else(|_| "[]".to_string()),
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    user.full_name,
                    payload.quote_id,
                    payload.notes.unwrap_or_default().trim(),
                    today,
                    user.id,
                    now
                ],
            )?;

            if paid_cents > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "wholesale",
                    "Wholesale Bulk Sale",
                    &format!("Wholesale {sale_code} ({customer_name})"),
                    &today,
                    &sale_code,
                    payload.contact_id.as_deref(),
                    &payments,
                    Some(&user.id),
                )?;
            }

            if let Some(ref qid) = payload.quote_id {
                tx.execute(
                    "UPDATE quotations SET status = 'converted', converted_sale_id = ?1, updated_at = ?2 WHERE id = ?3",
                    params![sale_id, now, qid],
                )?;
            }

            tx.commit()?;
            fetch_sale_by_id(conn, &sale_id)?
                .ok_or_else(|| AppError::internal("Failed to load wholesale sale"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(sale)))
}

#[derive(Debug, Deserialize)]
struct CreateQuotationRequest {
    contact_id: Option<String>,
    customer_name: Option<String>,
    items: Vec<WholesaleLineInput>,
    discount_cents: Option<i64>,
    notes: Option<String>,
}

async fn create_quotation(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateQuotationRequest>,
) -> AppResult<(StatusCode, Json<Quotation>)> {
    if payload.items.is_empty() {
        return Err(AppError::bad_request(
            "Quotation must include at least one item.",
        ));
    }

    let quote = state
        .db
        .with_conn(move |conn| {
            let (lines, subtotal_cents) = price_wholesale_lines(conn, &payload.items)?;
            let discount_cents = payload.discount_cents.unwrap_or(0).clamp(0, subtotal_cents);
            let total_cents = subtotal_cents - discount_cents;
            let customer_name = resolve_customer_name(
                conn,
                payload.contact_id.as_deref(),
                payload.customer_name.as_deref(),
            )?;

            let id = Uuid::new_v4().to_string();
            let quote_no = next_code(conn, "quotations", "quote_no", "QT")?;
            let now = Utc::now().to_rfc3339();
            let valid_until = (Utc::now().date_naive() + Duration::days(14))
                .format("%Y-%m-%d")
                .to_string();

            conn.execute(
                "INSERT INTO quotations (id, quote_no, contact_id, customer_name, items_json,
                    subtotal_cents, discount_cents, total_cents, status, valid_until, notes,
                    created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'open', ?9, ?10, ?11, ?12, ?12)",
                params![
                    id,
                    quote_no,
                    payload.contact_id,
                    customer_name,
                    serde_json::to_string(&lines).unwrap_or_else(|_| "[]".to_string()),
                    subtotal_cents,
                    discount_cents,
                    total_cents,
                    valid_until,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            fetch_quotation_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load quotation"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(quote)))
}

#[derive(Debug, Deserialize)]
struct ConvertQuotationRequest {
    #[serde(default)]
    on_credit: bool,
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

async fn convert_quotation(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ConvertQuotationRequest>,
) -> AppResult<Json<PosSale>> {
    let quote = state
        .db
        .with_conn(move |conn| {
            fetch_quotation_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Quotation not found."))
        })
        .await?;

    if quote.status != "open" {
        return Err(AppError::conflict("Only open quotations can be converted."));
    }

    let req = CreateWholesaleSaleRequest {
        contact_id: quote.contact_id,
        customer_name: Some(quote.customer_name),
        items: quote
            .items
            .into_iter()
            .map(|l| WholesaleLineInput {
                product_id: l.product_id,
                name: l.name,
                quantity_units: l.quantity,
                pack_size: 1,
                pack_name: l.variant,
                custom_unit_price_cents: Some(l.unit_price_cents),
            })
            .collect(),
        discount_cents: Some(quote.discount_cents),
        on_credit: payload.on_credit,
        payments: payload.payments,
        quote_id: Some(quote.id),
        notes: Some(format!("Converted from quotation {}", quote.quote_no)),
    };

    let (_, Json(sale)) = create_wholesale_sale(AuthUser(user), State(state), Json(req)).await?;
    Ok(Json(sale))
}

async fn cancel_quotation(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE quotations SET status = 'cancelled', updated_at = ?1 WHERE id = ?2 AND status = 'open'",
                params![Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Open quotation not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "cancelled": true })))
}

/// Applies wholesale base pricing & quantity price breaks for each order line.
fn price_wholesale_lines(
    conn: &Connection,
    inputs: &[WholesaleLineInput],
) -> AppResult<(Vec<SaleLine>, i64)> {
    let mut lines = Vec::with_capacity(inputs.len());
    let mut subtotal = 0_i64;

    for input in inputs {
        if input.quantity_units <= 0 {
            return Err(AppError::bad_request("Quantity must be greater than zero."));
        }
        let unit_price = if let Some(custom) = input.custom_unit_price_cents {
            custom.max(0)
        } else if let Some(ref pid) = input.product_id {
            let prod = crate::api::products::fetch_product_by_id(conn, pid)?.ok_or_else(|| {
                AppError::not_found(format!("Product '{}' not found.", input.name))
            })?;
            let base = if prod.wholesale_price_cents > 0 {
                prod.wholesale_price_cents
            } else {
                prod.unit_price_cents
            };
            resolve_price_break(base, &prod.price_breaks, input.quantity_units)
        } else {
            0
        };

        let line_total = unit_price * input.quantity_units;
        subtotal += line_total;
        let label = if input.pack_size > 1 && !input.pack_name.is_empty() {
            format!(
                "{} ({}×{})",
                input.pack_name,
                input.quantity_units / input.pack_size.max(1),
                input.pack_size
            )
        } else {
            input.pack_name.clone()
        };

        lines.push(SaleLine {
            product_id: input.product_id.clone(),
            name: input.name.clone(),
            variant: label,
            quantity: input.quantity_units,
            unit_price_cents: unit_price,
            line_total_cents: line_total,
        });
    }

    Ok((lines, subtotal))
}

pub fn resolve_price_break(base_cents: i64, breaks: &[PriceBreak], qty: i64) -> i64 {
    let mut best = base_cents;
    let mut best_min = 0_i64;
    for tier in breaks {
        if qty >= tier.min_qty && tier.min_qty >= best_min && tier.unit_price_cents > 0 {
            best = tier.unit_price_cents;
            best_min = tier.min_qty;
        }
    }
    best
}

fn fetch_quotations(conn: &Connection, limit: i64) -> AppResult<Vec<Quotation>> {
    let mut stmt = conn.prepare(
        "SELECT id, quote_no, contact_id, customer_name, items_json, subtotal_cents, discount_cents,
                total_cents, status, valid_until, converted_sale_id, notes, created_at
         FROM quotations
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_quotation_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_quotation_by_id(conn: &Connection, id: &str) -> AppResult<Option<Quotation>> {
    let item = conn
        .query_row(
            "SELECT id, quote_no, contact_id, customer_name, items_json, subtotal_cents, discount_cents,
                    total_cents, status, valid_until, converted_sale_id, notes, created_at
             FROM quotations
             WHERE id = ?1",
            params![id],
            map_quotation_row,
        )
        .optional()?;
    Ok(item)
}

fn map_quotation_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Quotation> {
    let items_raw: String = row.get(4)?;
    Ok(Quotation {
        id: row.get(0)?,
        quote_no: row.get(1)?,
        contact_id: row.get(2)?,
        customer_name: row.get(3)?,
        items: serde_json::from_str(&items_raw).unwrap_or_default(),
        subtotal_cents: row.get(5)?,
        discount_cents: row.get(6)?,
        total_cents: row.get(7)?,
        status: row.get(8)?,
        valid_until: row.get(9)?,
        converted_sale_id: row.get(10)?,
        notes: row.get(11)?,
        created_at: row.get(12)?,
    })
}
