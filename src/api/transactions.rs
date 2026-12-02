use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{account_to_payment_method, normalize_account};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::Transaction;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_transactions).post(create_transaction))
        .route("/categories", get(list_categories))
        .route("/export.csv", get(export_transactions_csv))
        .route(
            "/{id}",
            get(get_transaction)
                .put(update_transaction)
                .delete(delete_transaction),
        )
}

async fn list_categories(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let (income, expense) = state
        .db
        .with_conn(|conn| {
            let mut inc_stmt = conn.prepare(
                "SELECT DISTINCT category FROM transactions
                 WHERE kind = 'income' AND TRIM(category) != ''
                 ORDER BY category ASC",
            )?;
            let income: Vec<String> = inc_stmt
                .query_map([], |r| r.get(0))?
                .collect::<Result<Vec<_>, _>>()?;

            let mut exp_stmt = conn.prepare(
                "SELECT DISTINCT category FROM transactions
                 WHERE kind = 'expense' AND TRIM(category) != ''
                 ORDER BY category ASC",
            )?;
            let expense: Vec<String> = exp_stmt
                .query_map([], |r| r.get(0))?
                .collect::<Result<Vec<_>, _>>()?;

            Ok((income, expense))
        })
        .await?;

    Ok(Json(json!({ "income": income, "expense": expense })))
}

#[derive(Debug, Deserialize)]
struct TransactionFilter {
    kind: Option<String>,
    category: Option<String>,
    account: Option<String>,
    module: Option<String>,
    from: Option<String>,
    to: Option<String>,
    q: Option<String>,
}

async fn list_transactions(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<TransactionFilter>,
) -> AppResult<Json<Vec<Transaction>>> {
    let items = state
        .db
        .with_conn(move |conn| query_transactions(conn, filter))
        .await?;
    Ok(Json(items))
}

async fn export_transactions_csv(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<TransactionFilter>,
) -> AppResult<impl IntoResponse> {
    let rows = state
        .db
        .with_conn(move |conn| query_transactions(conn, filter))
        .await?;

    let mut csv = String::from(
        "Date,Type,Module,Account,Category,Description,Contact,M-Pesa Code,Reference,Tax Deductible,Amount\n",
    );
    for tx in rows {
        let signed = if tx.kind == "expense" {
            -(tx.amount_cents as f64) / 100.0
        } else {
            (tx.amount_cents as f64) / 100.0
        };
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{:.2}\n",
            csv_escape(&tx.tx_date),
            csv_escape(&tx.kind),
            csv_escape(&tx.module),
            csv_escape(&tx.account),
            csv_escape(&tx.category),
            csv_escape(&tx.description),
            csv_escape(tx.contact_name.as_deref().unwrap_or("")),
            csv_escape(&tx.mpesa_code),
            csv_escape(&tx.reference),
            if tx.tax_deductible { "Yes" } else { "No" },
            signed
        ));
    }

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"bizzy-transactions.csv\"",
            ),
        ],
        csv,
    ))
}

