use std::collections::{HashMap, HashSet};

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::simulator::{
    self, ExpenseCategoryAvg, FinancialSnapshot, ResolvedQuestion, SimPathwayId, SimPathwayMeta,
    SimulationResult, round2, series_stats,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/snapshot", get(get_snapshot))
        .route("/pathway", post(post_pathway))
        .route("/evaluate", post(post_evaluate))
}

#[derive(Debug, Serialize)]
pub struct SnapshotResponse {
    pub snapshot: FinancialSnapshot,
    pub pathways: Vec<SimPathwayMeta>,
}

#[derive(Debug, Deserialize)]
pub struct PathwayRequest {
    pub pathway_id: SimPathwayId,
    #[serde(default)]
    pub answers: HashMap<String, Value>,
}

#[derive(Debug, Serialize)]
pub struct PathwayResponse {
    pub pathway_id: SimPathwayId,
    pub pathway: SimPathwayMeta,
    pub snapshot: FinancialSnapshot,
    pub questions: Vec<ResolvedQuestion>,
}

#[derive(Debug, Deserialize)]
pub struct EvaluateRequest {
    pub pathway_id: SimPathwayId,
    #[serde(default)]
    pub answers: HashMap<String, Value>,
    pub stress_income_drop_pct: Option<f64>,
}

