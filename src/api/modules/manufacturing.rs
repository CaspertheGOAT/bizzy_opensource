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
use crate::api::modules::retail::next_code;
use crate::api::money::{
    account_to_payment_method, normalize_account, weighted_moving_average_cost,
};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/warehouses", post(create_warehouse))
        .route("/warehouses/{id}", delete(delete_warehouse))
        .route("/recipes", post(upsert_recipe))
        .route("/recipes/{id}", delete(delete_recipe))
        .route("/orders", post(create_order))
        .route("/orders/{id}/stage", post(stage_order))
        .route("/orders/{id}/start", post(start_order))
        .route("/orders/{id}/qc", post(send_to_qc))
        .route("/orders/{id}/complete", post(qc_decision))
        .route("/quick-log", post(quick_log_batch))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfgWarehouse {
    pub id: String,
    pub name: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfgRecipeLine {
    pub id: String,
    pub finished_product_id: String,
    pub finished_product_name: String,
    pub material_product_id: String,
    pub material_name: String,
    pub material_uom: String,
    pub material_stock_qty: i64,
    pub material_unit_cost_cents: i64,
    pub quantity_per_unit: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfgMaterialSnap {
    pub material_id: String,
    pub name: String,
    pub qty_required: f64,
    pub unit_cost_cents: i64,
    pub uom: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfgOrder {
    pub id: String,
    pub mo_code: String,
    pub warehouse_id: Option<String>,
    pub warehouse_name: String,
    pub finished_product_id: String,
    pub finished_product_name: String,
    pub target_qty: f64,
    pub yield_qty: f64,
    pub scrap_qty: f64,
    pub status: String,
    pub materials: Vec<MfgMaterialSnap>,
    pub overhead_cents: i64,
    pub unit_cost_cents: i64,
    pub total_cost_cents: i64,
    pub rework_count: i64,
    pub notes: String,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfgRun {
    pub id: String,
    pub batch_code: String,
    pub source: String,
    pub warehouse_name: String,
    pub finished_product_name: String,
    pub yield_qty: f64,
    pub scrap_qty: f64,
    pub unit_cost_cents: i64,
    pub total_cost_cents: i64,
    pub overhead_cents: i64,
    pub run_date: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let warehouses = fetch_warehouses(conn)?;
            let recipes = fetch_recipes(conn)?;
            let orders = fetch_orders(conn, 50)?;
            let runs = fetch_runs(conn, 40)?;
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let open_orders = orders
                .iter()
                .filter(|o| !matches!(o.status.as_str(), "done" | "failed"))
                .count();
            let batches_today: i64 = conn.query_row(
                "SELECT COUNT(*) FROM mfg_runs WHERE run_date = ?1",
                params![today],
                |r| r.get(0),
            )?;
            let low_raw_materials: i64 = conn.query_row(
                "SELECT COUNT(*) FROM products WHERE manufacturing_role = 'raw' AND stock_qty <= reorder_level",
                [],
                |r| r.get(0),
            )?;

            Ok(json!({
                "kpis": {
                    "open_orders": open_orders,
                    "batches_today": batches_today,
                    "low_raw_materials": low_raw_materials,
                    "warehouses_count": warehouses.len()
                },
                "warehouses": warehouses,
                "recipes": recipes,
                "orders": orders,
                "runs": runs
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateWarehouseRequest {
    name: String,
    location: Option<String>,
}

async fn create_warehouse(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateWarehouseRequest>,
) -> AppResult<(StatusCode, Json<MfgWarehouse>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Warehouse name is required."));
    }
    let location = payload.location.unwrap_or_default().trim().to_string();
    let wh = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO mfg_warehouses (id, name, location, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, location, Utc::now().to_rfc3339()],
            )?;
            Ok(MfgWarehouse { id, name, location })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(wh)))
}

async fn delete_warehouse(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM mfg_warehouses WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Warehouse not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct UpsertRecipeRequest {
    finished_product_id: String,
    material_product_id: String,
    quantity_per_unit: f64,
}

async fn upsert_recipe(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertRecipeRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if payload.finished_product_id == payload.material_product_id {
        return Err(AppError::bad_request(
            "A product cannot reference itself as a raw material.",
        ));
    }
    if payload.quantity_per_unit <= 0.0 {
        return Err(AppError::bad_request("Quantity per unit must be positive."));
    }

    state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO mfg_recipes (id, finished_product_id, material_product_id, quantity_per_unit)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(finished_product_id, material_product_id)
                 DO UPDATE SET quantity_per_unit = excluded.quantity_per_unit",
                params![
                    id,
                    payload.finished_product_id,
                    payload.material_product_id,
                    payload.quantity_per_unit
                ],
            )?;
            // Tag roles automatically
            conn.execute(
                "UPDATE products SET manufacturing_role = 'finished' WHERE id = ?1",
                params![payload.finished_product_id],
            )?;
            conn.execute(
                "UPDATE products SET manufacturing_role = 'raw' WHERE id = ?1",
                params![payload.material_product_id],
            )?;
            Ok(())
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "saved": true }))))
}

