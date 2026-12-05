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

    // Distribute seeded transactions across Cash, M-Pesa, and Bank for realistic account balances
    tx.execute(
        "UPDATE transactions SET account = 'Bank', module = 'retail' WHERE kind = 'income' AND rowid % 3 = 0",
        [],
    )?;
    tx.execute(
        "UPDATE transactions SET account = 'Mpesa', mpesa_code = 'UB29KX71PQ', module = 'retail' WHERE kind = 'income' AND rowid % 3 = 1",
        [],
    )?;
    tx.execute(
        "UPDATE transactions SET account = 'Cash', module = 'retail' WHERE kind = 'income' AND rowid % 3 = 2",
        [],
    )?;
    tx.execute(
        "UPDATE transactions SET account = CASE WHEN payment_method = 'card' THEN 'Bank' WHEN rowid % 3 = 0 THEN 'Mpesa' ELSE 'Bank' END WHERE kind = 'expense'",
        [],
    )?;

    tx.commit()?;
    Ok(())
}

/// Idempotently seeds realistic sample records for each enabled industry module if its tables are empty.
pub fn seed_enabled_modules(
    conn: &mut Connection,
    enabled_modules: &[String],
    creator_id: Option<&str>,
) -> AppResult<()> {
    let tx = conn.transaction()?;
    let now = Utc::now().to_rfc3339();
    let today = Utc::now().date_naive();
    let today_str = today.format("%Y-%m-%d").to_string();

    for module in enabled_modules {
        match module.as_str() {
            "retail" => {
                // Ensure products have variants & sample retail PoS sale
                tx.execute(
                    "UPDATE products
                     SET variants_json = '[{\"name\":\"Standard\",\"price_hike_cents\":0,\"stock_qty\":10},{\"name\":\"Pro Bundle\",\"price_hike_cents\":4500,\"stock_qty\":4}]'
                     WHERE sku = 'HW-POS-101' AND variants_json = '[]'",
                    [],
                )?;
                let po_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM purchase_orders", [], |r| r.get(0))?;
                if po_count == 0
                    && let Ok((pid, pname, pcost)) = tx.query_row(
                        "SELECT id, name, unit_cost_cents FROM products WHERE kind = 'product' LIMIT 1",
                        [],
                        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)),
                    )
                {
                    let items = serde_json::json!([{
                        "product_id": pid,
                        "name": pname,
                        "quantity": 10,
                        "unit_cost_cents": pcost,
                        "line_total_cents": pcost * 10
                    }])
                    .to_string();
                    tx.execute(
                        "INSERT INTO purchase_orders (id, po_code, supplier_id, supplier_name, status, items_json, total_cents, paid_account, expected_date, notes, created_by, created_at)
                         VALUES (?1, 'PO-261202-1001', NULL, 'Pacific Component Supply', 'pending', ?2, ?3, 'Bank', ?4, 'Scheduled hardware replenishment', ?5, ?6)",
                        params![
                            Uuid::new_v4().to_string(),
                            items,
                            pcost * 10,
                            (today + Duration::days(5)).format("%Y-%m-%d").to_string(),
                            creator_id,
                            now
                        ],
                    )?;
                }
            }
            "wholesale" => {
                // Add trade credit limits & bulk pack/price-break tiers
                tx.execute(
                    "UPDATE contacts SET credit_limit_cents = 5000000 WHERE kind IN ('customer', 'both') AND credit_limit_cents = 0",
                    [],
                )?;
                tx.execute(
                    "UPDATE products
                     SET wholesale_price_cents = CAST(unit_price_cents * 0.82 AS INTEGER),
                         pack_size = 12,
                         pack_name = 'Carton',
                         price_breaks_json = json_array(
                             json_object('min_qty', 24, 'unit_price_cents', CAST(unit_price_cents * 0.76 AS INTEGER)),
                             json_object('min_qty', 60, 'unit_price_cents', CAST(unit_price_cents * 0.70 AS INTEGER))
                         )
                     WHERE kind = 'product' AND pack_size = 1",
                    [],
                )?;
                let q_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM quotations", [], |r| r.get(0))?;
                if q_count == 0
                    && let Ok((pid, pname, wprice)) = tx.query_row(
                        "SELECT id, name, CASE WHEN wholesale_price_cents > 0 THEN wholesale_price_cents ELSE unit_price_cents END FROM products WHERE kind = 'product' LIMIT 1",
                        [],
                        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)),
                    )
                {
                    let qty = 24_i64;
                    let total = wprice * qty;
                    let items = serde_json::json!([{
                        "product_id": pid,
                        "name": pname,
                        "variant": "Carton (2×12)",
                        "quantity": qty,
                        "unit_price_cents": wprice,
                        "line_total_cents": total
                    }])
                    .to_string();
                    tx.execute(
                        "INSERT INTO quotations (id, quote_no, contact_id, customer_name, items_json, subtotal_cents, discount_cents, total_cents, status, valid_until, notes, created_by, created_at, updated_at)
                         VALUES (?1, 'QT-261202-1001', NULL, 'Meridian Retail Co.', ?2, ?3, 0, ?3, 'open', ?4, 'Bulk carton pricing — valid 14 days', ?5, ?6, ?6)",
                        params![
                            Uuid::new_v4().to_string(),
                            items,
                            total,
                            (today + Duration::days(14)).format("%Y-%m-%d").to_string(),
                            creator_id,
                            now
                        ],
                    )?;
                }
            }
            "restaurant" => {
                let m_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM menu_items", [], |r| r.get(0))?;
                if m_count == 0 {
                    let dishes = [
                        (
                            "Grilled Tilapia & Ugali",
                            "Mains",
                            "Whole fried/grilled lake tilapia with kachumbari",
                            125000_i64,
                            1,
                        ),
                        (
                            "Nyama Choma Platter (1kg)",
                            "Grills",
                            "Charcoal-grilled goat ribs with roasted potatoes",
                            180000,
                            1,
                        ),
                        (
                            "Chicken Tikka Wrap",
                            "Mains",
                            "Spiced grilled chicken in warm flatbread",
                            75000,
                            1,
                        ),
                        (
                            "Crispy Beef Samosas (4pc)",
                            "Starters",
                            "House-spiced beef samosas with tamarind dip",
                            40000,
                            1,
                        ),
                        (
                            "Swahili Pilau",
                            "Mains",
                            "Fragrant spiced beef pilau with kachumbari",
                            85000,
                            1,
                        ),
                        (
                            "Fresh Passion Juice",
                            "Drinks",
                            "Chilled fresh-pressed passion fruit",
                            25000,
                            1,
                        ),
                        (
                            "Spiced Kenyan Masala Chai",
                            "Drinks",
                            "Freshly brewed milk tea with ginger & cardamom",
                            18000,
                            1,
                        ),
                        (
                            "Chocolate Lava Cake",
                            "Desserts",
                            "Warm molten center with vanilla scoop",
                            55000,
                            0,
                        ),
                    ];
                    for (name, cat, desc, price, avail) in dishes {
                        tx.execute(
                            "INSERT INTO menu_items (id, name, category, description, price_cents, available, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                            params![Uuid::new_v4().to_string(), name, cat, desc, price, avail, now],
                        )?;
                    }
                    let items1 = serde_json::json!([
                        {"product_id": null, "name": "Nyama Choma Platter (1kg)", "variant": "", "quantity": 1, "unit_price_cents": 180000, "line_total_cents": 180000},
                        {"product_id": null, "name": "Fresh Passion Juice", "variant": "", "quantity": 2, "unit_price_cents": 25000, "line_total_cents": 50000}
                    ]).to_string();
                    tx.execute(
                        "INSERT INTO restaurant_orders (id, order_code, table_label, waiter_name, items_json, total_cents, order_status, payment_status, amount_paid_cents, payments_json, notes, order_date, created_by, created_at, updated_at)
                         VALUES (?1, 'ORD-261202-1001', 'Table 4', 'Grace W.', ?2, 230000, 'preparing', 'open_tab', 0, '[]', 'Medium well', ?3, ?4, ?5, ?5)",
                        params![Uuid::new_v4().to_string(), items1, today_str, creator_id, now],
                    )?;
                    let items2 = serde_json::json!([
                        {"product_id": null, "name": "Chicken Tikka Wrap", "variant": "", "quantity": 2, "unit_price_cents": 75000, "line_total_cents": 150000}
                    ]).to_string();
                    let pay2 = serde_json::json!([{"account":"Mpesa","amount_cents":150000,"mpesa_code":"UB88PL40QR"}]).to_string();
                    tx.execute(
                        "INSERT INTO restaurant_orders (id, order_code, table_label, waiter_name, items_json, total_cents, order_status, payment_status, amount_paid_cents, payments_json, paid_at, notes, order_date, created_by, created_at, updated_at)
                         VALUES (?1, 'ORD-261202-1002', 'Takeaway', 'David K.', ?2, 150000, 'ready', 'paid', 150000, ?3, ?4, 'No onions', ?5, ?6, ?4, ?4)",
                        params![Uuid::new_v4().to_string(), items2, pay2, now, today_str, creator_id],
                    )?;
                }
            }
            "hotel" => {
                let r_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM hotel_rooms", [], |r| r.get(0))?;
                if r_count == 0 {
                    let rooms = [
                        (
                            Uuid::new_v4().to_string(),
                            "101",
                            "Standard Queen",
                            650000_i64,
                            "occupied",
                            "",
                        ),
                        (
                            Uuid::new_v4().to_string(),
                            "102",
                            "Standard Queen",
                            650000,
                            "requires_cleaning",
                            "Mary N.",
                        ),
                        (
                            Uuid::new_v4().to_string(),
                            "103",
                            "Standard Twin",
                            720000,
                            "available",
                            "",
                        ),
                        (
                            Uuid::new_v4().to_string(),
                            "201",
                            "Deluxe King",
                            950000,
                            "available",
                            "",
                        ),
                        (
                            Uuid::new_v4().to_string(),
                            "202",
                            "Deluxe King",
                            950000,
                            "available",
                            "",
                        ),
                        (
                            Uuid::new_v4().to_string(),
                            "301",
                            "Executive Suite",
                            1650000,
                            "available",
                            "",
                        ),
                    ];
                    for (rid, num, rtype, price, status, cleaner) in &rooms {
                        tx.execute(
                            "INSERT INTO hotel_rooms (id, room_number, room_type, price_per_night_cents, status, assigned_cleaner, notes, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', ?7, ?7)",
                            params![rid, num, rtype, price, status, cleaner, now],
                        )?;
                    }
                    // Checked-in booking in Room 101
                    let pay1 = serde_json::json!([{"account":"Mpesa","amount_cents":650000,"mpesa_code":"UB71MN22KP"}]).to_string();
                    tx.execute(
                        "INSERT INTO hotel_bookings (id, booking_code, room_id, room_number, room_type, price_per_night_cents, guest_name, guest_phone, guest_email, check_in_date, check_out_date, nights, total_cents, amount_paid_cents, payments_json, status, notes, created_by, created_at, updated_at)
                         VALUES (?1, 'HTL-261202-1001', ?2, '101', 'Standard Queen', 650000, 'Samuel Otieno', '+254 712 345 678', 'sam@example.com', ?3, ?4, 2, 1300000, 650000, ?5, 'checked_in', '1 night deposit paid; balance at checkout', ?6, ?7, ?7)",
                        params![
                            Uuid::new_v4().to_string(),
                            rooms[0].0,
                            (today - Duration::days(1)).format("%Y-%m-%d").to_string(),
                            (today + Duration::days(1)).format("%Y-%m-%d").to_string(),
                            pay1,
                            creator_id,
                            now
                        ],
                    )?;
                    // Upcoming reservation in Room 201
                    tx.execute(
                        "INSERT INTO hotel_bookings (id, booking_code, room_id, room_number, room_type, price_per_night_cents, guest_name, guest_phone, guest_email, check_in_date, check_out_date, nights, total_cents, amount_paid_cents, payments_json, status, notes, created_by, created_at, updated_at)
                         VALUES (?1, 'HTL-261202-1002', ?2, '201', 'Deluxe King', 950000, 'Amina Hassan', '+254 722 987 654', 'amina@example.com', ?3, ?4, 3, 2850000, 950000, '[]', 'reserved', 'Airport pickup requested', ?5, ?6, ?6)",
                        params![
                            Uuid::new_v4().to_string(),
                            rooms[3].0,
                            (today + Duration::days(2)).format("%Y-%m-%d").to_string(),
                            (today + Duration::days(5)).format("%Y-%m-%d").to_string(),
                            creator_id,
                            now
                        ],
                    )?;
                }
            }
            "service" => {
                let a_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM service_appointments", [], |r| {
                        r.get(0)
                    })?;
                if a_count == 0 {
                    tx.execute(
                        "INSERT INTO service_appointments (id, client_name, client_phone, service_product_id, service_name, price_cents, staff_name, commission_rate, scheduled_at, status, notes, created_at, updated_at)
                         VALUES (?1, 'Faith Kamau', '+254 701 555 210', NULL, 'Full Systems Tune-Up & Diagnostics', 450000, 'Brian M.', 15.0, ?2, 'confirmed', 'Booked for morning slot', ?3, ?3)",
                        params![
                            Uuid::new_v4().to_string(),
                            format!("{today_str} 10:30"),
                            now
                        ],
                    )?;
                    tx.execute(
                        "INSERT INTO service_appointments (id, client_name, client_phone, service_product_id, service_name, price_cents, staff_name, commission_rate, scheduled_at, status, notes, created_at, updated_at)
                         VALUES (?1, 'Kevin Njoroge', '+254 718 441 902', NULL, 'Executive Styling & Treatment', 250000, 'Lucy W.', 20.0, ?2, 'pending', 'Awaiting confirmation', ?3, ?3)",
                        params![
                            Uuid::new_v4().to_string(),
                            format!("{} 14:00", (today + Duration::days(1)).format("%Y-%m-%d")),
                            now
                        ],
                    )?;
                    tx.execute(
                        "INSERT INTO staff_commissions (id, staff_name, module, sale_id, sale_amount_cents, rate_pct, commission_cents, status, created_at)
                         VALUES (?1, 'Brian M.', 'service', 'seed-srv-1', 350000, 15.0, 52500, 'pending', ?2)",
                        params![Uuid::new_v4().to_string(), now],
                    )?;
                }
            }
            "courier" => {
                let v_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM courier_vehicles", [], |r| r.get(0))?;
                if v_count == 0 {
                    let v1 = Uuid::new_v4().to_string();
                    let v2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO courier_vehicles (id, plate_number, vehicle_type, driver_name, driver_phone, status, created_at)
                         VALUES (?1, 'KDG 421B', 'Delivery Van', 'Peter Mwangi', '+254 711 223 344', 'active', ?2)",
                        params![v1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO courier_vehicles (id, plate_number, vehicle_type, driver_name, driver_phone, status, created_at)
                         VALUES (?1, 'KDJ 809M', 'Motorbike', 'James Ochieng', '+254 720 881 122', 'active', ?2)",
                        params![v2, now],
                    )?;
                    tx.execute(
                        "INSERT INTO courier_shipments (id, tracking_id, sender_name, sender_phone, recipient_name, recipient_phone, origin, destination, package_desc, fee_cents, payment_mode, payment_status, payments_json, delivery_status, vehicle_id, vehicle_plate, return_reason, notes, dispatched_at, created_by, created_at)
                         VALUES (?1, 'BZY-COU-10001', 'Meridian Retail', '+254 710 001 111', 'Sarah Mutua', '+254 722 334 455', 'Nairobi CBD', 'Westlands', 'Electronics Box (4.5 kg)', 85000, 'prepaid', 'paid', '[{\"account\":\"Mpesa\",\"amount_cents\":85000,\"mpesa_code\":\"UB19RT44KL\"}]', 'in_transit', ?2, 'KDG 421B', '', 'Fragile - handle upright', ?3, ?4, ?5)",
                        params![Uuid::new_v4().to_string(), v1, today_str, creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO courier_shipments (id, tracking_id, sender_name, sender_phone, recipient_name, recipient_phone, origin, destination, package_desc, fee_cents, payment_mode, payment_status, payments_json, delivery_status, vehicle_id, vehicle_plate, return_reason, notes, dispatched_at, created_by, created_at)
                         VALUES (?1, 'BZY-COU-10002', 'Blue Harbor Roasters', '+254 733 551 992', 'Kilimani Cafe', '+254 700 998 877', 'Industrial Area', 'Kilimani', '2x Roasted Bean Cartons', 65000, 'pay_on_delivery', 'pending', '[]', 'dispatched', NULL, '', '', 'Collect M-Pesa on drop-off', ?2, ?3, ?4)",
                        params![Uuid::new_v4().to_string(), today_str, creator_id, now],
                    )?;
                }
            }
            "real_estate" => {
                let p_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM re_properties", [], |r| r.get(0))?;
                if p_count == 0 {
                    let pid = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO re_properties (id, name, property_type, location, description, created_at)
                         VALUES (?1, 'Kileleshwa Heights', 'Rental Building', 'Oloitoktok Rd, Kileleshwa', 'Modern mixed-use residential & retail block', ?2)",
                        params![pid, now],
                    )?;
                    let u1 = Uuid::new_v4().to_string();
                    let u2 = Uuid::new_v4().to_string();
                    let u3 = Uuid::new_v4().to_string();
                    let u4 = Uuid::new_v4().to_string();
                    for (uid, num, utype, floor, rent, avail) in [
                        (&u1, "A1", "1BR Apartment", "1st Floor", 3500000_i64, 0),
                        (&u2, "A2", "2BR Apartment", "1st Floor", 5200000, 0),
                        (&u3, "B1", "Bedsitter", "2nd Floor", 1800000, 1),
                        (&u4, "G1", "Retail Shop", "Ground", 6500000, 1),
                    ] {
                        tx.execute(
                            "INSERT INTO re_units (id, property_id, unit_number, unit_type, floor, monthly_rent_cents, is_available, created_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                            params![uid, pid, num, utype, floor, rent, avail, now],
                        )?;
                    }
                    // Active paid-up lease
                    tx.execute(
                        "INSERT INTO re_leases (id, property_id, property_name, unit_id, unit_number, tenant_name, tenant_phone, tenant_email, monthly_rent_cents, deposit_cents, deposit_paid_cents, start_date, end_date, paid_until, status, notes, created_at)
                         VALUES (?1, ?2, 'Kileleshwa Heights', ?3, 'A1', 'Mercy Wanjiku', '+254 714 221 890', 'mercy@example.com', 3500000, 3500000, 3500000, ?4, ?5, ?6, 'active', 'Always pays on time', ?7)",
                        params![
                            Uuid::new_v4().to_string(),
                            pid,
                            u1,
                            (today - Duration::days(90)).format("%Y-%m-%d").to_string(),
                            (today + Duration::days(275)).format("%Y-%m-%d").to_string(),
                            (today + Duration::days(22)).format("%Y-%m-%d").to_string(),
                            now
                        ],
                    )?;
                    // Active overdue lease showing arrears
                    tx.execute(
                        "INSERT INTO re_leases (id, property_id, property_name, unit_id, unit_number, tenant_name, tenant_phone, tenant_email, monthly_rent_cents, deposit_cents, deposit_paid_cents, start_date, end_date, paid_until, status, notes, created_at)
                         VALUES (?1, ?2, 'Kileleshwa Heights', ?3, 'A2', 'Dennis Kiprop', '+254 725 890 112', 'dennis@example.com', 5200000, 5200000, 5200000, ?4, ?5, ?6, 'active', 'Reminder sent for current month rent', ?7)",
                        params![
                            Uuid::new_v4().to_string(),
                            pid,
                            u2,
                            (today - Duration::days(120)).format("%Y-%m-%d").to_string(),
                            (today + Duration::days(245)).format("%Y-%m-%d").to_string(),
                            (today - Duration::days(12)).format("%Y-%m-%d").to_string(),
                            now
                        ],
                    )?;
                }
            }
            "manufacturing" => {
                let w_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM mfg_warehouses", [], |r| r.get(0))?;
                if w_count == 0 {
                    let wid = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO mfg_warehouses (id, name, location, created_at)
                         VALUES (?1, 'Main Production Floor', 'Industrial Area, Bay 4', ?2)",
                        params![wid, now],
                    )?;
                    // Seed raw materials + finished good + BOM recipe
                    let raw1 = Uuid::new_v4().to_string();
                    let raw2 = Uuid::new_v4().to_string();
                    let fin1 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT OR IGNORE INTO products (id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents, wholesale_price_cents, pack_size, pack_name, price_breaks_json, variants_json, manufacturing_role, uom, stock_qty, reorder_level, active, created_at, updated_at)
                         VALUES (?1, 'RAW-ALU-01', 'Anodized Aluminum Enclosure', 'product', 'Raw Materials', 'CNC milled chassis housing', 3500, 0, 0, 1, 'pcs', '[]', '[]', 'raw', 'pcs', 45, 15, 1, ?2, ?2)",
                        params![raw1, now],
                    )?;
                    tx.execute(
                        "INSERT OR IGNORE INTO products (id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents, wholesale_price_cents, pack_size, pack_name, price_breaks_json, variants_json, manufacturing_role, uom, stock_qty, reorder_level, active, created_at, updated_at)
                         VALUES (?1, 'RAW-PCB-02', 'Main Controller Board v3', 'product', 'Raw Materials', 'Pre-assembled IoT controller PCB', 6200, 0, 0, 1, 'pcs', '[]', '[]', 'raw', 'pcs', 12, 15, 1, ?2, ?2)",
                        params![raw2, now],
                    )?;
                    tx.execute(
                        "INSERT OR IGNORE INTO products (id, sku, name, kind, category, description, unit_cost_cents, unit_price_cents, wholesale_price_cents, pack_size, pack_name, price_breaks_json, variants_json, manufacturing_role, uom, stock_qty, reorder_level, active, created_at, updated_at)
                         VALUES (?1, 'FIN-SEN-900', 'Bizzy Smart Sensor Unit', 'product', 'Finished Goods', 'Assembled & QC-tested smart sensor', 11500, 24500, 19500, 10, 'Box', '[]', '[]', 'finished', 'pcs', 18, 5, 1, ?2, ?2)",
                        params![fin1, now],
                    )?;
                    tx.execute(
                        "INSERT OR IGNORE INTO mfg_recipes (id, finished_product_id, material_product_id, quantity_per_unit)
                         VALUES (?1, ?2, ?3, 1.0)",
                        params![Uuid::new_v4().to_string(), fin1, raw1],
                    )?;
                    tx.execute(
                        "INSERT OR IGNORE INTO mfg_recipes (id, finished_product_id, material_product_id, quantity_per_unit)
                         VALUES (?1, ?2, ?3, 1.0)",
                        params![Uuid::new_v4().to_string(), fin1, raw2],
                    )?;
                    let mats = serde_json::json!([
                        {"material_id": raw1, "name": "Anodized Aluminum Enclosure", "qty_required": 10.0, "unit_cost_cents": 3500, "uom": "pcs"},
                        {"material_id": raw2, "name": "Main Controller Board v3", "qty_required": 10.0, "unit_cost_cents": 6200, "uom": "pcs"}
                    ]).to_string();
                    tx.execute(
                        "INSERT INTO mfg_orders (id, mo_code, warehouse_id, warehouse_name, finished_product_id, finished_product_name, target_qty, status, materials_json, overhead_cents, notes, created_by, created_at)
                         VALUES (?1, 'MO-261202-1001', ?2, 'Main Production Floor', ?3, 'Bizzy Smart Sensor Unit', 10.0, 'qc_holding', ?4, 18000, 'Ready for final QC sign-off', ?5, ?6)",
                        params![Uuid::new_v4().to_string(), wid, fin1, mats, creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO mfg_runs (id, batch_code, source, mo_id, warehouse_name, finished_product_id, finished_product_name, yield_qty, scrap_qty, unit_cost_cents, total_cost_cents, overhead_cents, run_date, created_at)
                         VALUES (?1, 'BCH-261202-1001', 'quick_log', NULL, 'Main Production Floor', ?2, 'Bizzy Smart Sensor Unit', 15.0, 0.0, 11200, 168000, 22500, ?3, ?4)",
                        params![Uuid::new_v4().to_string(), fin1, today_str, now],
                    )?;
                }
            }
            "projects" => {
                let p_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM pm_projects", [], |r| r.get(0))?;
                if p_count == 0 {
                    let p1 = Uuid::new_v4().to_string();
                    let p2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO pm_projects (id, code, name, client_name, manager_name, status, billing_type, budget_cents, hourly_rate_cents, start_date, due_date, notes, created_by, created_at, updated_at)
                         VALUES (?1, 'PRJ-261201-01', 'ERP Cloud Rollout', 'Apex Logistics Ltd', 'Amina Mwangi', 'active', 'fixed', 4800000, 450000, ?2, ?3, 'Multi-branch ERP deployment & training', ?4, ?5, ?5)",
                        params![p1, (today - Duration::days(18)).format("%Y-%m-%d").to_string(), (today + Duration::days(32)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO pm_projects (id, code, name, client_name, manager_name, status, billing_type, budget_cents, hourly_rate_cents, start_date, due_date, notes, created_by, created_at, updated_at)
                         VALUES (?1, 'PRJ-261203-02', 'Mobile App Redesign', 'Savannah Health', 'David Otieno', 'active', 'hourly', 2200000, 350000, ?2, ?3, 'Patient portal UX overhaul', ?4, ?5, ?5)",
                        params![p2, (today - Duration::days(7)).format("%Y-%m-%d").to_string(), (today + Duration::days(21)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                    let m1 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO pm_milestones (id, project_id, title, due_date, amount_cents, status, paid_cents, sort_order, created_at)
                         VALUES (?1, ?2, 'Discovery & Architecture Sign-Off', ?3, 1800000, 'billed', 1800000, 0, ?4)",
                        params![m1, p1, (today - Duration::days(5)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO pm_milestones (id, project_id, title, due_date, amount_cents, status, paid_cents, sort_order, created_at)
                         VALUES (?1, ?2, 'Production Cutover & Staff Training', ?3, 3000000, 'in_progress', 0, 1, ?4)",
                        params![Uuid::new_v4().to_string(), p1, (today + Duration::days(25)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    for (pid, title, assignee, status, prio, hrs) in [
                        (&p1, "Migrate legacy chart of accounts", "Amina Mwangi", "done", "high", 8.0),
                        (&p1, "Configure warehouse barcode scanners", "Brian Kamau", "in_progress", "high", 12.0),
                        (&p1, "Run UAT with branch cashiers", "Amina Mwangi", "review", "medium", 6.0),
                        (&p2, "Interactive Figma component kit", "David Otieno", "in_progress", "high", 16.0),
                        (&p2, "Build M-Pesa checkout screen", "Faith Njeri", "backlog", "medium", 10.0),
                    ] {
                        tx.execute(
                            "INSERT INTO pm_tasks (id, project_id, title, assignee_name, status, priority, due_date, estimated_hours, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
                            params![Uuid::new_v4().to_string(), pid, title, assignee, status, prio, (today + Duration::days(10)).format("%Y-%m-%d").to_string(), hrs, now],
                        )?;
                    }
                    tx.execute(
                        "INSERT INTO pm_time_logs (id, project_id, member_name, log_date, hours, billable, hourly_rate_cents, billed, description, created_at)
                         VALUES (?1, ?2, 'David Otieno', ?3, 6.5, 1, 350000, 0, 'Prototype wireframes & usability review', ?4)",
                        params![Uuid::new_v4().to_string(), p2, today_str, now],
                    )?;
                    tx.execute(
                        "INSERT INTO pm_expenses (id, project_id, category, description, amount_cents, expense_date, account, reference, created_by, created_at)
                         VALUES (?1, ?2, 'Cloud Hosting', 'Staging VPS cluster & SSL certificates', 185000, ?3, 'Bank', 'PRJ-HOST-01', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), p1, today_str, creator_id, now],
                    )?;
                }
            }
            "hr_payroll" => {
                let e_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM hr_employees", [], |r| r.get(0))?;
                if e_count == 0 {
                    let e1 = Uuid::new_v4().to_string();
                    let e2 = Uuid::new_v4().to_string();
                    let e3 = Uuid::new_v4().to_string();
                    for (id, code, name, role, dept, base, allow, tax, acct, det) in [
                        (&e1, "EMP-001", "Grace Wambui", "Operations Manager", "Operations", 12500000_i64, 1500000_i64, 2400000_i64, "Bank", "KCB 1104829100"),
                        (&e2, "EMP-002", "Samuel Omondi", "Lead Technician", "Engineering", 8500000, 1000000, 1450000, "Mpesa", "+254 712 440 812"),
                        (&e3, "EMP-003", "Beatrice Mutua", "Accounts & Admin", "Finance", 7200000, 800000, 1100000, "Bank", "Equity 0190283746"),
                    ] {
                        tx.execute(
                            "INSERT INTO hr_employees (id, emp_code, full_name, role_title, department, employment_type, base_salary_cents, allowances_cents, tax_deduction_cents, other_deduction_cents, payout_account, payout_details, hire_date, status, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, 'full_time', ?6, ?7, ?8, 250000, ?9, ?10, ?11, 'active', ?12, ?12)",
                            params![id, code, name, role, dept, base, allow, tax, acct, det, (today - Duration::days(320)).format("%Y-%m-%d").to_string(), now],
                        )?;
                    }
                    tx.execute(
                        "INSERT INTO hr_leave_requests (id, employee_id, employee_name, leave_type, start_date, end_date, days, status, reason, created_at)
                         VALUES (?1, ?2, 'Samuel Omondi', 'annual', ?3, ?4, 3, 'pending', 'Family travel', ?5)",
                        params![Uuid::new_v4().to_string(), e2, (today + Duration::days(6)).format("%Y-%m-%d").to_string(), (today + Duration::days(9)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO hr_advances (id, employee_id, employee_name, amount_cents, repaid_cents, account, advance_date, status, notes, created_by, created_at)
                         VALUES (?1, ?2, 'Samuel Omondi', 1500000, 0, 'Mpesa', ?3, 'open', 'Mid-month advance — deduct next payroll', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), e2, (today - Duration::days(6)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                }
            }
            "crm_pipeline" => {
                let d_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM crm_deals", [], |r| r.get(0))?;
                if d_count == 0 {
                    let d1 = Uuid::new_v4().to_string();
                    let d2 = Uuid::new_v4().to_string();
                    let d3 = Uuid::new_v4().to_string();
                    for (id, code, title, contact, comp, stage, val, prob, src) in [
                        (&d1, "DEAL-2612-01", "Annual Fleet GPS Supply", "Peter Njoroge", "Rift Valley Hauliers", "negotiation", 6500000_i64, 80_i64, "Referral"),
                        (&d2, "DEAL-2612-02", "Retail Branch PoS Bundle (6 Tills)", "Aisha Hassan", "Coastline Supermart", "proposal", 4200000, 60, "Inbound"),
                        (&d3, "DEAL-2612-03", "Corporate Catering Retainer", "Kevin Kipchoge", "Kilimani Tech Hub", "qualified", 2800000, 35, "LinkedIn"),
                    ] {
                        tx.execute(
                            "INSERT INTO crm_deals (id, deal_code, title, contact_name, company_name, owner_name, stage, value_cents, probability_pct, expected_close_date, source, created_by, created_at, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, 'Sales Team', ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
                            params![id, code, title, contact, comp, stage, val, prob, (today + Duration::days(14)).format("%Y-%m-%d").to_string(), src, creator_id, now],
                        )?;
                    }
                    tx.execute(
                        "INSERT INTO crm_activities (id, deal_id, activity_type, summary, due_date, completed, created_by, created_at)
                         VALUES (?1, ?2, 'call', 'Confirm final hardware discount with procurement director', ?3, 0, ?4, ?5)",
                        params![Uuid::new_v4().to_string(), d1, (today + Duration::days(1)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                }
            }
            "subscriptions" => {
                let s_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM sub_plans", [], |r| r.get(0))?;
                if s_count == 0 {
                    let pl1 = Uuid::new_v4().to_string();
                    let pl2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO sub_plans (id, name, billing_cycle, price_cents, grace_days, description, active, created_at)
                         VALUES (?1, 'Pro Monthly Membership', 'monthly', 550000, 5, 'Full access + priority support', 1, ?2)",
                        params![pl1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO sub_plans (id, name, billing_cycle, price_cents, grace_days, description, active, created_at)
                         VALUES (?1, 'Enterprise Quarterly', 'quarterly', 1500000, 7, 'Team seats + quarterly review', 1, ?2)",
                        params![pl2, now],
                    )?;
                    tx.execute(
                        "INSERT INTO sub_members (id, member_code, plan_id, plan_name, billing_cycle, price_cents, member_name, phone, email, status, start_date, next_billing_date, last_paid_date, total_paid_cents, created_at, updated_at)
                         VALUES (?1, 'SUB-2612-01', ?2, 'Pro Monthly Membership', 'monthly', 550000, 'Lydia Chebet', '+254 701 334 900', 'lydia@example.com', 'active', ?3, ?4, ?3, 550000, ?5, ?5)",
                        params![Uuid::new_v4().to_string(), pl1, (today - Duration::days(12)).format("%Y-%m-%d").to_string(), (today + Duration::days(18)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO sub_members (id, member_code, plan_id, plan_name, billing_cycle, price_cents, member_name, phone, email, status, start_date, next_billing_date, last_paid_date, total_paid_cents, created_at, updated_at)
                         VALUES (?1, 'SUB-2612-02', ?2, 'Enterprise Quarterly', 'quarterly', 1500000, 'Westlands Co-Work Ltd', '+254 720 882 110', 'billing@westlandscowork.example', 'active', ?3, ?4, ?3, 1500000, ?5, ?5)",
                        params![Uuid::new_v4().to_string(), pl2, (today - Duration::days(98)).format("%Y-%m-%d").to_string(), (today - Duration::days(8)).format("%Y-%m-%d").to_string(), now],
                    )?;
                }
            }
            "assets" => {
                let a_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM fixed_assets", [], |r| r.get(0))?;
                if a_count == 0 {
                    let a1 = Uuid::new_v4().to_string();
                    let a2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO fixed_assets (id, asset_tag, name, category, serial_number, purchase_date, purchase_cost_cents, salvage_value_cents, useful_life_years, custodian_name, location, status, next_service_date, created_at, updated_at)
                         VALUES (?1, 'AST-GEN-01', '30kVA Standby Diesel Generator', 'Machinery', 'PERK-30K-8821', ?2, 185000000, 25000000, 10, 'Facilities Team', 'HQ Compound', 'active', ?3, ?4, ?4)",
                        params![a1, (today - Duration::days(410)).format("%Y-%m-%d").to_string(), (today + Duration::days(12)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO fixed_assets (id, asset_tag, name, category, serial_number, purchase_date, purchase_cost_cents, salvage_value_cents, useful_life_years, custodian_name, location, status, next_service_date, created_at, updated_at)
                         VALUES (?1, 'AST-IT-04', 'MacBook Pro 16\" M3', 'IT Hardware', 'C02YM429MD6R', ?2, 34000000, 4000000, 4, 'David Otieno', 'Design Desk', 'active', NULL, ?3, ?3)",
                        params![a2, (today - Duration::days(180)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO asset_maintenance (id, asset_id, asset_tag, asset_name, work_type, description, vendor_name, scheduled_date, cost_cents, account, status, created_by, created_at)
                         VALUES (?1, ?2, 'AST-GEN-01', '30kVA Standby Diesel Generator', 'preventive', '250-hour oil & fuel filter service', 'PowerCare Engineers', ?3, 1850000, 'Bank', 'scheduled', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), a1, (today + Duration::days(5)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                }
            }
            "helpdesk" => {
                let t_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM hd_tickets", [], |r| r.get(0))?;
                if t_count == 0 {
                    let t1 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO hd_tickets (id, ticket_code, subject, description, customer_name, customer_phone, category, priority, status, assignee_name, sla_due_at, billable_cents, amount_paid_cents, payment_status, created_by, created_at, updated_at)
                         VALUES (?1, 'TKT-2612-01', 'Thermal receipt printer paper jam & calibration', 'Printer feeds blank slips after firmware update', 'Umoja Mini-Mart', '+254 711 553 201', 'Hardware Repair', 'urgent', 'in_progress', 'Samuel Omondi', ?2, 350000, 0, 'unpaid', ?3, ?4, ?4)",
                        params![t1, (Utc::now() + Duration::hours(3)).to_rfc3339(), creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO hd_tickets (id, ticket_code, subject, description, customer_name, customer_phone, category, priority, status, assignee_name, sla_due_at, billable_cents, amount_paid_cents, payment_status, created_by, created_at, updated_at)
                         VALUES (?1, 'TKT-2612-02', 'Add 2 new cashier logins for weekend shift', 'Need restricted PoS-only roles created', 'Coastline Supermart', '+254 722 908 114', 'Account Setup', 'medium', 'open', 'Support Desk', ?2, 0, 0, 'none', ?3, ?4, ?4)",
                        params![Uuid::new_v4().to_string(), (Utc::now() + Duration::hours(20)).to_rfc3339(), creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO hd_comments (id, ticket_id, author_name, is_internal, body, created_at)
                         VALUES (?1, ?2, 'Samuel Omondi', 1, 'Replacement thermal sensor head confirmed in store; visiting site at 2 PM.', ?3)",
                        params![Uuid::new_v4().to_string(), t1, now],
                    )?;
                }
            }
            "clinic" => {
                let c_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM clinic_patients", [], |r| r.get(0))?;
                if c_count == 0 {
                    let pt1 = Uuid::new_v4().to_string();
                    let pt2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO clinic_patients (id, patient_code, full_name, phone, date_of_birth, gender, blood_group, allergies, insurance_provider, insurance_number, created_at, updated_at)
                         VALUES (?1, 'PAT-2612-01', 'Esther Nyambura', '+254 718 220 441', '1991-06-14', 'Female', 'O+', 'Penicillin', 'Jubilee Health', 'JUB-884120', ?2, ?2)",
                        params![pt1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO clinic_patients (id, patient_code, full_name, phone, date_of_birth, gender, blood_group, allergies, insurance_provider, insurance_number, created_at, updated_at)
                         VALUES (?1, 'PAT-2612-02', 'Joseph Kariuki', '+254 729 661 003', '1985-11-02', 'Male', 'A+', 'None known', '', '', ?2, ?2)",
                        params![pt2, now],
                    )?;
                    tx.execute(
                        "INSERT INTO pharmacy_batches (id, product_name, batch_no, expiry_date, qty_remaining, unit_cost_cents, unit_price_cents, created_at)
                         VALUES (?1, 'Amoxicillin 500mg Caps (Strip of 10)', 'AMX-26A', ?2, 48, 12000, 35000, ?3)",
                        params![Uuid::new_v4().to_string(), (today + Duration::days(240)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO pharmacy_batches (id, product_name, batch_no, expiry_date, qty_remaining, unit_cost_cents, unit_price_cents, created_at)
                         VALUES (?1, 'Paracetamol 500mg Tabs (Strip of 10)', 'PCM-25Z', ?2, 18, 4500, 15000, ?3)",
                        params![Uuid::new_v4().to_string(), (today + Duration::days(32)).format("%Y-%m-%d").to_string(), now],
                    )?;
                    tx.execute(
                        "INSERT INTO clinic_visits (id, visit_code, patient_id, patient_name, doctor_name, visit_date, chief_complaint, diagnosis, prescription_notes, consultation_fee_cents, pharmacy_total_cents, total_cents, insurance_covered_cents, amount_paid_cents, payment_status, status, items_json, created_by, created_at, updated_at)
                         VALUES (?1, 'VST-2612-01', ?2, 'Esther Nyambura', 'Dr. Fatuma Ali', ?3, 'Persistent fever and sore throat (3 days)', 'Acute bacterial pharyngitis', 'Azithromycin 500mg OD x3 days (penicillin-allergic)', 250000, 0, 250000, 0, 0, 'unpaid', 'dispensing', '[]', ?4, ?5, ?5)",
                        params![Uuid::new_v4().to_string(), pt1, today_str, creator_id, now],
                    )?;
                }
            }
            "workshop" => {
                let v_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM ws_vehicles", [], |r| r.get(0))?;
                if v_count == 0 {
                    let v1 = Uuid::new_v4().to_string();
                    let v2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO ws_vehicles (id, plate_number, make, model, year, color, owner_name, owner_phone, mileage_km, created_at, updated_at)
                         VALUES (?1, 'KDJ 412M', 'Toyota', 'Fielder', 2018, 'Silver', 'Martin Ndegwa', '+254 714 902 331', 84200, ?2, ?2)",
                        params![v1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ws_vehicles (id, plate_number, make, model, year, color, owner_name, owner_phone, mileage_km, created_at, updated_at)
                         VALUES (?1, 'KDM 809K', 'Subaru', 'Forester', 2019, 'Pearl White', 'Caroline Achieng', '+254 726 118 450', 61500, ?2, ?2)",
                        params![v2, now],
                    )?;
                    let lines = serde_json::json!([
                        {"kind":"part","product_id":null,"description":"5W-30 Full Synthetic Engine Oil (4L)","quantity":1.0,"unit_price_cents":580000,"line_total_cents":580000},
                        {"kind":"part","product_id":null,"description":"Front Ceramic Brake Pads Set","quantity":1.0,"unit_price_cents":450000,"line_total_cents":450000},
                        {"kind":"labor","product_id":null,"description":"Major Service & Brake Overhaul Labor","quantity":1.0,"unit_price_cents":350000,"line_total_cents":350000}
                    ]).to_string();
                    tx.execute(
                        "INSERT INTO ws_job_cards (id, job_code, vehicle_id, plate_number, vehicle_label, owner_name, owner_phone, mechanic_name, complaint, diagnosis, status, lines_json, parts_cents, labor_cents, total_cents, amount_paid_cents, payment_status, mileage_in, created_by, created_at, updated_at)
                         VALUES (?1, 'JOB-2612-01', ?2, 'KDJ 412M', '2018 Toyota Fielder', 'Martin Ndegwa', '+254 714 902 331', 'John Mwema', '80,000km service & front brake squeal', 'Front pads worn to 2mm; oil filter due', 'in_bay', ?3, 1030000, 350000, 1380000, 0, 'unpaid', 84200, ?4, ?5, ?5)",
                        params![Uuid::new_v4().to_string(), v1, lines, creator_id, now],
                    )?;
                }
            }
            "academy" => {
                let c_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM edu_courses", [], |r| r.get(0))?;
                if c_count == 0 {
                    let c1 = Uuid::new_v4().to_string();
                    let s1 = Uuid::new_v4().to_string();
                    let s2 = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO edu_courses (id, code, title, instructor_name, term_label, fee_cents, capacity, schedule_text, status, created_at)
                         VALUES (?1, 'FS-101', 'Full-Stack Web Engineering Bootcamp', 'Eng. Victor Ochieng', 'Term 1 2026', 4500000, 25, 'Mon–Thu · 6:00 PM – 8:30 PM', 'active', ?2)",
                        params![c1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO edu_students (id, student_code, full_name, guardian_name, phone, email, status, created_at)
                         VALUES (?1, 'STU-2601', 'Brenda Wanjiru', 'Paul Wanjiru', '+254 705 112 889', 'brenda@example.com', 'active', ?2)",
                        params![s1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO edu_students (id, student_code, full_name, guardian_name, phone, email, status, created_at)
                         VALUES (?1, 'STU-2602', 'Ian Kiprotich', 'Self', '+254 719 778 231', 'ian@example.com', 'active', ?2)",
                        params![s2, now],
                    )?;
                    tx.execute(
                        "INSERT INTO edu_enrollments (id, course_id, course_title, term_label, student_id, student_name, fee_cents, discount_cents, paid_cents, status, enrolled_date, created_at)
                         VALUES (?1, ?2, 'Full-Stack Web Engineering Bootcamp', 'Term 1 2026', ?3, 'Brenda Wanjiru', 4500000, 0, 2500000, 'enrolled', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), c1, s1, today_str, now],
                    )?;
                    tx.execute(
                        "INSERT INTO edu_enrollments (id, course_id, course_title, term_label, student_id, student_name, fee_cents, discount_cents, paid_cents, status, enrolled_date, created_at)
                         VALUES (?1, ?2, 'Full-Stack Web Engineering Bootcamp', 'Term 1 2026', ?3, 'Ian Kiprotich', 4500000, 500000, 4000000, 'enrolled', ?4, ?5)",
                        params![Uuid::new_v4().to_string(), c1, s2, today_str, now],
                    )?;
                }
            }
            "events" => {
                let ev_count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM ev_events", [], |r| r.get(0))?;
                if ev_count == 0 {
                    let ev1 = Uuid::new_v4().to_string();
                    let t_reg = Uuid::new_v4().to_string();
                    let t_vip = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO ev_events (id, event_code, title, venue, event_date, start_time, capacity, status, description, created_by, created_at, updated_at)
                         VALUES (?1, 'EVT-2612-01', 'Nairobi Founders & SME Summit', 'Sarit Expo Centre', ?2, '09:00', 250, 'on_sale', 'Full-day entrepreneurship conference, expo & networking', ?3, ?4, ?4)",
                        params![ev1, (today + Duration::days(18)).format("%Y-%m-%d").to_string(), creator_id, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ev_tiers (id, event_id, name, price_cents, capacity, sold_count, created_at)
                         VALUES (?1, ?2, 'Regular Pass', 250000, 200, 2, ?3)",
                        params![t_reg, ev1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ev_tiers (id, event_id, name, price_cents, capacity, sold_count, created_at)
                         VALUES (?1, ?2, 'VIP Lounge Pass', 750000, 50, 1, ?3)",
                        params![t_vip, ev1, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ev_tickets (id, ticket_code, event_id, event_title, tier_id, tier_name, attendee_name, attendee_phone, quantity, total_cents, payment_summary, checked_in, created_at)
                         VALUES (?1, 'BZY-EVT-261201', ?2, 'Nairobi Founders & SME Summit', ?3, 'Regular Pass', 'Miriam Muthoni', '+254 713 884 120', 2, 500000, 'M-Pesa', 0, ?4)",
                        params![Uuid::new_v4().to_string(), ev1, t_reg, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ev_tickets (id, ticket_code, event_id, event_title, tier_id, tier_name, attendee_name, attendee_phone, quantity, total_cents, payment_summary, checked_in, created_at)
                         VALUES (?1, 'BZY-EVT-261202', ?2, 'Nairobi Founders & SME Summit', ?3, 'VIP Lounge Pass', 'Daniel Kimani', '+254 722 310 558', 1, 750000, 'Bank', 1, ?4)",
                        params![Uuid::new_v4().to_string(), ev1, t_vip, now],
                    )?;
                    tx.execute(
                        "INSERT INTO ev_expenses (id, event_id, category, vendor_name, description, amount_cents, account, expense_date, created_by, created_at)
                         VALUES (?1, ?2, 'AV & Staging', 'SoundWave Pro Kenya', 'Stage PA system, lighting & LED backdrop deposit', 320000, 'Bank', ?3, ?4, ?5)",
                        params![Uuid::new_v4().to_string(), ev1, today_str, creator_id, now],
                    )?;
                }
            }
            _ => {}
        }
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