async fn get_snapshot(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<SnapshotResponse>> {
    let snapshot = state.db.with_conn(build_snapshot_from_db).await?;
    Ok(Json(SnapshotResponse {
        snapshot,
        pathways: simulator::all_pathways(),
    }))
}

async fn post_pathway(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<PathwayRequest>,
) -> AppResult<Json<PathwayResponse>> {
    let raw_snap = state.db.with_conn(build_snapshot_from_db).await?;
    let questions = simulator::active_questions(req.pathway_id, &raw_snap, &req.answers);
    let eff_snap = simulator::effective_snapshot(&raw_snap, &req.answers);

    Ok(Json(PathwayResponse {
        pathway_id: req.pathway_id,
        pathway: simulator::pathway_meta(req.pathway_id),
        snapshot: eff_snap,
        questions,
    }))
}

async fn post_evaluate(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<EvaluateRequest>,
) -> AppResult<Json<SimulationResult>> {
    let raw_snap = state.db.with_conn(build_snapshot_from_db).await?;
    let stress_drop = req.stress_income_drop_pct.unwrap_or(20.0);
    let result = simulator::evaluate(req.pathway_id, &raw_snap, &req.answers, stress_drop);
    Ok(Json(result))
}

/// Builds a live multi-month [`FinancialSnapshot`] directly from the workspace SQLite database.
pub fn build_snapshot_from_db(conn: &mut Connection) -> AppResult<FinancialSnapshot> {
    let today = Utc::now().date_naive();
    let now_idx = today.year() * 12 + today.month() as i32;

    // 1. Workspace profile & currency settings
    let (company_name, currency_code, currency_symbol): (String, String, String) = conn
        .query_row(
            "SELECT company_name, currency_code, currency_symbol FROM settings WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap_or_else(|_| {
            (
                "Bizzy Workspace".to_string(),
                "USD".to_string(),
                "$".to_string(),
            )
        });

    // 2. Live liquid cash across Cash + M-Pesa + Bank accounts
    let money_accounts = crate::api::money::compute_account_balances(conn)?;
    let liquid_cash = money_accounts.total_cents as f64 / 100.0;

    // 3. Last 6 months of transactions
    let mut rev_by_month = [0.0_f64; 6];
    let mut cost_by_month = [0.0_f64; 6];
    let mut active_months: HashSet<usize> = HashSet::new();
    let mut cat_totals: HashMap<String, f64> = HashMap::new();
    let mut rent_total = 0.0_f64;
    let mut payroll_total = 0.0_f64;
    let mut transport_total = 0.0_f64;
    let mut discretionary_total = 0.0_f64;

    {
        let mut stmt = conn.prepare(
            "SELECT kind, category, description, amount_cents, tx_date FROM transactions",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;

        for row in rows {
            let (kind, category, description, amount_cents, tx_date) = row?;
            if amount_cents <= 0 {
                continue;
            }
            let Some(date) = parse_iso_date(&tx_date) else {
                continue;
            };
            let ago = now_idx - (date.year() * 12 + date.month() as i32);
            if !(0..=5).contains(&ago) {
                continue;
            }
            let bucket = (5 - ago) as usize;
            let amt = amount_cents as f64 / 100.0;
            active_months.insert(bucket);

            if kind == "income" {
                rev_by_month[bucket] += amt;
            } else {
                cost_by_month[bucket] += amt;
                let cat_label = if category.trim().is_empty() {
                    "Other / Misc".to_string()
                } else {
                    category.trim().to_string()
                };
                *cat_totals.entry(cat_label.clone()).or_insert(0.0) += amt;

                let lower_cat = cat_label.to_ascii_lowercase();
                let lower_desc = description.to_ascii_lowercase();

                if lower_cat.contains("rent")
                    || lower_desc.contains("rent")
                    || lower_cat.contains("lease")
                {
                    rent_total += amt;
                }
                if lower_cat.contains("salar")
                    || lower_cat.contains("wage")
                    || lower_cat.contains("payroll")
                    || lower_desc.contains("payroll")
                    || lower_desc.contains("salary")
                {
                    payroll_total += amt;
                }
                if lower_cat.contains("transport")
                    || lower_cat.contains("travel")
                    || lower_cat.contains("fuel")
                    || lower_desc.contains("fuel")
                    || lower_desc.contains("transport")
                {
                    transport_total += amt;
                }
                if lower_cat.contains("marketing")
                    || lower_cat.contains("office")
                    || lower_cat.contains("entertainment")
                    || lower_cat.contains("food")
                    || lower_cat.contains("other")
                    || lower_cat.contains("misc")
                {
                    discretionary_total += amt;
                }
            }
        }
    }

    let month_count = active_months.len() as i32;
    let current_month_factor = (today.day() as f64 / 30.0).clamp(0.25, 1.0);
    let effective_divisor = if month_count == 0 {
        1.0
    } else if month_count > 1 && active_months.contains(&5) {
        (month_count - 1) as f64 + current_month_factor
    } else {
        month_count as f64
    };

    let avg_rev = round2(rev_by_month.iter().sum::<f64>() / effective_divisor);
    let avg_cost = round2(cost_by_month.iter().sum::<f64>() / effective_divisor);
    let avg_rent = round2(rent_total / effective_divisor);
    let avg_payroll = round2(payroll_total / effective_divisor);
    let avg_transport = round2(transport_total / effective_divisor);
    let avg_discretionary = round2(discretionary_total / effective_divisor);

    let (volatility, trend_pct) = series_stats(&rev_by_month);

    let mut sorted_cats: Vec<(String, f64)> = cat_totals.into_iter().collect();
    sorted_cats.sort_by(|a, b| b.1.total_cmp(&a.1));
    let top_expense_categories = sorted_cats
        .into_iter()
        .take(6)
        .map(|(category, total)| ExpenseCategoryAvg {
            category,
            monthly_avg: round2(total / effective_divisor),
        })
        .collect();

    // 4. Active team count & inferred average pay
    let employee_count: i32 = conn
        .query_row("SELECT COUNT(*) FROM users WHERE active = 1", [], |r| {
            r.get(0)
        })
        .unwrap_or(0);
    let avg_employee_pay = if employee_count > 0 && avg_payroll > 0.0 {
        round2(avg_payroll / employee_count as f64)
    } else {
        0.0
    };

    // 5. Open payables (pending purchase orders + pending staff commissions)
    let mut total_outstanding_debt = 0.0_f64;
    let mut existing_monthly_debt = 0.0_f64;

    if let Ok(mut stmt) = conn
        .prepare("SELECT total_cents, expected_date FROM purchase_orders WHERE status = 'pending'")
        && let Ok(rows) = stmt.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
        })
    {
        for row in rows.flatten() {
            let (cents, exp_date) = row;
            if cents <= 0 {
                continue;
            }
            let amt = cents as f64 / 100.0;
            total_outstanding_debt += amt;
            let months_left = exp_date
                .as_deref()
                .and_then(parse_iso_date)
                .map(|d| ((d - today).num_days() as f64 / 30.0).clamp(1.0, 36.0))
                .unwrap_or(6.0);
            existing_monthly_debt += amt / months_left;
        }
    }

    let pending_comm_cents: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(commission_cents), 0) FROM staff_commissions WHERE status = 'pending'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if pending_comm_cents > 0 {
        let amt = pending_comm_cents as f64 / 100.0;
        total_outstanding_debt += amt;
        existing_monthly_debt += amt;
    }

    // 6. Estimated gross margin from active catalog items with both price & cost
    let gross_margin = conn
        .query_row(
            "SELECT COALESCE(SUM(unit_price_cents), 0), COALESCE(SUM(unit_cost_cents), 0) \
             FROM products WHERE active = 1 AND unit_price_cents > 0 AND unit_cost_cents > 0",
            [],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )
        .ok()
        .filter(|(price_sum, _)| *price_sum > 0)
        .map(|(price_sum, cost_sum)| {
            ((price_sum - cost_sum) as f64 / price_sum as f64).clamp(0.10, 0.90)
        })
        .unwrap_or(0.35);

    let mut snap = FinancialSnapshot {
        is_business: true,
        profile_name: company_name,
        currency_code,
        currency_symbol,
        months_analyzed: month_count,
        monthly_income: avg_rev,
        monthly_expenses: avg_cost,
        existing_monthly_debt: round2(existing_monthly_debt),
        total_outstanding_debt: round2(total_outstanding_debt),
        liquid_cash: round2(liquid_cash),
        detected_rent: avg_rent,
        detected_discretionary: avg_discretionary,
        detected_transport: avg_transport,
        employee_count,
        avg_employee_pay,
        monthly_payroll: avg_payroll,
        gross_margin: round2(gross_margin),
        income_volatility: volatility,
        income_trend_pct: trend_pct,
        top_expense_categories,
        ..Default::default()
    };
    snap.finalize();
    Ok(snap)
}

fn parse_iso_date(raw: &str) -> Option<NaiveDate> {
    let prefix = raw.trim().get(..10)?;
    NaiveDate::parse_from_str(prefix, "%Y-%m-%d").ok()
}