async fn delete_recipe(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            conn.execute("DELETE FROM mfg_recipes WHERE id = ?1", params![id])?;
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateOrderRequest {
    warehouse_id: Option<String>,
    finished_product_id: String,
    target_qty: f64,
    overhead_cents: Option<i64>,
    notes: Option<String>,
}

async fn create_order(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> AppResult<(StatusCode, Json<MfgOrder>)> {
    if payload.target_qty <= 0.0 {
        return Err(AppError::bad_request("Target quantity must be positive."));
    }

    let order = state
        .db
        .with_conn(move |conn| {
            let finished = crate::api::products::fetch_product_by_id(conn, &payload.finished_product_id)?
                .ok_or_else(|| AppError::not_found("Finished product not found."))?;

            let wh_name = match payload.warehouse_id.as_deref().filter(|s| !s.is_empty()) {
                Some(wid) => conn
                    .query_row(
                        "SELECT name FROM mfg_warehouses WHERE id = ?1",
                        params![wid],
                        |r| r.get::<_, String>(0),
                    )
                    .optional()?
                    .unwrap_or_else(|| "Unassigned".to_string()),
                None => "Unassigned".to_string(),
            };

            // Snapshot BOM materials multiplied by target_qty
            let mut stmt = conn.prepare(
                "SELECT r.material_product_id, p.name, r.quantity_per_unit, p.unit_cost_cents, p.uom
                 FROM mfg_recipes r
                 JOIN products p ON p.id = r.material_product_id
                 WHERE r.finished_product_id = ?1",
            )?;
            let materials: Vec<MfgMaterialSnap> = stmt
                .query_map(params![payload.finished_product_id], |r| {
                    let per_unit: f64 = r.get(2)?;
                    Ok(MfgMaterialSnap {
                        material_id: r.get(0)?,
                        name: r.get(1)?,
                        qty_required: (per_unit * payload.target_qty * 100.0).round() / 100.0,
                        unit_cost_cents: r.get(3)?,
                        uom: r.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;

            let id = Uuid::new_v4().to_string();
            let mo_code = next_code(conn, "mfg_orders", "mo_code", "MO")?;
            let now = Utc::now().to_rfc3339();
            let overhead = payload.overhead_cents.unwrap_or(0).max(0);

            conn.execute(
                "INSERT INTO mfg_orders (id, mo_code, warehouse_id, warehouse_name, finished_product_id,
                    finished_product_name, target_qty, status, materials_json, overhead_cents, notes,
                    created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'planned', ?8, ?9, ?10, ?11, ?12)",
                params![
                    id,
                    mo_code,
                    payload.warehouse_id,
                    wh_name,
                    finished.id,
                    finished.name,
                    payload.target_qty,
                    serde_json::to_string(&materials).unwrap_or_else(|_| "[]".to_string()),
                    overhead,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to load manufacturing order"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(order)))
}

/// Confirm & Stage: deducts BOM raw materials atomically and moves MO planned -> staged.
async fn stage_order(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<MfgOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_order_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))?;
            if existing.status != "planned" {
                return Err(AppError::bad_request("Only planned orders can be staged."));
            }
            let now = Utc::now().to_rfc3339();
            for mat in &existing.materials {
                let req_int = mat.qty_required.ceil() as i64;
                let prod = crate::api::products::fetch_product_by_id(&tx, &mat.material_id)?
                    .ok_or_else(|| {
                        AppError::not_found(format!("Raw material '{}' not found.", mat.name))
                    })?;
                if prod.stock_qty < req_int {
                    return Err(AppError::bad_request(format!(
                        "Insufficient raw material '{}' (available: {}, required: {}).",
                        prod.name, prod.stock_qty, req_int
                    )));
                }
                tx.execute(
                    "UPDATE products SET stock_qty = stock_qty - ?1, updated_at = ?2 WHERE id = ?3",
                    params![req_int, now, mat.material_id],
                )?;
            }
            tx.execute(
                "UPDATE mfg_orders SET status = 'staged' WHERE id = ?1",
                params![id],
            )?;
            tx.commit()?;
            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))
        })
        .await?;
    Ok(Json(order))
}

async fn start_order(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<MfgOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE mfg_orders SET status = 'in_progress' WHERE id = ?1 AND status = 'staged'",
                params![id],
            )?;
            if updated == 0 {
                return Err(AppError::bad_request(
                    "Order must be in 'staged' status to start production.",
                ));
            }
            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))
        })
        .await?;
    Ok(Json(order))
}

