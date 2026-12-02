use chrono::{Datelike, Duration, NaiveDate, Utc};
use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::error::AppResult;

/// Populates realistic 6-month business data (contacts, products, invoices, expenses, tasks)
/// so new self-hosters can explore the financial dashboard immediately.
pub fn seed_demo_data(conn: &mut Connection, creator_id: Option<&str>) -> AppResult<()> {
    let tx = conn.transaction()?;
    let now = Utc::now().to_rfc3339();
    let today = Utc::now().date_naive();

    // Update company profile if still using default name
    tx.execute(
        "UPDATE settings
         SET company_name = CASE WHEN company_name = 'Bizzy Workspace' THEN 'Northwind Studio LLC' ELSE company_name END,
             tagline = CASE WHEN tagline = '' THEN 'Design, Engineering & Consulting' ELSE tagline END,
             email = CASE WHEN email = '' THEN 'billing@northwind.example' ELSE email END,
             phone = CASE WHEN phone = '' THEN '+1 (555) 234-8910' ELSE phone END,
             address = CASE WHEN address = '' THEN '410 Market Street, Suite 300, San Francisco, CA 94105' ELSE address END,
             tax_id = CASE WHEN tax_id = '' THEN 'US-94-3829104' ELSE tax_id END,
             default_tax_rate = CASE WHEN default_tax_rate = 0.0 THEN 8.5 ELSE default_tax_rate END,
             updated_at = ?1
         WHERE id = 1",
        params![now],
    )?;

    // 1. Contacts (Customers & Suppliers)
    let contacts = vec![
        (
            Uuid::new_v4().to_string(),
            "customer",
            "Meridian Retail Co.",
            "Elena Vance",
            "elena@meridianretail.example",
            "+1 (415) 555-0192",
            "880 Howard St, San Francisco, CA",
            "US-77-112031",
            "active",
            "Key enterprise retainer client",
        ),
        (
            Uuid::new_v4().to_string(),
            "customer",
            "Apex Logistics Group",
            "Marcus Chen",
            "m.chen@apexlogistics.example",
            "+1 (312) 555-0148",
            "200 W Madison St, Chicago, IL",
            "US-36-441029",
            "active",
            "Quarterly fulfillment software & hardware client",
        ),
        (
            Uuid::new_v4().to_string(),
            "customer",
            "Solaris Health Labs",
            "Dr. Priya Patel",
            "priya@solarishealth.example",
            "+1 (617) 555-0183",
            "50 Binney St, Cambridge, MA",
            "US-04-889210",
            "active",
            "Net-30 billing terms",
        ),
        (
            Uuid::new_v4().to_string(),
            "customer",
            "Blue Harbor Coffee",
            "Daniel Brooks",
            "dan@blueharbor.example",
            "+1 (206) 555-0167",
            "1420 Western Ave, Seattle, WA",
            "US-91-334912",
            "active",
            "POS hardware + monthly maintenance",
        ),
        (
            Uuid::new_v4().to_string(),
            "customer",
            "Vanguard Architecture",
            "Sofia Morales",
            "sofia@vanguardarch.example",
            "+1 (512) 555-0124",
            "600 Congress Ave, Austin, TX",
            "US-74-209418",
            "lead",
            "Proposal sent for Q2 rollout",
        ),
        (
            Uuid::new_v4().to_string(),
            "supplier",
            "CloudScale Hosting",
            "Billing Desk",
            "billing@cloudscale.example",
            "+1 (800) 555-0199",
            "100 Cloud Way, Ashburn, VA",
            "US-54-778123",
            "active",
            "Primary cloud infrastructure vendor",
        ),
        (
            Uuid::new_v4().to_string(),
            "supplier",
            "Pacific Component Supply",
            "Kenji Sato",
            "orders@pacificcomp.example",
            "+1 (503) 555-0155",
            "1900 NW Industrial Way, Portland, OR",
            "US-93-661209",
            "active",
            "Hardware components & packaging",
        ),
    ];

    for c in &contacts {
        tx.execute(
            "INSERT INTO contacts (id, kind, name, contact_person, email, phone, address, tax_id, status, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
            params![c.0, c.1, c.2, c.3, c.4, c.5, c.6, c.7, c.8, c.9, now],
        )?;
    }

    // 2. Products & Services
    let products = vec![
        (
            Uuid::new_v4().to_string(),
            "SRV-RET-01",
            "Monthly Advisory Retainer",
            "service",
            "Consulting",
            "Dedicated monthly business & systems advisory",
            80000_i64,
            350000_i64,
            0_i64,
            0_i64,
        ),
        (
            Uuid::new_v4().to_string(),
            "SRV-IMP-02",
            "Platform Implementation",
            "service",
            "Engineering",
            "End-to-end deployment, migration & onboarding",
            150000,
            480000,
            0,
            0,
        ),
        (
            Uuid::new_v4().to_string(),
            "SRV-SUP-03",
            "Managed Support Plan",
            "service",
            "Support",
            "Priority SLA support and monthly maintenance",
            30000,
            125000,
            0,
            0,
        ),
        (
            Uuid::new_v4().to_string(),
            "HW-POS-101",
            "Smart POS Terminal Kit",
            "product",
            "Hardware",
            "All-in-one countertop POS terminal with stand",
            24000,
            49500,
            14,
            5,
        ),
        (
            Uuid::new_v4().to_string(),
            "HW-SCN-102",
            "Wireless Barcode Scanner",
            "product",
            "Hardware",
            "2D Bluetooth industrial barcode scanner",
            6500,
            14900,
            3,
            6,
        ),
        (
            Uuid::new_v4().to_string(),
            "HW-HUB-103",
            "Edge Gateway Hub v2",
            "product",
            "Hardware",
            "Compact PoE network edge controller",
            12000,
            28900,
            2,
            5,
        ),
        (
            Uuid::new_v4().to_string(),
            "SUP-LBL-201",
            "Thermal Receipt Rolls (50pk)",
            "product",
            "Supplies",
            "BPA-free thermal paper rolls, case of 50",
            2200,
            5400,
            28,
            10,
        ),
    ];

    for p in &products {
        tx.execute(
            "INSERT INTO products (id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents, stock_qty, reorder_level, active, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11, ?11)",
            params![p.0, p.1, p.2, p.3, p.4, p.5, p.6, p.7, p.8, p.9, now],
        )?;
    }

    // Helper to shift months back cleanly
    let month_date = |months_ago: i32, day: u32| -> NaiveDate {
        let mut year = today.year();
        let mut month = today.month() as i32 - months_ago;
        while month <= 0 {
            month += 12;
            year -= 1;
        }
        let max_day = days_in_month(year, month as u32);
        NaiveDate::from_ymd_opt(year, month as u32, day.min(max_day)).unwrap_or(today)
    };

    // 3. Historical Paid Invoices (last 6 months) + Current Open & Overdue Invoices
    struct SeedInvoice {
        num: String,
        contact_idx: usize,
        status: &'static str,
        issue: NaiveDate,
        due: NaiveDate,
        paid: Option<NaiveDate>,
        tax_rate: f64,
        items: Vec<(usize, f64)>, // (product_idx, qty)
    }

    let yr = today.year();
    let seed_invoices = vec![
        SeedInvoice {
            num: format!("INV-{yr}-1001"),
            contact_idx: 0,
            status: "paid",
            issue: month_date(5, 4),
            due: month_date(5, 25),
            paid: Some(month_date(5, 19)),
            tax_rate: 8.5,
            items: vec![(0, 1.0), (2, 1.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1002"),
            contact_idx: 1,
            status: "paid",
            issue: month_date(5, 12),
            due: month_date(4, 11),
            paid: Some(month_date(5, 28)),
            tax_rate: 8.5,
            items: vec![(3, 6.0), (4, 8.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1003"),
            contact_idx: 2,
            status: "paid",
            issue: month_date(4, 5),
            due: month_date(4, 28),
            paid: Some(month_date(4, 22)),
            tax_rate: 8.5,
            items: vec![(1, 1.0), (2, 2.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1004"),
            contact_idx: 0,
            status: "paid",
            issue: month_date(4, 15),
            due: month_date(3, 15),
            paid: Some(month_date(4, 29)),
            tax_rate: 8.5,
            items: vec![(0, 1.0), (5, 4.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1005"),
            contact_idx: 3,
            status: "paid",
            issue: month_date(3, 6),
            due: month_date(3, 27),
            paid: Some(month_date(3, 20)),
            tax_rate: 8.5,
            items: vec![(3, 4.0), (6, 10.0), (2, 1.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1006"),
            contact_idx: 1,
            status: "paid",
            issue: month_date(3, 18),
            due: month_date(2, 17),
            paid: Some(month_date(3, 28)),
            tax_rate: 8.5,
            items: vec![(1, 1.0), (5, 5.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1007"),
            contact_idx: 0,
            status: "paid",
            issue: month_date(2, 3),
            due: month_date(2, 26),
            paid: Some(month_date(2, 18)),
            tax_rate: 8.5,
            items: vec![(0, 2.0), (2, 1.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1008"),
            contact_idx: 2,
            status: "paid",
            issue: month_date(2, 14),
            due: month_date(1, 14),
            paid: Some(month_date(2, 26)),
            tax_rate: 8.5,
            items: vec![(1, 1.0), (4, 6.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1009"),
            contact_idx: 0,
            status: "paid",
            issue: month_date(1, 4),
            due: month_date(1, 25),
            paid: Some(month_date(1, 16)),
            tax_rate: 8.5,
            items: vec![(0, 2.0), (3, 5.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1010"),
            contact_idx: 3,
            status: "paid",
            issue: month_date(1, 15),
            due: today - Duration::days(10),
            paid: Some(month_date(1, 27)),
            tax_rate: 8.5,
            items: vec![(2, 2.0), (5, 6.0), (6, 8.0)],
        },
        SeedInvoice {
            num: format!("INV-{yr}-1011"),
            contact_idx: 1,
            status: "paid",
            issue: today - Duration::days(10),
            due: today + Duration::days(20),
            paid: Some(today),
            tax_rate: 8.5,
            items: vec![(1, 1.0), (0, 1.0), (3, 4.0)],
        },
        // Overdue invoice
        SeedInvoice {
            num: format!("INV-{yr}-1012"),
            contact_idx: 2,
            status: "overdue",
            issue: today - Duration::days(38),
            due: today - Duration::days(8),
            paid: None,
            tax_rate: 8.5,
            items: vec![(0, 1.0), (4, 5.0)],
        },
        // Open sent invoice
        SeedInvoice {
            num: format!("INV-{yr}-1013"),
            contact_idx: 0,
            status: "sent",
            issue: today - Duration::days(5),
            due: today + Duration::days(25),
            paid: None,
            tax_rate: 8.5,
            items: vec![(0, 2.0), (2, 2.0)],
        },
        // Draft invoice
        SeedInvoice {
            num: format!("INV-{yr}-1014"),
            contact_idx: 3,
            status: "draft",
            issue: today,
            due: today + Duration::days(30),
            paid: None,
            tax_rate: 8.5,
            items: vec![(3, 3.0), (6, 12.0)],
        },
    ];

    for inv in seed_invoices {
        let inv_id = Uuid::new_v4().to_string();
        let contact = &contacts[inv.contact_idx];
        let mut subtotal: i64 = 0;

        for (prod_idx, qty) in &inv.items {
            let prod = &products[*prod_idx];
            subtotal += (prod.7 as f64 * qty).round() as i64;
        }
        let tax_cents = ((subtotal as f64) * (inv.tax_rate / 100.0)).round() as i64;
        let total_cents = subtotal + tax_cents;
        let paid_str = inv.paid.map(|d| d.format("%Y-%m-%d").to_string());
        let stock_deducted = if inv.status == "paid" { 1 } else { 0 };

        tx.execute(
            "INSERT INTO invoices (id, invoice_number, contact_id, contact_name_snapshot, status, issue_date, due_date, paid_date, subtotal_cents, discount_cents, tax_rate, tax_cents, total_cents, notes, stock_deducted, created_by, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, ?12, 'Thank you for your business!', ?13, ?14, ?15, ?15)",
            params![
                inv_id,
                inv.num,
                contact.0,
                contact.2,
                inv.status,
                inv.issue.format("%Y-%m-%d").to_string(),
                inv.due.format("%Y-%m-%d").to_string(),
                paid_str,
                subtotal,
                inv.tax_rate,
                tax_cents,
                total_cents,
                stock_deducted,
                creator_id,
                now
            ],
        )?;

        for (order, (prod_idx, qty)) in inv.items.iter().enumerate() {
            let prod = &products[*prod_idx];
            let line_total = (prod.7 as f64 * qty).round() as i64;
            tx.execute(
                "INSERT INTO invoice_items (id, invoice_id, product_id, description, quantity, unit_price_cents, line_total_cents, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    inv_id,
                    prod.0,
                    prod.2,
                    qty,
                    prod.7,
                    line_total,
                    order as i64
                ],
            )?;
        }

        // Link paid invoice to income transaction
        if inv.status == "paid"
            && let Some(paid_date) = inv.paid
        {
            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date, payment_method, reference, contact_id, invoice_id, tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'income', 'Invoice Payment', ?2, ?3, ?4, 'bank_transfer', ?5, ?6, ?7, 0, 'Auto-recorded from invoice payment', ?8, ?9, ?9)",
                params![
                    Uuid::new_v4().to_string(),
                    format!("Payment for {} ({})", inv.num, contact.2),
                    total_cents,
                    paid_date.format("%Y-%m-%d").to_string(),
                    inv.num,
                    contact.0,
                    inv_id,
                    creator_id,
                    now
                ],
            )?;
        }
    }

    // 4. Recurring & Operational Expenses across the last 6 months
    let cloud_id = &contacts[5].0;
    let supply_id = &contacts[6].0;

    for m in 0..=5 {
        let pay_day = if m == 0 { today.day().clamp(1, 15) } else { 15 };
        let clamp_day = |d: u32| if m == 0 { today.day().min(d) } else { d };
        let expense_rows = vec![
            (
                "Payroll & Contractors",
                "Team payroll & specialist contractors",
                385000_i64 + (m as i64 % 2) * 15000,
                month_date(m, pay_day),
                "bank_transfer",
                None,
                1,
            ),
            (
                "Office & Facilities",
                "Workspace lease and utilities",
                145000,
                month_date(m, 1),
                "bank_transfer",
                None,
                1,
            ),
            (
                "Software & Cloud",
                "CloudScale production servers & tooling",
                68000 + ((5 - m) as i64) * 3500,
                month_date(m, clamp_day(8)),
                "card",
                Some(cloud_id.as_str()),
                1,
            ),
            (
                "Inventory & Supplies",
                "Hardware restock & shipping materials",
                92000 + (m as i64 % 3) * 28000,
                month_date(m, clamp_day(12)),
                "bank_transfer",
                Some(supply_id.as_str()),
                1,
            ),
            (
                "Marketing",
                "Search campaigns & customer case studies",
                54000 + (m as i64 % 2) * 18000,
                month_date(m, clamp_day(18)),
                "card",
                None,
                1,
            ),
        ];

        for (cat, desc, amt, dt, method, cid, ded) in expense_rows {
            // Avoid placing expenses in the future for the current month
            let effective_dt = if dt > today { today } else { dt };
            tx.execute(
                "INSERT INTO transactions (id, kind, category, description, amount_cents, tx_date, payment_method, reference, contact_id, invoice_id, tax_deductible, notes, created_by, created_at, updated_at)
                 VALUES (?1, 'expense', ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?9, '', ?10, ?11, ?11)",
                params![
                    Uuid::new_v4().to_string(),
                    cat,
                    desc,
                    amt,
                    effective_dt.format("%Y-%m-%d").to_string(),
                    method,
                    format!("EXP-{}-{:02}", effective_dt.year(), effective_dt.month()),
                    cid,
                    ded,
                    creator_id,
                    now
                ],
            )?;
        }
    }

    // 5. Operational Tasks
    let tasks = vec![
        (
            "Follow up on overdue Solaris Health invoice",
            "Call Dr. Priya Patel regarding INV-1012 payment status.",
            "todo",
            "high",
            Some(today + Duration::days(1)),
            Some(contacts[2].0.as_str()),
        ),
        (
            "Reorder Edge Gateway Hub v2 stock",
            "Stock dropped to 2 units (reorder threshold: 5). Request quote from Pacific Component Supply.",
            "in_progress",
            "high",
            Some(today + Duration::days(2)),
            Some(contacts[6].0.as_str()),
        ),
        (
            "Finalize Q2 advisory proposal for Vanguard Architecture",
            "Include phased implementation timeline and fixed-fee pricing.",
            "in_progress",
            "medium",
            Some(today + Duration::days(4)),
            Some(contacts[4].0.as_str()),
        ),
        (
            "Reconcile monthly bank statements",
            "Verify all cloud hosting and inventory vendor receipts for tax filing.",
            "todo",
            "medium",
            Some(today + Duration::days(7)),
            None,
        ),
        (
            "Ship POS terminal replacement for Blue Harbor Coffee",
            "Completed calibration and courier dispatch.",
            "done",
            "low",
            Some(today - Duration::days(2)),
            Some(contacts[3].0.as_str()),
        ),
    ];

    for (title, desc, status, priority, due, cid) in tasks {
        tx.execute(
            "INSERT INTO tasks (id, title, description, status, priority, due_date, assignee_id, contact_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
            params![
                Uuid::new_v4().to_string(),
                title,
                desc,
                status,
                priority,
                due.map(|d| d.format("%Y-%m-%d").to_string()),
                creator_id,
                cid,
                now
            ],
        )?;
    }

    tx.commit()?;
    Ok(())
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next_month
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}
