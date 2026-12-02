use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::{PriceBreak, Product, ProductVariant};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_products).post(create_product))
        .route(
            "/{id}",
            get(get_product).put(update_product).delete(delete_product),
        )
        .route("/{id}/adjust-stock", post(adjust_stock))
}

#[derive(Debug, Deserialize)]
struct ProductFilter {
    kind: Option<String>,
    category: Option<String>,
    manufacturing_role: Option<String>,
    low_stock_only: Option<bool>,
    q: Option<String>,
}

const PRODUCT_SELECT: &str =
    "SELECT id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents,
    wholesale_price_cents, pack_size, pack_name, price_breaks_json, variants_json,
    manufacturing_role, uom, stock_qty, reorder_level, active, created_at, updated_at
    FROM products";

async fn list_products(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ProductFilter>,
) -> AppResult<Json<Vec<Product>>> {
    let products = state
        .db
        .with_conn(move |conn| {
            let kind = filter
                .kind
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let category = filter
                .category
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let mfg_role = filter
                .manufacturing_role
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let q_pattern = filter
                .q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!("%{}%", s.to_lowercase()));
            let low_only = filter.low_stock_only.unwrap_or(false);

            let sql = format!(
                "{PRODUCT_SELECT}
                 WHERE (?1 IS NULL OR kind = ?1)
                   AND (?2 IS NULL OR category = ?2)
                   AND (?3 IS NULL OR manufacturing_role = ?3)
                   AND (?4 IS NULL OR lower(name) LIKE ?4 OR lower(sku) LIKE ?4 OR lower(category) LIKE ?4)
                   AND (?5 = 0 OR (kind = 'product' AND stock_qty <= reorder_level AND active = 1))
                 ORDER BY name COLLATE NOCASE ASC"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![kind, category, mfg_role, q_pattern, if low_only { 1 } else { 0 }],
                map_product_row,
            )?;
            let mut items = Vec::new();
            for r in rows {
                items.push(r?);
            }
            Ok(items)
        })
        .await?;

    Ok(Json(products))
}

async fn get_product(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Product>> {
    let product = state
        .db
        .with_conn(move |conn| fetch_product_by_id(conn, &id))
        .await?
        .ok_or_else(|| AppError::not_found("Product not found."))?;
    Ok(Json(product))
}

#[derive(Debug, Deserialize)]
struct UpsertProductRequest {
    sku: String,
    name: String,
    kind: Option<String>,
    category: Option<String>,
    description: Option<String>,
    unit_cost_cents: Option<i64>,
    unit_price_cents: i64,
    wholesale_price_cents: Option<i64>,
    pack_size: Option<i64>,
    pack_name: Option<String>,
    price_breaks: Option<Vec<PriceBreak>>,
    variants: Option<Vec<ProductVariant>>,
    manufacturing_role: Option<String>,
    uom: Option<String>,
    stock_qty: Option<i64>,
    reorder_level: Option<i64>,
    active: Option<bool>,
}

async fn create_product(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertProductRequest>,
) -> AppResult<(StatusCode, Json<Product>)> {
    let sku = payload.sku.trim().to_uppercase();
    let name = payload.name.trim().to_string();
    if sku.is_empty() || name.is_empty() {
        return Err(AppError::bad_request("SKU and product name are required."));
    }
    let kind = validate_kind(payload.kind.as_deref().unwrap_or("product"))?;
    let unit_cost_cents = payload.unit_cost_cents.unwrap_or(0).max(0);
    let unit_price_cents = payload.unit_price_cents.max(0);
    let wholesale_price_cents = payload
        .wholesale_price_cents
        .unwrap_or(unit_price_cents)
        .max(0);
    let pack_size = payload.pack_size.unwrap_or(1).max(1);
    let pack_name = payload
        .pack_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("pack")
        .to_string();
    let price_breaks_json = serde_json::to_string(&payload.price_breaks.unwrap_or_default())
        .unwrap_or_else(|_| "[]".to_string());
    let variants_json = serde_json::to_string(&payload.variants.unwrap_or_default())
        .unwrap_or_else(|_| "[]".to_string());
    let mfg_role = validate_mfg_role(payload.manufacturing_role.as_deref().unwrap_or("none"))?;
    let uom = payload
        .uom
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("pcs")
        .to_string();
    let stock_qty = if kind == "service" {
        0
    } else {
        payload.stock_qty.unwrap_or(0).max(0)
    };
    let reorder_level = if kind == "service" {
        0
    } else {
        payload.reorder_level.unwrap_or(5).max(0)
    };
    let active = if payload.active.unwrap_or(true) { 1 } else { 0 };
    let category = payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("General")
        .to_string();

    let product = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO products (id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents,
                    wholesale_price_cents, pack_size, pack_name, price_breaks_json, variants_json,
                    manufacturing_role, uom, stock_qty, reorder_level, active, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?19)",
                params![
                    id,
                    sku,
                    name,
                    kind,
                    category,
                    payload.description.unwrap_or_default().trim(),
                    unit_cost_cents,
                    unit_price_cents,
                    wholesale_price_cents,
                    pack_size,
                    pack_name,
                    price_breaks_json,
                    variants_json,
                    mfg_role,
                    uom,
                    stock_qty,
                    reorder_level,
                    active,
                    now
                ],
            )?;
            fetch_product_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to fetch created product"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(product)))
}

