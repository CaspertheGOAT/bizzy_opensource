use std::collections::BTreeMap;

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
    CategoryBreakdown, DashboardKpis, DashboardOverview, InvoiceStatusSummary, ModuleLiveStat,
    MonthlyCashFlowPoint, ProfitAndLossStatement,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_dashboard))
}

#[derive(Debug, Deserialize)]
pub struct DashboardQuery {
    pub period: Option<String>,
    pub module: Option<String>,
}

async fn get_dashboard(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<DashboardQuery>,
) -> AppResult<Json<DashboardOverview>> {
    let period = query.period.unwrap_or_else(|| "last_6_months".to_string());
    let module = query
        .module
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(ToString::to_string);

    let overview = state
        .db
        .with_conn(move |conn| compute_dashboard(conn, &period, module.as_deref()))
        .await?;

    Ok(Json(overview))
}

fn compute_dashboard(
    conn: &mut Connection,
    period: &str,
    module_filter: Option<&str>,
) -> AppResult<DashboardOverview> {
    // Keep overdue statuses fresh before aggregating
    crate::api::invoices::sync_overdue_invoices(conn)?;

    let today = Utc::now().date_naive();
    let (normalized_period, start_date, end_date, prev_start, prev_end, chart_months) =
        resolve_period(period, today);

    let start_str = start_date.format("%Y-%m-%d").to_string();
    let end_str = end_date.format("%Y-%m-%d").to_string();
    let prev_start_str = prev_start.format("%Y-%m-%d").to_string();
    let prev_end_str = prev_end.format("%Y-%m-%d").to_string();

    let (revenue_cents, expenses_cents) =
        sum_income_expense(conn, &start_str, &end_str, module_filter)?;
    let (revenue_prev_cents, expenses_prev_cents) =
        sum_income_expense(conn, &prev_start_str, &prev_end_str, module_filter)?;

    let net_profit_cents = revenue_cents - expenses_cents;
    let net_profit_prev_cents = revenue_prev_cents - expenses_prev_cents;
    let profit_margin_pct = if revenue_cents > 0 {
        round2((net_profit_cents as f64 / revenue_cents as f64) * 100.0)
    } else {
        0.0
    };

    let revenue_change_pct = pct_change(revenue_cents, revenue_prev_cents);
    let expenses_change_pct = pct_change(expenses_cents, expenses_prev_cents);

    let money_accounts = crate::api::money::compute_account_balances(conn)?;
    let total_cash_balance_cents = money_accounts.total_cents;

    // Invoice status summary & Accounts Receivable
    let invoice_status_summary = fetch_invoice_status_summary(conn)?;
    let accounts_receivable_cents =
        invoice_status_summary.sent_cents + invoice_status_summary.overdue_cents;

    let active_customers_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM contacts WHERE kind IN ('customer', 'both') AND status = 'active'",
        [],
        |r| r.get(0),
    )?;
    let total_contacts_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
    let total_products_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM products WHERE active = 1", [], |r| {
            r.get(0)
        })?;
    let total_invoices_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))?;
    let total_transactions_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))?;

    let low_stock_products = crate::api::products::fetch_low_stock_products(conn)?;
    let low_stock_count = low_stock_products.len() as i64;

    let open_tasks_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tasks WHERE status != 'done'",
        [],
        |r| r.get(0),
    )?;
    let today_str = today.format("%Y-%m-%d").to_string();
    let module_stats = fetch_module_live_stats(conn, &today_str)?;

    let monthly_cash_flow = fetch_monthly_cash_flow(conn, today, chart_months, module_filter)?;
    let expense_by_category = fetch_category_breakdown(
        conn,
        "expense",
        &start_str,
        &end_str,
        expenses_cents,
        module_filter,
    )?;
    let income_by_category = fetch_category_breakdown(
        conn,
        "income",
        &start_str,
        &end_str,
        revenue_cents,
        module_filter,
    )?;

    let tax_deductible_expenses_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(amount_cents), 0)
         FROM transactions
         WHERE kind = 'expense' AND tax_deductible = 1 AND tx_date >= ?1 AND tx_date <= ?2
           AND (?3 IS NULL OR module = ?3)",
        params![start_str, end_str, module_filter],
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
    let recent_transactions =
        crate::api::transactions::fetch_recent_transactions(conn, 10, module_filter)?;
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
        module_filter: module_filter.unwrap_or("all").to_string(),
        start_date: start_str,
        end_date: end_str,
        generated_at: Utc::now().to_rfc3339(),
        money_accounts,
        module_stats,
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
            total_contacts_count,
            total_products_count,
            total_invoices_count,
            total_transactions_count,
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

