use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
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
        .route("/employees", post(create_employee))
        .route("/employees/{id}", put(update_employee).delete(delete_employee))
        .route("/leave", post(create_leave))
        .route("/leave/{id}/status", put(update_leave_status))
        .route("/advances", post(create_advance))
        .route("/payroll-runs", post(create_payroll_run))
        .route("/payroll-runs/{id}/pay", post(pay_payroll_run))
}

#[derive(Debug, Clone, Serialize)]
pub struct HrEmployee {
    pub id: String,
    pub emp_code: String,
    pub full_name: String,
    pub role_title: String,
    pub department: String,
    pub email: String,
    pub phone: String,
    pub employment_type: String,
    pub base_salary_cents: i64,
    pub allowances_cents: i64,
    pub tax_deduction_cents: i64,
    pub other_deduction_cents: i64,
    pub net_monthly_cents: i64,
    pub payout_account: String,
    pub payout_details: String,
    pub hire_date: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HrLeave {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub leave_type: String,
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub status: String,
    pub reason: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HrAdvance {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub amount_cents: i64,
    pub repaid_cents: i64,
    pub balance_cents: i64,
    pub account: String,
    pub advance_date: String,
    pub status: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HrPayslip {
    pub id: String,
    pub run_id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub role_title: String,
    pub department: String,
    pub base_salary_cents: i64,
    pub allowances_cents: i64,
    pub gross_cents: i64,
    pub tax_deduction_cents: i64,
    pub other_deduction_cents: i64,
    pub advance_deduction_cents: i64,
    pub net_pay_cents: i64,
    pub payout_account: String,
    pub payout_details: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HrPayrollRun {
    pub id: String,
    pub run_code: String,
    pub pay_period: String,
    pub pay_date: String,
    pub total_gross_cents: i64,
    pub total_deductions_cents: i64,
    pub total_advances_cents: i64,
    pub total_net_cents: i64,
    pub employee_count: i64,
    pub status: String,
    pub notes: String,
    pub paid_at: Option<String>,
    pub payslips: Vec<HrPayslip>,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let employees = fetch_employees(conn)?;
            let leave_requests = fetch_leave(conn)?;
            let advances = fetch_advances(conn)?;
            let payroll_runs = fetch_payroll_runs(conn)?;

            let active_staff = employees.iter().filter(|e| e.status == "active").count();
            let monthly_commitment_cents: i64 = employees
                .iter()
                .filter(|e| e.status == "active")
                .map(|e| e.net_monthly_cents)
                .sum();
            let pending_leave = leave_requests
                .iter()
                .filter(|l| l.status == "pending")
                .count();
            let open_advances_cents: i64 = advances
                .iter()
                .filter(|a| a.status == "open")
                .map(|a| a.balance_cents)
                .sum();
            let total_paid_payroll_cents: i64 = payroll_runs
                .iter()
                .filter(|r| r.status == "paid")
                .map(|r| r.total_net_cents)
                .sum();

            Ok(json!({
                "kpis": {
                    "total_employees": employees.len(),
                    "active_employees": active_staff,
                    "monthly_commitment_cents": monthly_commitment_cents,
                    "pending_leave": pending_leave,
                    "open_advances_cents": open_advances_cents,
                    "total_paid_payroll_cents": total_paid_payroll_cents
                },
                "employees": employees,
                "leave_requests": leave_requests,
                "advances": advances,
                "payroll_runs": payroll_runs
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct UpsertEmployeeRequest {
    full_name: String,
    role_title: Option<String>,
    department: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    employment_type: Option<String>,
    base_salary_cents: i64,
    allowances_cents: Option<i64>,
    tax_deduction_cents: Option<i64>,
    other_deduction_cents: Option<i64>,
    payout_account: Option<String>,
    payout_details: Option<String>,
    hire_date: Option<String>,
    status: Option<String>,
}

async fn create_employee(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertEmployeeRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::bad_request("Employee full name is required."));
    }
    let emp_type = validate_emp_type(payload.employment_type.as_deref().unwrap_or("full_time"))?;
    let status = validate_emp_status(payload.status.as_deref().unwrap_or("active"))?;
    let payout_account = normalize_account(payload.payout_account.as_deref().unwrap_or("Bank"))?;
    let hire_date = payload
        .hire_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let emp_code = super::gen_code("EMP");
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO hr_employees (id, emp_code, full_name, role_title, department, email, phone, employment_type,
                    base_salary_cents, allowances_cents, tax_deduction_cents, other_deduction_cents,
                    payout_account, payout_details, hire_date, status, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?17)",
                params![
                    id,
                    emp_code,
                    full_name,
                    payload.role_title.as_deref().unwrap_or("Staff").trim(),
                    payload.department.as_deref().unwrap_or("Operations").trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.phone.unwrap_or_default().trim(),
                    emp_type,
                    payload.base_salary_cents.max(0),
                    payload.allowances_cents.unwrap_or(0).max(0),
                    payload.tax_deduction_cents.unwrap_or(0).max(0),
                    payload.other_deduction_cents.unwrap_or(0).max(0),
                    payout_account,
                    payload.payout_details.unwrap_or_default().trim(),
                    hire_date,
                    status,
                    now
                ],
            )?;
            Ok(json!({ "id": id, "emp_code": emp_code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

async fn update_employee(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertEmployeeRequest>,
) -> AppResult<Json<Value>> {
    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::bad_request("Employee full name is required."));
    }
    let emp_type = validate_emp_type(payload.employment_type.as_deref().unwrap_or("full_time"))?;
    let status = validate_emp_status(payload.status.as_deref().unwrap_or("active"))?;
    let payout_account = normalize_account(payload.payout_account.as_deref().unwrap_or("Bank"))?;

    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE hr_employees
                 SET full_name = ?1, role_title = ?2, department = ?3, email = ?4, phone = ?5,
                     employment_type = ?6, base_salary_cents = ?7, allowances_cents = ?8,
                     tax_deduction_cents = ?9, other_deduction_cents = ?10, payout_account = ?11,
                     payout_details = ?12, status = ?13, updated_at = ?14
                 WHERE id = ?15",
                params![
                    full_name,
                    payload.role_title.as_deref().unwrap_or("Staff").trim(),
                    payload.department.as_deref().unwrap_or("Operations").trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.phone.unwrap_or_default().trim(),
                    emp_type,
                    payload.base_salary_cents.max(0),
                    payload.allowances_cents.unwrap_or(0).max(0),
                    payload.tax_deduction_cents.unwrap_or(0).max(0),
                    payload.other_deduction_cents.unwrap_or(0).max(0),
                    payout_account,
                    payload.payout_details.unwrap_or_default().trim(),
                    status,
                    Utc::now().to_rfc3339(),
                    id
                ],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Employee not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "updated": true })))
}

async fn delete_employee(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM hr_employees WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Employee not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateLeaveRequest {
    employee_id: String,
    leave_type: Option<String>,
    start_date: String,
    end_date: String,
    days: Option<i64>,
    reason: Option<String>,
}

async fn create_leave(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateLeaveRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let leave_type = match payload.leave_type.as_deref().unwrap_or("annual").trim() {
        "annual" | "sick" | "unpaid" | "maternity" | "other" => {
            payload.leave_type.as_deref().unwrap_or("annual").trim().to_string()
        }
        _ => return Err(AppError::bad_request("Invalid leave type.")),
    };
    let days = payload.days.unwrap_or(1).max(1);
    let id = state
        .db
        .with_conn(move |conn| {
            let emp_name: Option<String> = conn
                .query_row(
                    "SELECT full_name FROM hr_employees WHERE id = ?1",
                    params![payload.employee_id],
                    |r| r.get(0),
                )
                .optional()?;
            let emp_name = emp_name.ok_or_else(|| AppError::not_found("Employee not found."))?;
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO hr_leave_requests (id, employee_id, employee_name, leave_type, start_date, end_date, days, status, reason, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', ?8, ?9)",
                params![
                    id,
                    payload.employee_id,
                    emp_name,
                    leave_type,
                    payload.start_date.trim(),
                    payload.end_date.trim(),
                    days,
                    payload.reason.unwrap_or_default().trim(),
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(id)
        })
        .await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

#[derive(Debug, Deserialize)]
struct UpdateLeaveStatusRequest {
    status: String,
}

async fn update_leave_status(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateLeaveStatusRequest>,
) -> AppResult<Json<Value>> {
    let status = match payload.status.trim() {
        "pending" | "approved" | "rejected" => payload.status.trim().to_string(),
        _ => return Err(AppError::bad_request("Status must be pending, approved, or rejected.")),
    };
    state
        .db
        .with_conn(move |conn| {
            let updated = conn.execute(
                "UPDATE hr_leave_requests SET status = ?1 WHERE id = ?2",
                params![status, id],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Leave request not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "updated": true })))
}

#[derive(Debug, Deserialize)]
struct CreateAdvanceRequest {
    employee_id: String,
    amount_cents: i64,
    account: Option<String>,
    advance_date: Option<String>,
    notes: Option<String>,
}

async fn create_advance(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAdvanceRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if payload.amount_cents <= 0 {
        return Err(AppError::bad_request("Advance amount must be greater than zero."));
    }
    let account = normalize_account(payload.account.as_deref().unwrap_or("Mpesa"))?;
    let advance_date = payload
        .advance_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let id = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let emp_name: Option<String> = tx
                .query_row(
                    "SELECT full_name FROM hr_employees WHERE id = ?1",
                    params![payload.employee_id],
                    |r| r.get(0),
                )
                .optional()?;
            let emp_name = emp_name.ok_or_else(|| AppError::not_found("Employee not found."))?;
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            let notes = payload.notes.unwrap_or_default().trim().to_string();
            tx.execute(
                "INSERT INTO hr_advances (id, employee_id, employee_name, amount_cents, repaid_cents, account, advance_date, status, notes, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, 'open', ?7, ?8, ?9)",
                params![
                    id,
                    payload.employee_id,
                    emp_name,
                    payload.amount_cents,
                    account,
                    advance_date,
                    notes,
                    user.id,
                    now
                ],
            )?;

            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                    payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                    tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'expense', 'Salary Advance', ?2, ?3, ?4, ?5, ?6, 'hr_payroll', '', '', NULL, NULL, 0, ?7, ?8, ?9, ?9)",
                params![
                    Uuid::new_v4().to_string(),
                    format!("Salary advance to {emp_name}"),
                    payload.amount_cents,
                    advance_date,
                    account_to_payment_method(&account),
                    account,
                    notes,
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

#[derive(Debug, Deserialize)]
struct CreatePayrollRunRequest {
    pay_period: String,
    pay_date: Option<String>,
    notes: Option<String>,
    #[serde(default = "default_true")]
    deduct_advances: bool,
}

fn default_true() -> bool {
    true
}

async fn create_payroll_run(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePayrollRunRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let pay_period = payload.pay_period.trim().to_string();
    if pay_period.is_empty() {
        return Err(AppError::bad_request("Pay period (e.g. 2026-12) is required."));
    }
    let pay_date = payload
        .pay_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let employees = fetch_employees(&tx)?;
            let active: Vec<HrEmployee> = employees
                .into_iter()
                .filter(|e| e.status == "active" || e.status == "on_leave")
                .collect();
            if active.is_empty() {
                return Err(AppError::bad_request(
                    "Add at least one active employee before generating a payroll run.",
                ));
            }

            let run_id = Uuid::new_v4().to_string();
            let run_code = super::gen_code("PAY");
            let now = Utc::now().to_rfc3339();

            let mut total_gross = 0_i64;
            let mut total_deductions = 0_i64;
            let mut total_advances = 0_i64;
            let mut total_net = 0_i64;

            tx.execute(
                "INSERT INTO hr_payroll_runs (id, run_code, pay_period, pay_date, employee_count, status, notes, created_by, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'draft', ?6, ?7, ?8)",
                params![
                    run_id,
                    run_code,
                    pay_period,
                    pay_date,
                    active.len() as i64,
                    payload.notes.unwrap_or_default().trim(),
                    user.id,
                    now
                ],
            )?;

            for emp in &active {
                let gross = emp.base_salary_cents + emp.allowances_cents;
                let statutory = emp.tax_deduction_cents + emp.other_deduction_cents;
                let pre_adv_net = (gross - statutory).max(0);
                let open_adv: i64 = if payload.deduct_advances {
                    tx.query_row(
                        "SELECT COALESCE(SUM(amount_cents - repaid_cents), 0) FROM hr_advances WHERE employee_id = ?1 AND status = 'open'",
                        params![emp.id],
                        |r| r.get(0),
                    )?
                } else {
                    0
                };
                let adv_ded = open_adv.min(pre_adv_net).max(0);
                let net_pay = (pre_adv_net - adv_ded).max(0);

                total_gross += gross;
                total_deductions += statutory;
                total_advances += adv_ded;
                total_net += net_pay;

                tx.execute(
                    "INSERT INTO hr_payslips (id, run_id, employee_id, employee_name, role_title, department,
                        base_salary_cents, allowances_cents, gross_cents, tax_deduction_cents, other_deduction_cents,
                        advance_deduction_cents, net_pay_cents, payout_account, payout_details, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                    params![
                        Uuid::new_v4().to_string(),
                        run_id,
                        emp.id,
                        emp.full_name,
                        emp.role_title,
                        emp.department,
                        emp.base_salary_cents,
                        emp.allowances_cents,
                        gross,
                        emp.tax_deduction_cents,
                        emp.other_deduction_cents,
                        adv_ded,
                        net_pay,
                        emp.payout_account,
                        emp.payout_details,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE hr_payroll_runs
                 SET total_gross_cents = ?1, total_deductions_cents = ?2, total_advances_cents = ?3, total_net_cents = ?4
                 WHERE id = ?5",
                params![total_gross, total_deductions, total_advances, total_net, run_id],
            )?;

            tx.commit()?;
            Ok(json!({
                "id": run_id,
                "run_code": run_code,
                "total_net_cents": total_net,
                "employee_count": active.len()
            }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

async fn pay_payroll_run(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let run: Option<(String, String, String, String)> = tx
                .query_row(
                    "SELECT run_code, pay_period, pay_date, status FROM hr_payroll_runs WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let (run_code, pay_period, pay_date, status) =
                run.ok_or_else(|| AppError::not_found("Payroll run not found."))?;
            if status == "paid" {
                return Err(AppError::bad_request("Payroll run has already been disbursed."));
            }

            let payslips = fetch_payslips_for_run(&tx, &id)?;
            let mut by_account: BTreeMap<String, i64> = BTreeMap::new();
            for slip in &payslips {
                if slip.net_pay_cents > 0 {
                    *by_account.entry(slip.payout_account.clone()).or_insert(0) += slip.net_pay_cents;
                }
                // Apply advance repayment FIFO across open advances for employee
                let mut to_repay = slip.advance_deduction_cents;
                if to_repay > 0 {
                    let mut adv_stmt = tx.prepare(
                        "SELECT id, amount_cents, repaid_cents FROM hr_advances
                         WHERE employee_id = ?1 AND status = 'open' ORDER BY advance_date ASC",
                    )?;
                    let open_advs: Vec<(String, i64, i64)> = adv_stmt
                        .query_map(params![slip.employee_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    drop(adv_stmt);
                    for (adv_id, amt, rep) in open_advs {
                        if to_repay <= 0 {
                            break;
                        }
                        let bal = (amt - rep).max(0);
                        let take = bal.min(to_repay);
                        let new_rep = rep + take;
                        let new_st = if new_rep >= amt { "repaid" } else { "open" };
                        tx.execute(
                            "UPDATE hr_advances SET repaid_cents = ?1, status = ?2 WHERE id = ?3",
                            params![new_rep, new_st, adv_id],
                        )?;
                        to_repay -= take;
                    }
                }
            }

            let now = Utc::now().to_rfc3339();
            for (account, amt) in &by_account {
                tx.execute(
                    "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date,
                        payment_method, account, module, mpesa_code, reference, contact_id, invoice_id,
                        tax_deductible, notes, created_by, created_at, updated_at)
                     VALUES (?1, 'expense', 'Payroll & Salaries', ?2, ?3, ?4, ?5, ?6, 'hr_payroll', '', ?7, NULL, NULL, 1, '', ?8, ?9, ?9)",
                    params![
                        Uuid::new_v4().to_string(),
                        format!("Payroll disbursement {pay_period} ({run_code})"),
                        amt,
                        pay_date,
                        account_to_payment_method(account),
                        account,
                        run_code,
                        user.id,
                        now
                    ],
                )?;
            }

            tx.execute(
                "UPDATE hr_payroll_runs SET status = 'paid', paid_at = ?1 WHERE id = ?2",
                params![now, id],
            )?;
            tx.commit()?;
            Ok(json!({ "paid": true, "run_code": run_code, "disbursements": by_account }))
        })
        .await?;

    Ok(Json(res))
}

fn fetch_employees(conn: &Connection) -> AppResult<Vec<HrEmployee>> {
    let mut stmt = conn.prepare(
        "SELECT id, emp_code, full_name, role_title, department, email, phone, employment_type,
                base_salary_cents, allowances_cents, tax_deduction_cents, other_deduction_cents,
                payout_account, payout_details, hire_date, status
         FROM hr_employees
         ORDER BY status ASC, full_name ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let base: i64 = r.get(8)?;
        let allow: i64 = r.get(9)?;
        let tax: i64 = r.get(10)?;
        let other: i64 = r.get(11)?;
        Ok(HrEmployee {
            id: r.get(0)?,
            emp_code: r.get(1)?,
            full_name: r.get(2)?,
            role_title: r.get(3)?,
            department: r.get(4)?,
            email: r.get(5)?,
            phone: r.get(6)?,
            employment_type: r.get(7)?,
            base_salary_cents: base,
            allowances_cents: allow,
            tax_deduction_cents: tax,
            other_deduction_cents: other,
            net_monthly_cents: (base + allow - tax - other).max(0),
            payout_account: r.get(12)?,
            payout_details: r.get(13)?,
            hire_date: r.get(14)?,
            status: r.get(15)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_leave(conn: &Connection) -> AppResult<Vec<HrLeave>> {
    let mut stmt = conn.prepare(
        "SELECT id, employee_id, employee_name, leave_type, start_date, end_date, days, status, reason, created_at
         FROM hr_leave_requests ORDER BY created_at DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(HrLeave {
            id: r.get(0)?,
            employee_id: r.get(1)?,
            employee_name: r.get(2)?,
            leave_type: r.get(3)?,
            start_date: r.get(4)?,
            end_date: r.get(5)?,
            days: r.get(6)?,
            status: r.get(7)?,
            reason: r.get(8)?,
            created_at: r.get(9)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_advances(conn: &Connection) -> AppResult<Vec<HrAdvance>> {
    let mut stmt = conn.prepare(
        "SELECT id, employee_id, employee_name, amount_cents, repaid_cents, account, advance_date, status, notes
         FROM hr_advances ORDER BY advance_date DESC, created_at DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |r| {
        let amt: i64 = r.get(3)?;
        let rep: i64 = r.get(4)?;
        Ok(HrAdvance {
            id: r.get(0)?,
            employee_id: r.get(1)?,
            employee_name: r.get(2)?,
            amount_cents: amt,
            repaid_cents: rep,
            balance_cents: (amt - rep).max(0),
            account: r.get(5)?,
            advance_date: r.get(6)?,
            status: r.get(7)?,
            notes: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_payslips_for_run(conn: &Connection, run_id: &str) -> AppResult<Vec<HrPayslip>> {
    let mut stmt = conn.prepare(
        "SELECT id, run_id, employee_id, employee_name, role_title, department,
                base_salary_cents, allowances_cents, gross_cents, tax_deduction_cents,
                other_deduction_cents, advance_deduction_cents, net_pay_cents, payout_account, payout_details
         FROM hr_payslips WHERE run_id = ?1 ORDER BY employee_name ASC",
    )?;
    let rows = stmt.query_map(params![run_id], |r| {
        Ok(HrPayslip {
            id: r.get(0)?,
            run_id: r.get(1)?,
            employee_id: r.get(2)?,
            employee_name: r.get(3)?,
            role_title: r.get(4)?,
            department: r.get(5)?,
            base_salary_cents: r.get(6)?,
            allowances_cents: r.get(7)?,
            gross_cents: r.get(8)?,
            tax_deduction_cents: r.get(9)?,
            other_deduction_cents: r.get(10)?,
            advance_deduction_cents: r.get(11)?,
            net_pay_cents: r.get(12)?,
            payout_account: r.get(13)?,
            payout_details: r.get(14)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_payroll_runs(conn: &Connection) -> AppResult<Vec<HrPayrollRun>> {
    let mut stmt = conn.prepare(
        "SELECT id, run_code, pay_period, pay_date, total_gross_cents, total_deductions_cents,
                total_advances_cents, total_net_cents, employee_count, status, notes, paid_at
         FROM hr_payroll_runs ORDER BY created_at DESC LIMIT 36",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
            r.get::<_, i64>(7)?,
            r.get::<_, i64>(8)?,
            r.get::<_, String>(9)?,
            r.get::<_, String>(10)?,
            r.get::<_, Option<String>>(11)?,
        ))
    })?;
    let mut out = Vec::new();
    for r in rows {
        let (
            id,
            run_code,
            pay_period,
            pay_date,
            total_gross_cents,
            total_deductions_cents,
            total_advances_cents,
            total_net_cents,
            employee_count,
            status,
            notes,
            paid_at,
        ) = r?;
        let payslips = fetch_payslips_for_run(conn, &id)?;
        out.push(HrPayrollRun {
            id,
            run_code,
            pay_period,
            pay_date,
            total_gross_cents,
            total_deductions_cents,
            total_advances_cents,
            total_net_cents,
            employee_count,
            status,
            notes,
            paid_at,
            payslips,
        });
    }
    Ok(out)
}

fn validate_emp_type(s: &str) -> AppResult<String> {
    match s.trim() {
        "full_time" | "part_time" | "contractor" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Employment type must be full_time, part_time, or contractor.",
        )),
    }
}

fn validate_emp_status(s: &str) -> AppResult<String> {
    match s.trim() {
        "active" | "on_leave" | "terminated" => Ok(s.trim().to_string()),
        _ => Err(AppError::bad_request(
            "Employee status must be active, on_leave, or terminated.",
        )),
    }
}
