use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{account_to_payment_method, normalize_account};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/assets", post(create_asset))
        .route("/assets/{id}", delete(delete_asset))
        .route("/assets/{id}/status", put(update_asset_status))
        .route("/assets/{id}/checkout", post(checkout_asset))
        .route("/checkouts/{id}/return", post(return_checkout))
        .route("/maintenance", post(create_maintenance))
        .route("/maintenance/{id}/complete", post(complete_maintenance))
}

#[derive(Debug, Clone, Serialize)]
pub struct FixedAsset {
    pub id: String,
    pub asset_tag: String,
    pub name: String,
    pub category: String,
    pub serial_number: String,
    pub purchase_date: String,
    pub purchase_cost_cents: i64,
    pub salvage_value_cents: i64,
    pub useful_life_years: i64,
    pub current_book_value_cents: i64,
    pub accumulated_depreciation_cents: i64,
    pub custodian_name: String,
    pub location: String,
    pub status: String,
    pub next_service_date: Option<String>,
    pub service_due: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssetMaintenance {
    pub id: String,
    pub asset_id: String,
    pub asset_tag: String,
    pub asset_name: String,
    pub work_type: String,
    pub description: String,
    pub vendor_name: String,
    pub scheduled_date: String,
    pub completed_date: Option<String>,
    pub cost_cents: i64,
    pub account: String,
    pub status: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssetCheckout {
    pub id: String,
    pub asset_id: String,
    pub asset_tag: String,
    pub asset_name: String,
    pub custodian_name: String,
    pub checked_out_at: String,
    pub expected_return_date: Option<String>,
    pub returned_at: Option<String>,
    pub condition_notes: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let assets = fetch_assets(conn)?;
            let maintenance = fetch_maintenance(conn)?;
            let checkouts = fetch_checkouts(conn)?;

            let total_purchase_cents: i64 = assets
                .iter()
                .filter(|a| a.status != "disposed")
                .map(|a| a.purchase_cost_cents)
                .sum();
            let total_book_value_cents: i64 = assets
                .iter()
                .filter(|a| a.status != "disposed")
                .map(|a| a.current_book_value_cents)
                .sum();
            let in_maintenance = assets
                .iter()
                .filter(|a| a.status == "in_maintenance")
                .count();
            let open_work_orders = maintenance
                .iter()
                .filter(|m| m.status != "completed")
                .count();
            let total_maintenance_spend_cents: i64 = maintenance
                .iter()
                .filter(|m| m.status == "completed")
                .map(|m| m.cost_cents)
                .sum();
            let active_checkouts = checkouts.iter().filter(|c| c.returned_at.is_none()).count();

            Ok(json!({
                "kpis": {
                    "total_assets": assets.len(),
                    "total_purchase_cents": total_purchase_cents,
                    "total_book_value_cents": total_book_value_cents,
                    "in_maintenance": in_maintenance,
                    "open_work_orders": open_work_orders,
                    "total_maintenance_spend_cents": total_maintenance_spend_cents,
                    "active_checkouts": active_checkouts
                },
                "assets": assets,
                "maintenance": maintenance,
                "checkouts": checkouts
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateAssetRequest {
    asset_tag: Option<String>,
    name: String,
    category: Option<String>,
    serial_number: Option<String>,
    purchase_date: Option<String>,
    purchase_cost_cents: i64,
    salvage_value_cents: Option<i64>,
    useful_life_years: Option<i64>,
    custodian_name: Option<String>,
    location: Option<String>,
    next_service_date: Option<String>,
    notes: Option<String>,
}

async fn create_asset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAssetRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Asset name is required."));
    }
    let tag = payload
        .asset_tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| super::gen_code("AST"));
    let purchase_date = payload
        .purchase_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let next_service = payload
        .next_service_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let res = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO fixed_assets (id, asset_tag, name, category, serial_number, purchase_date,
                    purchase_cost_cents, salvage_value_cents, useful_life_years, custodian_name,
                    location, status, next_service_date, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'active', ?12, ?13, ?14, ?14)",
                params![
                    id,
                    tag,
                    name,
                    payload.category.as_deref().unwrap_or("Equipment").trim(),
                    payload.serial_number.unwrap_or_default().trim(),
                    purchase_date,
                    payload.purchase_cost_cents.max(0),
                    payload.salvage_value_cents.unwrap_or(0).max(0),
                    payload.useful_life_years.unwrap_or(5).clamp(1, 50),
                    payload.custodian_name.unwrap_or_default().trim(),
                    payload.location.unwrap_or_default().trim(),
                    next_service,
                    payload.notes.unwrap_or_default().trim(),
                    now
                ],
            )?;
            Ok(json!({ "id": id, "asset_tag": tag }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct AssetStatusRequest {
    status: String,
}

async fn update_asset_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AssetStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = match payload.status.trim() {
        "active" | "in_maintenance" | "retired" | "disposed" => payload.status.trim().to_string(),
        _ => return Err(AppError::bad_request("Invalid asset status.")),
    };
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE fixed_assets SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Asset not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

async fn delete_asset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM fixed_assets WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Asset not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CheckoutRequest {
    custodian_name: String,
    expected_return_date: Option<String>,
    condition_notes: Option<String>,
}

async fn checkout_asset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(asset_id): Path<String>,
    Json(payload): Json<CheckoutRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let custodian = payload.custodian_name.trim().to_string();
    if custodian.is_empty() {
        return Err(AppError::bad_request("Custodian name is required."));
    }
    let expected = payload
        .expected_return_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let asset: Option<(String, String)> = tx
                .query_row(
                    "SELECT asset_tag, name FROM fixed_assets WHERE id = ?1",
                    params![asset_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (tag, name) = asset.ok_or_else(|| AppError::not_found("Asset not found."))?;
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO asset_checkouts (id, asset_id, asset_tag, asset_name, custodian_name, checked_out_at, expected_return_date, condition_notes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    id,
                    asset_id,
                    tag,
                    name,
                    custodian,
                    now,
                    expected,
                    payload.condition_notes.unwrap_or_default().trim()
                ],
            )?;
            tx.execute(
                "UPDATE fixed_assets SET custodian_name = ?1, updated_at = ?2 WHERE id = ?3",
                params![custodian, now, asset_id],
            )?;
            tx.commit()?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn return_checkout(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let asset_id: Option<String> = tx
                .query_row(
                    "SELECT asset_id FROM asset_checkouts WHERE id = ?1 AND returned_at IS NULL",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;
            let asset_id =
                asset_id.ok_or_else(|| AppError::bad_request("Active checkout not found."))?;
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE asset_checkouts SET returned_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;
            tx.execute(
                "UPDATE fixed_assets SET custodian_name = '', updated_at = ?1 WHERE id = ?2",
                params![now, asset_id],
            )?;
            tx.commit()?;
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "returned": true })))
}

#[derive(Debug, Deserialize)]
struct CreateMaintenanceRequest {
    asset_id: String,
    work_type: Option<String>,
    description: String,
    vendor_name: Option<String>,
    scheduled_date: Option<String>,
    cost_cents: Option<i64>,
    account: Option<String>,
    notes: Option<String>,
}

async fn create_maintenance(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateMaintenanceRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let description = payload.description.trim().to_string();
    if description.is_empty() {
        return Err(AppError::bad_request("Maintenance description is required."));
    }
    let work_type = match payload.work_type.as_deref().unwrap_or("preventive").trim() {
        "preventive" | "repair" | "inspection" => {
            payload.work_type.as_deref().unwrap_or("preventive").trim().to_string()
        }
        _ => return Err(AppError::bad_request("Invalid work type.")),
    };
    let account = normalize_account(payload.account.as_deref().unwrap_or("Bank"))?;
    let scheduled_date = payload
        .scheduled_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let asset: Option<(String, String)> = tx
                .query_row(
                    "SELECT asset_tag, name FROM fixed_assets WHERE id = ?1",
                    params![payload.asset_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (tag, name) = asset.ok_or_else(|| AppError::not_found("Asset not found."))?;
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO asset_maintenance (id, asset_id, asset_tag, asset_name, work_type, description, vendor_name, scheduled_date, cost_cents, account, status, notes, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'scheduled', ?11, ?12, ?13)",
                params![
                    id,
                    payload.asset_id,
                    tag,
                    name,
                    work_type,
                    description,
                    payload.vendor_name.unwrap_or_default().trim(),
                    scheduled_date,
                    payload.cost_cents.unwrap_or(0).max(0),
                    account,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;
            if work_type == "repair" {
                tx.execute(
                    "UPDATE fixed_assets SET status = 'in_maintenance', updated_at = ?1 WHERE id = ?2",
                    params![now, payload.asset_id],
                )?;
            }
            tx.commit()?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Debug, Deserialize)]
struct CompleteMaintenanceRequest {
    cost_cents: Option<i64>,
    account: Option<String>,
    next_service_date: Option<String>,
}

async fn complete_maintenance(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CompleteMaintenanceRequest>,
) -> AppResult<Json<Value>> {
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, String, String, i64, String, String)> = tx
                .query_row(
                    "SELECT asset_id, asset_tag, asset_name, description, cost_cents, account, status
                     FROM asset_maintenance WHERE id = ?1",
                    params![id],
                    |r| {
                        Ok((
                            r.get(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            r.get(3)?,
                            r.get(4)?,
                            r.get(5)?,
                            r.get(6)?,
                        ))
                    },
                )
                .optional()?;
            let (asset_id, tag, name, desc, est_cost, def_account, status) =
                row.ok_or_else(|| AppError::not_found("Maintenance record not found."))?;
            if status == "completed" {
                return Err(AppError::bad_request("Maintenance work order already completed."));
            }
            let final_cost = payload.cost_cents.unwrap_or(est_cost).max(0);
            let account = normalize_account(payload.account.as_deref().unwrap_or(&def_account))?;
            let now = Utc::now().to_rfc3339();

            tx.execute(
                "UPDATE asset_maintenance
                 SET status = 'completed', completed_date = ?1, cost_cents = ?2, account = ?3
                 WHERE id = ?4",
                params![today, final_cost, account, id],
            )?;

            let next_svc = payload
                .next_service_date
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(ns) = next_svc {
                tx.execute(
                    "UPDATE fixed_assets SET status = 'active', next_service_date = ?1, updated_at = ?2 WHERE id = ?3",
                    params![ns, now, asset_id],
                )?;
            } else {
                tx.execute(
                    "UPDATE fixed_assets SET status = 'active', updated_at = ?1 WHERE id = ?2",
                    params![now, asset_id],
                )?;
            }

            if final_cost > 0 {
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Asset Maintenance', ?2, ?3, ?4, ?5, ?6, 'assets', '', ?7, NULL, NULL, 1, '', ?8, ?9, ?9)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("{name} ({tag}): {desc}"),
                        final_cost,
                        today,
                        account_to_payment_method(&account),
                        account,
                        tag,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.commit()?;
            Ok(json!({ "completed": true, "cost_cents": final_cost }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_assets(conn: &Connection) -> AppResult<Vec<FixedAsset>> {
    let today = Utc::now().date_naive();
    let today_str = today.format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT id, asset_tag, name, category, serial_number, purchase_date, purchase_cost_cents,
                salvage_value_cents, useful_life_years, custodian_name, location, status, next_service_date, notes
         FROM fixed_assets ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let purchase_date: String = r.get(5)?;
        let cost: i64 = r.get(6)?;
        let salvage: i64 = r.get(7)?;
        let life_years: i64 = r.get(8)?;
        let next_svc: Option<String> = r.get(12)?;
        let status: String = r.get(11)?;

        let p_dt = NaiveDate::parse_from_str(&purchase_date, "%Y-%m-%d").unwrap_or(today);
        let age_days = (today - p_dt).num_days().max(0) as f64;
        let life_days = (life_years.max(1) as f64) * 365.25;
        let depreciable = (cost - salvage).max(0) as f64;
        let accum = (depreciable * (age_days / life_days).min(1.0)).round() as i64;
        let book_val = (cost - accum).max(salvage).min(cost);
        let service_due = status == "active"
            && next_svc
                .as_deref()
                .map(|d| d <= today_str.as_str())
                .unwrap_or(false);

        Ok(FixedAsset {
            id: r.get(0)?,
            asset_tag: r.get(1)?,
            name: r.get(2)?,
            category: r.get(3)?,
            serial_number: r.get(4)?,
            purchase_date,
            purchase_cost_cents: cost,
            salvage_value_cents: salvage,
            useful_life_years: life_years,
            current_book_value_cents: book_val,
            accumulated_depreciation_cents: accum,
            custodian_name: r.get(9)?,
            location: r.get(10)?,
            status,
            next_service_date: next_svc,
            service_due,
            notes: r.get(13)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_maintenance(conn: &Connection) -> AppResult<Vec<AssetMaintenance>> {
    let mut stmt = conn.prepare(
        "SELECT id, asset_id, asset_tag, asset_name, work_type, description, vendor_name,
                scheduled_date, completed_date, cost_cents, account, status, notes
         FROM asset_maintenance ORDER BY CASE status WHEN 'completed' THEN 1 ELSE 0 END ASC, scheduled_date ASC LIMIT 120",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AssetMaintenance {
            id: r.get(0)?,
            asset_id: r.get(1)?,
            asset_tag: r.get(2)?,
            asset_name: r.get(3)?,
            work_type: r.get(4)?,
            description: r.get(5)?,
            vendor_name: r.get(6)?,
            scheduled_date: r.get(7)?,
            completed_date: r.get(8)?,
            cost_cents: r.get(9)?,
            account: r.get(10)?,
            status: r.get(11)?,
            notes: r.get(12)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_checkouts(conn: &Connection) -> AppResult<Vec<AssetCheckout>> {
    let mut stmt = conn.prepare(
        "SELECT id, asset_id, asset_tag, asset_name, custodian_name, checked_out_at, expected_return_date, returned_at, condition_notes
         FROM asset_checkouts ORDER BY returned_at IS NOT NULL ASC, checked_out_at DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AssetCheckout {
            id: r.get(0)?,
            asset_id: r.get(1)?,
            asset_tag: r.get(2)?,
            asset_name: r.get(3)?,
            custodian_name: r.get(4)?,
            checked_out_at: r.get(5)?,
            expected_return_date: r.get(6)?,
            returned_at: r.get(7)?,
            condition_notes: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