fn fetch_module_live_stats(
    conn: &Connection,
    today: &str,
) -> AppResult<BTreeMap<String, ModuleLiveStat>> {
    let mut stats = BTreeMap::new();

    // 1. Retail
    let retail_today: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pos_sales WHERE module = 'retail' AND sale_date = ?1 AND returned = 0",
        params![today],
        |r| r.get(0),
    )?;
    let pending_pos: i64 = conn.query_row(
        "SELECT COUNT(*) FROM purchase_orders WHERE status = 'pending'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "retail".to_string(),
        ModuleLiveStat {
            badge: if retail_today > 0 {
                format!("{retail_today} today")
            } else if pending_pos > 0 {
                format!("{pending_pos} PO")
            } else {
                String::new()
            },
            metric_label: "Sales today".to_string(),
            metric_value: retail_today,
            secondary_value: pending_pos,
        },
    );

    // 2. Wholesale
    let open_quotes: i64 = conn.query_row(
        "SELECT COUNT(*) FROM quotations WHERE status = 'open'",
        [],
        |r| r.get(0),
    )?;
    let wholesale_orders: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pos_sales WHERE module = 'wholesale' AND returned = 0",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "wholesale".to_string(),
        ModuleLiveStat {
            badge: if open_quotes > 0 {
                format!(
                    "{open_quotes} quote{}",
                    if open_quotes == 1 { "" } else { "s" }
                )
            } else if wholesale_orders > 0 {
                format!("{wholesale_orders} orders")
            } else {
                String::new()
            },
            metric_label: "Open quotations".to_string(),
            metric_value: open_quotes,
            secondary_value: wholesale_orders,
        },
    );

    // 3. Restaurant
    let active_kitchen: i64 = conn.query_row(
        "SELECT COUNT(*) FROM restaurant_orders WHERE order_status IN ('received', 'preparing', 'ready')",
        [],
        |r| r.get(0),
    )?;
    let open_tabs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM restaurant_orders WHERE payment_status = 'open_tab' AND order_status != 'cancelled'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "restaurant".to_string(),
        ModuleLiveStat {
            badge: if active_kitchen > 0 {
                format!("{active_kitchen} active")
            } else if open_tabs > 0 {
                format!("{open_tabs} tab{}", if open_tabs == 1 { "" } else { "s" })
            } else {
                String::new()
            },
            metric_label: "Active kitchen orders".to_string(),
            metric_value: active_kitchen,
            secondary_value: open_tabs,
        },
    );

    // 4. Hotel
    let total_rooms: i64 = conn.query_row("SELECT COUNT(*) FROM hotel_rooms", [], |r| r.get(0))?;
    let occupied_rooms: i64 = conn.query_row(
        "SELECT COUNT(*) FROM hotel_rooms WHERE status = 'occupied'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "hotel".to_string(),
        ModuleLiveStat {
            badge: if total_rooms > 0 {
                format!("{occupied_rooms}/{total_rooms} occ")
            } else {
                String::new()
            },
            metric_label: "Occupied rooms".to_string(),
            metric_value: occupied_rooms,
            secondary_value: total_rooms,
        },
    );

    // 5. Service
    let upcoming_appts: i64 = conn.query_row(
        "SELECT COUNT(*) FROM service_appointments WHERE status IN ('pending', 'confirmed')",
        [],
        |r| r.get(0),
    )?;
    let pending_comms: i64 = conn.query_row(
        "SELECT COUNT(*) FROM staff_commissions WHERE status = 'pending'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "service".to_string(),
        ModuleLiveStat {
            badge: if upcoming_appts > 0 {
                format!("{upcoming_appts} booked")
            } else if pending_comms > 0 {
                format!("{pending_comms} comm")
            } else {
                String::new()
            },
            metric_label: "Upcoming appointments".to_string(),
            metric_value: upcoming_appts,
            secondary_value: pending_comms,
        },
    );

    // 6. Courier
    let on_road: i64 = conn.query_row(
        "SELECT COUNT(*) FROM courier_shipments WHERE delivery_status IN ('dispatched', 'in_transit')",
        [],
        |r| r.get(0),
    )?;
    let active_vehicles: i64 = conn.query_row(
        "SELECT COUNT(*) FROM courier_vehicles WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "courier".to_string(),
        ModuleLiveStat {
            badge: if on_road > 0 {
                format!("{on_road} on road")
            } else if active_vehicles > 0 {
                format!("{active_vehicles} fleet")
            } else {
                String::new()
            },
            metric_label: "Parcels on road".to_string(),
            metric_value: on_road,
            secondary_value: active_vehicles,
        },
    );

    // 7. Real Estate
    let active_leases: i64 = conn.query_row(
        "SELECT COUNT(*) FROM re_leases WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    let overdue_leases: i64 = conn.query_row(
        "SELECT COUNT(*) FROM re_leases WHERE status = 'active' AND paid_until < ?1",
        params![today],
        |r| r.get(0),
    )?;
    stats.insert(
        "real_estate".to_string(),
        ModuleLiveStat {
            badge: if overdue_leases > 0 {
                format!("{overdue_leases} overdue")
            } else if active_leases > 0 {
                format!("{active_leases} leased")
            } else {
                String::new()
            },
            metric_label: "Active leases".to_string(),
            metric_value: active_leases,
            secondary_value: overdue_leases,
        },
    );

    // 8. Manufacturing
    let open_mos: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mfg_orders WHERE status NOT IN ('done', 'failed')",
        [],
        |r| r.get(0),
    )?;
    let batches_today: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mfg_runs WHERE run_date = ?1",
        params![today],
        |r| r.get(0),
    )?;
    stats.insert(
        "manufacturing".to_string(),
        ModuleLiveStat {
            badge: if open_mos > 0 {
                format!("{open_mos} open")
            } else if batches_today > 0 {
                format!("{batches_today} today")
            } else {
                String::new()
            },
            metric_label: "Open Mfg Orders".to_string(),
            metric_value: open_mos,
            secondary_value: batches_today,
        },
    );

    // 9. Project Management
    let active_projects: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pm_projects WHERE status IN ('planning', 'active')",
        [],
        |r| r.get(0),
    )?;
    let open_pm_tasks: i64 = conn.query_row(
        "SELECT COUNT(*) FROM pm_tasks WHERE status != 'done'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "projects".to_string(),
        ModuleLiveStat {
            badge: if active_projects > 0 {
                format!("{active_projects} active")
            } else if open_pm_tasks > 0 {
                format!("{open_pm_tasks} tasks")
            } else {
                String::new()
            },
            metric_label: "Active projects".to_string(),
            metric_value: active_projects,
            secondary_value: open_pm_tasks,
        },
    );

    // 10. HR & Payroll
    let active_staff: i64 = conn.query_row(
        "SELECT COUNT(*) FROM hr_employees WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    let pending_leave: i64 = conn.query_row(
        "SELECT COUNT(*) FROM hr_leave_requests WHERE status = 'pending'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "hr_payroll".to_string(),
        ModuleLiveStat {
            badge: if pending_leave > 0 {
                format!("{pending_leave} leave")
            } else if active_staff > 0 {
                format!("{active_staff} staff")
            } else {
                String::new()
            },
            metric_label: "Active staff".to_string(),
            metric_value: active_staff,
            secondary_value: pending_leave,
        },
    );

    // 11. Sales CRM & Pipeline
    let open_deals: i64 = conn.query_row(
        "SELECT COUNT(*) FROM crm_deals WHERE stage NOT IN ('won', 'lost')",
        [],
        |r| r.get(0),
    )?;
    let won_deals: i64 = conn.query_row(
        "SELECT COUNT(*) FROM crm_deals WHERE stage = 'won'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "crm_pipeline".to_string(),
        ModuleLiveStat {
            badge: if open_deals > 0 {
                format!("{open_deals} open")
            } else if won_deals > 0 {
                format!("{won_deals} won")
            } else {
                String::new()
            },
            metric_label: "Open deals".to_string(),
            metric_value: open_deals,
            secondary_value: won_deals,
        },
    );

    // 12. Subscriptions & Memberships
    let active_subs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sub_members WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    let overdue_subs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sub_members WHERE status = 'active' AND next_billing_date < ?1",
        params![today],
        |r| r.get(0),
    )?;
    stats.insert(
        "subscriptions".to_string(),
        ModuleLiveStat {
            badge: if overdue_subs > 0 {
                format!("{overdue_subs} due")
            } else if active_subs > 0 {
                format!("{active_subs} active")
            } else {
                String::new()
            },
            metric_label: "Active subscribers".to_string(),
            metric_value: active_subs,
            secondary_value: overdue_subs,
        },
    );

    // 13. Assets, Fleet & Maintenance
    let total_assets: i64 = conn.query_row(
        "SELECT COUNT(*) FROM fixed_assets WHERE status != 'disposed'",
        [],
        |r| r.get(0),
    )?;
    let open_maint: i64 = conn.query_row(
        "SELECT COUNT(*) FROM asset_maintenance WHERE status != 'completed'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "assets".to_string(),
        ModuleLiveStat {
            badge: if open_maint > 0 {
                format!("{open_maint} maint")
            } else if total_assets > 0 {
                format!("{total_assets} assets")
            } else {
                String::new()
            },
            metric_label: "Tracked assets".to_string(),
            metric_value: total_assets,
            secondary_value: open_maint,
        },
    );

    // 14. Helpdesk & Support
    let open_tickets: i64 = conn.query_row(
        "SELECT COUNT(*) FROM hd_tickets WHERE status IN ('open', 'in_progress', 'waiting')",
        [],
        |r| r.get(0),
    )?;
    let urgent_tickets: i64 = conn.query_row(
        "SELECT COUNT(*) FROM hd_tickets WHERE status IN ('open', 'in_progress', 'waiting') AND priority IN ('urgent', 'high')",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "helpdesk".to_string(),
        ModuleLiveStat {
            badge: if urgent_tickets > 0 {
                format!("{urgent_tickets} urgent")
            } else if open_tickets > 0 {
                format!("{open_tickets} open")
            } else {
                String::new()
            },
            metric_label: "Open tickets".to_string(),
            metric_value: open_tickets,
            secondary_value: urgent_tickets,
        },
    );

    // 15. Clinic & Pharmacy
    let active_visits: i64 = conn.query_row(
        "SELECT COUNT(*) FROM clinic_visits WHERE status != 'completed'",
        [],
        |r| r.get(0),
    )?;
    let total_patients: i64 =
        conn.query_row("SELECT COUNT(*) FROM clinic_patients", [], |r| r.get(0))?;
    stats.insert(
        "clinic".to_string(),
        ModuleLiveStat {
            badge: if active_visits > 0 {
                format!("{active_visits} active")
            } else if total_patients > 0 {
                format!("{total_patients} pts")
            } else {
                String::new()
            },
            metric_label: "Active visits".to_string(),
            metric_value: active_visits,
            secondary_value: total_patients,
        },
    );

    // 16. Auto Garage & Workshop
    let active_jobs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM ws_job_cards WHERE status != 'delivered'",
        [],
        |r| r.get(0),
    )?;
    let ready_jobs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM ws_job_cards WHERE status = 'ready'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "workshop".to_string(),
        ModuleLiveStat {
            badge: if ready_jobs > 0 {
                format!("{ready_jobs} ready")
            } else if active_jobs > 0 {
                format!("{active_jobs} in bay")
            } else {
                String::new()
            },
            metric_label: "Active job cards".to_string(),
            metric_value: active_jobs,
            secondary_value: ready_jobs,
        },
    );

    // 17. School & Training Academy
    let active_students: i64 = conn.query_row(
        "SELECT COUNT(*) FROM edu_students WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    let active_courses: i64 = conn.query_row(
        "SELECT COUNT(*) FROM edu_courses WHERE status = 'active'",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "academy".to_string(),
        ModuleLiveStat {
            badge: if active_students > 0 {
                format!("{active_students} students")
            } else if active_courses > 0 {
                format!("{active_courses} courses")
            } else {
                String::new()
            },
            metric_label: "Active students".to_string(),
            metric_value: active_students,
            secondary_value: active_courses,
        },
    );

    // 18. Events & Ticketing
    let active_events: i64 = conn.query_row(
        "SELECT COUNT(*) FROM ev_events WHERE status IN ('on_sale', 'live')",
        [],
        |r| r.get(0),
    )?;
    let tickets_sold: i64 = conn.query_row(
        "SELECT COALESCE(SUM(quantity), 0) FROM ev_tickets",
        [],
        |r| r.get(0),
    )?;
    stats.insert(
        "events".to_string(),
        ModuleLiveStat {
            badge: if active_events > 0 {
                format!("{active_events} live")
            } else if tickets_sold > 0 {
                format!("{tickets_sold} sold")
            } else {
                String::new()
            },
            metric_label: "Live events".to_string(),
            metric_value: active_events,
            secondary_value: tickets_sold,
        },
    );

    Ok(stats)
}

fn sum_income_expense(
    conn: &Connection,
    start_date: &str,
    end_date: &str,
    module_filter: Option<&str>,
) -> AppResult<(i64, i64)> {
    let row = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0)
         FROM transactions
         WHERE tx_date >= ?1 AND tx_date <= ?2
           AND (?3 IS NULL OR module = ?3)",
        params![start_date, end_date, module_filter],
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
    module_filter: Option<&str>,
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
             WHERE substr(tx_date, 1, 7) = ?1
               AND (?2 IS NULL OR module = ?2)",
            params![ym, module_filter],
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
    module_filter: Option<&str>,
) -> AppResult<Vec<CategoryBreakdown>> {
    let mut stmt = conn.prepare(
        "SELECT category, COALESCE(SUM(amount_cents), 0) AS total, COUNT(*)
         FROM transactions
         WHERE kind = ?1 AND tx_date >= ?2 AND tx_date <= ?3
           AND (?4 IS NULL OR module = ?4)
         GROUP BY category
         ORDER BY total DESC",
    )?;

    let rows = stmt.query_map(params![kind, start_date, end_date, module_filter], |r| {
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
