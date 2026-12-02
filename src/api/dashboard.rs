use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use rusqlite::{Connection, params};
use serde::Deserialize;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::models::{
    CategoryBreakdown, DashboardKpis, DashboardOverview, InvoiceStatusSummary,
    MonthlyCashFlowPoint, ProfitAndLossStatement,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_dashboard))
}

#[derive(Debug, Deserialize)]
pub struct DashboardQuery {
    pub period: Option<String>,
}

async fn get_dashboard(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<DashboardQuery>,
) -> AppResult<Json<DashboardOverview>> {
    let period = query.period.unwrap_or_else(|| "last_6_months".to_string());

    let overview = state
        .db
        .with_conn(move |conn| compute_dashboard(conn, &period))
        .await?;

    Ok(Json(overview))
}

fn compute_dashboard(conn: &mut Connection, period: &str) -> AppResult<DashboardOverview> {
    // Keep overdue statuses fresh before aggregating
    crate::api::invoices::sync_overdue_invoices(conn)?;

    let today = Utc::now().date_naive();
    let (normalized_period, start_date, end_date, prev_start, prev_end, chart_months) =
        resolve_period(period, today);

    let start_str = start_date.format("%Y-%m-%d").to_string();
    let end_str = end_date.format("%Y-%m-%d").to_string();
    let prev_start_str = prev_start.format("%Y-%m-%d").to_string();
    let prev_end_str = prev_end.format("%Y-%m-%d").to_string();

    let (revenue_cents, expenses_cents) = sum_income_expense(conn, &start_str, &end_str)?;
    let (revenue_prev_cents, expenses_prev_cents) =
        sum_income_expense(conn, &prev_start_str, &prev_end_str)?;

    let net_profit_cents = revenue_cents - expenses_cents;
    let net_profit_prev_cents = revenue_prev_cents - expenses_prev_cents;
    let profit_margin_pct = if revenue_cents > 0 {
        round2((net_profit_cents as f64 / revenue_cents as f64) * 100.0)
    } else {
        0.0
    };

    let revenue_change_pct = pct_change(revenue_cents, revenue_prev_cents);
    let expenses_change_pct = pct_change(expenses_cents, expenses_prev_cents);

    // Cumulative all-time cash balance across transactions
    let total_cash_balance_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0)
         FROM transactions",
        [],
        |r| r.get(0),
    )?;

    // Invoice status summary & Accounts Receivable
    let invoice_status_summary = fetch_invoice_status_summary(conn)?;
    let accounts_receivable_cents =
        invoice_status_summary.sent_cents + invoice_status_summary.overdue_cents;

    let active_customers_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM contacts WHERE kind IN ('customer', 'both') AND status = 'active'",
        [],
        |r| r.get(0),
    )?;

    let low_stock_products = crate::api::products::fetch_low_stock_products(conn)?;
    let low_stock_count = low_stock_products.len() as i64;

    let open_tasks_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE status != 'done'",
        [],
        |r| r.get(0),
    )?;

    let monthly_cash_flow = fetch_monthly_cash_flow(conn, today, chart_months)?;
    let expense_by_category =
        fetch_category_breakdown(conn, "expense", &start_str, &end_str, expenses_cents)?;
    let income_by_category =
        fetch_category_breakdown(conn, "income", &start_str, &end_str, revenue_cents)?;

    let tax_deductible_expenses_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(amount_cents), 0)
         FROM transactions
         WHERE kind = 'expense' AND tax_deductible = 1 AND tx_date >= ?1 AND tx_date <= ?2",
        params![start_str, end_str],
        |r| r.get(0),
    )?;

    let tax_collected_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(tax_cents), 0)
         FROM invoices
         WHERE status = 'paid' AND paid_date IS NOT NULL AND paid_date >= ?1 AND paid_date <= ?2",
        params![start_str, end_str],
        |r| r.get(0),
    )?;

    let overdue_invoices = crate::api::invoices::fetch_overdue_and_due_soon(conn, 8)?;
    let recent_transactions = crate::api::transactions::fetch_recent_transactions(conn, 10)?;
    let upcoming_tasks = crate::api::tasks::fetch_upcoming_tasks(conn, 6)?;

    let profit_and_loss = ProfitAndLossStatement {
        gross_revenue_cents: revenue_cents,
        total_expenses_cents: expenses_cents,
        tax_deductible_expenses_cents,
        net_operating_income_cents: net_profit_cents,
        profit_margin_pct,
        tax_collected_cents,
        revenue_lines: income_by_category.clone(),
        expense_lines: expense_by_category.clone(),
    };

    Ok(DashboardOverview {
        period: normalized_period,
        start_date: start_str,
        end_date: end_str,
        kpis: DashboardKpis {
            revenue_cents,
            revenue_prev_cents,
            revenue_change_pct,
            expenses_cents,
            expenses_prev_cents,
            expenses_change_pct,
            net_profit_cents,
            net_profit_prev_cents,
            profit_margin_pct,
            accounts_receivable_cents,
            overdue_receivable_cents: invoice_status_summary.overdue_cents,
            overdue_invoice_count: invoice_status_summary.overdue_count,
            total_cash_balance_cents,
            active_customers_count,
            low_stock_count,
            open_tasks_count,
        },
        monthly_cash_flow,
        expense_by_category,
        income_by_category,
        invoice_status_summary,
        overdue_invoices,
        low_stock_products,
        recent_transactions,
        upcoming_tasks,
        profit_and_loss,
    })
}