async fn update_product(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertProductRequest>,
) -> AppResult<Json<Product>> {
    let sku = payload.sku.trim().to_uppercase();
    let name = payload.name.trim().to_string();
    if sku.is_empty() || name.is_empty() {
        return Err(AppError::bad_request("SKU and product name are required."));
    }
    let kind = validate_kind(payload.kind.as_deref().unwrap_or("product"))?;
    let unit_cost_cents = payload.unit_cost_cents.unwrap_or(0).max(0);
    let unit_price_cents = payload.unit_price_cents.max(0);
    let wholesale_price_cents = payload
        .wholesale_price_cents
        .unwrap_or(unit_price_cents)
        .max(0);
    let pack_size = payload.pack_size.unwrap_or(1).max(1);
    let pack_name = payload
        .pack_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("pack")
        .to_string();
    let price_breaks_json = serde_json::to_string(&payload.price_breaks.unwrap_or_default())
        .unwrap_or_else(|_| "[]".to_string());
    let variants_json = serde_json::to_string(&payload.variants.unwrap_or_default())
        .unwrap_or_else(|_| "[]".to_string());
    let mfg_role = validate_mfg_role(payload.manufacturing_role.as_deref().unwrap_or("none"))?;
    let uom = payload
        .uom
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("pcs")
        .to_string();
    let stock_qty = if kind == "service" {
        0
    } else {
        payload.stock_qty.unwrap_or(0).max(0)
    };
    let reorder_level = if kind == "service" {
        0
    } else {
        payload.reorder_level.unwrap_or(5).max(0)
    };
    let active = if payload.active.unwrap_or(true) { 1 } else { 0 };
    let category = payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("General")
        .to_string();

    let product = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            let updated = conn.execute(
                "UPDATE products
                 SET sku = ?1, name = ?2, kind = ?3, category = ?4, description = ?5,
                     unit_cost_cents = ?6, unit_price_cents = ?7, wholesale_price_cents = ?8,
                     pack_size = ?9, pack_name = ?10, price_breaks_json = ?11, variants_json = ?12,
                     manufacturing_role = ?13, uom = ?14, stock_qty = ?15,
                     reorder_level = ?16, active = ?17, updated_at = ?18
                 WHERE id = ?19",
                params![
                    sku,
                    name,
                    kind,
                    category,
                    payload.description.unwrap_or_default().trim(),
                    unit_cost_cents,
                    unit_price_cents,
                    wholesale_price_cents,
                    pack_size,
                    pack_name,
                    price_breaks_json,
                    variants_json,
                    mfg_role,
                    uom,
                    stock_qty,
                    reorder_level,
                    active,
                    now,
                    id
                ],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Product not found."));
            }
            fetch_product_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Product not found."))
        })
        .await?;

    Ok(Json(product))
}

#[derive(Debug, Deserialize)]
struct AdjustStockRequest {
    delta: i64,
}

async fn adjust_stock(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AdjustStockRequest>,
) -> AppResult<Json<Product>> {
    let product = state
        .db
        .with_conn(move |conn| {
            let existing = fetch_product_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Product not found."))?;
            if existing.kind != "product" {
                return Err(AppError::bad_request(
                    "Stock tracking only applies to physical products, not services.",
                ));
            }
            let new_qty = (existing.stock_qty + payload.delta).max(0);
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE products SET stock_qty = ?1, updated_at = ?2 WHERE id = ?3",
                params![new_qty, now, id],
            )?;
            fetch_product_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Product not found."))
        })
        .await?;

    Ok(Json(product))
}

async fn delete_product(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM products WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Product not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub fn fetch_low_stock_products(conn: &Connection) -> AppResult<Vec<Product>> {
    let sql = format!(
        "{PRODUCT_SELECT}
         WHERE kind = 'product' AND active = 1 AND stock_qty <= reorder_level
         ORDER BY (stock_qty - reorder_level) ASC, name ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map_product_row)?;
    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

pub fn fetch_product_by_id(conn: &Connection, id: &str) -> AppResult<Option<Product>> {
    let sql = format!("{PRODUCT_SELECT} WHERE id = ?1");
    let item = conn
        .query_row(&sql, params![id], map_product_row)
        .optional()?;
    Ok(item)
}

pub fn map_product_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Product> {
    let kind: String = row.get(3)?;
    let price_breaks_raw: String = row.get(11)?;
    let variants_raw: String = row.get(12)?;
    let stock_qty: i64 = row.get(15)?;
    let reorder_level: i64 = row.get(16)?;
    let active = row.get::<_, i64>(17)? != 0;
    Ok(Product {
        id: row.get(0)?,
        sku: row.get(1)?,
        name: row.get(2)?,
        is_low_stock: kind == "product" && active && stock_qty <= reorder_level,
        kind,
        category: row.get(4)?,
        description: row.get(5)?,
        unit_cost_cents: row.get(6)?,
        unit_price_cents: row.get(7)?,
        wholesale_price_cents: row.get(8)?,
        pack_size: row.get(9)?,
        pack_name: row.get(10)?,
        price_breaks: serde_json::from_str(&price_breaks_raw).unwrap_or_default(),
        variants: serde_json::from_str(&variants_raw).unwrap_or_default(),
        manufacturing_role: row.get(13)?,
        uom: row.get(14)?,
        stock_qty,
        reorder_level,
        active,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
    })
}

fn validate_kind(kind: &str) -> AppResult<String> {
    match kind {
        "product" | "service" => Ok(kind.to_string()),
        _ => Err(AppError::bad_request(
            "Product kind must be 'product' or 'service'.",
        )),
    }
}

fn validate_mfg_role(role: &str) -> AppResult<String> {
    match role {
        "none" | "raw" | "finished" => Ok(role.to_string()),
        _ => Err(AppError::bad_request(
            "Manufacturing role must be 'none', 'raw', or 'finished'.",
        )),
    }
}