async fn send_to_qc(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<MfgOrder>> {
    let order = state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE mfg_orders SET status = 'qc_holding' WHERE id = ?1 AND status = 'in_progress'",
                params![id],
            )?;
            if updated == 0 {
                return Err(AppError::bad_request(
                    "Order must be 'in_progress' to enter QC gate.",
                ));
            }
            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))
        })
        .await?;
    Ok(Json(order))
}

#[derive(Debug, Deserialize)]
struct QcDecisionRequest {
    decision: String, // pass | rework | scrap
    scrap_qty: Option<f64>,
    overhead_account: Option<String>,
}

/// QC Gate: Pass (adds finished goods + moving-average unit cost + logs production_run),
/// Rework (sends back to in_progress & increments rework_count), or Scrap (marks failed).
async fn qc_decision(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<QcDecisionRequest>,
) -> AppResult<Json<MfgOrder>> {
    let decision = payload.decision.trim().to_lowercase();
    if !matches!(decision.as_str(), "pass" | "rework" | "scrap") {
        return Err(AppError::bad_request(
            "QC decision must be 'pass', 'rework', or 'scrap'.",
        ));
    }

    let order = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_order_by_id(&tx, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))?;
            if existing.status != "qc_holding" {
                return Err(AppError::bad_request(
                    "Order must be in 'qc_holding' for a QC gate decision.",
                ));
            }

            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            if decision == "rework" {
                tx.execute(
                    "UPDATE mfg_orders SET status = 'in_progress', rework_count = rework_count + 1 WHERE id = ?1",
                    params![id],
                )?;
                tx.commit()?;
                return fetch_order_by_id(conn, &id)?
                    .ok_or_else(|| AppError::not_found("Manufacturing order not found."));
            }

            if decision == "scrap" {
                tx.execute(
                    "UPDATE mfg_orders SET status = 'failed', scrap_qty = target_qty, completed_at = ?1 WHERE id = ?2",
                    params![now, id],
                )?;
                tx.commit()?;
                return fetch_order_by_id(conn, &id)?
                    .ok_or_else(|| AppError::not_found("Manufacturing order not found."));
            }

            // Pass & Complete: calculate batch unit cost and update finished product moving-average cost
            let scrap = payload.scrap_qty.unwrap_or(0.0).clamp(0.0, existing.target_qty);
            let yield_qty = (existing.target_qty - scrap).max(0.0);
            let mat_cost_cents: i64 = existing
                .materials
                .iter()
                .map(|m| (m.qty_required * m.unit_cost_cents as f64).round() as i64)
                .sum();
            let total_cost_cents = mat_cost_cents + existing.overhead_cents;
            let unit_cost_cents = if yield_qty > 0.0 {
                (total_cost_cents as f64 / yield_qty).round() as i64
            } else {
                0
            };

            if yield_qty > 0.0
                && let Some(fin_prod) =
                    crate::api::products::fetch_product_by_id(&tx, &existing.finished_product_id)?
            {
                let new_cost = weighted_moving_average_cost(
                    fin_prod.stock_qty as f64,
                    fin_prod.unit_cost_cents,
                    yield_qty,
                    unit_cost_cents,
                );
                let add_int = yield_qty.round() as i64;
                tx.execute(
                    "UPDATE products
                     SET stock_qty = stock_qty + ?1, unit_cost_cents = ?2, updated_at = ?3
                     WHERE id = ?4",
                    params![add_int, new_cost, now, existing.finished_product_id],
                )?;
            }

            if existing.overhead_cents > 0 {
                let acc = normalize_account(payload.overhead_account.as_deref().unwrap_or("Cash"))?;
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Manufacturing Overhead', ?2, ?3, ?4, ?5, ?6, 'manufacturing', '', ?7, NULL, NULL, 1, 'MO overhead', ?8, ?9, ?9)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Overhead for {} ({})", existing.mo_code, existing.finished_product_name),
                        existing.overhead_cents,
                        today,
                        account_to_payment_method(&acc),
                        acc,
                        existing.mo_code,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE mfg_orders
                 SET status = 'done', yield_qty = ?1, scrap_qty = ?2, unit_cost_cents = ?3,
                     total_cost_cents = ?4, completed_at = ?5
                 WHERE id = ?6",
                params![yield_qty, scrap, unit_cost_cents, total_cost_cents, now, id],
            )?;

            let batch_code = next_code(&tx, "mfg_runs", "batch_code", "BCH")?;
            tx.execute(
                "INSERT INTO mfg_runs (id, batch_code, source, mo_id, warehouse_name, finished_product_id,
                    finished_product_name, yield_qty, scrap_qty, unit_cost_cents, total_cost_cents,
                    overhead_cents, run_date, created_at)
                 VALUES (?1, ?2, 'mo', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    Uuid::new_v4().to_string(),
                    batch_code,
                    id,
                    existing.warehouse_name,
                    existing.finished_product_id,
                    existing.finished_product_name,
                    yield_qty,
                    scrap,
                    unit_cost_cents,
                    total_cost_cents,
                    existing.overhead_cents,
                    today,
                    now
                ],
            )?;

            tx.commit()?;
            fetch_order_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Manufacturing order not found."))
        })
        .await?;

    Ok(Json(order))
}

