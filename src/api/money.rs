use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::{MoneyAccountsSummary, MoneyTransfer, PaymentPart};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/accounts", get(get_accounts))
        .route("/transfer", post(transfer_money))
}

async fn get_accounts(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let balances = compute_account_balances(conn)?;
            let transfers = fetch_recent_transfers(conn, 25)?;
            Ok((balances, transfers))
        })
        .await?;

    Ok(Json(json!({
        "accounts": data.0,
        "transfers": data.1
    })))
}

#[derive(Debug, Deserialize)]
struct TransferRequest {
    from_account: String,
    to_account: String,
    amount_cents: i64,
    fee_cents: Option<i64>,
    reference: Option<String>,
    notes: Option<String>,
    transfer_date: Option<String>,
}

async fn transfer_money(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<TransferRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let from = normalize_account(&payload.from_account)?;
    let to = normalize_account(&payload.to_account)?;
    if from == to {
        return Err(AppError::bad_request(
            "Source and destination accounts must be different.",
        ));
    }
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request(
            "Transfer amount must be greater than zero.",
        ));
    }
    let fee_cents = payload.fee_cents.unwrap_or(0).max(0);
    let transfer_date = payload
        .transfer_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let (transfer, balances) = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let current = compute_account_balances(&tx)?;
            let available = balance_of(&current, &from);
            let required = payload.amount_cents + fee_cents;
            if available < required {
                return Err(AppError::bad_request(format!(
                    "Insufficient balance in {from}. Available: {:.2}, required: {:.2}.",
                    available as f64 / 100.0,
                    required as f64 / 100.0
                )));
            }

            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            let reference = payload.reference.unwrap_or_default().trim().to_string();
            let notes = payload.notes.unwrap_or_default().trim().to_string();

            tx.execute(
                "INSERT INTO money_transfers (id, from_account, to_account, amount_cents, fee_cents, reference, notes, transfer_date, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    from,
                    to,
                    payload.amount_cents,
                    fee_cents,
                    reference,
                    notes,
                    transfer_date,
                    user.id,
                    now
                ],
            )?;

            // Book optional transaction fee as an operating expense on the source account
            if fee_cents > 0 {
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Transaction Fees', ?2, ?3, ?4, ?5, ?6, 'general', '', ?7, NULL, NULL, 1, ?8, ?9, ?10, ?10)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Transfer fee ({from} -> {to})"),
                        fee_cents,
                        transfer_date,
                        account_to_payment_method(&from),
                        from,
                        reference,
                        notes,
                        user.id,
                        now
                    ],
                )?;
            }

            let updated_balances = compute_account_balances(&tx)?;
            tx.commit()?;

            let transfer = MoneyTransfer {
                id,
                from_account: from,
                to_account: to,
                amount_cents: payload.amount_cents,
                fee_cents,
                reference,
                notes,
                transfer_date,
                created_at: now,
            };
            Ok((transfer, updated_balances))
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "transfer": transfer,
            "accounts": balances
        })),
    ))
}

pub fn normalize_account(raw: &str) -> AppResult<String> {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "cash" => Ok("Cash".to_string()),
        "mpesa" | "m-pesa" | "mobile_money" | "mobile money" => Ok("Mpesa".to_string()),
        "bank" | "bank_transfer" | "bank transfer" | "card" | "check" => Ok("Bank".to_string()),
        _ => Err(AppError::bad_request(
            "Account must be one of: Cash, Mpesa, Bank.",
        )),
    }
}

pub fn account_to_payment_method(account: &str) -> &'static str {
    match account {
        "Cash" => "cash",
        "Mpesa" => "mobile_money",
        _ => "bank_transfer",
    }
}

pub fn balance_of(summary: &MoneyAccountsSummary, account: &str) -> i64 {
    match account {
        "Cash" => summary.cash_cents,
        "Mpesa" => summary.mpesa_cents,
        "Bank" => summary.bank_cents,
        _ => 0,
    }
}

