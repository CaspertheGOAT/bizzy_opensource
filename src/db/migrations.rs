use chrono::Utc;
use rusqlite::{Connection, params};

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "initial_schema",
        sql: r#"
        CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            company_name TEXT NOT NULL DEFAULT 'Bizzy Workspace',
            tagline TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            phone TEXT NOT NULL DEFAULT '',
            address TEXT NOT NULL DEFAULT '',
            tax_id TEXT NOT NULL DEFAULT '',
            currency_code TEXT NOT NULL DEFAULT 'USD',
            currency_symbol TEXT NOT NULL DEFAULT '$',
            default_tax_rate REAL NOT NULL DEFAULT 0.0,
            invoice_prefix TEXT NOT NULL DEFAULT 'INV',
            payment_terms_days INTEGER NOT NULL DEFAULT 30,
            fiscal_year_start_month INTEGER NOT NULL DEFAULT 1,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            email TEXT NOT NULL UNIQUE COLLATE NOCASE,
            full_name TEXT NOT NULL,
            role TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin', 'manager', 'member')),
            password_hash TEXT NOT NULL,
            active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sessions (
            token_hash TEXT PRIMARY KEY,
            user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            expires_at TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
        CREATE INDEX IF NOT EXISTS idx_sessions_expires_at ON sessions(expires_at);

        CREATE TABLE IF NOT EXISTS contacts (
            id TEXT PRIMARY KEY,
            kind TEXT NOT NULL DEFAULT 'customer' CHECK (kind IN ('customer', 'supplier', 'both')),
            name TEXT NOT NULL,
            contact_person TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            phone TEXT NOT NULL DEFAULT '',
            address TEXT NOT NULL DEFAULT '',
            tax_id TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'lead', 'inactive')),
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_contacts_kind_status ON contacts(kind, status);

        CREATE TABLE IF NOT EXISTS products (
            id TEXT PRIMARY KEY,
            sku TEXT NOT NULL UNIQUE COLLATE NOCASE,
            name TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT 'product' CHECK (kind IN ('product', 'service')),
            category TEXT NOT NULL DEFAULT 'General',
            description TEXT NOT NULL DEFAULT '',
            unit_cost_cents INTEGER NOT NULL DEFAULT 0,
            unit_price_cents INTEGER NOT NULL DEFAULT 0,
            stock_qty INTEGER NOT NULL DEFAULT 0,
            reorder_level INTEGER NOT NULL DEFAULT 5,
            active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_products_category ON products(category);

        CREATE TABLE IF NOT EXISTS invoices (
            id TEXT PRIMARY KEY,
            invoice_number TEXT NOT NULL UNIQUE COLLATE NOCASE,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            contact_name_snapshot TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'sent', 'paid', 'overdue', 'cancelled')),
            issue_date TEXT NOT NULL,
            due_date TEXT NOT NULL,
            paid_date TEXT,
            subtotal_cents INTEGER NOT NULL DEFAULT 0,
            discount_cents INTEGER NOT NULL DEFAULT 0,
            tax_rate REAL NOT NULL DEFAULT 0.0,
            tax_cents INTEGER NOT NULL DEFAULT 0,
            total_cents INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT '',
            stock_deducted INTEGER NOT NULL DEFAULT 0,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_invoices_status ON invoices(status);
        CREATE INDEX IF NOT EXISTS idx_invoices_issue_date ON invoices(issue_date);
        CREATE INDEX IF NOT EXISTS idx_invoices_due_date ON invoices(due_date);
        CREATE INDEX IF NOT EXISTS idx_invoices_contact_id ON invoices(contact_id);

        CREATE TABLE IF NOT EXISTS invoice_items (
            id TEXT PRIMARY KEY,
            invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
            product_id TEXT REFERENCES products(id) ON DELETE SET NULL,
            description TEXT NOT NULL,
            quantity REAL NOT NULL DEFAULT 1.0,
            unit_price_cents INTEGER NOT NULL DEFAULT 0,
            line_total_cents INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_invoice_items_invoice_id ON invoice_items(invoice_id);

        CREATE TABLE IF NOT EXISTS transactions (
            id TEXT PRIMARY KEY,
            kind TEXT NOT NULL CHECK (kind IN ('income', 'expense')),
            category TEXT NOT NULL,
            description TEXT NOT NULL,
            amount_cents INTEGER NOT NULL CHECK (amount_cents >= 0),
            tx_date TEXT NOT NULL,
            payment_method TEXT NOT NULL DEFAULT 'bank_transfer',
            reference TEXT NOT NULL DEFAULT '',
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            invoice_id TEXT REFERENCES invoices(id) ON DELETE SET NULL,
            tax_deductible INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(tx_date);
        CREATE INDEX IF NOT EXISTS idx_transactions_kind_date ON transactions(kind, tx_date);
        CREATE INDEX IF NOT EXISTS idx_transactions_category ON transactions(category);
        CREATE UNIQUE INDEX IF NOT EXISTS idx_transactions_invoice_id ON transactions(invoice_id) WHERE invoice_id IS NOT NULL;

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'in_progress', 'done')),
            priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low', 'medium', 'high')),
            due_date TEXT,
            assignee_id TEXT REFERENCES users(id) ON DELETE SET NULL,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
        CREATE INDEX IF NOT EXISTS idx_tasks_due_date ON tasks(due_date);
    "#,
    },
    Migration {
        version: 2,
        name: "industry_modules_and_money_accounts",
        sql: r#"
        -- Workspace industry modules configuration
        ALTER TABLE settings ADD COLUMN primary_module TEXT NOT NULL DEFAULT 'retail';
        ALTER TABLE settings ADD COLUMN enabled_modules TEXT NOT NULL DEFAULT '["retail"]';

        -- Money account & module attribution on transactions
        ALTER TABLE transactions ADD COLUMN account TEXT NOT NULL DEFAULT 'Cash';
        ALTER TABLE transactions ADD COLUMN module TEXT NOT NULL DEFAULT 'general';
        ALTER TABLE transactions ADD COLUMN mpesa_code TEXT NOT NULL DEFAULT '';
        CREATE INDEX IF NOT EXISTS idx_transactions_account ON transactions(account);
        CREATE INDEX IF NOT EXISTS idx_transactions_module ON transactions(module);

        -- Money transfers between Cash, M-Pesa, and Bank
        CREATE TABLE IF NOT EXISTS money_transfers (
            id TEXT PRIMARY KEY,
            from_account TEXT NOT NULL CHECK (from_account IN ('Cash', 'Mpesa', 'Bank')),
            to_account TEXT NOT NULL CHECK (to_account IN ('Cash', 'Mpesa', 'Bank')),
            amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
            fee_cents INTEGER NOT NULL DEFAULT 0 CHECK (fee_cents >= 0),
            reference TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            transfer_date TEXT NOT NULL,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_money_transfers_date ON money_transfers(transfer_date);

        -- Trade credit limit on contacts (Wholesale)
        ALTER TABLE contacts ADD COLUMN credit_limit_cents INTEGER NOT NULL DEFAULT 0;

        -- Extended product fields (Retail variants, Wholesale packs/price breaks, Manufacturing role)
        ALTER TABLE products ADD COLUMN wholesale_price_cents INTEGER NOT NULL DEFAULT 0;
        ALTER TABLE products ADD COLUMN pack_size INTEGER NOT NULL DEFAULT 1;
        ALTER TABLE products ADD COLUMN pack_name TEXT NOT NULL DEFAULT 'pack';
        ALTER TABLE products ADD COLUMN price_breaks_json TEXT NOT NULL DEFAULT '[]';
        ALTER TABLE products ADD COLUMN variants_json TEXT NOT NULL DEFAULT '[]';
        ALTER TABLE products ADD COLUMN manufacturing_role TEXT NOT NULL DEFAULT 'none';
        ALTER TABLE products ADD COLUMN uom TEXT NOT NULL DEFAULT 'pcs';

        -- Module attribution on invoices
        ALTER TABLE invoices ADD COLUMN module TEXT NOT NULL DEFAULT 'general';

        -- 1. Retail & Shared PoS Sales + Supplier Purchase Orders
        CREATE TABLE IF NOT EXISTS pos_sales (
            id TEXT PRIMARY KEY,
            sale_code TEXT NOT NULL UNIQUE,
            module TEXT NOT NULL DEFAULT 'retail',
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            customer_name TEXT NOT NULL DEFAULT 'Walk-in Customer',
            subtotal_cents INTEGER NOT NULL DEFAULT 0,
            discount_cents INTEGER NOT NULL DEFAULT 0,
            total_cents INTEGER NOT NULL DEFAULT 0,
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payment_status TEXT NOT NULL DEFAULT 'paid' CHECK (payment_status IN ('paid', 'partial', 'unpaid')),
            payment_summary TEXT NOT NULL DEFAULT 'Cash',
            payments_json TEXT NOT NULL DEFAULT '[]',
            items_json TEXT NOT NULL DEFAULT '[]',
            served_by TEXT NOT NULL DEFAULT '',
            returned INTEGER NOT NULL DEFAULT 0,
            returned_at TEXT,
            return_reason TEXT NOT NULL DEFAULT '',
            quote_id TEXT,
            notes TEXT NOT NULL DEFAULT '',
            sale_date TEXT NOT NULL,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pos_sales_module_date ON pos_sales(module, sale_date);

        CREATE TABLE IF NOT EXISTS purchase_orders (
            id TEXT PRIMARY KEY,
            po_code TEXT NOT NULL UNIQUE,
            supplier_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            supplier_name TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'received', 'cancelled')),
            items_json TEXT NOT NULL DEFAULT '[]',
            total_cents INTEGER NOT NULL DEFAULT 0,
            paid_account TEXT NOT NULL DEFAULT 'Bank',
            expected_date TEXT,
            received_at TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );

        -- 2. Wholesale Quotations
        CREATE TABLE IF NOT EXISTS quotations (
            id TEXT PRIMARY KEY,
            quote_no TEXT NOT NULL UNIQUE,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            customer_name TEXT NOT NULL,
            items_json TEXT NOT NULL DEFAULT '[]',
            subtotal_cents INTEGER NOT NULL DEFAULT 0,
            discount_cents INTEGER NOT NULL DEFAULT 0,
            total_cents INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'converted', 'cancelled')),
            valid_until TEXT NOT NULL,
            converted_sale_id TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        -- 3. Restaurant Menu Items & Kitchen Orders
        CREATE TABLE IF NOT EXISTS menu_items (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT 'Mains',
            description TEXT NOT NULL DEFAULT '',
            price_cents INTEGER NOT NULL DEFAULT 0,
            available INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS restaurant_orders (
            id TEXT PRIMARY KEY,
            order_code TEXT NOT NULL UNIQUE,
            table_label TEXT NOT NULL DEFAULT 'Takeaway',
            waiter_name TEXT NOT NULL DEFAULT '',
            items_json TEXT NOT NULL DEFAULT '[]',
            total_cents INTEGER NOT NULL DEFAULT 0,
            order_status TEXT NOT NULL DEFAULT 'received' CHECK (order_status IN ('received', 'preparing', 'ready', 'served', 'cancelled')),
            payment_status TEXT NOT NULL DEFAULT 'open_tab' CHECK (payment_status IN ('paid', 'open_tab', 'refunded')),
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payments_json TEXT NOT NULL DEFAULT '[]',
            paid_at TEXT,
            notes TEXT NOT NULL DEFAULT '',
            order_date TEXT NOT NULL,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_restaurant_orders_status ON restaurant_orders(order_status, payment_status);

        -- 4. Hotel Rooms & Date-Based Bookings
        CREATE TABLE IF NOT EXISTS hotel_rooms (
            id TEXT PRIMARY KEY,
            room_number TEXT NOT NULL UNIQUE,
            room_type TEXT NOT NULL DEFAULT 'Standard',
            price_per_night_cents INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'available' CHECK (status IN ('available', 'occupied', 'requires_cleaning', 'maintenance')),
            assigned_cleaner TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS hotel_bookings (
            id TEXT PRIMARY KEY,
            booking_code TEXT NOT NULL UNIQUE,
            room_id TEXT NOT NULL REFERENCES hotel_rooms(id) ON DELETE RESTRICT,
            room_number TEXT NOT NULL,
            room_type TEXT NOT NULL,
            price_per_night_cents INTEGER NOT NULL,
            guest_name TEXT NOT NULL,
            guest_phone TEXT NOT NULL DEFAULT '',
            guest_email TEXT NOT NULL DEFAULT '',
            check_in_date TEXT NOT NULL,
            check_out_date TEXT NOT NULL,
            nights INTEGER NOT NULL DEFAULT 1,
            total_cents INTEGER NOT NULL DEFAULT 0,
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payments_json TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'reserved' CHECK (status IN ('reserved', 'checked_in', 'checked_out', 'cancelled')),
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_hotel_bookings_room_dates ON hotel_bookings(room_id, status, check_in_date, check_out_date);

        -- 5. Service Appointments & Staff Commissions
        CREATE TABLE IF NOT EXISTS service_appointments (
            id TEXT PRIMARY KEY,
            client_name TEXT NOT NULL,
            client_phone TEXT NOT NULL DEFAULT '',
            service_product_id TEXT REFERENCES products(id) ON DELETE SET NULL,
            service_name TEXT NOT NULL,
            price_cents INTEGER NOT NULL DEFAULT 0,
            staff_name TEXT NOT NULL DEFAULT '',
            commission_rate REAL NOT NULL DEFAULT 10.0,
            scheduled_at TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'confirmed', 'completed', 'no_show', 'cancelled')),
            sale_id TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS staff_commissions (
            id TEXT PRIMARY KEY,
            staff_name TEXT NOT NULL,
            module TEXT NOT NULL DEFAULT 'service',
            sale_id TEXT NOT NULL,
            sale_amount_cents INTEGER NOT NULL DEFAULT 0,
            rate_pct REAL NOT NULL DEFAULT 0.0,
            commission_cents INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'paid')),
            paid_at TEXT,
            created_at TEXT NOT NULL
        );

        -- 6. Courier Vehicles & Parcel Shipments
        CREATE TABLE IF NOT EXISTS courier_vehicles (
            id TEXT PRIMARY KEY,
            plate_number TEXT NOT NULL UNIQUE,
            vehicle_type TEXT NOT NULL DEFAULT 'Van',
            driver_name TEXT NOT NULL,
            driver_phone TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'in_service', 'inactive')),
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS courier_shipments (
            id TEXT PRIMARY KEY,
            tracking_id TEXT NOT NULL UNIQUE,
            sender_name TEXT NOT NULL,
            sender_phone TEXT NOT NULL DEFAULT '',
            recipient_name TEXT NOT NULL,
            recipient_phone TEXT NOT NULL DEFAULT '',
            origin TEXT NOT NULL,
            destination TEXT NOT NULL,
            package_desc TEXT NOT NULL,
            fee_cents INTEGER NOT NULL DEFAULT 0,
            payment_mode TEXT NOT NULL DEFAULT 'prepaid' CHECK (payment_mode IN ('prepaid', 'pay_on_delivery')),
            payment_status TEXT NOT NULL DEFAULT 'paid' CHECK (payment_status IN ('paid', 'pending')),
            payments_json TEXT NOT NULL DEFAULT '[]',
            delivery_status TEXT NOT NULL DEFAULT 'dispatched' CHECK (delivery_status IN ('dispatched', 'in_transit', 'delivered', 'returned')),
            vehicle_id TEXT REFERENCES courier_vehicles(id) ON DELETE SET NULL,
            vehicle_plate TEXT NOT NULL DEFAULT '',
            return_reason TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            dispatched_at TEXT NOT NULL,
            delivered_at TEXT,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_courier_shipments_status ON courier_shipments(delivery_status);

        -- 7. Real Estate Properties, Units & Leases
        CREATE TABLE IF NOT EXISTS re_properties (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            property_type TEXT NOT NULL DEFAULT 'Rental Building',
            location TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS re_units (
            id TEXT PRIMARY KEY,
            property_id TEXT NOT NULL REFERENCES re_properties(id) ON DELETE CASCADE,
            unit_number TEXT NOT NULL,
            unit_type TEXT NOT NULL DEFAULT '1BR',
            floor TEXT NOT NULL DEFAULT 'Ground',
            monthly_rent_cents INTEGER NOT NULL DEFAULT 0,
            is_available INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            UNIQUE(property_id, unit_number)
        );

        CREATE TABLE IF NOT EXISTS re_leases (
            id TEXT PRIMARY KEY,
            property_id TEXT NOT NULL REFERENCES re_properties(id) ON DELETE RESTRICT,
            property_name TEXT NOT NULL,
            unit_id TEXT NOT NULL REFERENCES re_units(id) ON DELETE RESTRICT,
            unit_number TEXT NOT NULL,
            tenant_name TEXT NOT NULL,
            tenant_phone TEXT NOT NULL DEFAULT '',
            tenant_email TEXT NOT NULL DEFAULT '',
            monthly_rent_cents INTEGER NOT NULL DEFAULT 0,
            deposit_cents INTEGER NOT NULL DEFAULT 0,
            deposit_paid_cents INTEGER NOT NULL DEFAULT 0,
            start_date TEXT NOT NULL,
            end_date TEXT NOT NULL,
            paid_until TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'terminated')),
            deposit_refunded_cents INTEGER NOT NULL DEFAULT 0,
            deposit_retained_cents INTEGER NOT NULL DEFAULT 0,
            terminated_at TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        -- 8. Manufacturing Warehouses, BOM Recipes, Orders & Production Runs
        CREATE TABLE IF NOT EXISTS mfg_warehouses (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            location TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS mfg_recipes (
            id TEXT PRIMARY KEY,
            finished_product_id TEXT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
            material_product_id TEXT NOT NULL REFERENCES products(id) ON DELETE CASCADE,
            quantity_per_unit REAL NOT NULL CHECK (quantity_per_unit > 0),
            UNIQUE(finished_product_id, material_product_id)
        );

        CREATE TABLE IF NOT EXISTS mfg_orders (
            id TEXT PRIMARY KEY,
            mo_code TEXT NOT NULL UNIQUE,
            warehouse_id TEXT REFERENCES mfg_warehouses(id) ON DELETE SET NULL,
            warehouse_name TEXT NOT NULL DEFAULT 'Main Warehouse',
            finished_product_id TEXT NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
            finished_product_name TEXT NOT NULL,
            target_qty REAL NOT NULL CHECK (target_qty > 0),
            yield_qty REAL NOT NULL DEFAULT 0,
            scrap_qty REAL NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned', 'staged', 'in_progress', 'qc_holding', 'done', 'failed')),
            materials_json TEXT NOT NULL DEFAULT '[]',
            overhead_cents INTEGER NOT NULL DEFAULT 0,
            unit_cost_cents INTEGER NOT NULL DEFAULT 0,
            total_cost_cents INTEGER NOT NULL DEFAULT 0,
            rework_count INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            completed_at TEXT
        );

        CREATE TABLE IF NOT EXISTS mfg_runs (
            id TEXT PRIMARY KEY,
            batch_code TEXT NOT NULL UNIQUE,
            source TEXT NOT NULL DEFAULT 'quick_log' CHECK (source IN ('mo', 'quick_log')),
            mo_id TEXT REFERENCES mfg_orders(id) ON DELETE SET NULL,
            warehouse_name TEXT NOT NULL DEFAULT 'Main Warehouse',
            finished_product_id TEXT NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
            finished_product_name TEXT NOT NULL,
            yield_qty REAL NOT NULL,
            scrap_qty REAL NOT NULL DEFAULT 0,
            unit_cost_cents INTEGER NOT NULL DEFAULT 0,
            total_cost_cents INTEGER NOT NULL DEFAULT 0,
            overhead_cents INTEGER NOT NULL DEFAULT 0,
            run_date TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
    "#,
    },
    Migration {
        version: 3,
        name: "restaurant_tables",
        sql: r#"
        CREATE TABLE IF NOT EXISTS restaurant_tables (
            id TEXT PRIMARY KEY,
            label TEXT NOT NULL UNIQUE COLLATE NOCASE,
            seats INTEGER NOT NULL DEFAULT 4 CHECK (seats >= 1),
            zone TEXT NOT NULL DEFAULT 'Main Dining',
            created_at TEXT NOT NULL
        );
    "#,
    },
    Migration {
        version: 4,
        name: "business_logo",
        sql: r#"
        ALTER TABLE settings ADD COLUMN logo_data_url TEXT NOT NULL DEFAULT '';
    "#,
    },
];

pub fn run(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    for migration in MIGRATIONS {
        let already_applied: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
            params![migration.version],
            |row| row.get(0),
        )?;

        if !already_applied {
            tracing::info!(
                version = migration.version,
                name = migration.name,
                "Applying database migration"
            );
            let tx = conn.transaction()?;
            tx.execute_batch(migration.sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
                params![migration.version, migration.name, Utc::now().to_rfc3339()],
            )?;
            tx.commit()?;
        }
    }

    // Ensure singleton settings row exists
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO settings (id, updated_at) VALUES (1, ?1)",
        params![now],
    )?;

    Ok(())
}