async fn get_transaction(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Transaction>> {
    let tx = state
        .db
        .with_conn(move |conn| fetch_transaction_by_id(conn, &id))
        .await?
        .ok_or_else(|| AppError::not_found("Transaction not found."))?;
    Ok(Json(tx))
}

#[derive(Debug, Deserialize)]
struct UpsertTransactionRequest {
    kind: String,
    category: String,
    description: String,
    amount_cents: i64,
    tx_date: String,
    payment_method: Option<String>,
    account: Option<String>,
    module: Option<String>,
    mpesa_code: Option<String>,
    reference: Option<String>,
    contact_id: Option<String>,
    tax_deductible: Option<bool>,
    notes: Option<String>,
}

async fn create_transaction(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertTransactionRequest>,
) -> AppResult<(StatusCode, Json<Transaction>)> {
    let (kind, category, description, account, payment_method, module, mpesa_code, contact_id) =
        validate_payload(&payload)?;

    let tx = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                    payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                    tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL, ?13, ?14, ?15, ?16, ?16)",
                params![
                    id,
                    kind,
                    category,
                    description,
                    payload.amount_cents,
                    payload.tx_date,
                    payment_method,
                    account,
                    module,
                    mpesa_code,
                    payload.reference.unwrap_or_default().trim(),
                    contact_id,
                    if payload.tax_deductible.unwrap_or(false) { 1 } else { 0 },
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;
            fetch_transaction_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to fetch created transaction"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(tx)))
}

async fn update_transaction(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertTransactionRequest>,
) -> AppResult<Json<Transaction>> {
    let (kind, category, description, account, payment_method, module, mpesa_code, contact_id) =
        validate_payload(&payload)?;

    let tx = state
        .db
        .with_conn(move |conn| {
            let existing = fetch_transaction_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Transaction not found."))?;
            if existing.invoice_id.is_some() {
                return Err(AppError::bad_request(
                    "Invoice-linked payment transactions must be edited via their parent invoice.",
                ));
            }
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE transactions
                 SET kind = ?1, category = ?2, description = ?3, amount_cents = ?4, tx_date = ?5,
                     payment_method = ?6, account = ?7, module = ?8, mpesa_code = ?9,
                     reference = ?10, contact_id = ?11, tax_deductible = ?12,
                     notes = ?13, updated_at = ?14
                 WHERE id = ?15",
                params![
                    kind,
                    category,
                    description,
                    payload.amount_cents,
                    payload.tx_date,
                    payment_method,
                    account,
                    module,
                    mpesa_code,
                    payload.reference.unwrap_or_default().trim(),
                    contact_id,
                    if payload.tax_deductible.unwrap_or(false) {
                        1
                    } else {
                        0
                    },
                    payload.notes.unwrap_or_default().trim(),
                    now,
                    id
                ],
            )?;
            fetch_transaction_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Transaction not found."))
        })
        .await?;

    Ok(Json(tx))
}

async fn delete_transaction(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let existing = fetch_transaction_by_id(conn, &id)?
                .ok_or_else(|| AppError::not_found("Transaction not found."))?;
            if existing.invoice_id.is_some() {
                return Err(AppError::bad_request(
                    "This income entry is linked to a paid invoice. Change the invoice status instead.",
                ));
            }
            conn.execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub fn fetch_recent_transactions(
    conn: &Connection,
    limit: i64,
    module_filter: Option<&str>,
) -> AppResult<Vec<Transaction>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.kind, t.category, t.description, t.amount_cents, t.tx_date,
                t.payment_method, t.account, t.module, t.mpesa_code, t.reference,
                t.contact_id, c.name, t.invoice_id, t.tax_deductible, t.notes,
                t.created_at, t.updated_at
         FROM transactions t
         LEFT JOIN contacts c ON c.id = t.contact_id
         WHERE (?2 IS NULL OR t.module = ?2)
         ORDER BY t.tx_date DESC, t.created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit, module_filter], map_transaction_row)?;
    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