#[derive(Debug, Deserialize)]
struct QuickLogMaterial {
    material_id: String,
    qty_consumed: f64,
}

#[derive(Debug, Deserialize)]
struct QuickLogRequest {
    warehouse_name: Option<String>,
    finished_product_id: String,
    yield_qty: f64,
    #[serde(default)]
    materials: Vec<QuickLogMaterial>,
    overhead_cents: Option<i64>,
    overhead_account: Option<String>,
}

/// Quick Log: one-step batch recording (deducts materials, books overhead, updates moving-average cost).
async fn quick_log_batch(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<QuickLogRequest>,
) -> AppResult<(StatusCode, Json<MfgRun>)> {
    if payload.yield_qty <= 0.0 {
        return Err(AppError::bad_request(
            "Yield quantity must be greater than zero.",
        ));
    }
    let overhead_cents = payload.overhead_cents.unwrap_or(0).max(0);
    let overhead_acc = normalize_account(payload.overhead_account.as_deref().unwrap_or("Cash"))?;

    let run = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let fin = crate::api::products::fetch_product_by_id(&tx, &payload.finished_product_id)?
                .ok_or_else(|| AppError::not_found("Finished product not found."))?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            let mut mat_cost = 0_i64;
            for m in &payload.materials {
                if m.qty_consumed <= 0.0 {
                    continue;
                }
                let mat = crate::api::products::fetch_product_by_id(&tx, &m.material_id)?
                    .ok_or_else(|| AppError::not_found("Raw material not found."))?;
                let deduct = m.qty_consumed.ceil() as i64;
                if mat.stock_qty < deduct {
                    return Err(AppError::bad_request(format!(
                        "Insufficient stock for raw material '{}' (available: {}, needed: {}).",
                        mat.name, mat.stock_qty, deduct
                    )));
                }
                mat_cost += (m.qty_consumed * mat.unit_cost_cents as f64).round() as i64;
                tx.execute(
                    "UPDATE products SET stock_qty = stock_qty - ?1, updated_at = ?2 WHERE id = ?3",
                    params![deduct, now, mat.id],
                )?;
            }

            let total_cost = mat_cost + overhead_cents;
            let unit_cost = (total_cost as f64 / payload.yield_qty).round() as i64;
            let new_avg_cost = weighted_moving_average_cost(
                fin.stock_qty as f64,
                fin.unit_cost_cents,
                payload.yield_qty,
                unit_cost,
            );
            let add_units = payload.yield_qty.round() as i64;
            tx.execute(
                "UPDATE products SET stock_qty = stock_qty + ?1, unit_cost_cents = ?2, updated_at = ?3 WHERE id = ?4",
                params![add_units, new_avg_cost, now, fin.id],
            )?;

            let wh_name = payload
                .warehouse_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Unassigned")
                .to_string();
            let run_id = Uuid::new_v4().to_string();
            let batch_code = next_code(&tx, "mfg_runs", "batch_code", "BCH")?;

            if overhead_cents > 0 {
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Manufacturing Overhead', ?2, ?3, ?4, ?5, ?6, 'manufacturing', '', ?7, NULL, NULL, 1, 'Quick Log batch overhead', ?8, ?9, ?9)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Batch {batch_code} overhead ({})", fin.name),
                        overhead_cents,
                        today,
                        account_to_payment_method(&overhead_acc),
                        overhead_acc,
                        batch_code,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.execute(
                "INSERT INTO mfg_runs (id, batch_code, source, mo_id, warehouse_name, finished_product_id,
                    finished_product_name, yield_qty, scrap_qty, unit_cost_cents, total_cost_cents,
                    overhead_cents, run_date, created_at)
                 VALUES (?1, ?2, 'quick_log', NULL, ?3, ?4, ?5, ?6, 0, ?7, ?8, ?9, ?10, ?11)",
                params![
                    run_id,
                    batch_code,
                    wh_name,
                    fin.id,
                    fin.name,
                    payload.yield_qty,
                    unit_cost,
                    total_cost,
                    overhead_cents,
                    today,
                    now
                ],
            )?;

            tx.commit()?;
            Ok(MfgRun {
                id: run_id,
                batch_code,
                source: "quick_log".to_string(),
                warehouse_name: wh_name,
                finished_product_name: fin.name,
                yield_qty: payload.yield_qty,
                scrap_qty: 0.0,
                unit_cost_cents: unit_cost,
                total_cost_cents: total_cost,
                overhead_cents,
                run_date: today,
            })
        })
        .await?;

    Ok((StatusCode::CREATED, Json(run)))
}

