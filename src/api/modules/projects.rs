use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{
    account_to_payment_method, normalize_account, normalize_payment_parts,
    record_split_transactions,
};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/projects", post(create_project))
        .route("/projects/{id}", delete(delete_project))
        .route("/projects/{id}/status", put(update_project_status))
        .route("/projects/{id}/milestones", post(create_milestone))
        .route("/milestones/{id}/complete", post(complete_milestone))
        .route("/milestones/{id}/collect", post(collect_milestone))
        .route("/milestones/{id}/invoice", post(invoice_milestone))
        .route("/projects/{id}/tasks", post(create_task))
        .route("/tasks/{id}/status", put(update_task_status))
        .route("/tasks/{id}", delete(delete_task))
        .route("/projects/{id}/time-logs", post(create_time_log))
        .route("/projects/{id}/bill-time", post(bill_project_time))
        .route("/projects/{id}/expenses", post(create_expense))
}

#[derive(Debug, Clone, Serialize)]
pub struct PmProject {
    pub id: String,
    pub code: String,
    pub name: String,
    pub client_contact_id: Option<String>,
    pub client_name: String,
    pub manager_name: String,
    pub status: String,
    pub billing_type: String,
    pub budget_cents: i64,
    pub hourly_rate_cents: i64,
    pub start_date: String,
    pub due_date: Option<String>,
    pub notes: String,
    pub billed_cents: i64,
    pub expense_cents: i64,
    pub profit_cents: i64,
    pub total_hours: f64,
    pub unbilled_hours: f64,
    pub unbilled_amount_cents: i64,
    pub tasks_total: usize,
    pub tasks_done: usize,
    pub progress_pct: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PmMilestone {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub title: String,
    pub due_date: Option<String>,
    pub amount_cents: i64,
    pub status: String,
    pub paid_cents: i64,
    pub invoice_id: Option<String>,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PmTask {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub milestone_id: Option<String>,
    pub title: String,
    pub assignee_name: String,
    pub status: String,
    pub priority: String,
    pub due_date: Option<String>,
    pub estimated_hours: f64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PmTimeLog {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub task_id: Option<String>,
    pub member_name: String,
    pub log_date: String,
    pub hours: f64,
    pub billable: bool,
    pub hourly_rate_cents: i64,
    pub amount_cents: i64,
    pub billed: bool,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PmExpense {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub category: String,
    pub description: String,
    pub amount_cents: i64,
    pub expense_date: String,
    pub account: String,
    pub reference: String,
    pub created_at: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let milestones = fetch_milestones(conn)?;
            let tasks = fetch_tasks(conn)?;
            let time_logs = fetch_time_logs(conn)?;
            let expenses = fetch_expenses(conn)?;
            let projects = fetch_projects(conn, &milestones, &tasks, &time_logs, &expenses)?;

            let active_projects = projects
                .iter()
                .filter(|p| p.status == "active" || p.status == "planning")
                .count();
            let total_budget_cents: i64 = projects.iter().map(|p| p.budget_cents).sum();
            let total_billed_cents: i64 = projects.iter().map(|p| p.billed_cents).sum();
            let total_expense_cents: i64 = projects.iter().map(|p| p.expense_cents).sum();
            let unbilled_hours: f64 = projects.iter().map(|p| p.unbilled_hours).sum();
            let unbilled_amount_cents: i64 = projects.iter().map(|p| p.unbilled_amount_cents).sum();
            let open_tasks = tasks.iter().filter(|t| t.status != "done").count();

            Ok(json!({
                "kpis": {
                    "total_projects": projects.len(),
                    "active_projects": active_projects,
                    "total_budget_cents": total_budget_cents,
                    "total_billed_cents": total_billed_cents,
                    "total_expense_cents": total_expense_cents,
                    "net_margin_cents": total_billed_cents - total_expense_cents,
                    "unbilled_hours": (unbilled_hours * 100.0).round() / 100.0,
                    "unbilled_amount_cents": unbilled_amount_cents,
                    "open_tasks": open_tasks
                },
                "projects": projects,
                "milestones": milestones,
                "tasks": tasks,
                "time_logs": time_logs,
                "expenses": expenses
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateProjectRequest {
    name: String,
    client_contact_id: Option<String>,
    client_name: Option<String>,
    manager_name: Option<String>,
    status: Option<String>,
    billing_type: Option<String>,
    budget_cents: Option<i64>,
    hourly_rate_cents: Option<i64>,
    start_date: Option<String>,
    due_date: Option<String>,
    notes: Option<String>,
}

async fn create_project(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateProjectRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = payload.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::bad_request("Project name is required."));
    }
    let status = validate_project_status(payload.status.as_deref().unwrap_or("active"))?;
    let billing_type = validate_billing_type(payload.billing_type.as_deref().unwrap_or("fixed"))?;
    let budget_cents = payload.budget_cents.unwrap_or(0).max(0);
    let hourly_rate_cents = payload.hourly_rate_cents.unwrap_or(0).max(0);
    let start_date = payload
        .start_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let due_date = payload
        .due_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let result = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("PRJ");
            let now = Utc::now().to_rfc3339();
            let contact_id = payload
                .client_contact_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let client_name = if let Some(ref cid) = contact_id {
                conn.query_row(
                    "SELECT name FROM contacts WHERE id = ?1",
                    params![cid],
                    |r| r.get::<_, String>(0),
                )
                .optional()?
                .unwrap_or_else(|| {
                    payload
                        .client_name
                        .clone()
                        .unwrap_or_else(|| "Internal".to_string())
                })
            } else {
                payload
                    .client_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Internal")
                    .to_string()
            };
            let manager_name = payload
                .manager_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&user.full_name)
                .to_string();

            conn.execute(
                "INSERT INTO pm_projects (id, code, name, client_contact_id, client_name, manager_name, status, billing_type, budget_cents, hourly_rate_cents, start_date, due_date, notes, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)",
                params![
                    id,
                    code,
                    name,
                    contact_id,
                    client_name,
                    manager_name,
                    status,
                    billing_type,
                    budget_cents,
                    hourly_rate_cents,
                    start_date,
                    due_date,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;
            Ok(json!({
                "id": id,
                "code": code,
                "name": name,
                "client_name": client_name,
                "status": status
            }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(result)))
}

#[derive(Debug, Deserialize)]
struct UpdateStatusRequest {
    status: String,
}

async fn update_project_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = validate_project_status(&payload.status)?;
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE pm_projects SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Project not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

async fn delete_project(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM pm_projects WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Project not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateMilestoneRequest {
    title: String,
    due_date: Option<String>,
    amount_cents: i64,
    notes: Option<String>,
}

async fn create_milestone(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CreateMilestoneRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Milestone title is required."));
    }
    let amount_cents = payload.amount_cents.max(0);
    let due_date = payload
        .due_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let id = state
        .db
        .with_conn(move |conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM pm_projects WHERE id = ?1)",
                params![project_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(AppError::not_found("Project not found."));
            }
            let id = Uuid::new_v4().to_string();
            let order: i64 = conn.query_row(
                "SELECT COUNT(*) FROM pm_milestones WHERE project_id = ?1",
                params![project_id],
                |r| r.get(0),
            )?;
            conn.execute(
                "INSERT INTO pm_milestones (id, project_id, title, due_date, amount_cents, status, paid_cents, notes, sort_order, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'pending', 0, ?6, ?7, ?8)",
                params![
                    id,
                    project_id,
                    title,
                    due_date,
                    amount_cents,
                    payload.notes.unwrap_or_default().trim(),
                    order,
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn complete_milestone(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE pm_milestones SET status = 'completed' WHERE id = ?1 AND status != 'billed'",
                params![id],
            )?;
            if updated == 0 {
                return Err(AppError::bad_request(
                    "Milestone not found or already billed.",
                ));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "completed": true })))
}

#[derive(Debug, Deserialize)]
struct CollectPaymentRequest {
    payments: Vec<PaymentPart>,
    tx_date: Option<String>,
}

async fn collect_milestone(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CollectPaymentRequest>,
) -> AppResult<Json<Value>> {
    let tx_date = payload
        .tx_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let collected = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, i64, i64, String, String, Option<String>)> = tx
                .query_row(
                    "SELECT m.project_id, m.title, m.amount_cents, m.paid_cents, m.status, p.code, p.client_contact_id
                     FROM pm_milestones m
                     JOIN pm_projects p ON p.id = m.project_id
                     WHERE m.id = ?1",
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
            let (_, title, amount_cents, paid_cents, status, prj_code, contact_id) =
                row.ok_or_else(|| AppError::not_found("Milestone not found."))?;
            if status == "billed" && paid_cents >= amount_cents && amount_cents > 0 {
                return Err(AppError::bad_request("Milestone is already fully paid."));
            }
            let remaining = (amount_cents - paid_cents).max(0);
            let (parts, summary, sum) = normalize_payment_parts(&payload.payments, None)?;
            if sum <= 0 {
                return Err(AppError::bad_request(
                    "Payment amount must be greater than zero.",
                ));
            }
            if remaining > 0 && sum > remaining {
                return Err(AppError::bad_request(
                    "Payment exceeds remaining milestone balance.",
                ));
            }

            let new_paid = paid_cents + sum;
            let new_status = if amount_cents == 0 || new_paid >= amount_cents {
                "billed"
            } else {
                "in_progress"
            };
            tx.execute(
                "UPDATE pm_milestones SET paid_cents = ?1, status = ?2 WHERE id = ?3",
                params![new_paid, new_status, id],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "projects",
                "Project Milestone",
                &format!("Milestone: {title} ({prj_code})"),
                &tx_date,
                &prj_code,
                contact_id.as_deref(),
                &parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            Ok(json!({
                "paid_cents": new_paid,
                "status": new_status,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(collected))
}

async fn invoice_milestone(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let inv = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, i64, Option<String>, String, String, Option<String>)> = tx
                .query_row(
                    "SELECT m.title, m.amount_cents, m.invoice_id, p.name, p.client_name, p.client_contact_id
                     FROM pm_milestones m
                     JOIN pm_projects p ON p.id = m.project_id
                     WHERE m.id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let (title, amount_cents, existing_inv, project_name, client_name, contact_id) =
                row.ok_or_else(|| AppError::not_found("Milestone not found."))?;
            if existing_inv.is_some() {
                return Err(AppError::bad_request(
                    "An invoice has already been generated for this milestone.",
                ));
            }
            if amount_cents <= 0 {
                return Err(AppError::bad_request(
                    "Milestone amount must be greater than zero to generate an invoice.",
                ));
            }

            let today = Utc::now().date_naive();
            let due = (today + Duration::days(14)).format("%Y-%m-%d").to_string();
            let issue = today.format("%Y-%m-%d").to_string();
            let (inv_id, inv_no) = super::create_module_invoice(
                &tx,
                "projects",
                contact_id.as_deref(),
                &client_name,
                &issue,
                &due,
                &format!("{project_name} — Milestone: {title}"),
                amount_cents,
                &format!("Generated from project milestone: {title}"),
                Some(&user.id),
            )?;
            tx.execute(
                "UPDATE pm_milestones SET invoice_id = ?1, status = 'billed' WHERE id = ?2",
                params![inv_id, id],
            )?;
            tx.commit()?;
            Ok(json!({ "invoice_id": inv_id, "invoice_number": inv_no }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(inv)))
}

#[derive(Debug, Deserialize)]
struct CreateTaskRequest {
    title: String,
    milestone_id: Option<String>,
    assignee_name: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    due_date: Option<String>,
    estimated_hours: Option<f64>,
}

async fn create_task(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Task title is required."));
    }
    let status = validate_task_status(payload.status.as_deref().unwrap_or("backlog"))?;
    let priority = validate_priority(payload.priority.as_deref().unwrap_or("medium"))?;
    let est_hours = payload.estimated_hours.unwrap_or(0.0).max(0.0);
    let due_date = payload
        .due_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let milestone_id = payload
        .milestone_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let assignee = payload
        .assignee_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();

    let id = state
        .db
        .with_conn(move |conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM pm_projects WHERE id = ?1)",
                params![project_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(AppError::not_found("Project not found."));
            }
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO pm_tasks (id, project_id, milestone_id, title, assignee_name, status, priority, due_date, estimated_hours, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
                params![
                    id,
                    project_id,
                    milestone_id,
                    title,
                    assignee,
                    status,
                    priority,
                    due_date,
                    est_hours,
                    now
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn update_task_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = validate_task_status(&payload.status)?;
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE pm_tasks SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, Utc::now().to_rfc3339(), id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Project task not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

async fn delete_task(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM pm_tasks WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Project task not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateTimeLogRequest {
    task_id: Option<String>,
    member_name: Option<String>,
    log_date: Option<String>,
    hours: f64,
    #[serde(default = "default_true")]
    billable: bool,
    hourly_rate_cents: Option<i64>,
    description: Option<String>,
}

fn default_true() -> bool {
    true
}

async fn create_time_log(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CreateTimeLogRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if !payload.hours.is_finite() || payload.hours <= 0.0 {
        return Err(AppError::bad_request("Logged hours must be greater than zero."));
    }
    let log_date = payload
        .log_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let member_name = payload
        .member_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.full_name)
        .to_string();

    let id = state
        .db
        .with_conn(move |conn| {
            let default_rate: Option<i64> = conn
                .query_row(
                    "SELECT hourly_rate_cents FROM pm_projects WHERE id = ?1",
                    params![project_id],
                    |r| r.get(0),
                )
                .optional()?;
            let default_rate = default_rate.ok_or_else(|| AppError::not_found("Project not found."))?;
            let rate = payload.hourly_rate_cents.unwrap_or(default_rate).max(0);
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO pm_time_logs (id, project_id, task_id, member_name, log_date, hours, billable, hourly_rate_cents, billed, description, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10)",
                params![
                    id,
                    project_id,
                    payload.task_id.as_deref().filter(|s| !s.trim().is_empty()),
                    member_name,
                    log_date,
                    payload.hours,
                    if payload.billable { 1 } else { 0 },
                    rate,
                    payload.description.unwrap_or_default().trim(),
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn bill_project_time(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CollectPaymentRequest>,
) -> AppResult<Json<Value>> {
    let tx_date = payload
        .tx_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let prj: Option<(String, String, Option<String>)> = tx
                .query_row(
                    "SELECT code, name, client_contact_id FROM pm_projects WHERE id = ?1",
                    params![project_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let (prj_code, prj_name, contact_id) =
                prj.ok_or_else(|| AppError::not_found("Project not found."))?;

            let mut stmt = tx.prepare(
                "SELECT id, hours, hourly_rate_cents FROM pm_time_logs
                 WHERE project_id = ?1 AND billable = 1 AND billed = 0",
            )?;
            let rows: Vec<(String, f64, i64)> = stmt
                .query_map(params![project_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            drop(stmt);

            if rows.is_empty() {
                return Err(AppError::bad_request(
                    "No unbilled billable time entries for this project.",
                ));
            }
            let total_cents: i64 = rows
                .iter()
                .map(|(_, h, r)| (h * (*r as f64)).round() as i64)
                .sum();
            let total_hours: f64 = rows.iter().map(|(_, h, _)| *h).sum();
            if total_cents <= 0 {
                return Err(AppError::bad_request(
                    "Billable time total is zero. Set an hourly rate first.",
                ));
            }

            let (parts, summary, _) =
                normalize_payment_parts(&payload.payments, Some(total_cents))?;

            tx.execute(
                "UPDATE pm_time_logs SET billed = 1 WHERE project_id = ?1 AND billable = 1 AND billed = 0",
                params![project_id],
            )?;

            record_split_transactions(
                &tx,
                "income",
                "projects",
                "Project Time Billing",
                &format!("Time billing ({:.1}h) — {prj_name}", total_hours),
                &tx_date,
                &prj_code,
                contact_id.as_deref(),
                &parts,
                Some(&user.id),
            )?;

            tx.commit()?;
            Ok(json!({
                "billed_entries": rows.len(),
                "total_hours": (total_hours * 100.0).round() / 100.0,
                "total_cents": total_cents,
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct CreateExpenseRequest {
    category: Option<String>,
    description: String,
    amount_cents: i64,
    expense_date: Option<String>,
    account: Option<String>,
    reference: Option<String>,
}

async fn create_expense(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CreateExpenseRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let description = payload.description.trim().to_string();
    if description.is_empty() {
        return Err(AppError::bad_request("Expense description is required."));
    }
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request("Expense amount must be greater than zero."));
    }
    let account = normalize_account(payload.account.as_deref().unwrap_or("Bank"))?;
    let category = payload
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Project Expense")
        .to_string();
    let expense_date = payload
        .expense_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());
    let reference = payload.reference.unwrap_or_default().trim().to_string();

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let prj_code: Option<String> = tx
                .query_row(
                    "SELECT code FROM pm_projects WHERE id = ?1",
                    params![project_id],
                    |r| r.get(0),
                )
                .optional()?;
            let prj_code = prj_code.ok_or_else(|| AppError::not_found("Project not found."))?;

            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO pm_expenses (id, project_id, category, description, amount_cents, expense_date, account, reference, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    project_id,
                    category,
                    description,
                    payload.amount_cents,
                    expense_date,
                    account,
                    reference,
                    user.id,
                    now
                ],
            )?;

            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                    payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                    tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'expense', ?2, ?3, ?4, ?5, ?6, ?7, 'projects', '', ?8, NULL, NULL, 1, '', ?9, ?10, ?10)",
                params![
                    Uuid::new_v4().to_string(),
                    category,
                    format!("{description} ({prj_code})"),
                    payload.amount_cents,
                    expense_date,
                    account_to_payment_method(&account),
                    account,
                    if reference.is_empty() { prj_code } else { reference },
                    user.id,
                    now
                ],
            )?;

            tx.commit()?;
            Ok(id)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

fn fetch_projects(
    conn: &Connection,
    milestones: &[PmMilestone],
    tasks: &[PmTask],
    time_logs: &[PmTimeLog],
    expenses: &[PmExpense],
) -> AppResult<Vec<PmProject>> {
    let mut stmt = conn.prepare(
        "SELECT id, code, name, client_contact_id, client_name, manager_name, status, billing_type,
                budget_cents, hourly_rate_cents, start_date, due_date, notes, created_at
         FROM pm_projects
         ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, i64>(8)?,
            r.get::<_, i64>(9)?,
            r.get::<_, String>(10)?,
            r.get::<_, Option<String>>(11)?,
            r.get::<_, String>(12)?,
            r.get::<_, String>(13)?,
        ))
    })?;

    let mut out = Vec::new();
    for r in rows {
        let (
            id,
            code,
            name,
            client_contact_id,
            client_name,
            manager_name,
            status,
            billing_type,
            budget_cents,
            hourly_rate_cents,
            start_date,
            due_date,
            notes,
            created_at,
        ) = r?;

        let ms_paid: i64 = milestones
            .iter()
            .filter(|m| m.project_id == id)
            .map(|m| m.paid_cents)
            .sum();
        let time_billed: i64 = time_logs
            .iter()
            .filter(|t| t.project_id == id && t.billable && t.billed)
            .map(|t| t.amount_cents)
            .sum();
        let billed_cents = ms_paid + time_billed;
        let expense_cents: i64 = expenses
            .iter()
            .filter(|e| e.project_id == id)
            .map(|e| e.amount_cents)
            .sum();
        let total_hours: f64 = time_logs
            .iter()
            .filter(|t| t.project_id == id)
            .map(|t| t.hours)
            .sum();
        let unbilled_hours: f64 = time_logs
            .iter()
            .filter(|t| t.project_id == id && t.billable && !t.billed)
            .map(|t| t.hours)
            .sum();
        let unbilled_amount_cents: i64 = time_logs
            .iter()
            .filter(|t| t.project_id == id && t.billable && !t.billed)
            .map(|t| t.amount_cents)
            .sum();
        let p_tasks: Vec<&PmTask> = tasks.iter().filter(|t| t.project_id == id).collect();
        let tasks_total = p_tasks.len();
        let tasks_done = p_tasks.iter().filter(|t| t.status == "done").count();
        let progress_pct = if tasks_total > 0 {
            ((tasks_done as f64 / tasks_total as f64) * 100.0).round() as i64
        } else if status == "completed" {
            100
        } else {
            0
        };

        out.push(PmProject {
            id,
            code,
            name,
            client_contact_id,
            client_name,
            manager_name,
            status,
            billing_type,
            budget_cents,
            hourly_rate_cents,
            start_date,
            due_date,
            notes,
            billed_cents,
            expense_cents,
            profit_cents: billed_cents - expense_cents,
            total_hours: (total_hours * 100.0).round() / 100.0,
            unbilled_hours: (unbilled_hours * 100.0).round() / 100.0,
            unbilled_amount_cents,
            tasks_total,
            tasks_done,
            progress_pct,
            created_at,
        });
    }
    Ok(out)
}

fn fetch_milestones(conn: &Connection) -> AppResult<Vec<PmMilestone>> {
    let mut stmt = conn.prepare(
        "SELECT m.id, m.project_id, p.name, m.title, m.due_date, m.amount_cents, m.status, m.paid_cents, m.invoice_id, m.notes, m.created_at
         FROM pm_milestones m
         JOIN pm_projects p ON p.id = m.project_id
         ORDER BY COALESCE(m.due_date, '9999-12-31') ASC, m.sort_order ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PmMilestone {
            id: r.get(0)?,
            project_id: r.get(1)?,
            project_name: r.get(2)?,
            title: r.get(3)?,
            due_date: r.get(4)?,
            amount_cents: r.get(5)?,
            status: r.get(6)?,
            paid_cents: r.get(7)?,
            invoice_id: r.get(8)?,
            notes: r.get(9)?,
            created_at: r.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_tasks(conn: &Connection) -> AppResult<Vec<PmTask>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.project_id, p.name, t.milestone_id, t.title, t.assignee_name, t.status, t.priority, t.due_date, t.estimated_hours, t.created_at
         FROM pm_tasks t
         JOIN pm_projects p ON p.id = t.project_id
         ORDER BY CASE t.priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END ASC, COALESCE(t.due_date, '9999-12-31') ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PmTask {
            id: r.get(0)?,
            project_id: r.get(1)?,
            project_name: r.get(2)?,
            milestone_id: r.get(3)?,
            title: r.get(4)?,
            assignee_name: r.get(5)?,
            status: r.get(6)?,
            priority: r.get(7)?,
            due_date: r.get(8)?,
            estimated_hours: r.get(9)?,
            created_at: r.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_time_logs(conn: &Connection) -> AppResult<Vec<PmTimeLog>> {
    let mut stmt = conn.prepare(
        "SELECT l.id, l.project_id, p.name, l.task_id, l.member_name, l.log_date, l.hours, l.billable, l.hourly_rate_cents, l.billed, l.description, l.created_at
         FROM pm_time_logs l
         JOIN pm_projects p ON p.id = l.project_id
         ORDER BY l.log_date DESC, l.created_at DESC
         LIMIT 150",
    )?;
    let rows = stmt.query_map([], |r| {
        let hours: f64 = r.get(6)?;
        let rate: i64 = r.get(8)?;
        Ok(PmTimeLog {
            id: r.get(0)?,
            project_id: r.get(1)?,
            project_name: r.get(2)?,
            task_id: r.get(3)?,
            member_name: r.get(4)?,
            log_date: r.get(5)?,
            hours,
            billable: r.get::<_, i64>(7)? != 0,
            hourly_rate_cents: rate,
            amount_cents: (hours * rate as f64).round() as i64,
            billed: r.get::<_, i64>(9)? != 0,
            description: r.get(10)?,
            created_at: r.get(11)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_expenses(conn: &Connection) -> AppResult<Vec<PmExpense>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.project_id, p.name, e.category, e.description, e.amount_cents, e.expense_date, e.account, e.reference, e.created_at
         FROM pm_expenses e
         JOIN pm_projects p ON p.id = e.project_id
         ORDER BY e.expense_date DESC, e.created_at DESC
         LIMIT 150",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PmExpense {
            id: r.get(0)?,
            project_id: r.get(1)?,
            project_name: r.get(2)?,
            category: r.get(3)?,
            description: r.get(4)?,
            amount_cents: r.get(5)?,
            expense_date: r.get(6)?,
            account: r.get(7)?,
            reference: r.get(8)?,
            created_at: r.get(9)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn validate_project_status(s: &str) -> AppResult<String> {
    match s.trim() {
        "planning" | "active" | "on_hold" | "completed" | "cancelled" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Project status must be planning, active, on_hold, completed, or cancelled.",
        )),
    }
}

fn validate_billing_type(s: &str) -> AppResult<String> {
    match s.trim() {
        "fixed" | "hourly" | "retainer" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Billing type must be fixed, hourly, or retainer.",
        )),
    }
}

fn validate_task_status(s: &str) -> AppResult<String> {
    match s.trim() {
        "backlog" | "in_progress" | "review" | "done" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Task status must be backlog, in_progress, review, or done.",
        )),
    }
}

fn validate_priority(s: &str) -> AppResult<String> {
    match s.trim() {
        "low" | "medium" | "high" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Priority must be low, medium, or high.",
        )),
    }
}