/// Computes Cash, M-Pesa, and Bank balances strictly from the ledger (`transactions` + `money_transfers`)
/// so balances can never drift out of sync with recorded financial entries.
pub fn compute_account_balances(conn: &Connection) -> AppResult<MoneyAccountsSummary> {
    let mut cash = 0_i64;
    let mut mpesa = 0_i64;
    let mut bank = 0_i64;

    {
        let mut stmt = conn.prepare(
            "SELECT account,
                    COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0)
             FROM transactions
             GROUP BY account",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        for r in rows {
            let (acc, net) = r?;
            match acc.as_str() {
                "Cash" => cash += net,
                "Mpesa" => mpesa += net,
                "Bank" => bank += net,
                _ => cash += net,
            }
        }
    }

    {
        let mut stmt =
            conn.prepare("SELECT from_account, to_account, amount_cents FROM money_transfers")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        for r in rows {
            let (from, to, amt) = r?;
            match from.as_str() {
                "Cash" => cash -= amt,
                "Mpesa" => mpesa -= amt,
                "Bank" => bank -= amt,
                _ => {}
            }
            match to.as_str() {
                "Cash" => cash += amt,
                "Mpesa" => mpesa += amt,
                "Bank" => bank += amt,
                _ => {}
            }
        }
    }

    Ok(MoneyAccountsSummary {
        cash_cents: cash,
        mpesa_cents: mpesa,
        bank_cents: bank,
        total_cents: cash + mpesa + bank,
    })
}

fn fetch_recent_transfers(conn: &Connection, limit: i64) -> AppResult<Vec<MoneyTransfer>> {
    let mut stmt = conn.prepare(
        "SELECT id, from_account, to_account, amount_cents, fee_cents, reference, notes, transfer_date, created_at
         FROM money_transfers
         ORDER BY transfer_date DESC, created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(MoneyTransfer {
            id: r.get(0)?,
            from_account: r.get(1)?,
            to_account: r.get(2)?,
            amount_cents: r.get(3)?,
            fee_cents: r.get(4)?,
            reference: r.get(5)?,
            notes: r.get(6)?,
            transfer_date: r.get(7)?,
            created_at: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// Validates and normalizes split payment parts, returning normalized parts and a summary label
/// (e.g. "Cash", "M-Pesa", "Bank", or "Split").
pub fn normalize_payment_parts(
    parts: &[PaymentPart],
    expected_total_cents: Option<i64>,
) -> AppResult<(Vec<PaymentPart>, String, i64)> {
    let mut normalized = Vec::new();
    let mut sum = 0_i64;
    for part in parts {
        if part.amount_cents <= 0 {
            continue;
        }
        let account = normalize_account(&part.account)?;
        sum += part.amount_cents;
        normalized.push(PaymentPart {
            account,
            amount_cents: part.amount_cents,
            mpesa_code: part.mpesa_code.trim().to_uppercase(),
        });
    }

    if let Some(expected) = expected_total_cents
        && expected > 0
        && sum != expected
    {
        return Err(AppError::bad_request(format!(
            "Payment parts ({:.2}) must equal expected amount ({:.2}).",
            sum as f64 / 100.0,
            expected as f64 / 100.0
        )));
    }

    let summary = match normalized.len() {
        0 => "Unpaid".to_string(),
        1 => match normalized[0].account.as_str() {
            "Mpesa" => "M-Pesa".to_string(),
            other => other.to_string(),
        },
        _ => "Split".to_string(),
    };

    Ok((normalized, summary, sum))
}

/// Writes income or expense entries for one or more split payment parts inside an active SQLite transaction.
#[allow(clippy::too_many_arguments)]
pub fn record_split_transactions(
    conn: &Connection,
    kind: &str,
    module: &str,
    category: &str,
    description: &str,
    tx_date: &str,
    reference: &str,
    contact_id: Option<&str>,
    parts: &[PaymentPart],
    user_id: Option<&str>,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    for part in parts {
        if part.amount_cents <= 0 {
            continue;
        }
        conn.execute(
            "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                tax_deductible, notes, created_by, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL, ?13, '', ?14, ?15, ?15)",
            params![
                Uuid::new_v4().to_string(),
                kind,
                category,
                description,
                part.amount_cents,
                tx_date,
                account_to_payment_method(&part.account),
                part.account,
                module,
                part.mpesa_code,
                reference,
                contact_id,
                if kind == "expense" { 1 } else { 0 },
                user_id,
                now
            ],
        )?;
    }
    Ok(())
}

/// Moving-average weighted unit cost in cents: `(old_qty * old_cost + add_qty * add_cost) / (old_qty + add_qty)`.
pub fn weighted_moving_average_cost(
    old_qty: f64,
    old_cost_cents: i64,
    add_qty: f64,
    add_cost_cents: i64,
) -> i64 {
    let safe_old = old_qty.max(0.0);
    let safe_add = add_qty.max(0.0);
    let total_qty = safe_old + safe_add;
    if total_qty <= 0.0 {
        return add_cost_cents.max(0);
    }
    let numerator = safe_old * (old_cost_cents as f64) + safe_add * (add_cost_cents as f64);
    (numerator / total_qty).round().max(0.0) as i64
}
