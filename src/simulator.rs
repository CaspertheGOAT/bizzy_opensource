//! Pure Financial Simulator engine for Bizzy Open.
//!
//! Combines:
//! 1. [`FinancialSnapshot`] — multi-month cash-flow baseline built from real
//!    SQLite business transactions, account balances, products, purchase orders,
//!    and workspace staff records.
//! 2. [`active_questions`] — dynamic branching decision graph across 6 major
//!    business & life pathways where downstream questions adapt to BOTH live
//!    financial records and prior user answers.
//! 3. [`evaluate`] — deterministic cash-flow modeling, reducing-balance and
//!    flat-rate loan math, 12-month Base vs. Stress-Test cash projections with
//!    ramp-up lag, 5-pillar 0–100 Readiness Score, and concrete "what-if" safe
//!    ceilings (max safe loan/commitment, buffer gap, break-even sales, payback).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub fn round2(v: f64) -> f64 {
    if v.is_finite() {
        (v * 100.0).round() / 100.0
    } else {
        0.0
    }
}

/// Format a major-unit monetary value using the workspace's configured currency symbol.
pub fn fmt_money(currency_symbol: &str, v: f64) -> String {
    let abs_rounded = v.abs().round() as i64;
    let digits = abs_rounded.to_string();
    let mut with_commas = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let formatted: String = with_commas.chars().rev().collect();
    let sym = if currency_symbol.is_empty() {
        "$"
    } else {
        currency_symbol
    };
    let sign = if v < -0.5 { "-" } else { "" };
    format!("{sign}{sym}{formatted}")
}

/// Multiplier for sensible currency-scaled default examples & quick-fill chips.
/// For high-unit currencies like KES/TZS/UGX/NGN/RWF, scale = 100.0 (e.g. Ksh 1,200,000);
/// for USD/EUR/GBP/etc., scale = 1.0 (e.g. $12,000).
fn currency_scale(currency_code: &str) -> f64 {
    match currency_code.trim().to_uppercase().as_str() {
        "KES" | "KSH" | "ZAR" | "EGP" | "MAD" | "INR" | "PHP" | "MXN" => 100.0,
        "NGN" | "TZS" | "UGX" | "RWF" | "XOF" | "XAF" | "JPY" | "KRW" => 1000.0,
        _ => 1.0,
    }
}

fn ans_f64(ans: &HashMap<String, Value>, key: &str, fallback: f64) -> f64 {
    match ans.get(key) {
        None | Some(Value::Null) => fallback,
        Some(Value::Number(n)) => n
            .as_f64()
            .filter(|v| v.is_finite())
            .unwrap_or(fallback),
        Some(Value::String(s)) => s
            .trim()
            .replace(',', "")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .unwrap_or(fallback),
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        _ => fallback,
    }
}

fn ans_str<'a>(ans: &'a HashMap<String, Value>, key: &str, fallback: &'a str) -> &'a str {
    match ans.get(key) {
        Some(Value::String(s)) if !s.is_empty() => s.as_str(),
        _ => fallback,
    }
}

fn ans_bool(ans: &HashMap<String, Value>, key: &str, fallback: bool) -> bool {
    match ans.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "yes" | "true" | "1" => true,
            "no" | "false" | "0" => false,
            _ => fallback,
        },
        Some(Value::Number(n)) => n.as_i64().map(|i| i != 0).unwrap_or(fallback),
        _ => fallback,
    }
}

// ─── Financial Math Utilities ─────────────────────────────────────────────────

/// Standard reducing-balance amortizing monthly payment (PMT).
pub fn amortizing_monthly_payment(principal: f64, annual_rate_pct: f64, months: i32) -> f64 {
    if !principal.is_finite() || principal <= 0.0 || months <= 0 {
        return 0.0;
    }
    if !annual_rate_pct.is_finite() || annual_rate_pct <= 0.0 {
        return round2(principal / months as f64);
    }
    let r = (annual_rate_pct / 100.0) / 12.0;
    let pow_val = (1.0 + r).powi(months);
    if !pow_val.is_finite() || pow_val <= 1.0 {
        return round2(principal / months as f64);
    }
    round2(principal * (r * pow_val) / (pow_val - 1.0))
}

/// Inverse PMT: maximum principal supported by `monthly_payment` at `annual_rate_pct`% over `months`.
pub fn max_amortizing_principal(monthly_payment: f64, annual_rate_pct: f64, months: i32) -> f64 {
    if !monthly_payment.is_finite() || monthly_payment <= 0.0 || months <= 0 {
        return 0.0;
    }
    if !annual_rate_pct.is_finite() || annual_rate_pct <= 0.0 {
        return round2(monthly_payment * months as f64);
    }
    let r = (annual_rate_pct / 100.0) / 12.0;
    let pow_val = (1.0 + r).powi(months);
    if !pow_val.is_finite() || pow_val <= 1.0 {
        return round2(monthly_payment * months as f64);
    }
    round2(monthly_payment * (pow_val - 1.0) / (r * pow_val))
}

/// Flat-rate monthly payment where `monthly_rate_pct` is charged on original principal each month.
pub fn flat_rate_monthly_payment(principal: f64, monthly_rate_pct: f64, months: i32) -> f64 {
    if !principal.is_finite() || principal <= 0.0 || months <= 0 {
        return 0.0;
    }
    let rate = monthly_rate_pct.max(0.0) / 100.0;
    let total_interest = principal * rate * months as f64;
    round2((principal + total_interest) / months as f64)
}

/// Computes (coefficient of variation 0..1, recent-vs-early trend %).
pub fn series_stats(monthly: &[f64]) -> (f64, f64) {
    let non_zero: Vec<f64> = monthly.iter().copied().filter(|&v| v > 0.0).collect();
    if non_zero.len() < 2 {
        return (0.15, 0.0);
    }
    let mean = non_zero.iter().sum::<f64>() / non_zero.len() as f64;
    if mean <= 0.0 {
        return (0.25, 0.0);
    }
    let variance = non_zero
        .iter()
        .map(|v| {
            let d = v - mean;
            d * d
        })
        .sum::<f64>()
        / non_zero.len() as f64;
    let cv = (variance.sqrt() / mean).clamp(0.0, 1.0);

    let half = non_zero.len() / 2;
    let early = non_zero[..half].iter().sum::<f64>() / half as f64;
    let recent = non_zero[half..].iter().sum::<f64>() / (non_zero.len() - half) as f64;
    let trend = if early > 0.0 {
        ((recent - early) / early * 100.0).clamp(-80.0, 150.0)
    } else {
        0.0
    };
    (round2(cv), round2(trend))
}

// ─── Live Financial Baseline Snapshot ─────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseCategoryAvg {
    pub category: String,
    pub monthly_avg: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialSnapshot {
    pub is_business: bool,
    pub profile_name: String,
    pub currency_code: String,
    pub currency_symbol: String,
    pub months_analyzed: i32,

    /// Average monthly income / net revenue (major currency units).
    pub monthly_income: f64,
    /// Average monthly operating expenses + COGS (major currency units).
    pub monthly_expenses: f64,
    /// Estimated monthly debt servicing across active unpaid payables.
    pub existing_monthly_debt: f64,
    /// Total unpaid payable balance right now.
    pub total_outstanding_debt: f64,
    /// Liquid cash available today (Cash + M-Pesa + Bank).
    pub liquid_cash: f64,

    /// Auto-detected monthly rent spend.
    pub detected_rent: f64,
    /// Auto-detected monthly discretionary / flexible spend.
    pub detected_discretionary: f64,
    /// Auto-detected monthly transport / fuel spend.
    pub detected_transport: f64,

    /// Active workspace team count & payroll estimates.
    pub employee_count: i32,
    pub avg_employee_pay: f64,
    pub monthly_payroll: f64,

    /// Estimated business gross margin (0.10..0.90), defaulting to 0.35.
    pub gross_margin: f64,
    /// Income volatility across analyzed months (0 = steady, >=0.5 = erratic).
    pub income_volatility: f64,
    /// Recent vs earlier income growth percentage.
    pub income_trend_pct: f64,
    /// Top monthly average spending categories, descending.
    pub top_expense_categories: Vec<ExpenseCategoryAvg>,

    // Derived metrics (kept synchronized via `finalize()`).
    pub has_reliable_history: bool,
    pub net_monthly_cash_flow: f64,
    pub total_monthly_outflow: f64,
    pub current_runway_months: f64,
    pub savings_rate: f64,
    pub current_dti: f64,
}

impl Default for FinancialSnapshot {
    fn default() -> Self {
        let mut s = Self {
            is_business: true,
            profile_name: "Bizzy Workspace".to_string(),
            currency_code: "USD".to_string(),
            currency_symbol: "$".to_string(),
            months_analyzed: 0,
            monthly_income: 0.0,
            monthly_expenses: 0.0,
            existing_monthly_debt: 0.0,
            total_outstanding_debt: 0.0,
            liquid_cash: 0.0,
            detected_rent: 0.0,
            detected_discretionary: 0.0,
            detected_transport: 0.0,
            employee_count: 0,
            avg_employee_pay: 0.0,
            monthly_payroll: 0.0,
            gross_margin: 0.35,
            income_volatility: 0.15,
            income_trend_pct: 0.0,
            top_expense_categories: Vec::new(),
            has_reliable_history: false,
            net_monthly_cash_flow: 0.0,
            total_monthly_outflow: 0.0,
            current_runway_months: 0.0,
            savings_rate: 0.0,
            current_dti: 0.0,
        };
        s.finalize();
        s
    }
}

impl FinancialSnapshot {
    pub fn finalize(&mut self) {
        self.monthly_income = round2(self.monthly_income);
        self.monthly_expenses = round2(self.monthly_expenses);
        self.existing_monthly_debt = round2(self.existing_monthly_debt);
        self.total_outstanding_debt = round2(self.total_outstanding_debt);
        self.liquid_cash = round2(self.liquid_cash);
        self.detected_rent = round2(self.detected_rent);
        self.detected_discretionary = round2(self.detected_discretionary);
        self.detected_transport = round2(self.detected_transport);
        self.avg_employee_pay = round2(self.avg_employee_pay);
        self.monthly_payroll = round2(self.monthly_payroll);
        self.gross_margin = round2(self.gross_margin.clamp(0.10, 0.90));

        self.has_reliable_history =
            self.months_analyzed >= 1 && (self.monthly_income > 0.0 || self.monthly_expenses > 0.0);
        self.total_monthly_outflow = round2(self.monthly_expenses + self.existing_monthly_debt);
        self.net_monthly_cash_flow =
            round2(self.monthly_income - self.monthly_expenses - self.existing_monthly_debt);
        self.current_runway_months = if self.total_monthly_outflow <= 0.0 {
            if self.liquid_cash > 0.0 { 12.0 } else { 0.0 }
        } else {
            round2(self.liquid_cash.max(0.0) / self.total_monthly_outflow)
        };
        self.savings_rate = if self.monthly_income > 0.0 {
            round2((self.net_monthly_cash_flow / self.monthly_income).clamp(-1.0, 1.0))
        } else {
            0.0
        };
        self.current_dti = if self.monthly_income > 0.0 {
            round2((self.existing_monthly_debt / self.monthly_income).clamp(0.0, 2.0))
        } else {
            0.0
        };
    }

    pub fn with_overrides(
        &self,
        monthly_income: Option<f64>,
        monthly_expenses: Option<f64>,
        liquid_cash: Option<f64>,
        existing_monthly_debt: Option<f64>,
    ) -> Self {
        let mut next = self.clone();
        if let Some(v) = monthly_income {
            next.monthly_income = v;
        }
        if let Some(v) = monthly_expenses {
            next.monthly_expenses = v;
        }
        if let Some(v) = liquid_cash {
            next.liquid_cash = v;
        }
        if let Some(v) = existing_monthly_debt {
            next.existing_monthly_debt = v;
        }
        next.finalize();
        // Keep `has_reliable_history` reflecting whether real DB history was present,
        // while derived metrics use the overridden baseline values.
        next.has_reliable_history = self.has_reliable_history;
        next
    }

    pub fn fmt(&self, v: f64) -> String {
        fmt_money(&self.currency_symbol, v)
    }

    fn scale(&self) -> f64 {
        currency_scale(&self.currency_code)
    }
}