fn sum_income_expense(
    conn: &Connection,
    start_date: &str,
    end_date: &str,
) -> AppResult<(i64, i64)> {
    let row = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0)
         FROM transactions
         WHERE tx_date >= ?1 AND tx_date <= ?2",
        params![start_date, end_date],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    )?;
    Ok(row)
}

fn fetch_invoice_status_summary(conn: &Connection) -> AppResult<InvoiceStatusSummary> {
    let mut stmt = conn.prepare(
        "SELECT status, COUNT(*), COALESCE(SUM(total_cents), 0)
         FROM invoices
         GROUP BY status",
    )?;

    let mut summary = InvoiceStatusSummary {
        draft_count: 0,
        draft_cents: 0,
        sent_count: 0,
        sent_cents: 0,
        overdue_count: 0,
        overdue_cents: 0,
        paid_count: 0,
        paid_cents: 0,
    };

    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;

    for row in rows {
        let (status, count, cents) = row?;
        match status.as_str() {
            "draft" => {
                summary.draft_count = count;
                summary.draft_cents = cents;
            }
            "sent" => {
                summary.sent_count = count;
                summary.sent_cents = cents;
            }
            "overdue" => {
                summary.overdue_count = count;
                summary.overdue_cents = cents;
            }
            "paid" => {
                summary.paid_count = count;
                summary.paid_cents = cents;
            }
            _ => {}
        }
    }

    Ok(summary)
}

fn fetch_monthly_cash_flow(
    conn: &Connection,
    today: NaiveDate,
    months_count: i32,
) -> AppResult<Vec<MonthlyCashFlowPoint>> {
    let mut points = Vec::with_capacity(months_count as usize);

    for offset in (0..months_count).rev() {
        let (year, month) = shift_year_month(today.year(), today.month() as i32, -offset);
        let ym = format!("{year:04}-{month:02}");
        let label = format!("{} {year}", short_month(month as u32));

        let (rev, exp): (i64, i64) = conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0)
             FROM transactions
             WHERE substr(tx_date, 1, 7) = ?1",
            params![ym],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        points.push(MonthlyCashFlowPoint {
            month: ym,
            label,
            revenue_cents: rev,
            expenses_cents: exp,
            net_cents: rev - exp,
        });
    }

    Ok(points)
}