fn fetch_warehouses(conn: &Connection) -> AppResult<Vec<MfgWarehouse>> {
    let mut stmt =
        conn.prepare("SELECT id, name, location FROM mfg_warehouses ORDER BY name ASC")?;
    let rows = stmt.query_map([], |r| {
        Ok(MfgWarehouse {
            id: r.get(0)?,
            name: r.get(1)?,
            location: r.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_recipes(conn: &Connection) -> AppResult<Vec<MfgRecipeLine>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.finished_product_id, fp.name, r.material_product_id, mp.name, mp.uom,
                mp.stock_qty, mp.unit_cost_cents, r.quantity_per_unit
         FROM mfg_recipes r
         JOIN products fp ON fp.id = r.finished_product_id
         JOIN products mp ON mp.id = r.material_product_id
         ORDER BY fp.name ASC, mp.name ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(MfgRecipeLine {
            id: r.get(0)?,
            finished_product_id: r.get(1)?,
            finished_product_name: r.get(2)?,
            material_product_id: r.get(3)?,
            material_name: r.get(4)?,
            material_uom: r.get(5)?,
            material_stock_qty: r.get(6)?,
            material_unit_cost_cents: r.get(7)?,
            quantity_per_unit: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_orders(conn: &Connection, limit: i64) -> AppResult<Vec<MfgOrder>> {
    let mut stmt = conn.prepare(
        "SELECT id, mo_code, warehouse_id, warehouse_name, finished_product_id, finished_product_name,
                target_qty, yield_qty, scrap_qty, status, materials_json, overhead_cents,
                unit_cost_cents, total_cost_cents, rework_count, notes, created_at, completed_at
         FROM mfg_orders
         ORDER BY CASE status WHEN 'qc_holding' THEN 0 WHEN 'in_progress' THEN 1 WHEN 'staged' THEN 2 WHEN 'planned' THEN 3 ELSE 4 END ASC, created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_order_row)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_order_by_id(conn: &Connection, id: &str) -> AppResult<Option<MfgOrder>> {
    let item = conn
        .query_row(
            "SELECT id, mo_code, warehouse_id, warehouse_name, finished_product_id, finished_product_name,
                    target_qty, yield_qty, scrap_qty, status, materials_json, overhead_cents,
                    unit_cost_cents, total_cost_cents, rework_count, notes, created_at, completed_at
             FROM mfg_orders
             WHERE id = ?1",
            params![id],
            map_order_row,
        )
        .optional()?;
    Ok(item)
}

fn map_order_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MfgOrder> {
    let mats_raw: String = row.get(10)?;
    Ok(MfgOrder {
        id: row.get(0)?,
        mo_code: row.get(1)?,
        warehouse_id: row.get(2)?,
        warehouse_name: row.get(3)?,
        finished_product_id: row.get(4)?,
        finished_product_name: row.get(5)?,
        target_qty: row.get(6)?,
        yield_qty: row.get(7)?,
        scrap_qty: row.get(8)?,
        status: row.get(9)?,
        materials: serde_json::from_str(&mats_raw).unwrap_or_default(),
        overhead_cents: row.get(11)?,
        unit_cost_cents: row.get(12)?,
        total_cost_cents: row.get(13)?,
        rework_count: row.get(14)?,
        notes: row.get(15)?,
        created_at: row.get(16)?,
        completed_at: row.get(17)?,
    })
}

fn fetch_runs(conn: &Connection, limit: i64) -> AppResult<Vec<MfgRun>> {
    let mut stmt = conn.prepare(
        "SELECT id, batch_code, source, warehouse_name, finished_product_name, yield_qty, scrap_qty,
                unit_cost_cents, total_cost_cents, overhead_cents, run_date
         FROM mfg_runs
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(MfgRun {
            id: r.get(0)?,
            batch_code: r.get(1)?,
            source: r.get(2)?,
            warehouse_name: r.get(3)?,
            finished_product_name: r.get(4)?,
            yield_qty: r.get(5)?,
            scrap_qty: r.get(6)?,
            unit_cost_cents: r.get(7)?,
            total_cost_cents: r.get(8)?,
            overhead_cents: r.get(9)?,
            run_date: r.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