fn query_transactions(conn: &Connection, filter: TransactionFilter) -> AppResult<Vec<Transaction>> {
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
    let account = filter
        .account
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all")
        .map(normalize_account)
        .transpose()?;
    let module = filter
        .module
        .as_deref()
        .filter(|s| !s.is_empty() && *s != "all")
        .map(ToString::to_string);
    let from = filter
        .from
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let to = filter
        .to
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let q_pattern = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let mut stmt = conn.prepare(
        "SELECT t.id, t.kind, t.category, t.description, t.amount_cents, t.tx_date,
                t.payment_method, t.account, t.module, t.mpesa_code, t.reference,
                t.contact_id, c.name, t.invoice_id, t.tax_deductible, t.notes,
                t.created_at, t.updated_at
         FROM transactions t
         LEFT JOIN contacts c ON c.id = t.contact_id
         WHERE (?1 IS NULL OR t.kind = ?1)
           AND (?2 IS NULL OR t.category = ?2)
           AND (?3 IS NULL OR t.account = ?3)
           AND (?4 IS NULL OR t.module = ?4)
           AND (?5 IS NULL OR t.tx_date >= ?5)
           AND (?6 IS NULL OR t.tx_date <= ?6)
           AND (?7 IS NULL OR lower(t.description) LIKE ?7 OR lower(t.category) LIKE ?7 OR lower(t.reference) LIKE ?7 OR lower(t.mpesa_code) LIKE ?7 OR lower(COALESCE(c.name, '')) LIKE ?7)
         ORDER BY t.tx_date DESC, t.created_at DESC",
    )?;

    let rows = stmt.query_map(
        params![kind, category, account, module, from, to, q_pattern],
        map_transaction_row,
    )?;
    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

fn fetch_transaction_by_id(conn: &Connection, id: &str) -> AppResult<Option<Transaction>> {
    let item = conn
        .query_row(
            "SELECT t.id, t.kind, t.category, t.description, t.amount_cents, t.tx_date,
                    t.payment_method, t.account, t.module, t.mpesa_code, t.reference,
                    t.contact_id, c.name, t.invoice_id, t.tax_deductible, t.notes,
                    t.created_at, t.updated_at
             FROM transactions t
             LEFT JOIN contacts c ON c.id = t.contact_id
             WHERE t.id = ?1",
            params![id],
            map_transaction_row,
        )
        .optional()?;
    Ok(item)
}

fn map_transaction_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get(0)?,
        kind: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_cents: row.get(4)?,
        tx_date: row.get(5)?,
        payment_method: row.get(6)?,
        account: row.get(7)?,
        module: row.get(8)?,
        mpesa_code: row.get(9)?,
        reference: row.get(10)?,
        contact_id: row.get(11)?,
        contact_name: row.get(12)?,
        invoice_id: row.get(13)?,
        tax_deductible: row.get::<_, i64>(14)? != 0,
        notes: row.get(15)?,
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
    })
}

#[allow(clippy::type_complexity)]
fn validate_payload(
    payload: &UpsertTransactionRequest,
) -> AppResult<(
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
)> {
    let kind = match payload.kind.as_str() {
        "income" | "expense" => payload.kind.clone(),
        _ => {
            return Err(AppError::bad_request(
                "Transaction kind must be 'income' or 'expense'.",
            ));
        }
    };
    let category = payload.category.trim().to_string();
    let description = payload.description.trim().to_string();
    if category.is_empty() || description.is_empty() {
        return Err(AppError::bad_request(
            "Category and description are required.",
        ));
    }
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request("Amount must be greater than zero."));
    }
    NaiveDate::parse_from_str(&payload.tx_date, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Invalid transaction date; expected YYYY-MM-DD."))?;

    let account = match payload
        .account
        .as_deref()
        .or(payload.payment_method.as_deref())
    {
        Some(raw) => normalize_account(raw).unwrap_or_else(|_| "Cash".to_string()),
        None => "Cash".to_string(),
    };

    let payment_method = payload
        .payment_method
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| account_to_payment_method(&account).to_string());

    let module = payload
        .module
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("general")
        .to_lowercase();

    let mpesa_code = payload
        .mpesa_code
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_uppercase();

    let contact_id = payload
        .contact_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    Ok((
        kind,
        category,
        description,
        account,
        payment_method,
        module,
        mpesa_code,
        contact_id,
    ))
}

fn csv_escape(value: &str) -> String {
    let sanitized = if matches!(
        value.chars().next(),
        Some('=' | '+' | '-' | '@' | '\t' | '\r')
    ) {
        format!("'{value}")
    } else {
        value.to_string()
    };

    if sanitized.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", sanitized.replace('"', "\"\""))
    } else {
        sanitized
    }
}