fn fetch_category_breakdown(
    conn: &Connection,
    kind: &str,
    start_date: &str,
    end_date: &str,
    total_cents: i64,
) -> AppResult<Vec<CategoryBreakdown>> {
    let mut stmt = conn.prepare(
        "SELECT category, COALESCE(SUM(amount_cents), 0) AS total, COUNT(*)
         FROM transactions
         WHERE kind = ?1 AND tx_date >= ?2 AND tx_date <= ?3
         GROUP BY category
         ORDER BY total DESC",
    )?;

    let rows = stmt.query_map(params![kind, start_date, end_date], |r| {
        let category: String = r.get(0)?;
        let amount_cents: i64 = r.get(1)?;
        let count: i64 = r.get(2)?;
        let share_pct = if total_cents > 0 {
            round2((amount_cents as f64 / total_cents as f64) * 100.0)
        } else {
            0.0
        };
        Ok(CategoryBreakdown {
            category,
            amount_cents,
            share_pct,
            count,
        })
    })?;

    let mut result = Vec::new();
    for r in rows {
        result.push(r?);
    }
    Ok(result)
}

fn resolve_period(
    period: &str,
    today: NaiveDate,
) -> (String, NaiveDate, NaiveDate, NaiveDate, NaiveDate, i32) {
    match period {
        "this_month" => {
            let start = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
            let (py, pm) = shift_year_month(today.year(), today.month() as i32, -1);
            let prev_start = NaiveDate::from_ymd_opt(py, pm as u32, 1).unwrap_or(start);
            let prev_end = start - Duration::days(1);
            (
                "this_month".to_string(),
                start,
                today,
                prev_start,
                prev_end,
                6,
            )
        }
        "last_3_months" => {
            let (sy, sm) = shift_year_month(today.year(), today.month() as i32, -2);
            let start = NaiveDate::from_ymd_opt(sy, sm as u32, 1).unwrap_or(today);
            let (psy, psm) = shift_year_month(sy, sm, -3);
            let prev_start = NaiveDate::from_ymd_opt(psy, psm as u32, 1).unwrap_or(start);
            let prev_end = start - Duration::days(1);
            (
                "last_3_months".to_string(),
                start,
                today,
                prev_start,
                prev_end,
                6,
            )
        }
        "ytd" => {
            let start = NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today);
            let prev_start = NaiveDate::from_ymd_opt(today.year() - 1, 1, 1).unwrap_or(start);
            let prev_end =
                NaiveDate::from_ymd_opt(today.year() - 1, today.month(), today.day().min(28))
                    .unwrap_or(start - Duration::days(1));
            ("ytd".to_string(), start, today, prev_start, prev_end, 12)
        }
        "all_time" => {
            let start = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
            let prev_start = NaiveDate::from_ymd_opt(1999, 1, 1).unwrap();
            let prev_end = NaiveDate::from_ymd_opt(1999, 12, 31).unwrap();
            (
                "all_time".to_string(),
                start,
                today,
                prev_start,
                prev_end,
                12,
            )
        }
        _ => {
            // Default: last_6_months
            let (sy, sm) = shift_year_month(today.year(), today.month() as i32, -5);
            let start = NaiveDate::from_ymd_opt(sy, sm as u32, 1).unwrap_or(today);
            let (psy, psm) = shift_year_month(sy, sm, -6);
            let prev_start = NaiveDate::from_ymd_opt(psy, psm as u32, 1).unwrap_or(start);
            let prev_end = start - Duration::days(1);
            (
                "last_6_months".to_string(),
                start,
                today,
                prev_start,
                prev_end,
                6,
            )
        }
    }
}

fn shift_year_month(year: i32, month: i32, delta_months: i32) -> (i32, i32) {
    let total = year * 12 + (month - 1) + delta_months;
    let new_year = total.div_euclid(12);
    let new_month = total.rem_euclid(12) + 1;
    (new_year, new_month)
}

fn short_month(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "---",
    }
}

fn pct_change(current: i64, previous: i64) -> Option<f64> {
    if previous == 0 {
        return None;
    }
    Some(round2(
        ((current - previous) as f64 / previous.abs() as f64) * 100.0,
    ))
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