/// Applies any baseline overrides entered by the user during sparse-history onboarding.
pub fn effective_snapshot(
    raw: &FinancialSnapshot,
    answers: &HashMap<String, Value>,
) -> FinancialSnapshot {
    if !answers.contains_key("baseline_income")
        && !answers.contains_key("baseline_expenses")
        && !answers.contains_key("baseline_cash")
    {
        return raw.clone();
    }
    raw.with_overrides(
        answers
            .contains_key("baseline_income")
            .then(|| ans_f64(answers, "baseline_income", raw.monthly_income)),
        answers
            .contains_key("baseline_expenses")
            .then(|| ans_f64(answers, "baseline_expenses", raw.monthly_expenses)),
        answers
            .contains_key("baseline_cash")
            .then(|| ans_f64(answers, "baseline_cash", raw.liquid_cash)),
        None,
    )
}

// ─── Dynamic Decision Pathway Graph ───────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimPathwayId {
    CarLoan,
    WorkspaceUpgrade,
    HireStaff,
    BusinessLoan,
    HomeUpgrade,
    GoalPlanner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimAudience {
    Personal,
    Business,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimInputKind {
    Choice,
    Money,
    Number,
    Percent,
    Months,
    Toggle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimPathwayMeta {
    pub id: SimPathwayId,
    pub title: String,
    pub subtitle: String,
    pub tag: String,
    pub audience: SimAudience,
    pub icon_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimChoiceOption {
    pub value: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
}

/// Fully resolved question sent to the client for the current branch state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedQuestion {
    pub id: String,
    pub stage: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub kind: SimInputKind,
    pub options: Vec<SimChoiceOption>,
    pub default_value: Value,
    pub quick_numbers: Vec<f64>,
    pub suffix: Option<String>,
    pub allow_zero: bool,
}

pub fn all_pathways() -> Vec<SimPathwayMeta> {
    vec![
        SimPathwayMeta {
            id: SimPathwayId::WorkspaceUpgrade,
            title: "Office / Workspace Upgrade".to_string(),
            subtitle: "Test bigger premises, new rent, deposit, team size, payroll growth & expected sales lift.".to_string(),
            tag: "Expansion".to_string(),
            audience: SimAudience::Business,
            icon_key: "office".to_string(),
        },
        SimPathwayMeta {
            id: SimPathwayId::CarLoan,
            title: "Car / Vehicle Loan".to_string(),
            subtitle: "Check if your cash flow supports a vehicle loan, deposit, fuel & insurance — or commercial fleet ROI.".to_string(),
            tag: "Loan & Asset".to_string(),
            audience: SimAudience::Both,
            icon_key: "car".to_string(),
        },
        SimPathwayMeta {
            id: SimPathwayId::HireStaff,
            title: "Hiring New Staff".to_string(),
            subtitle: "Model salaries, payroll overhead, onboarding cost & break-even sales per new employee.".to_string(),
            tag: "Team & Payroll".to_string(),
            audience: SimAudience::Business,
            icon_key: "team".to_string(),
        },
        SimPathwayMeta {
            id: SimPathwayId::BusinessLoan,
            title: "Business Loan / Equipment".to_string(),
            subtitle: "Evaluate reducing-balance vs flat loans, DSCR coverage, payback period & downturn survival.".to_string(),
            tag: "Financing".to_string(),
            audience: SimAudience::Business,
            icon_key: "loan".to_string(),
        },
        SimPathwayMeta {
            id: SimPathwayId::GoalPlanner,
            title: "Emergency Fund / Big Goal".to_string(),
            subtitle: "Plan a 3–12 month safety net, save for a milestone, or accelerate debt payoff.".to_string(),
            tag: "Savings & Debt".to_string(),
            audience: SimAudience::Both,
            icon_key: "goal".to_string(),
        },
        SimPathwayMeta {
            id: SimPathwayId::HomeUpgrade,
            title: "Mortgage / Home Upgrade".to_string(),
            subtitle: "Compare buying on mortgage vs upgrading rent, emergency runway & co-borrower income.".to_string(),
            tag: "Housing".to_string(),
            audience: SimAudience::Personal,
            icon_key: "home".to_string(),
        },
    ]
}

pub fn pathway_meta(id: SimPathwayId) -> SimPathwayMeta {
    all_pathways()
        .into_iter()
        .find(|p| p.id == id)
        .expect("all SimPathwayId variants exist in all_pathways()")
}

fn opt(value: &str, label: &str, subtitle: Option<&str>, badge: Option<&str>) -> SimChoiceOption {
    SimChoiceOption {
        value: value.to_string(),
        label: label.to_string(),
        subtitle: subtitle.map(ToString::to_string),
        badge: badge.map(ToString::to_string),
    }
}

/// Returns the live, ordered list of active questions for `pathway_id` given
/// the workspace's `raw_snap` and the user's `answers` so far.
pub fn active_questions(
    pathway_id: SimPathwayId,
    raw_snap: &FinancialSnapshot,
    answers: &HashMap<String, Value>,
) -> Vec<ResolvedQuestion> {
    let mut qs = Vec::new();
    let eff = effective_snapshot(raw_snap, answers);
    let sc = raw_snap.scale();

    // 0. Automatic sparse-history baseline questions when DB has no/limited income records
    if !raw_snap.has_reliable_history || raw_snap.monthly_income <= 0.0 {
        qs.push(ResolvedQuestion {
            id: "baseline_income".to_string(),
            stage: "Financial Baseline".to_string(),
            title: if raw_snap.is_business {
                "What is your average monthly revenue?".to_string()
            } else {
                "What is your average monthly take-home income?".to_string()
            },
            subtitle: Some(format!(
                "We found limited transaction history ({} mo). Enter your typical monthly inflow so we can model accurately.",
                raw_snap.months_analyzed
            )),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(if raw_snap.monthly_income > 0.0 {
                raw_snap.monthly_income
            } else {
                0.0
            }),
            quick_numbers: vec![1500.0 * sc, 3500.0 * sc, 7500.0 * sc, 15000.0 * sc],
            suffix: None,
            allow_zero: false,
        });
        qs.push(ResolvedQuestion {
            id: "baseline_expenses".to_string(),
            stage: "Financial Baseline".to_string(),
            title: if raw_snap.is_business {
                "What are your typical monthly business costs?".to_string()
            } else {
                "What are your typical monthly living expenses?".to_string()
            },
            subtitle: Some(if raw_snap.is_business {
                "Include stock/COGS, rent, salaries, utilities and routine expenses.".to_string()
            } else {
                "Include rent, food, transport, utilities and everyday bills.".to_string()
            }),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(if raw_snap.monthly_expenses > 0.0 {
                raw_snap.monthly_expenses
            } else {
                0.0
            }),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
        qs.push(ResolvedQuestion {
            id: "baseline_cash".to_string(),
            stage: "Financial Baseline".to_string(),
            title: "How much liquid cash / reserves do you have today?".to_string(),
            subtitle: Some(
                "Cash, M-Pesa, bank or money-market balances available right now.".to_string(),
            ),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(raw_snap.liquid_cash.max(0.0)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }

    match pathway_id {
        SimPathwayId::CarLoan => build_car_loan_questions(&eff, answers, sc, &mut qs),
        SimPathwayId::WorkspaceUpgrade => build_workspace_questions(&eff, answers, sc, &mut qs),
        SimPathwayId::HireStaff => build_hire_staff_questions(&eff, answers, sc, &mut qs),
        SimPathwayId::BusinessLoan => build_business_loan_questions(&eff, answers, sc, &mut qs),
        SimPathwayId::HomeUpgrade => build_home_upgrade_questions(&eff, answers, sc, &mut qs),
        SimPathwayId::GoalPlanner => build_goal_planner_questions(&eff, answers, sc, &mut qs),
    }

    qs
}

fn build_car_loan_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let funding = ans_str(a, "car_funding", "loan");
    let price = ans_f64(a, "car_price", 0.0);
    let purpose = ans_str(a, "car_purpose", "personal");
    let driver_mode = ans_str(a, "car_driver_mode", "self");

    out.push(ResolvedQuestion {
        id: "car_funding".to_string(),
        stage: "Acquisition Plan".to_string(),
        title: "How do you plan to pay for the vehicle?".to_string(),
        subtitle: Some("This shapes your financing terms and upfront cash impact.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "loan",
                "Asset finance / Car loan",
                Some("Pay a deposit now and clear the balance in monthly instalments."),
                Some("Most common"),
            ),
            opt(
                "cash",
                "Buy outright with cash",
                Some("Zero interest cost, higher immediate impact on cash reserves."),
                None,
            ),
        ],
        default_value: json!("loan"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "car_price".to_string(),
        stage: "Acquisition Plan".to_string(),
        title: "What is the total purchase price of the vehicle?".to_string(),
        subtitle: Some("Include duty, registration and initial comprehensive cover.".to_string()),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2(12000.0 * sc)),
        quick_numbers: vec![8000.0 * sc, 12000.0 * sc, 18000.0 * sc, 25000.0 * sc],
        suffix: None,
        allow_zero: false,
    });

    if funding == "loan" {
        let rec_dep = round2(price * 0.2);
        let quick_dep = if price > 0.0 {
            vec![
                round2(price * 0.1),
                round2(price * 0.2),
                round2(price * 0.3),
                round2(price * 0.5),
            ]
        } else {
            vec![]
        };
        out.push(ResolvedQuestion {
            id: "car_deposit".to_string(),
            stage: "Financing Terms".to_string(),
            title: "How much deposit will you put down?".to_string(),
            subtitle: Some(format!(
                "Most lenders ask for 15–25% ({}). Your available liquid cash is {}.",
                s.fmt(rec_dep),
                s.fmt(s.liquid_cash)
            )),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(rec_dep),
            quick_numbers: quick_dep,
            suffix: None,
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "car_rate".to_string(),
            stage: "Financing Terms".to_string(),
            title: "What is the loan interest rate (% per year)?".to_string(),
            subtitle: Some("Typical bank / SACCO asset finance ranges from 10% to 19% p.a.".to_string()),
            kind: SimInputKind::Percent,
            options: vec![],
            default_value: json!(15.0),
            quick_numbers: vec![10.0, 14.0, 16.0, 18.0],
            suffix: Some("% p.a.".to_string()),
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "car_term".to_string(),
            stage: "Financing Terms".to_string(),
            title: "How many months will you repay the loan?".to_string(),
            subtitle: Some("Longer terms lower monthly instalments but increase total interest.".to_string()),
            kind: SimInputKind::Months,
            options: vec![],
            default_value: json!(48.0),
            quick_numbers: vec![24.0, 36.0, 48.0, 60.0],
            suffix: Some("months".to_string()),
            allow_zero: false,
        });
    }

    out.push(ResolvedQuestion {
        id: "car_purpose".to_string(),
        stage: "Usage & Cash Flow".to_string(),
        title: "Will the vehicle generate income or is it for personal / internal commute?".to_string(),
        subtitle: Some("Income-generating vehicles (delivery, fleet, ride-hailing) unlock revenue modeling.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "personal",
                "Personal & internal operations",
                Some("Pure expense offset only by transport/delivery costs you stop paying."),
                None,
            ),
            opt(
                "income",
                "Income-generating (commercial)",
                Some("Ride-hailing, courier deliveries, logistics or fleet hire."),
                Some("ROI branch"),
            ),
            opt(
                "hybrid",
                "Hybrid (operations + side income)",
                Some("Use internally and earn part-time commercial revenue."),
                None,
            ),
        ],
        default_value: json!("personal"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if purpose != "personal" {
        let default_inc = if purpose == "hybrid" {
            round2(250.0 * sc)
        } else {
            round2(900.0 * sc)
        };
        out.push(ResolvedQuestion {
            id: "car_income".to_string(),
            stage: "Commercial Revenue".to_string(),
            title: if purpose == "hybrid" {
                "How much extra monthly side-income do you realistically expect?".to_string()
            } else {
                "What monthly gross revenue do you expect the vehicle to earn?".to_string()
            },
            subtitle: Some("Use conservative numbers — our stress test also checks a -20% slow month.".to_string()),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(default_inc),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });

        out.push(ResolvedQuestion {
            id: "car_driver_mode".to_string(),
            stage: "Commercial Revenue".to_string(),
            title: "Will you drive it yourself or pay a driver / platform commission?".to_string(),
            subtitle: Some("Driver wages and platform commissions significantly reduce net take-home.".to_string()),
            kind: SimInputKind::Choice,
            options: vec![
                opt(
                    "self",
                    "Self-driven (no extra driver wage)",
                    Some("Only fuel, insurance and maintenance apply."),
                    None,
                ),
                opt(
                    "driver",
                    "Hired driver / platform commission",
                    Some("We will deduct monthly driver pay or app fees."),
                    None,
                ),
            ],
            default_value: json!("self"),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });

        if driver_mode == "driver" {
            let car_inc = ans_f64(a, "car_income", default_inc);
            out.push(ResolvedQuestion {
                id: "car_driver_cost".to_string(),
                stage: "Commercial Revenue".to_string(),
                title: "Estimated monthly driver pay & platform fees?".to_string(),
                subtitle: Some("Combine fixed driver salary + app commission (e.g. 18–25% of gross).".to_string()),
                kind: SimInputKind::Money,
                options: vec![],
                default_value: json!(round2(car_inc * 0.25)),
                quick_numbers: vec![],
                suffix: None,
                allow_zero: true,
            });
        }
    }

    let ins = round2((price * 0.045) / 12.0);
    let fuel = if purpose == "income" {
        250.0 * sc
    } else {
        120.0 * sc
    };
    let default_running = round2(ins + fuel + 40.0 * sc);
    out.push(ResolvedQuestion {
        id: "car_running".to_string(),
        stage: "Operating Costs".to_string(),
        title: "Monthly fuel, insurance & maintenance budget?".to_string(),
        subtitle: Some(format!(
            "Comprehensive cover alone is ~{}/mo (~4.5% p.a.), plus fuel & servicing.",
            s.fmt(ins)
        )),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(default_running),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "car_transport_offset".to_string(),
        stage: "Operating Costs".to_string(),
        title: "How much current monthly transport spend will this vehicle replace?".to_string(),
        subtitle: Some(if s.detected_transport > 0.0 {
            format!(
                "Detected ~{}/mo in Transport/Fuel from your records — adjust if needed.",
                s.fmt(s.detected_transport)
            )
        } else {
            "E.g. third-party courier, ride-hailing or commuting fares you will no longer spend.".to_string()
        }),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(s.detected_transport),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });
}

fn build_workspace_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let cur_rent = ans_f64(a, "ws_current_rent", s.detected_rent);
    let new_rent = ans_f64(a, "ws_new_rent", 0.0);
    let upfront = ans_f64(a, "ws_upfront", round2(new_rent * 3.0));
    let funding = ans_str(
        a,
        "ws_funding",
        if s.liquid_cash >= upfront * 1.2 {
            "cash"
        } else {
            "loan"
        },
    );
    let emp_count = ans_f64(a, "ws_emp_count", s.employee_count as f64);
    let cur_avg_pay = ans_f64(a, "ws_emp_avg_pay", s.avg_employee_pay);
    let hire_more = ans_bool(a, "ws_hire_more", false);
    let lift_mode = ans_str(a, "ws_revenue_lift", "none");

    out.push(ResolvedQuestion {
        id: "ws_current_rent".to_string(),
        stage: "Current Overhead".to_string(),
        title: "How much do you currently pay in monthly rent?".to_string(),
        subtitle: Some(if s.detected_rent > 0.0 {
            format!(
                "Auto-detected ~{}/mo under Rent from your expense records.",
                s.fmt(s.detected_rent)
            )
        } else {
            "Enter 0 if you currently operate from home or rent-free.".to_string()
        }),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(s.detected_rent),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    let quick_new_rent = if cur_rent <= 0.0 {
        vec![300.0 * sc, 600.0 * sc, 1000.0 * sc, 1500.0 * sc]
    } else {
        vec![
            round2(cur_rent * 1.3),
            round2(cur_rent * 1.5),
            round2(cur_rent * 2.0),
            round2(cur_rent * 2.5),
        ]
    };
    out.push(ResolvedQuestion {
        id: "ws_new_rent".to_string(),
        stage: "New Workspace".to_string(),
        title: "What is the monthly rent for the bigger workspace?".to_string(),
        subtitle: Some(if cur_rent > 0.0 {
            format!(
                "Current rent is {}/mo — we will calculate the exact monthly rent jump.",
                s.fmt(cur_rent)
            )
        } else {
            "Include service charge if billed alongside base rent.".to_string()
        }),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(if cur_rent > 0.0 {
            round2(cur_rent * 1.5)
        } else {
            round2(600.0 * sc)
        }),
        quick_numbers: quick_new_rent,
        suffix: None,
        allow_zero: false,
    });

    out.push(ResolvedQuestion {
        id: "ws_upfront".to_string(),
        stage: "Move-In & Fit-Out".to_string(),
        title: "Total upfront deposit, renovation & moving cost?".to_string(),
        subtitle: Some(format!(
            "Typically 2–3 months security deposit ({}) plus partitions, furniture & branding.",
            s.fmt(new_rent * 2.0)
        )),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2(new_rent * 3.0)),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "ws_funding".to_string(),
        stage: "Move-In & Fit-Out".to_string(),
        title: "How will you fund the deposit & fit-out?".to_string(),
        subtitle: Some(format!(
            "Available business cash is {} vs {} upfront cost.",
            s.fmt(s.liquid_cash),
            s.fmt(upfront)
        )),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "cash",
                "Pay from cash reserves",
                Some("No new loan payments, lowers your immediate cash runway."),
                None,
            ),
            opt(
                "loan",
                "Finance with a business loan",
                Some("Preserves working capital while adding monthly debt instalments."),
                Some("Loan branch"),
            ),
        ],
        default_value: json!(if s.liquid_cash >= upfront * 1.2 {
            "cash"
        } else {
            "loan"
        }),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if funding == "loan" {
        out.push(ResolvedQuestion {
            id: "ws_loan_rate".to_string(),
            stage: "Fit-Out Loan".to_string(),
            title: "Expected annual interest rate on the fit-out loan?".to_string(),
            subtitle: None,
            kind: SimInputKind::Percent,
            options: vec![],
            default_value: json!(16.0),
            quick_numbers: vec![12.0, 15.0, 18.0, 22.0],
            suffix: Some("% p.a.".to_string()),
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "ws_loan_months".to_string(),
            stage: "Fit-Out Loan".to_string(),
            title: "Loan repayment period (months)?".to_string(),
            subtitle: None,
            kind: SimInputKind::Months,
            options: vec![],
            default_value: json!(24.0),
            quick_numbers: vec![12.0, 18.0, 24.0, 36.0],
            suffix: Some("months".to_string()),
            allow_zero: false,
        });
    }

    out.push(ResolvedQuestion {
        id: "ws_emp_count".to_string(),
        stage: "Team & Payroll".to_string(),
        title: "How many employees do you currently have?".to_string(),
        subtitle: Some(if s.employee_count > 0 {
            format!(
                "We detected {} active team account{} in your workspace.",
                s.employee_count,
                if s.employee_count == 1 { "" } else { "s" }
            )
        } else {
            "Helps calculate workspace cost per employee and fixed payroll ratio.".to_string()
        }),
        kind: SimInputKind::Number,
        options: vec![],
        default_value: json!(s.employee_count as f64),
        quick_numbers: vec![0.0, 2.0, 5.0, 10.0, 20.0],
        suffix: Some("staff".to_string()),
        allow_zero: true,
    });

    if emp_count > 0.0 {
        out.push(ResolvedQuestion {
            id: "ws_emp_avg_pay".to_string(),
            stage: "Team & Payroll".to_string(),
            title: "What is the average monthly pay per current employee?".to_string(),
            subtitle: Some(if s.avg_employee_pay > 0.0 {
                format!(
                    "Detected ~{}/mo average from your salary & payroll records.",
                    s.fmt(s.avg_employee_pay)
                )
            } else {
                "Used to check your total fixed commitment (rent + payroll) against revenue.".to_string()
            }),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(s.avg_employee_pay),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }

    out.push(ResolvedQuestion {
        id: "ws_hire_more".to_string(),
        stage: "Team Expansion".to_string(),
        title: "Will upgrading the workspace require hiring more staff?".to_string(),
        subtitle: Some("Bigger locations often need extra floor, reception or support staff.".to_string()),
        kind: SimInputKind::Toggle,
        options: vec![],
        default_value: json!(false),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if hire_more {
        let default_new_pay = if cur_avg_pay > 0.0 {
            cur_avg_pay
        } else if s.avg_employee_pay > 0.0 {
            s.avg_employee_pay
        } else {
            round2(250.0 * sc)
        };
        out.push(ResolvedQuestion {
            id: "ws_new_hires".to_string(),
            stage: "Team Expansion".to_string(),
            title: "How many additional employees will you hire?".to_string(),
            subtitle: None,
            kind: SimInputKind::Number,
            options: vec![],
            default_value: json!(2.0),
            quick_numbers: vec![1.0, 2.0, 3.0, 5.0],
            suffix: Some("hires".to_string()),
            allow_zero: false,
        });
        out.push(ResolvedQuestion {
            id: "ws_new_hire_pay".to_string(),
            stage: "Team Expansion".to_string(),
            title: "Expected average monthly salary per new hire?".to_string(),
            subtitle: Some("Include basic pay and any statutory payroll deductions.".to_string()),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(default_new_pay),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: false,
        });
    }

    out.push(ResolvedQuestion {
        id: "ws_utilities_delta".to_string(),
        stage: "Operating Costs".to_string(),
        title: "Extra monthly utilities, internet, security & cleaning?".to_string(),
        subtitle: Some("Bigger spaces generally increase electricity, water and upkeep bills.".to_string()),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2((new_rent - cur_rent).max(0.0) * 0.15)),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "ws_revenue_lift".to_string(),
        stage: "Growth Impact".to_string(),
        title: "Do you expect higher monthly revenue from the upgrade?".to_string(),
        subtitle: Some("Better foot traffic, larger capacity or enterprise credibility can grow sales.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "none",
                "No immediate revenue lift",
                Some("Treat as a pure fixed-cost upgrade (most conservative test)."),
                None,
            ),
            opt(
                "moderate",
                "Moderate growth (+15% revenue)",
                Some("Gradual customer/capacity increase after moving."),
                None,
            ),
            opt(
                "strong",
                "Strong growth (+30% revenue)",
                Some("High-traffic prime location or expanded service capacity."),
                None,
            ),
            opt(
                "custom",
                "Custom monthly revenue gain",
                Some("Enter your own expected extra monthly sales."),
                None,
            ),
        ],
        default_value: json!("none"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if lift_mode == "custom" {
        out.push(ResolvedQuestion {
            id: "ws_custom_lift".to_string(),
            stage: "Growth Impact".to_string(),
            title: "Expected extra monthly sales from the new workspace?".to_string(),
            subtitle: Some(format!(
                "We will apply your gross margin (~{}%) to estimate real profit gain.",
                (s.gross_margin * 100.0).round() as i32
            )),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(s.monthly_income * 0.2)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }

    if lift_mode != "none" {
        out.push(ResolvedQuestion {
            id: "ws_ramp_months".to_string(),
            stage: "Growth Impact".to_string(),
            title: "How many months before the extra revenue stabilizes?".to_string(),
            subtitle: Some("During ramp-up you pay full new rent while customers adjust.".to_string()),
            kind: SimInputKind::Months,
            options: vec![],
            default_value: json!(3.0),
            quick_numbers: vec![1.0, 2.0, 3.0, 6.0],
            suffix: Some("months".to_string()),
            allow_zero: true,
        });
    }
}

fn build_hire_staff_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let count = ans_f64(a, "hire_count", 1.0).max(1.0);
    let default_sal = if s.avg_employee_pay > 0.0 {
        s.avg_employee_pay
    } else {
        round2(250.0 * sc)
    };
    let salary = ans_f64(a, "hire_salary", default_sal);
    let role_type = ans_str(a, "hire_role_type", "revenue");

    out.push(ResolvedQuestion {
        id: "hire_count".to_string(),
        stage: "Hiring Plan".to_string(),
        title: "How many new employees do you plan to hire?".to_string(),
        subtitle: Some(if s.employee_count > 0 {
            format!(
                "You currently have {} active team member{} (detected payroll ~{}).",
                s.employee_count,
                if s.employee_count == 1 { "" } else { "s" },
                s.fmt(s.monthly_payroll)
            )
        } else {
            "Start small and stress-test your payroll commitment first.".to_string()
        }),
        kind: SimInputKind::Number,
        options: vec![],
        default_value: json!(1.0),
        quick_numbers: vec![1.0, 2.0, 3.0, 5.0],
        suffix: Some("hires".to_string()),
        allow_zero: false,
    });

    out.push(ResolvedQuestion {
        id: "hire_salary".to_string(),
        stage: "Compensation".to_string(),
        title: "Average monthly gross pay per new hire?".to_string(),
        subtitle: Some(if s.avg_employee_pay > 0.0 {
            format!("Your existing team averages {}/mo.", s.fmt(s.avg_employee_pay))
        } else {
            "Enter the total monthly gross salary before taxes/deductions.".to_string()
        }),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(default_sal),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: false,
    });

    out.push(ResolvedQuestion {
        id: "hire_overhead_pct".to_string(),
        stage: "Compensation".to_string(),
        title: "Employer statutory & benefits overhead (%)?".to_string(),
        subtitle: Some("Employer payroll taxes, pension match, medical or allowances (typically 5–12%).".to_string()),
        kind: SimInputKind::Percent,
        options: vec![],
        default_value: json!(7.5),
        quick_numbers: vec![0.0, 5.0, 7.5, 12.0],
        suffix: Some("%".to_string()),
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "hire_role_type".to_string(),
        stage: "Role Impact".to_string(),
        title: "What type of role are you hiring for?".to_string(),
        subtitle: Some("Revenue-generating roles unlock ROI & break-even timelines.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "revenue",
                "Revenue-generating role",
                Some("Sales rep, technician, stylist, courier or billable staff."),
                Some("ROI branch"),
            ),
            opt(
                "support",
                "Operations / Admin / Support",
                Some("Cashier, receptionist, storekeeper, cleaner or manager."),
                None,
            ),
        ],
        default_value: json!("revenue"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if role_type == "revenue" {
        out.push(ResolvedQuestion {
            id: "hire_expected_rev".to_string(),
            stage: "Revenue Output".to_string(),
            title: "Expected monthly sales generated per new hire?".to_string(),
            subtitle: Some("Once fully trained, how much incremental revenue will each hire bring in?".to_string()),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(salary * 4.0)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "hire_gross_margin".to_string(),
            stage: "Revenue Output".to_string(),
            title: "Gross profit margin on those sales (%)?".to_string(),
            subtitle: Some(format!(
                "Estimated from your product catalog: ~{}%.",
                (s.gross_margin * 100.0).round() as i32
            )),
            kind: SimInputKind::Percent,
            options: vec![],
            default_value: json!(round2(s.gross_margin * 100.0)),
            quick_numbers: vec![20.0, 35.0, 50.0, 75.0],
            suffix: Some("%".to_string()),
            allow_zero: false,
        });
        out.push(ResolvedQuestion {
            id: "hire_ramp_months".to_string(),
            stage: "Revenue Output".to_string(),
            title: "Months needed to train & reach full output?".to_string(),
            subtitle: Some("You pay full salary during onboarding before revenue catches up.".to_string()),
            kind: SimInputKind::Months,
            options: vec![],
            default_value: json!(2.0),
            quick_numbers: vec![1.0, 2.0, 3.0, 6.0],
            suffix: Some("months".to_string()),
            allow_zero: true,
        });
    }

    out.push(ResolvedQuestion {
        id: "hire_onboarding".to_string(),
        stage: "Upfront Cost".to_string(),
        title: "One-time hiring, uniform & equipment cost?".to_string(),
        subtitle: Some("Tools, desk, laptop, training or recruitment costs across all new hires.".to_string()),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2(count * 100.0 * sc)),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });
}

fn build_business_loan_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let purpose = ans_str(a, "bl_purpose", "equipment");
    let total_need = ans_f64(a, "bl_total_need", round2(5000.0 * sc));
    let structure = ans_str(a, "bl_structure", "reducing");
    let return_default = if purpose == "bridge" { "none" } else { "profit" };
    let return_type = ans_str(a, "bl_return_type", return_default);

    out.push(ResolvedQuestion {
        id: "bl_purpose".to_string(),
        stage: "Loan Purpose".to_string(),
        title: "What is this financing for?".to_string(),
        subtitle: None,
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "equipment",
                "Machinery / Equipment / Vehicle",
                Some("Long-term productive asset to expand output or reduce costs."),
                None,
            ),
            opt(
                "stock",
                "Bulk Stock / Working Capital",
                Some("Increase inventory turnover or capture supplier discounts."),
                None,
            ),
            opt(
                "expansion",
                "New Branch / Business Expansion",
                Some("Open a second location or launch a new product line."),
                None,
            ),
            opt(
                "bridge",
                "Cash Flow Bridge / Emergency",
                Some("Cover temporary shortfalls without immediate extra revenue."),
                None,
            ),
        ],
        default_value: json!("equipment"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "bl_total_need".to_string(),
        stage: "Financing Size".to_string(),
        title: "Total project / purchase amount needed?".to_string(),
        subtitle: None,
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2(5000.0 * sc)),
        quick_numbers: vec![2500.0 * sc, 5000.0 * sc, 10000.0 * sc, 25000.0 * sc],
        suffix: None,
        allow_zero: false,
    });

    out.push(ResolvedQuestion {
        id: "bl_own_cash".to_string(),
        stage: "Financing Size".to_string(),
        title: "How much of your own business cash will you contribute?".to_string(),
        subtitle: Some(format!("Available liquid business cash: {}.", s.fmt(s.liquid_cash))),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(round2(total_need * 0.15)),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "bl_structure".to_string(),
        stage: "Loan Terms".to_string(),
        title: "What type of interest structure does the lender use?".to_string(),
        subtitle: Some("Flat-rate digital loans cost nearly 2x more than reducing-balance loans at the same headline rate.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "reducing",
                "Reducing balance (Bank / SACCO)",
                Some("Annual interest % charged on the remaining principal."),
                Some("Lower cost"),
            ),
            opt(
                "flat",
                "Flat monthly rate (Digital / Microfinance)",
                Some("Fixed monthly % charged on the original borrowed amount."),
                None,
            ),
        ],
        default_value: json!("reducing"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    let is_flat = structure == "flat";
    out.push(ResolvedQuestion {
        id: "bl_rate".to_string(),
        stage: "Loan Terms".to_string(),
        title: if is_flat {
            "Monthly flat interest rate (% per month)?".to_string()
        } else {
            "Annual interest rate (% per year)?".to_string()
        },
        subtitle: None,
        kind: SimInputKind::Percent,
        options: vec![],
        default_value: json!(if is_flat { 3.5 } else { 16.0 }),
        quick_numbers: if is_flat {
            vec![2.0, 3.5, 5.0, 7.5]
        } else {
            vec![12.0, 15.0, 18.0, 22.0]
        },
        suffix: Some(if is_flat {
            "% / mo".to_string()
        } else {
            "% p.a.".to_string()
        }),
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "bl_months".to_string(),
        stage: "Loan Terms".to_string(),
        title: "Loan repayment duration (months)?".to_string(),
        subtitle: None,
        kind: SimInputKind::Months,
        options: vec![],
        default_value: json!(if is_flat { 6.0 } else { 24.0 }),
        quick_numbers: if is_flat {
            vec![3.0, 6.0, 9.0, 12.0]
        } else {
            vec![12.0, 24.0, 36.0, 48.0]
        },
        suffix: Some("months".to_string()),
        allow_zero: false,
    });

    out.push(ResolvedQuestion {
        id: "bl_return_type".to_string(),
        stage: "Expected Return".to_string(),
        title: "How will this investment improve your monthly cash flow?".to_string(),
        subtitle: None,
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "profit",
                "Generate extra monthly net profit",
                Some("New sales or capacity after direct product/operating costs."),
                None,
            ),
            opt(
                "savings",
                "Cut monthly operating expenses",
                Some("Lower production, outsourcing, transport or energy costs."),
                None,
            ),
            opt(
                "none",
                "No direct monthly return yet",
                Some("Must be covered entirely by your current operating profit."),
                None,
            ),
        ],
        default_value: json!(return_default),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if return_type != "none" {
        out.push(ResolvedQuestion {
            id: "bl_monthly_benefit".to_string(),
            stage: "Expected Return".to_string(),
            title: if return_type == "savings" {
                "Estimated monthly cost savings?".to_string()
            } else {
                "Estimated extra monthly net profit (after direct costs)?".to_string()
            },
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(total_need * 0.08)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "bl_ramp_months".to_string(),
            stage: "Expected Return".to_string(),
            title: "Months before the investment starts paying back?".to_string(),
            subtitle: Some("Installation, licensing, delivery or ramp-up delay.".to_string()),
            kind: SimInputKind::Months,
            options: vec![],
            default_value: json!(2.0),
            quick_numbers: vec![0.0, 1.0, 2.0, 3.0, 6.0],
            suffix: Some("months".to_string()),
            allow_zero: true,
        });
    }
}

fn build_home_upgrade_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let mode = ans_str(a, "home_mode", "mortgage");
    let cur_rent = ans_f64(a, "home_current_rent", s.detected_rent);
    let price = ans_f64(a, "home_price", round2(65000.0 * sc));
    let new_rent = ans_f64(a, "home_new_rent", 0.0);
    let co_income = ans_bool(a, "home_co_income", false);

    out.push(ResolvedQuestion {
        id: "home_mode".to_string(),
        stage: "Housing Goal".to_string(),
        title: "Are you buying a property or upgrading your rental?".to_string(),
        subtitle: Some("Each option follows its own cost structure and affordability rules.".to_string()),
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "mortgage",
                "Buy with a mortgage",
                Some("Down payment, closing fees, long-term mortgage & maintenance."),
                None,
            ),
            opt(
                "rent",
                "Move to a bigger rental",
                Some("Higher monthly rent, security deposit & moving costs."),
                None,
            ),
        ],
        default_value: json!("mortgage"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    out.push(ResolvedQuestion {
        id: "home_current_rent".to_string(),
        stage: "Current Housing".to_string(),
        title: "How much rent do you currently pay per month?".to_string(),
        subtitle: Some(if s.detected_rent > 0.0 {
            format!(
                "Detected ~{}/mo in Rent from your records.",
                s.fmt(s.detected_rent)
            )
        } else {
            "This rent will be freed up once you move (enter 0 if living rent-free).".to_string()
        }),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(s.detected_rent),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if mode == "mortgage" {
        out.push(ResolvedQuestion {
            id: "home_price".to_string(),
            stage: "Property Details".to_string(),
            title: "What is the property purchase price?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(65000.0 * sc)),
            quick_numbers: vec![45000.0 * sc, 65000.0 * sc, 95000.0 * sc, 140000.0 * sc],
            suffix: None,
            allow_zero: false,
        });
        out.push(ResolvedQuestion {
            id: "home_deposit".to_string(),
            stage: "Mortgage Terms".to_string(),
            title: "How much down payment (deposit) can you put down?".to_string(),
            subtitle: Some(format!(
                "Lenders typically require 10–20% ({}).",
                s.fmt(price * 0.15)
            )),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(price * 0.15)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "home_closing".to_string(),
            stage: "Mortgage Terms".to_string(),
            title: "Estimated stamp duty, legal & valuation fees?".to_string(),
            subtitle: Some("Typically ~5–6% of the property value paid upfront.".to_string()),
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(price * 0.05)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "home_rate".to_string(),
            stage: "Mortgage Terms".to_string(),
            title: "Mortgage interest rate (% per year)?".to_string(),
            subtitle: None,
            kind: SimInputKind::Percent,
            options: vec![],
            default_value: json!(13.0),
            quick_numbers: vec![7.0, 9.5, 13.0, 15.0],
            suffix: Some("% p.a.".to_string()),
            allow_zero: true,
        });
        out.push(ResolvedQuestion {
            id: "home_years".to_string(),
            stage: "Mortgage Terms".to_string(),
            title: "Mortgage repayment period (years)?".to_string(),
            subtitle: None,
            kind: SimInputKind::Number,
            options: vec![],
            default_value: json!(15.0),
            quick_numbers: vec![10.0, 15.0, 20.0, 25.0],
            suffix: Some("years".to_string()),
            allow_zero: false,
        });
        out.push(ResolvedQuestion {
            id: "home_maintenance".to_string(),
            stage: "Ongoing Costs".to_string(),
            title: "Monthly service charge, insurance & upkeep?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(80.0 * sc)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    } else {
        let quick_r = if cur_rent <= 0.0 {
            vec![250.0 * sc, 400.0 * sc, 600.0 * sc, 900.0 * sc]
        } else {
            vec![
                round2(cur_rent * 1.25),
                round2(cur_rent * 1.5),
                round2(cur_rent * 1.75),
                round2(cur_rent * 2.0),
            ]
        };
        out.push(ResolvedQuestion {
            id: "home_new_rent".to_string(),
            stage: "New Rental".to_string(),
            title: "What is the monthly rent of the new property?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(if cur_rent > 0.0 {
                round2(cur_rent * 1.4)
            } else {
                round2(400.0 * sc)
            }),
            quick_numbers: quick_r,
            suffix: None,
            allow_zero: false,
        });
        out.push(ResolvedQuestion {
            id: "home_moving_cost".to_string(),
            stage: "New Rental".to_string(),
            title: "Security deposit, movers & setup cost?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(round2(new_rent * 2.0)),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }

    out.push(ResolvedQuestion {
        id: "home_co_income".to_string(),
        stage: "Shared Contribution".to_string(),
        title: "Will a partner or co-borrower share the monthly cost?".to_string(),
        subtitle: None,
        kind: SimInputKind::Toggle,
        options: vec![],
        default_value: json!(false),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if co_income {
        out.push(ResolvedQuestion {
            id: "home_partner_monthly".to_string(),
            stage: "Shared Contribution".to_string(),
            title: "Partner's reliable monthly contribution?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(0.0),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }
}

fn build_goal_planner_questions(
    s: &FinancialSnapshot,
    a: &HashMap<String, Value>,
    sc: f64,
    out: &mut Vec<ResolvedQuestion>,
) {
    let goal_type = ans_str(a, "goal_type", "emergency");
    let trim_expenses = ans_bool(a, "goal_trim_expenses", false);

    out.push(ResolvedQuestion {
        id: "goal_type".to_string(),
        stage: "Your Objective".to_string(),
        title: "What financial milestone are you planning?".to_string(),
        subtitle: None,
        kind: SimInputKind::Choice,
        options: vec![
            opt(
                "emergency",
                "Build an Emergency Safety Net",
                Some("Target 3–12 months of living or operating expenses."),
                Some("Recommended"),
            ),
            opt(
                "purchase",
                "Save for a Major Goal / Capital",
                Some("Equipment reserve, expansion capital, land or major purchase."),
                None,
            ),
            opt(
                "debt_free",
                "Become Debt-Free Faster",
                Some("Calculate payoff timeline and interest saved with extra payments."),
                None,
            ),
        ],
        default_value: json!("emergency"),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    match goal_type {
        "emergency" => {
            out.push(ResolvedQuestion {
                id: "goal_runway_months".to_string(),
                stage: "Safety Target".to_string(),
                title: "How many months of expenses do you want saved?".to_string(),
                subtitle: Some(format!(
                    "Your monthly burn is ~{}/mo (current runway: {:.1} mo).",
                    s.fmt(s.total_monthly_outflow),
                    s.current_runway_months
                )),
                kind: SimInputKind::Months,
                options: vec![],
                default_value: json!(6.0),
                quick_numbers: vec![3.0, 6.0, 9.0, 12.0],
                suffix: Some("months".to_string()),
                allow_zero: false,
            });
            out.push(ResolvedQuestion {
                id: "goal_deadline_months".to_string(),
                stage: "Timeline".to_string(),
                title: "In how many months do you want to hit this target?".to_string(),
                subtitle: None,
                kind: SimInputKind::Months,
                options: vec![],
                default_value: json!(12.0),
                quick_numbers: vec![6.0, 12.0, 18.0, 24.0, 36.0],
                suffix: Some("months".to_string()),
                allow_zero: false,
            });
        }
        "purchase" => {
            out.push(ResolvedQuestion {
                id: "goal_target_amount".to_string(),
                stage: "Goal Target".to_string(),
                title: "How much do you want to save in total?".to_string(),
                subtitle: None,
                kind: SimInputKind::Money,
                options: vec![],
                default_value: json!(round2(3000.0 * sc)),
                quick_numbers: vec![1000.0 * sc, 3000.0 * sc, 5000.0 * sc, 10000.0 * sc],
                suffix: None,
                allow_zero: false,
            });
            out.push(ResolvedQuestion {
                id: "goal_existing_saved".to_string(),
                stage: "Goal Target".to_string(),
                title: "How much have you already set aside for this goal?".to_string(),
                subtitle: Some(format!(
                    "Total liquid cash across your accounts is {}.",
                    s.fmt(s.liquid_cash)
                )),
                kind: SimInputKind::Money,
                options: vec![],
                default_value: json!(0.0),
                quick_numbers: vec![],
                suffix: None,
                allow_zero: true,
            });
            out.push(ResolvedQuestion {
                id: "goal_deadline_months".to_string(),
                stage: "Timeline".to_string(),
                title: "In how many months do you want to hit this target?".to_string(),
                subtitle: None,
                kind: SimInputKind::Months,
                options: vec![],
                default_value: json!(12.0),
                quick_numbers: vec![6.0, 12.0, 18.0, 24.0, 36.0],
                suffix: Some("months".to_string()),
                allow_zero: false,
            });
        }
        _ => {
            // debt_free
            out.push(ResolvedQuestion {
                id: "goal_debt_amount".to_string(),
                stage: "Debt Profile".to_string(),
                title: "Total debt balance you want to clear?".to_string(),
                subtitle: Some(if s.total_outstanding_debt > 0.0 {
                    format!(
                        "Auto-detected {} in open payables from your workspace records.",
                        s.fmt(s.total_outstanding_debt)
                    )
                } else {
                    "Enter the combined balance of loans/debts you want to pay off.".to_string()
                }),
                kind: SimInputKind::Money,
                options: vec![],
                default_value: json!(s.total_outstanding_debt),
                quick_numbers: vec![],
                suffix: None,
                allow_zero: false,
            });
            out.push(ResolvedQuestion {
                id: "goal_debt_rate".to_string(),
                stage: "Debt Profile".to_string(),
                title: "Average annual interest rate on your debt (%)?".to_string(),
                subtitle: None,
                kind: SimInputKind::Percent,
                options: vec![],
                default_value: json!(14.0),
                quick_numbers: vec![0.0, 10.0, 14.0, 20.0],
                suffix: Some("% p.a.".to_string()),
                allow_zero: true,
            });
            out.push(ResolvedQuestion {
                id: "goal_debt_monthly".to_string(),
                stage: "Debt Profile".to_string(),
                title: "Total monthly amount you can put toward clearing this debt?".to_string(),
                subtitle: Some(format!(
                    "Your current free cash flow is {}/mo.",
                    s.fmt(s.net_monthly_cash_flow.max(0.0))
                )),
                kind: SimInputKind::Money,
                options: vec![],
                default_value: json!(round2(
                    s.existing_monthly_debt
                        .max(s.net_monthly_cash_flow.max(0.0) * 0.5)
                )),
                quick_numbers: vec![],
                suffix: None,
                allow_zero: false,
            });
        }
    }

    out.push(ResolvedQuestion {
        id: "goal_trim_expenses".to_string(),
        stage: "Accelerate".to_string(),
        title: "Are you willing to trim discretionary spending to reach this faster?".to_string(),
        subtitle: Some(if s.detected_discretionary > 0.0 {
            format!(
                "We detected ~{}/mo in flexible/discretionary categories.",
                s.fmt(s.detected_discretionary)
            )
        } else {
            "Cutting even 10–15% of non-essentials dramatically shortens timelines.".to_string()
        }),
        kind: SimInputKind::Toggle,
        options: vec![],
        default_value: json!(false),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });

    if trim_expenses {
        let def_trim = if s.detected_discretionary > 0.0 {
            round2(s.detected_discretionary * 0.2)
        } else {
            round2(s.monthly_expenses * 0.1)
        };
        out.push(ResolvedQuestion {
            id: "goal_trim_amount".to_string(),
            stage: "Accelerate".to_string(),
            title: "How much per month could you comfortably trim?".to_string(),
            subtitle: None,
            kind: SimInputKind::Money,
            options: vec![],
            default_value: json!(def_trim),
            quick_numbers: vec![],
            suffix: None,
            allow_zero: true,
        });
    }

    out.push(ResolvedQuestion {
        id: "goal_extra_income".to_string(),
        stage: "Accelerate".to_string(),
        title: "Any extra monthly revenue or bonus you will dedicate?".to_string(),
        subtitle: Some("Leave at 0 to plan strictly from your current cash flow.".to_string()),
        kind: SimInputKind::Money,
        options: vec![],
        default_value: json!(0.0),
        quick_numbers: vec![],
        suffix: None,
        allow_zero: true,
    });
}

// ─── Simulation Evaluation & Stress-Test Engine ───────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimVerdict {
    Safe,
    Caution,
    Risky,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScorePillar {
    pub name: String,
    pub score: i32,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimLever {
    pub title: String,
    pub value: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub pathway_id: SimPathwayId,
    pub pathway_title: String,
    pub snapshot: FinancialSnapshot,
    pub verdict: SimVerdict,
    pub readiness_score: i32,
    pub headline: String,
    pub summary: String,

    pub upfront_cost: f64,
    pub loan_amount: f64,
    pub monthly_loan_payment: f64,
    pub total_interest_paid: f64,
    pub monthly_new_cost: f64,
    pub monthly_new_benefit: f64,

    pub net_monthly_impact: f64,
    pub steady_state_monthly_cash_flow: f64,
    pub stress_test_monthly_cash_flow: f64,
    pub stress_income_drop_pct: f64,
    pub cash_after_upfront: f64,
    pub runway_months_after: f64,
    pub post_debt_to_income: f64,
    pub payback_months: Option<f64>,
    pub break_even_monthly_revenue: Option<f64>,

    /// 13 points: Month 0 (right after upfront cost) through Month 12.
    pub base_trajectory: Vec<f64>,
    pub stress_trajectory: Vec<f64>,
    pub month_labels: Vec<String>,

    pub pillars: Vec<ScorePillar>,
    pub levers: Vec<SimLever>,
    pub insights: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn evaluate(
    pathway_id: SimPathwayId,
    raw_snapshot: &FinancialSnapshot,
    answers: &HashMap<String, Value>,
    stress_income_drop_pct: f64,
) -> SimulationResult {
    let snap = effective_snapshot(raw_snapshot, answers);
    let stress_drop = stress_income_drop_pct.clamp(0.0, 60.0);
    let sc = snap.scale();

    let mut upfront_cost = 0.0;
    let mut loan_amount = 0.0;
    let mut monthly_loan = 0.0;
    let mut total_interest = 0.0;
    let mut monthly_new_cost = 0.0; // recurring cost EXCLUDING loan payment
    let mut monthly_new_benefit = 0.0; // recurring benefit / offset / profit lift
    let mut ramp_months: i32 = 0;
    let extra_fixed_note: String;
    let mut custom_annual_rate: Option<f64> = None;
    let mut custom_loan_months: Option<i32> = None;
    let mut is_flat_loan = false;
    let mut goal_months_needed: Option<f64> = None;
    let mut goal_target_gap: Option<f64> = None;

    match pathway_id {
        SimPathwayId::CarLoan => {
            let funding = ans_str(answers, "car_funding", "loan");
            let price = ans_f64(answers, "car_price", 0.0).max(0.0);
            let purpose = ans_str(answers, "car_purpose", "personal");
            let running = ans_f64(answers, "car_running", 0.0).max(0.0);
            let offset = ans_f64(answers, "car_transport_offset", 0.0).max(0.0);
            let gross_income = if purpose == "personal" {
                0.0
            } else {
                ans_f64(answers, "car_income", 0.0).max(0.0)
            };
            let driver_cost =
                if purpose != "personal" && ans_str(answers, "car_driver_mode", "self") == "driver"
                {
                    ans_f64(answers, "car_driver_cost", 0.0).max(0.0)
                } else {
                    0.0
                };

            if funding == "loan" {
                let deposit = ans_f64(answers, "car_deposit", price * 0.2).clamp(0.0, price);
                let rate = ans_f64(answers, "car_rate", 15.0).max(0.0);
                let months = ans_f64(answers, "car_term", 48.0).round().max(1.0) as i32;
                upfront_cost = deposit;
                loan_amount = (price - deposit).max(0.0);
                monthly_loan = amortizing_monthly_payment(loan_amount, rate, months);
                total_interest = round2((monthly_loan * months as f64 - loan_amount).max(0.0));
                custom_annual_rate = Some(rate);
                custom_loan_months = Some(months);
            } else {
                upfront_cost = price;
            }
            monthly_new_cost = round2(running + driver_cost);
            monthly_new_benefit = round2(gross_income + offset);
            ramp_months = if purpose == "personal" { 0 } else { 1 };
            extra_fixed_note = if purpose == "personal" {
                "Vehicle loan + fuel & insurance".to_string()
            } else {
                format!(
                    "Commercial vehicle (loan, fuel, insurance{})",
                    if driver_cost > 0.0 { " & driver" } else { "" }
                )
            };
        }

        SimPathwayId::WorkspaceUpgrade => {
            let cur_rent = ans_f64(answers, "ws_current_rent", snap.detected_rent).max(0.0);
            let new_rent = ans_f64(answers, "ws_new_rent", 0.0).max(0.0);
            let upfront_total = ans_f64(answers, "ws_upfront", new_rent * 3.0).max(0.0);
            let funding = ans_str(answers, "ws_funding", "cash");
            let cur_emp_count =
                ans_f64(answers, "ws_emp_count", snap.employee_count as f64).max(0.0);
            let cur_avg_pay = ans_f64(answers, "ws_emp_avg_pay", snap.avg_employee_pay).max(0.0);
            let hire_more = ans_bool(answers, "ws_hire_more", false);
            let new_hires = if hire_more {
                ans_f64(answers, "ws_new_hires", 0.0).max(0.0)
            } else {
                0.0
            };
            let new_hire_pay = if hire_more {
                ans_f64(answers, "ws_new_hire_pay", cur_avg_pay).max(0.0)
            } else {
                0.0
            };
            let utilities_delta = ans_f64(answers, "ws_utilities_delta", 0.0).max(0.0);
            let lift_mode = ans_str(answers, "ws_revenue_lift", "none");

            if funding == "loan" {
                let rate = ans_f64(answers, "ws_loan_rate", 16.0).max(0.0);
                let months = ans_f64(answers, "ws_loan_months", 24.0).round().max(1.0) as i32;
                loan_amount = upfront_total;
                monthly_loan = amortizing_monthly_payment(loan_amount, rate, months);
                total_interest = round2((monthly_loan * months as f64 - loan_amount).max(0.0));
                custom_annual_rate = Some(rate);
                custom_loan_months = Some(months);
            } else {
                upfront_cost = upfront_total;
            }

            let rent_delta = (new_rent - cur_rent).max(0.0);
            let new_payroll = new_hires * new_hire_pay * 1.075;
            monthly_new_cost = round2(rent_delta + utilities_delta + new_payroll);

            let extra_rev = match lift_mode {
                "moderate" => snap.monthly_income * 0.15,
                "strong" => snap.monthly_income * 0.30,
                "custom" => ans_f64(answers, "ws_custom_lift", 0.0).max(0.0),
                _ => 0.0,
            };
            monthly_new_benefit = round2(extra_rev * snap.gross_margin);
            ramp_months = if lift_mode == "none" {
                0
            } else {
                ans_f64(answers, "ws_ramp_months", 3.0).round().max(0.0) as i32
            };

            let total_team = cur_emp_count + new_hires;
            let total_payroll = cur_emp_count * cur_avg_pay + new_payroll;
            extra_fixed_note = if total_team > 0.0 {
                format!(
                    "New rent {} + team payroll {} ({} staff)",
                    snap.fmt(new_rent),
                    snap.fmt(total_payroll),
                    total_team.round() as i32
                )
            } else {
                format!(
                    "New rent {} (+{}/mo)",
                    snap.fmt(new_rent),
                    snap.fmt(rent_delta)
                )
            };
        }

        SimPathwayId::HireStaff => {
            let count = ans_f64(answers, "hire_count", 1.0).max(1.0);
            let salary = ans_f64(answers, "hire_salary", 0.0).max(0.0);
            let overhead_pct = ans_f64(answers, "hire_overhead_pct", 7.5).clamp(0.0, 50.0);
            let role_type = ans_str(answers, "hire_role_type", "revenue");
            let onboarding = ans_f64(answers, "hire_onboarding", 0.0).max(0.0);

            upfront_cost = onboarding;
            monthly_new_cost = round2(count * salary * (1.0 + overhead_pct / 100.0));
            if role_type == "revenue" {
                let rev_per_hire = ans_f64(answers, "hire_expected_rev", 0.0).max(0.0);
                let margin_pct =
                    ans_f64(answers, "hire_gross_margin", snap.gross_margin * 100.0).clamp(5.0, 95.0);
                monthly_new_benefit = round2(count * rev_per_hire * (margin_pct / 100.0));
                ramp_months = ans_f64(answers, "hire_ramp_months", 2.0).round().max(0.0) as i32;
            }
            let c_int = count.round() as i32;
            extra_fixed_note = format!(
                "{} new hire{} at {}/mo fully loaded",
                c_int,
                if c_int == 1 { "" } else { "s" },
                snap.fmt(monthly_new_cost)
            );
        }

        SimPathwayId::BusinessLoan => {
            let total_need = ans_f64(answers, "bl_total_need", 0.0).max(0.0);
            let own_cash = ans_f64(answers, "bl_own_cash", 0.0).clamp(0.0, total_need);
            let structure = ans_str(answers, "bl_structure", "reducing");
            let is_flat = structure == "flat";
            let rate = ans_f64(answers, "bl_rate", if is_flat { 3.5 } else { 16.0 }).max(0.0);
            let months = ans_f64(answers, "bl_months", if is_flat { 6.0 } else { 24.0 })
                .round()
                .max(1.0) as i32;
            let return_type = ans_str(answers, "bl_return_type", "none");

            upfront_cost = own_cash;
            loan_amount = (total_need - own_cash).max(0.0);
            if is_flat {
                is_flat_loan = true;
                monthly_loan = flat_rate_monthly_payment(loan_amount, rate, months);
                custom_annual_rate = Some(rate * 12.0);
            } else {
                monthly_loan = amortizing_monthly_payment(loan_amount, rate, months);
                custom_annual_rate = Some(rate);
            }
            custom_loan_months = Some(months);
            total_interest = round2((monthly_loan * months as f64 - loan_amount).max(0.0));
            if return_type != "none" {
                monthly_new_benefit = ans_f64(answers, "bl_monthly_benefit", 0.0).max(0.0);
                ramp_months = ans_f64(answers, "bl_ramp_months", 2.0).round().max(0.0) as i32;
            }
            extra_fixed_note = format!(
                "Loan {} over {} mo ({})",
                snap.fmt(loan_amount),
                months,
                if is_flat { "flat" } else { "reducing" }
            );
        }

        SimPathwayId::HomeUpgrade => {
            let mode = ans_str(answers, "home_mode", "mortgage");
            let cur_rent = ans_f64(answers, "home_current_rent", snap.detected_rent).max(0.0);
            let partner = if ans_bool(answers, "home_co_income", false) {
                ans_f64(answers, "home_partner_monthly", 0.0).max(0.0)
            } else {
                0.0
            };

            if mode == "mortgage" {
                let price = ans_f64(answers, "home_price", 0.0).max(0.0);
                let deposit = ans_f64(answers, "home_deposit", price * 0.15).clamp(0.0, price);
                let closing = ans_f64(answers, "home_closing", price * 0.05).max(0.0);
                let rate = ans_f64(answers, "home_rate", 13.0).max(0.0);
                let years = ans_f64(answers, "home_years", 15.0).round().max(1.0) as i32;
                let months = years * 12;
                let maint = ans_f64(answers, "home_maintenance", 80.0 * sc).max(0.0);

                upfront_cost = round2(deposit + closing);
                loan_amount = (price - deposit).max(0.0);
                monthly_loan = amortizing_monthly_payment(loan_amount, rate, months);
                total_interest = round2((monthly_loan * months as f64 - loan_amount).max(0.0));
                monthly_new_cost = maint;
                monthly_new_benefit = round2(cur_rent + partner);
                custom_annual_rate = Some(rate);
                custom_loan_months = Some(months);
                extra_fixed_note = format!(
                    "{}-year mortgage ({}/mo) + upkeep",
                    years,
                    snap.fmt(monthly_loan)
                );
            } else {
                let new_rent = ans_f64(answers, "home_new_rent", 0.0).max(0.0);
                let moving = ans_f64(answers, "home_moving_cost", new_rent * 2.0).max(0.0);
                upfront_cost = moving;
                monthly_new_cost = (new_rent - cur_rent).max(0.0);
                monthly_new_benefit = partner;
                extra_fixed_note = format!(
                    "Rental upgrade (+{}/mo over current rent)",
                    snap.fmt(monthly_new_cost)
                );
            }
        }

        SimPathwayId::GoalPlanner => {
            let goal_type = ans_str(answers, "goal_type", "emergency");
            let trim = if ans_bool(answers, "goal_trim_expenses", false) {
                ans_f64(answers, "goal_trim_amount", 0.0).max(0.0)
            } else {
                0.0
            };
            let extra_inc = ans_f64(answers, "goal_extra_income", 0.0).max(0.0);
            monthly_new_benefit = round2(trim + extra_inc);

            if goal_type == "emergency" {
                let target_months = ans_f64(answers, "goal_runway_months", 6.0).max(1.0);
                let deadline = ans_f64(answers, "goal_deadline_months", 12.0)
                    .round()
                    .max(1.0) as i32;
                let target_fund = round2(snap.total_monthly_outflow * target_months);
                let gap = (target_fund - snap.liquid_cash.max(0.0)).max(0.0);
                goal_target_gap = Some(gap);
                monthly_new_cost = round2(gap / deadline as f64);
                let capacity = snap.net_monthly_cash_flow + monthly_new_benefit;
                goal_months_needed = if gap <= 0.0 {
                    Some(0.0)
                } else if capacity > 0.0 {
                    Some(gap / capacity)
                } else {
                    None
                };
                extra_fixed_note = format!(
                    "Emergency fund target: {} ({} mo runway)",
                    snap.fmt(target_fund),
                    target_months.round() as i32
                );
            } else if goal_type == "purchase" {
                let target = ans_f64(answers, "goal_target_amount", 0.0).max(0.0);
                let saved = ans_f64(answers, "goal_existing_saved", 0.0).max(0.0);
                let deadline = ans_f64(answers, "goal_deadline_months", 12.0)
                    .round()
                    .max(1.0) as i32;
                let gap = (target - saved).max(0.0);
                goal_target_gap = Some(gap);
                monthly_new_cost = round2(gap / deadline as f64);
                let capacity = snap.net_monthly_cash_flow + monthly_new_benefit;
                goal_months_needed = if gap <= 0.0 {
                    Some(0.0)
                } else if capacity > 0.0 {
                    Some(gap / capacity)
                } else {
                    None
                };
                extra_fixed_note = format!(
                    "Savings goal: {} remaining over {} months",
                    snap.fmt(gap),
                    deadline
                );
            } else {
                let debt_amt =
                    ans_f64(answers, "goal_debt_amount", snap.total_outstanding_debt).max(0.0);
                let rate = ans_f64(answers, "goal_debt_rate", 14.0).max(0.0);
                let monthly_pay = ans_f64(answers, "goal_debt_monthly", 0.0).max(0.0);
                goal_target_gap = Some(debt_amt);
                monthly_new_cost = round2((monthly_pay - snap.existing_monthly_debt).max(0.0));
                if debt_amt > 0.0 && monthly_pay > 0.0 {
                    let r = (rate / 100.0) / 12.0;
                    if r > 0.0 && monthly_pay <= debt_amt * r {
                        goal_months_needed = None;
                    } else {
                        let mut bal = debt_amt;
                        let mut m = 0;
                        let mut int_acc = 0.0;
                        while bal > 0.01 && m < 360 {
                            let interest = bal * r;
                            int_acc += interest;
                            bal = bal + interest - monthly_pay;
                            m += 1;
                        }
                        goal_months_needed = Some(m as f64);
                        total_interest = round2(int_acc);
                    }
                }
                extra_fixed_note = format!(
                    "Debt payoff plan: {}/mo toward {}",
                    snap.fmt(monthly_pay),
                    snap.fmt(debt_amt)
                );
            }
        }
    }

    // ── Core Cash-Flow, Runway, DTI & 12-Month Trajectories ───────────────────
    let total_new_monthly_outflow = round2(monthly_loan + monthly_new_cost);
    let net_monthly_impact = round2(monthly_new_benefit - total_new_monthly_outflow);
    let steady_cash_flow = round2(snap.net_monthly_cash_flow + net_monthly_impact);

    let stressed_income = snap.monthly_income * (1.0 - stress_drop / 100.0);
    let stressed_benefit = monthly_new_benefit * (1.0 - (stress_drop / 100.0).min(0.4));
    let stress_cash_flow = round2(
        (stressed_income - snap.monthly_expenses - snap.existing_monthly_debt)
            + (stressed_benefit - total_new_monthly_outflow),
    );

    let cash_after_upfront = round2(snap.liquid_cash - upfront_cost);
    let post_monthly_burn = (snap.total_monthly_outflow + total_new_monthly_outflow).max(1.0);
    let runway_after = if cash_after_upfront <= 0.0 {
        0.0
    } else {
        round2(cash_after_upfront / post_monthly_burn)
    };

    let total_monthly_debt = snap.existing_monthly_debt + monthly_loan;
    let post_dti = if snap.monthly_income > 0.0 {
        round2(total_monthly_debt / snap.monthly_income)
    } else if total_monthly_debt > 0.0 {
        1.0
    } else {
        0.0
    };

    let mut base_traj = Vec::with_capacity(13);
    let mut stress_traj = Vec::with_capacity(13);
    let mut labels = Vec::with_capacity(13);
    base_traj.push(cash_after_upfront);
    stress_traj.push(cash_after_upfront);
    labels.push("Now".to_string());

    let mut cur_base = cash_after_upfront;
    let mut cur_stress = cash_after_upfront;
    for m in 1..=12 {
        let ramp_frac = if ramp_months <= 0 {
            1.0
        } else {
            (m as f64 / ramp_months as f64).clamp(0.0, 1.0)
        };
        let month_base_flow =
            snap.net_monthly_cash_flow + (monthly_new_benefit * ramp_frac) - total_new_monthly_outflow;
        let month_stress_flow =
            (stressed_income - snap.monthly_expenses - snap.existing_monthly_debt)
                + (stressed_benefit * ramp_frac)
                - total_new_monthly_outflow;
        cur_base = round2(cur_base + month_base_flow);
        cur_stress = round2(cur_stress + month_stress_flow);
        base_traj.push(cur_base);
        stress_traj.push(cur_stress);
        labels.push(format!("M{m}"));
    }

    let payback_months = if upfront_cost > 0.0 && net_monthly_impact > 0.0 {
        Some(round2(ramp_months as f64 + (upfront_cost / net_monthly_impact)))
    } else if loan_amount > 0.0 && monthly_new_benefit > monthly_new_cost {
        let net_asset_gain = monthly_new_benefit - monthly_new_cost;
        if net_asset_gain > 0.0 {
            Some(round2(
                ramp_months as f64 + ((upfront_cost + loan_amount) / net_asset_gain),
            ))
        } else {
            None
        }
    } else {
        None
    };

    let break_even_rev = if snap.is_business && total_new_monthly_outflow > monthly_new_benefit {
        let gap = total_new_monthly_outflow - monthly_new_benefit;
        let margin = snap.gross_margin.clamp(0.10, 0.95);
        Some(round2(gap / margin))
    } else {
        None
    };

    // ── 5-Pillar Readiness Score (0..100) ─────────────────────────────────────
    let mut pillars = Vec::with_capacity(5);

    // 1. Cash Flow (30%)
    let (cash_flow_score, cash_flow_detail) = if steady_cash_flow < 0.0 {
        (
            10,
            format!("Creates a {}/mo deficit", snap.fmt(steady_cash_flow.abs())),
        )
    } else if snap.monthly_income > 0.0 {
        let margin_ratio = steady_cash_flow / snap.monthly_income;
        if margin_ratio >= 0.25 {
            (
                96,
                format!(
                    "Strong {}/mo cushion ({}% of inflow)",
                    snap.fmt(steady_cash_flow),
                    (margin_ratio * 100.0).round() as i32
                ),
            )
        } else if margin_ratio >= 0.12 {
            (
                78,
                format!("Healthy {}/mo surplus after commitment", snap.fmt(steady_cash_flow)),
            )
        } else if margin_ratio >= 0.05 {
            (
                58,
                format!("Tight {}/mo buffer remaining", snap.fmt(steady_cash_flow)),
            )
        } else {
            (
                36,
                format!("Razor-thin surplus ({}/mo)", snap.fmt(steady_cash_flow)),
            )
        }
    } else {
        (25, "No recurring income detected".to_string())
    };
    pillars.push(ScorePillar {
        name: "Cash Flow".to_string(),
        score: cash_flow_score,
        detail: cash_flow_detail,
    });

    // 2. Liquidity & Runway (25%)
    let (liquidity_score, liquidity_detail) = if cash_after_upfront < 0.0 {
        (
            5,
            format!(
                "Short {} on upfront cash",
                snap.fmt(cash_after_upfront.abs())
            ),
        )
    } else if runway_after >= 6.0 {
        (95, format!("{runway_after:.1} months of reserves remain"))
    } else if runway_after >= 3.0 {
        (76, format!("{runway_after:.1} months runway left (safe zone)"))
    } else if runway_after >= 1.5 {
        (52, format!("Only {runway_after:.1} months buffer left"))
    } else {
        (
            28,
            format!("Depletes reserves below 1.5 months ({runway_after:.1} mo)"),
        )
    };
    pillars.push(ScorePillar {
        name: "Liquidity".to_string(),
        score: liquidity_score,
        detail: liquidity_detail,
    });

    // 3. Debt / Fixed Commitment Load (20%)
    let commit_ratio = if snap.monthly_income > 0.0 {
        (total_monthly_debt + (monthly_new_cost - monthly_new_benefit).max(0.0))
            / snap.monthly_income
    } else {
        1.0
    };
    let (debt_score, debt_detail) = if monthly_loan > 0.0 {
        let pct = (post_dti * 100.0).round() as i32;
        if post_dti <= 0.25 {
            (92, format!("Debt servicing is {pct}% of inflow (healthy <=30%)"))
        } else if post_dti <= 0.36 {
            (72, format!("Debt servicing is {pct}% of inflow (moderate)"))
        } else if post_dti <= 0.50 {
            (45, format!("High debt load: {pct}% of monthly inflow"))
        } else {
            (18, format!("Severe debt burden: {pct}% of monthly inflow"))
        }
    } else {
        let pct = (commit_ratio * 100.0).round() as i32;
        if commit_ratio <= 0.20 {
            (92, format!("Low new fixed commitment ({pct}% of inflow)"))
        } else if commit_ratio <= 0.35 {
            (70, format!("Manageable fixed commitment ({pct}% of inflow)"))
        } else {
            (38, format!("Heavy new fixed commitment ({pct}% of inflow)"))
        }
    };
    pillars.push(ScorePillar {
        name: "Commitment".to_string(),
        score: debt_score,
        detail: debt_detail,
    });

    // 4. Stress Test Resilience (15%)
    let min_stress_cash = stress_traj
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let stress_drop_i = stress_drop.round() as i32;
    let (stress_score, stress_detail) = if stress_cash_flow >= 0.0 && min_stress_cash >= 0.0 {
        (
            95,
            format!("Stays cash-positive even in a -{stress_drop_i}% dip"),
        )
    } else if min_stress_cash >= 0.0 {
        (
            68,
            format!("Reserves survive a full 12-month -{stress_drop_i}% downturn"),
        )
    } else {
        let crash_month = stress_traj
            .iter()
            .position(|&v| v < 0.0)
            .unwrap_or(0);
        let sc_val = if crash_month >= 6 { 42 } else { 18 };
        let detail = if crash_month == 0 {
            "Immediate cash shortfall under stress".to_string()
        } else {
            format!("Cash runs dry by month {crash_month} in a -{stress_drop_i}% dip")
        };
        (sc_val, detail)
    };
    pillars.push(ScorePillar {
        name: "Stress Test".to_string(),
        score: stress_score,
        detail: stress_detail,
    });

    // 5. Historical Stability & Trend (10%)
    let (stability_score, stability_detail) = if !snap.has_reliable_history {
        (
            55,
            "Based on manual baseline (keep logging transactions for tighter accuracy)".to_string(),
        )
    } else {
        let vol_penalty = (snap.income_volatility * 60.0).round() as i32;
        let trend_bonus = ((snap.income_trend_pct / 3.0).round() as i32).clamp(-15, 15);
        let sc_val = (82 - vol_penalty + trend_bonus).clamp(20, 98);
        let detail = if snap.income_volatility <= 0.2 {
            format!(
                "Steady revenue across {} mo ({}{}% trend)",
                snap.months_analyzed,
                if snap.income_trend_pct >= 0.0 { "+" } else { "" },
                snap.income_trend_pct.round() as i32
            )
        } else {
            format!(
                "Variable inflow ({}% swing) — keep extra buffer",
                (snap.income_volatility * 100.0).round() as i32
            )
        };
        (sc_val, detail)
    };
    pillars.push(ScorePillar {
        name: "Stability".to_string(),
        score: stability_score,
        detail: stability_detail,
    });

    let weighted = (cash_flow_score as f64 * 0.30
        + liquidity_score as f64 * 0.25
        + debt_score as f64 * 0.20
        + stress_score as f64 * 0.15
        + stability_score as f64 * 0.10)
        .round()
        .clamp(0.0, 100.0) as i32;

    let verdict = if cash_after_upfront < 0.0 || steady_cash_flow < 0.0 || weighted < 45 {
        SimVerdict::Risky
    } else if weighted >= 72 && runway_after >= 2.5 && stress_score >= 60 {
        SimVerdict::Safe
    } else {
        SimVerdict::Caution
    };

    let meta = pathway_meta(pathway_id);
    let (headline, summary) = match verdict {
        SimVerdict::Safe => (
            "Your finances can support this".to_string(),
            format!(
                "{} fits comfortably within your {}/mo cash flow, leaving {}/mo surplus and {:.1} months of reserves.",
                extra_fixed_note,
                snap.fmt(snap.monthly_income),
                snap.fmt(steady_cash_flow),
                runway_after
            ),
        ),
        SimVerdict::Caution => (
            "Manageable, but tight on safety margin".to_string(),
            format!(
                "{} stays cash-flow positive ({}/mo), yet your buffer or downturn cushion is thin ({:.1} mo runway). Use the what-if levers below to strengthen the plan.",
                meta.title,
                snap.fmt(steady_cash_flow),
                runway_after
            ),
        ),
        SimVerdict::Risky => {
            if cash_after_upfront < 0.0 {
                (
                    "Not enough upfront cash right now".to_string(),
                    format!(
                        "You are short {} for the upfront payment. Build your cash reserve or reduce the upfront size first.",
                        snap.fmt(cash_after_upfront.abs())
                    ),
                )
            } else if steady_cash_flow < 0.0 {
                (
                    "High cash-flow strain — hold off for now".to_string(),
                    format!(
                        "This commitment puts you {}/mo in the red based on your current records. Adjust the terms or grow inflow before signing.",
                        snap.fmt(steady_cash_flow.abs())
                    ),
                )
            } else {
                (
                    "High cash-flow strain — hold off for now".to_string(),
                    "Your reserves or debt load become fragile under this plan. Check the safe ceilings below to resize it.".to_string(),
                )
            }
        }
    };

    // ── Actionable "What-If" Levers ───────────────────────────────────────────
    let mut levers = Vec::new();
    let max_safe_monthly = round2(
        (snap.net_monthly_cash_flow * 0.70 + monthly_new_benefit)
            .min(snap.monthly_income * 0.32 - snap.existing_monthly_debt + monthly_new_benefit)
            .max(0.0),
    );
    levers.push(SimLever {
        title: "Max safe monthly commitment".to_string(),
        value: format!("{}/mo", snap.fmt(max_safe_monthly)),
        explanation:
            "Leaves at least 30% of free cash flow as safety cushion and keeps debt within safe bounds."
                .to_string(),
    });

    if loan_amount > 0.0
        && let (Some(ann_rate), Some(l_months)) = (custom_annual_rate, custom_loan_months)
    {
        let safe_for_loan = (max_safe_monthly - monthly_new_cost).max(0.0);
        let max_loan = if is_flat_loan {
            if safe_for_loan > 0.0 {
                round2(
                    (safe_for_loan * l_months as f64)
                        / (1.0 + (ann_rate / 12.0 / 100.0) * l_months as f64),
                )
            } else {
                0.0
            }
        } else {
            max_amortizing_principal(safe_for_loan, ann_rate, l_months)
        };
        levers.push(SimLever {
            title: "Max safe loan at these terms".to_string(),
            value: snap.fmt(max_loan),
            explanation: format!(
                "At {:.1}% over {} months after running costs.",
                ann_rate, l_months
            ),
        });
    }

    let safe_cash_needed = round2(upfront_cost + post_monthly_burn * 3.0);
    if snap.liquid_cash < safe_cash_needed {
        let cash_gap = round2(safe_cash_needed - snap.liquid_cash.max(0.0));
        let months_to_save = if snap.net_monthly_cash_flow > 0.0 {
            Some((cash_gap / snap.net_monthly_cash_flow).ceil() as i32)
        } else {
            None
        };
        levers.push(SimLever {
            title: "Extra cash buffer to feel safe".to_string(),
            value: snap.fmt(cash_gap),
            explanation: match months_to_save {
                Some(m) => format!(
                    "Covers upfront cost + 3 months runway (~{m} mo at current savings rate)."
                ),
                None => "Covers upfront cost while keeping a 3-month emergency buffer.".to_string(),
            },
        });
    }

    if let Some(be) = break_even_rev
        && be > 0.0
    {
        levers.push(SimLever {
            title: "Break-even extra monthly sales".to_string(),
            value: format!("{}/mo", snap.fmt(be)),
            explanation: format!(
                "Extra sales needed (at {}% gross margin) to fully self-fund this move.",
                (snap.gross_margin * 100.0).round() as i32
            ),
        });
    }

    if let Some(pb) = payback_months
        && pb > 0.0
        && pb <= 120.0
    {
        levers.push(SimLever {
            title: "Estimated payback period".to_string(),
            value: format!("{pb:.1} months"),
            explanation: "Time for expected net returns to recover your upfront investment."
                .to_string(),
        });
    }

    if let (Some(gm), Some(gap)) = (goal_months_needed, goal_target_gap)
        && gap > 0.0
    {
        levers.push(SimLever {
            title: "Realistic completion time".to_string(),
            value: format!("{} months", gm.ceil() as i32),
            explanation: "At your projected free cash flow (including any trims or extra income)."
                .to_string(),
        });
    }

    // ── Insights & Warnings ───────────────────────────────────────────────────
    let mut insights = Vec::new();
    if snap.has_reliable_history {
        insights.push(format!(
            "Analyzed {} month{} of live {} records: avg inflow {}/mo, outflow {}/mo.",
            snap.months_analyzed,
            if snap.months_analyzed == 1 { "" } else { "s" },
            if snap.is_business { "business" } else { "personal" },
            snap.fmt(snap.monthly_income),
            snap.fmt(snap.total_monthly_outflow)
        ));
    } else {
        insights.push(format!(
            "Simulated using your entered baseline: {}/mo inflow, {}/mo outflow.",
            snap.fmt(snap.monthly_income),
            snap.fmt(snap.total_monthly_outflow)
        ));
    }
    if total_interest > 0.0 {
        let pct_of_p = if loan_amount > 0.0 {
            ((total_interest / loan_amount) * 100.0).round() as i32
        } else {
            0
        };
        insights.push(format!(
            "Total loan interest over the full term is {} ({}% of principal).",
            snap.fmt(total_interest),
            pct_of_p
        ));
    }
    if ramp_months > 0 && monthly_new_benefit > 0.0 {
        insights.push(format!(
            "Modeled a {ramp_months}-month ramp-up period where full costs hit immediately while expected returns build gradually."
        ));
    }
    if monthly_new_benefit > 0.0 && pathway_id == SimPathwayId::CarLoan {
        insights.push(format!(
            "Vehicle income/transport offset reduces your net monthly burden by {}/mo.",
            snap.fmt(monthly_new_benefit)
        ));
    }

    let mut warnings = Vec::new();
    if cash_after_upfront < 0.0 {
        warnings.push(format!(
            "Upfront requirement ({}) exceeds your current liquid cash ({}) by {}.",
            snap.fmt(upfront_cost),
            snap.fmt(snap.liquid_cash),
            snap.fmt(cash_after_upfront.abs())
        ));
    }
    if steady_cash_flow < 0.0 {
        warnings.push(format!(
            "Even in a normal month, this pushes your cash flow into a {}/mo deficit.",
            snap.fmt(steady_cash_flow.abs())
        ));
    }
    if steady_cash_flow >= 0.0 && stress_cash_flow < 0.0 {
        warnings.push(format!(
            "A -{stress_drop_i}% income dip turns your cash flow negative ({}/mo). Keep extra reserves before committing.",
            snap.fmt(stress_cash_flow)
        ));
    }
    if cash_after_upfront >= 0.0 && runway_after < 2.0 {
        warnings.push(format!(
            "Your cash runway drops to {runway_after:.1} months after paying upfront costs — dangerously low for unexpected shocks."
        ));
    }
    if post_dti > 0.38 {
        warnings.push(format!(
            "Combined monthly debt repayments reach {}% of inflow (above the 35% prudent ceiling).",
            (post_dti * 100.0).round() as i32
        ));
    }
    if is_flat_loan && total_interest > loan_amount * 0.25 {
        warnings.push(
            "This flat-rate loan carries a steep effective interest burden — compare a reducing-balance bank or SACCO facility."
                .to_string(),
        );
    }
    if pathway_id == SimPathwayId::GoalPlanner
        && ans_str(answers, "goal_type", "") == "debt_free"
        && goal_months_needed.is_none()
    {
        warnings.push(
            "Your proposed monthly payment does not exceed the monthly interest — increase payment or refinance."
                .to_string(),
        );
    }

    SimulationResult {
        pathway_id,
        pathway_title: meta.title,
        snapshot: snap,
        verdict,
        readiness_score: weighted,
        headline,
        summary,
        upfront_cost: round2(upfront_cost),
        loan_amount: round2(loan_amount),
        monthly_loan_payment: round2(monthly_loan),
        total_interest_paid: round2(total_interest),
        monthly_new_cost: round2(monthly_new_cost),
        monthly_new_benefit: round2(monthly_new_benefit),
        net_monthly_impact,
        steady_state_monthly_cash_flow: steady_cash_flow,
        stress_test_monthly_cash_flow: stress_cash_flow,
        stress_income_drop_pct: stress_drop,
        cash_after_upfront,
        runway_months_after: runway_after,
        post_debt_to_income: post_dti,
        payback_months,
        break_even_monthly_revenue: break_even_rev,
        base_trajectory: base_traj,
        stress_trajectory: stress_traj,
        month_labels: labels,
        pillars,
        levers,
        insights,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strong_business_snapshot() -> FinancialSnapshot {
        let mut s = FinancialSnapshot {
            is_business: true,
            profile_name: "Acme Trading".to_string(),
            currency_code: "KES".to_string(),
            currency_symbol: "Ksh ".to_string(),
            months_analyzed: 6,
            monthly_income: 650_000.0,
            monthly_expenses: 360_000.0,
            existing_monthly_debt: 20_000.0,
            total_outstanding_debt: 120_000.0,
            liquid_cash: 2_800_000.0,
            detected_rent: 45_000.0,
            detected_discretionary: 35_000.0,
            detected_transport: 18_000.0,
            employee_count: 5,
            avg_employee_pay: 32_000.0,
            monthly_payroll: 160_000.0,
            gross_margin: 0.42,
            income_volatility: 0.12,
            income_trend_pct: 8.0,
            ..Default::default()
        };
        s.finalize();
        s
    }

    #[test]
    fn loan_math_round_trip() {
        let pmt = amortizing_monthly_payment(1_000_000.0, 15.0, 48);
        assert!((pmt - 27_830.75).abs() < 1.0, "got {pmt}");
        let inv = max_amortizing_principal(pmt, 15.0, 48);
        assert!((inv - 1_000_000.0).abs() < 20.0, "got {inv}");

        let zero_rate = amortizing_monthly_payment(120_000.0, 0.0, 12);
        assert_eq!(zero_rate, 10_000.0);

        let flat = flat_rate_monthly_payment(100_000.0, 4.0, 10);
        assert_eq!(flat, 14_000.0);
    }

    #[test]
    fn sparse_history_injects_baseline_questions() {
        let snap = FinancialSnapshot::default();
        let qs = active_questions(SimPathwayId::CarLoan, &snap, &HashMap::new());
        let ids: Vec<&str> = qs.iter().map(|q| q.id.as_str()).collect();
        assert!(ids.contains(&"baseline_income"));
        assert!(ids.contains(&"baseline_expenses"));
        assert!(ids.contains(&"baseline_cash"));
    }

    #[test]
    fn car_loan_branching_adapts_to_funding_and_commercial_driver() {
        let snap = strong_business_snapshot();

        // Cash funding hides loan terms
        let mut ans = HashMap::new();
        ans.insert("car_funding".to_string(), json!("cash"));
        ans.insert("car_purpose".to_string(), json!("personal"));
        let ids: Vec<String> = active_questions(SimPathwayId::CarLoan, &snap, &ans)
            .into_iter()
            .map(|q| q.id)
            .collect();
        assert!(!ids.contains(&"car_deposit".to_string()));
        assert!(!ids.contains(&"car_rate".to_string()));
        assert!(!ids.contains(&"car_income".to_string()));

        // Commercial + hired driver unlocks income & driver cost
        ans.insert("car_funding".to_string(), json!("loan"));
        ans.insert("car_purpose".to_string(), json!("income"));
        ans.insert("car_driver_mode".to_string(), json!("driver"));
        let ids2: Vec<String> = active_questions(SimPathwayId::CarLoan, &snap, &ans)
            .into_iter()
            .map(|q| q.id)
            .collect();
        assert!(ids2.contains(&"car_deposit".to_string()));
        assert!(ids2.contains(&"car_income".to_string()));
        assert!(ids2.contains(&"car_driver_cost".to_string()));
    }

    #[test]
    fn workspace_upgrade_branching_and_safe_vs_risky_verdicts() {
        let snap = strong_business_snapshot();

        // Comfortable upgrade
        let mut safe_ans = HashMap::new();
        safe_ans.insert("ws_current_rent".to_string(), json!(45_000.0));
        safe_ans.insert("ws_new_rent".to_string(), json!(75_000.0));
        safe_ans.insert("ws_upfront".to_string(), json!(225_000.0));
        safe_ans.insert("ws_funding".to_string(), json!("cash"));
        safe_ans.insert("ws_emp_count".to_string(), json!(5.0));
        safe_ans.insert("ws_emp_avg_pay".to_string(), json!(32_000.0));
        safe_ans.insert("ws_hire_more".to_string(), json!(false));
        safe_ans.insert("ws_utilities_delta".to_string(), json!(5_000.0));
        safe_ans.insert("ws_revenue_lift".to_string(), json!("none"));

        let res_safe = evaluate(SimPathwayId::WorkspaceUpgrade, &snap, &safe_ans, 20.0);
        assert_eq!(res_safe.verdict, SimVerdict::Safe);
        assert!(res_safe.readiness_score >= 72);
        assert_eq!(res_safe.base_trajectory.len(), 13);
        assert_eq!(res_safe.pillars.len(), 5);
        assert!(res_safe.break_even_monthly_revenue.is_some());

        // Massive overstretched expansion -> Risky
        let mut risky_ans = safe_ans.clone();
        risky_ans.insert("ws_new_rent".to_string(), json!(350_000.0));
        risky_ans.insert("ws_upfront".to_string(), json!(3_500_000.0));
        risky_ans.insert("ws_hire_more".to_string(), json!(true));
        risky_ans.insert("ws_new_hires".to_string(), json!(6.0));
        risky_ans.insert("ws_new_hire_pay".to_string(), json!(45_000.0));

        let qs = active_questions(SimPathwayId::WorkspaceUpgrade, &snap, &risky_ans);
        assert!(qs.iter().any(|q| q.id == "ws_new_hires"));
        assert!(qs.iter().any(|q| q.id == "ws_new_hire_pay"));

        let res_risky = evaluate(SimPathwayId::WorkspaceUpgrade, &snap, &risky_ans, 20.0);
        assert_eq!(res_risky.verdict, SimVerdict::Risky);
        assert!(res_risky.cash_after_upfront < 0.0);
        assert!(!res_risky.warnings.is_empty());
    }

    #[test]
    fn flat_rate_business_loan_triggers_interest_warning() {
        let snap = strong_business_snapshot();
        let mut ans = HashMap::new();
        ans.insert("bl_purpose".to_string(), json!("stock"));
        ans.insert("bl_total_need".to_string(), json!(400_000.0));
        ans.insert("bl_own_cash".to_string(), json!(50_000.0));
        ans.insert("bl_structure".to_string(), json!("flat"));
        ans.insert("bl_rate".to_string(), json!(5.0)); // 5% flat/month * 8 mo = 40% total interest
        ans.insert("bl_months".to_string(), json!(8.0));
        ans.insert("bl_return_type".to_string(), json!("none"));

        let res = evaluate(SimPathwayId::BusinessLoan, &snap, &ans, 20.0);
        assert!(res.total_interest_paid > res.loan_amount * 0.25);
        assert!(
            res.warnings
                .iter()
                .any(|w| w.to_lowercase().contains("flat-rate"))
        );
    }

    #[test]
    fn debt_free_goal_warns_when_payment_below_monthly_interest() {
        let snap = strong_business_snapshot();
        let mut ans = HashMap::new();
        ans.insert("goal_type".to_string(), json!("debt_free"));
        ans.insert("goal_debt_amount".to_string(), json!(1_000_000.0));
        ans.insert("goal_debt_rate".to_string(), json!(24.0)); // 20k/mo interest
        ans.insert("goal_debt_monthly".to_string(), json!(15_000.0)); // < 20k

        let res = evaluate(SimPathwayId::GoalPlanner, &snap, &ans, 20.0);
        assert!(
            res.warnings
                .iter()
                .any(|w| w.to_lowercase().contains("monthly interest"))
        );
    }
}
