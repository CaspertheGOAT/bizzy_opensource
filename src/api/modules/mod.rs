pub mod academy;
pub mod assets;
pub mod clinic;
pub mod courier;
pub mod crm_pipeline;
pub mod events;
pub mod helpdesk;
pub mod hotel;
pub mod hr_payroll;
pub mod manufacturing;
pub mod projects;
pub mod real_estate;
pub mod restaurant;
pub mod retail;
pub mod service;
pub mod subscriptions;
pub mod wholesale;
pub mod workshop;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::models::ModuleDescriptor;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_modules))
        .nest("/retail", retail::router())
        .nest("/wholesale", wholesale::router())
        .nest("/restaurant", restaurant::router())
        .nest("/hotel", hotel::router())
        .nest("/service", service::router())
        .nest("/courier", courier::router())
        .nest("/real_estate", real_estate::router())
        .nest("/manufacturing", manufacturing::router())
        .nest("/projects", projects::router())
        .nest("/hr_payroll", hr_payroll::router())
        .nest("/crm_pipeline", crm_pipeline::router())
        .nest("/subscriptions", subscriptions::router())
        .nest("/assets", assets::router())
        .nest("/helpdesk", helpdesk::router())
        .nest("/clinic", clinic::router())
        .nest("/workshop", workshop::router())
        .nest("/academy", academy::router())
        .nest("/events", events::router())
}

pub fn module_catalog() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        (
            "retail",
            "Retail & Till PoS",
            "Retail PoS",
            "Fast till with cart, variants, split Cash/M-Pesa/Bank payments, returns, and supplier purchase orders.",
        ),
        (
            "wholesale",
            "Wholesale & Bulk PoS",
            "Wholesale",
            "Sell by pack or unit with automatic quantity price breaks, trade credit limits, and quotations.",
        ),
        (
            "restaurant",
            "Restaurant & Kitchen",
            "Restaurant",
            "Menu PoS for tables or takeaway, open tabs, live kitchen board (Received to Served), and sold-out controls.",
        ),
        (
            "hotel",
            "Hotel & Lodging",
            "Hotel",
            "Date-based room availability with zero double-booking, check-in/out, stay deposits, and housekeeping.",
        ),
        (
            "service",
            "Services & Appointments",
            "Services",
            "Service PoS with staff attribution, automatic commissions, and one-tap Complete & Charge appointments.",
        ),
        (
            "courier",
            "Courier & Logistics",
            "Courier",
            "Dispatch parcels with BZY-COU tracking IDs, printable waybills, fleet assignment, and pay-on-delivery collection.",
        ),
        (
            "real_estate",
            "Real Estate & Rentals",
            "Real Estate",
            "Manage buildings, units, tenant leases, rent collection with paid-until dates, arrears, and deposits.",
        ),
        (
            "manufacturing",
            "Manufacturing & BOM",
            "Manufacturing",
            "Bill of materials recipes, warehouses, manufacturing orders with QC gates, Quick Log, and moving-average batch costing.",
        ),
        (
            "projects",
            "Project Management",
            "Projects",
            "Client & internal projects with Kanban deliverables, milestones, billable time tracking, budgets, and milestone invoicing.",
        ),
        (
            "hr_payroll",
            "HR & Payroll",
            "HR & Payroll",
            "Employee directory, leave approvals, salary advances, payroll runs with printable payslips, and atomic ledger payouts.",
        ),
        (
            "crm_pipeline",
            "Sales CRM & Pipeline",
            "Sales CRM",
            "Visual Kanban deal pipeline, weighted revenue forecasting, follow-up activities, and one-click invoice conversion.",
        ),
        (
            "subscriptions",
            "Subscriptions & Memberships",
            "Subscriptions",
            "Recurring membership plans, renewal billing, grace & overdue tracking, pause/cancel lifecycle, and MRR KPIs.",
        ),
        (
            "assets",
            "Assets, Fleet & Maintenance",
            "Assets & Fleet",
            "Fixed asset registry with straight-line depreciation, custodian checkouts, preventive service schedules, and repair costing.",
        ),
        (
            "helpdesk",
            "Helpdesk & Support",
            "Helpdesk",
            "Customer issue & warranty ticket inbox, SLA priority timers, internal/customer notes, and billable support escalation.",
        ),
        (
            "clinic",
            "Clinic & Pharmacy",
            "Clinic",
            "Patient records, consultation notes, batch & expiry-checked pharmacy dispensing, insurance co-pay, and billing.",
        ),
        (
            "workshop",
            "Auto Garage & Workshop",
            "Auto Workshop",
            "Vehicle registry, bay job cards (Checked In to Delivered), parts-from-stock & mechanic labor billing, and service history.",
        ),
        (
            "academy",
            "School & Training Academy",
            "Academy",
            "Courses & cohorts, student enrollment, termly tuition fee installments, receipts, and session attendance registers.",
        ),
        (
            "events",
            "Events & Venue Ticketing",
            "Events",
            "Tiered event ticketing with capacity enforcement, unique check-in codes, vendor expenses, and live per-event P&L.",
        ),
    ]
}

