use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessSettings {
    pub company_name: String,
    pub tagline: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub tax_id: String,
    pub currency_code: String,
    pub currency_symbol: String,
    pub default_tax_rate: f64,
    pub invoice_prefix: String,
    pub payment_terms_days: i64,
    pub fiscal_year_start_month: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub contact_person: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub tax_id: String,
    pub status: String,
    pub notes: String,
    pub total_invoiced_cents: i64,
    pub outstanding_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub kind: String,
    pub category: String,
    pub description: String,
    pub unit_cost_cents: i64,
    pub unit_price_cents: i64,
    pub stock_qty: i64,
    pub reorder_level: i64,
    pub active: bool,
    pub is_low_stock: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceItem {
    pub id: String,
    pub invoice_id: String,
    pub product_id: Option<String>,
    pub description: String,
    pub quantity: f64,
    pub unit_price_cents: i64,
    pub line_total_cents: i64,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub invoice_number: String,
    pub contact_id: Option<String>,
    pub contact_name: String,
    pub status: String,
    pub issue_date: String,
    pub due_date: String,
    pub paid_date: Option<String>,
    pub subtotal_cents: i64,
    pub discount_cents: i64,
    pub tax_rate: f64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub notes: String,
    pub items: Vec<InvoiceItem>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub kind: String,
    pub category: String,
    pub description: String,
    pub amount_cents: i64,
    pub tx_date: String,
    pub payment_method: String,
    pub reference: String,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub invoice_id: Option<String>,
    pub tax_deductible: bool,
    pub notes: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub due_date: Option<String>,
    pub assignee_id: Option<String>,
    pub assignee_name: Option<String>,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardOverview {
    pub period: String,
    pub start_date: String,
    pub end_date: String,
    pub kpis: DashboardKpis,
    pub monthly_cash_flow: Vec<MonthlyCashFlowPoint>,
    pub expense_by_category: Vec<CategoryBreakdown>,
    pub income_by_category: Vec<CategoryBreakdown>,
    pub invoice_status_summary: InvoiceStatusSummary,
    pub overdue_invoices: Vec<Invoice>,
    pub low_stock_products: Vec<Product>,
    pub recent_transactions: Vec<Transaction>,
    pub upcoming_tasks: Vec<TaskItem>,
    pub profit_and_loss: ProfitAndLossStatement,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardKpis {
    pub revenue_cents: i64,
    pub revenue_prev_cents: i64,
    pub revenue_change_pct: Option<f64>,
    pub expenses_cents: i64,
    pub expenses_prev_cents: i64,
    pub expenses_change_pct: Option<f64>,
    pub net_profit_cents: i64,
    pub net_profit_prev_cents: i64,
    pub profit_margin_pct: f64,
    pub accounts_receivable_cents: i64,
    pub overdue_receivable_cents: i64,
    pub overdue_invoice_count: i64,
    pub total_cash_balance_cents: i64,
    pub active_customers_count: i64,
    pub low_stock_count: i64,
    pub open_tasks_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyCashFlowPoint {
    pub month: String, // YYYY-MM
    pub label: String, // e.g., "Dec 2026"
    pub revenue_cents: i64,
    pub expenses_cents: i64,
    pub net_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryBreakdown {
    pub category: String,
    pub amount_cents: i64,
    pub share_pct: f64,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceStatusSummary {
    pub draft_count: i64,
    pub draft_cents: i64,
    pub sent_count: i64,
    pub sent_cents: i64,
    pub overdue_count: i64,
    pub overdue_cents: i64,
    pub paid_count: i64,
    pub paid_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfitAndLossStatement {
    pub gross_revenue_cents: i64,
    pub total_expenses_cents: i64,
    pub tax_deductible_expenses_cents: i64,
    pub net_operating_income_cents: i64,
    pub profit_margin_pct: f64,
    pub tax_collected_cents: i64,
    pub revenue_lines: Vec<CategoryBreakdown>,
    pub expense_lines: Vec<CategoryBreakdown>,
}