async fn list_modules(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ModuleDescriptor>>> {
    let settings = state
        .db
        .with_conn(|conn| crate::api::settings::fetch_settings(conn))
        .await?;

    let descriptors = module_catalog()
        .into_iter()
        .map(|(id, name, short_name, tagline)| ModuleDescriptor {
            id: id.to_string(),
            name: name.to_string(),
            short_name: short_name.to_string(),
            tagline: tagline.to_string(),
            enabled: settings.enabled_modules.iter().any(|m| m == id),
            is_primary: settings.primary_module == id,
        })
        .collect();

    Ok(Json(descriptors))
}

/// Generates a compact human-readable reference code like `PRJ-261205-A9F2`.
pub fn gen_code(prefix: &str) -> String {
    let date_part = Utc::now().format("%y%m%d");
    let raw = Uuid::new_v4().simple().to_string();
    let suffix = raw[..6].to_uppercase();
    format!("{prefix}-{date_part}-{suffix}")
}

/// Creates a standard Bizzy `sent` invoice attributed to a composable module (e.g. `projects` or `crm_pipeline`).
#[allow(clippy::too_many_arguments)]
pub fn create_module_invoice(
    conn: &Connection,
    module: &str,
    contact_id: Option<&str>,
    contact_name: &str,
    issue_date: &str,
    due_date: &str,
    line_description: &str,
    amount_cents: i64,
    notes: &str,
    created_by: Option<&str>,
) -> AppResult<(String, String)> {
    let (prefix, tax_rate): (String, f64) = conn.query_row(
        "SELECT invoice_prefix, default_tax_rate FROM settings WHERE id = 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM invoices", [], |r| r.get(0))?;
    let mut seq = count + 1;
    let inv_no = loop {
        let candidate = format!("{prefix}-{:04}", seq);
        let exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM invoices WHERE invoice_number = ?1)",
            params![candidate],
            |r| r.get(0),
        )?;
        if !exists {
            break candidate;
        }
        seq += 1;
    };

    let tax_cents = ((amount_cents as f64) * (tax_rate / 100.0)).round() as i64;
    let total_cents = amount_cents + tax_cents;
    let inv_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO invoices (id, invoice_number, contact_id, contact_name_snapshot, status, issue_date, due_date,
            paid_date, subtotal_cents, discount_cents, tax_rate, tax_cents, total_cents, notes,
            stock_deducted, module, created_by, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'sent', ?5, ?6, NULL, ?7, 0, ?8, ?9, ?10, ?11, 0, ?12, ?13, ?14, ?14)",
        params![
            inv_id,
            inv_no,
            contact_id,
            contact_name,
            issue_date,
            due_date,
            amount_cents,
            tax_rate,
            tax_cents,
            total_cents,
            notes,
            module,
            created_by,
            now
        ],
    )?;

    conn.execute(
        "INSERT INTO invoice_items (id, invoice_id, product_id, description, quantity, unit_price_cents, line_total_cents, sort_order)
         VALUES (?1, ?2, NULL, ?3, 1.0, ?4, ?4, 0)",
        params![Uuid::new_v4().to_string(), inv_id, line_description, amount_cents],
    )?;

    Ok((inv_id, inv_no))
}
