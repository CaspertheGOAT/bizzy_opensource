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
    Migration {
        version: 5,
        name: "extended_business_and_vertical_modules",
        sql: r#"
        -- 9. Project Management (projects)
        CREATE TABLE IF NOT EXISTS pm_projects (
            id TEXT PRIMARY KEY,
            code TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            client_contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            client_name TEXT NOT NULL DEFAULT 'Internal',
            manager_name TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('planning', 'active', 'on_hold', 'completed', 'cancelled')),
            billing_type TEXT NOT NULL DEFAULT 'fixed' CHECK (billing_type IN ('fixed', 'hourly', 'retainer')),
            budget_cents INTEGER NOT NULL DEFAULT 0,
            hourly_rate_cents INTEGER NOT NULL DEFAULT 0,
            start_date TEXT NOT NULL,
            due_date TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pm_projects_status ON pm_projects(status);

        CREATE TABLE IF NOT EXISTS pm_milestones (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES pm_projects(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            due_date TEXT,
            amount_cents INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'in_progress', 'completed', 'billed')),
            paid_cents INTEGER NOT NULL DEFAULT 0,
            invoice_id TEXT REFERENCES invoices(id) ON DELETE SET NULL,
            notes TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pm_milestones_project ON pm_milestones(project_id);

        CREATE TABLE IF NOT EXISTS pm_tasks (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES pm_projects(id) ON DELETE CASCADE,
            milestone_id TEXT REFERENCES pm_milestones(id) ON DELETE SET NULL,
            title TEXT NOT NULL,
            assignee_name TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'backlog' CHECK (status IN ('backlog', 'in_progress', 'review', 'done')),
            priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low', 'medium', 'high')),
            due_date TEXT,
            estimated_hours REAL NOT NULL DEFAULT 0.0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pm_tasks_project_status ON pm_tasks(project_id, status);

        CREATE TABLE IF NOT EXISTS pm_time_logs (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES pm_projects(id) ON DELETE CASCADE,
            task_id TEXT REFERENCES pm_tasks(id) ON DELETE SET NULL,
            member_name TEXT NOT NULL,
            log_date TEXT NOT NULL,
            hours REAL NOT NULL CHECK (hours > 0),
            billable INTEGER NOT NULL DEFAULT 1,
            hourly_rate_cents INTEGER NOT NULL DEFAULT 0,
            billed INTEGER NOT NULL DEFAULT 0,
            description TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pm_time_logs_project ON pm_time_logs(project_id);

        CREATE TABLE IF NOT EXISTS pm_expenses (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES pm_projects(id) ON DELETE CASCADE,
            category TEXT NOT NULL DEFAULT 'Project Expense',
            description TEXT NOT NULL,
            amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
            expense_date TEXT NOT NULL,
            account TEXT NOT NULL DEFAULT 'Bank',
            reference TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_pm_expenses_project ON pm_expenses(project_id);

        -- 10. HR & Payroll (hr_payroll)
        CREATE TABLE IF NOT EXISTS hr_employees (
            id TEXT PRIMARY KEY,
            emp_code TEXT NOT NULL UNIQUE,
            full_name TEXT NOT NULL,
            role_title TEXT NOT NULL DEFAULT 'Staff',
            department TEXT NOT NULL DEFAULT 'Operations',
            email TEXT NOT NULL DEFAULT '',
            phone TEXT NOT NULL DEFAULT '',
            employment_type TEXT NOT NULL DEFAULT 'full_time' CHECK (employment_type IN ('full_time', 'part_time', 'contractor')),
            base_salary_cents INTEGER NOT NULL DEFAULT 0,
            allowances_cents INTEGER NOT NULL DEFAULT 0,
            tax_deduction_cents INTEGER NOT NULL DEFAULT 0,
            other_deduction_cents INTEGER NOT NULL DEFAULT 0,
            payout_account TEXT NOT NULL DEFAULT 'Bank' CHECK (payout_account IN ('Cash', 'Mpesa', 'Bank')),
            payout_details TEXT NOT NULL DEFAULT '',
            hire_date TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'on_leave', 'terminated')),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS hr_leave_requests (
            id TEXT PRIMARY KEY,
            employee_id TEXT NOT NULL REFERENCES hr_employees(id) ON DELETE CASCADE,
            employee_name TEXT NOT NULL,
            leave_type TEXT NOT NULL DEFAULT 'annual' CHECK (leave_type IN ('annual', 'sick', 'unpaid', 'maternity', 'other')),
            start_date TEXT NOT NULL,
            end_date TEXT NOT NULL,
            days INTEGER NOT NULL DEFAULT 1,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected')),
            reason TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS hr_advances (
            id TEXT PRIMARY KEY,
            employee_id TEXT NOT NULL REFERENCES hr_employees(id) ON DELETE CASCADE,
            employee_name TEXT NOT NULL,
            amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
            repaid_cents INTEGER NOT NULL DEFAULT 0,
            account TEXT NOT NULL DEFAULT 'Mpesa',
            advance_date TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'repaid')),
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS hr_payroll_runs (
            id TEXT PRIMARY KEY,
            run_code TEXT NOT NULL UNIQUE,
            pay_period TEXT NOT NULL,
            pay_date TEXT NOT NULL,
            total_gross_cents INTEGER NOT NULL DEFAULT 0,
            total_deductions_cents INTEGER NOT NULL DEFAULT 0,
            total_advances_cents INTEGER NOT NULL DEFAULT 0,
            total_net_cents INTEGER NOT NULL DEFAULT 0,
            employee_count INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'paid')),
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            paid_at TEXT
        );

        CREATE TABLE IF NOT EXISTS hr_payslips (
            id TEXT PRIMARY KEY,
            run_id TEXT NOT NULL REFERENCES hr_payroll_runs(id) ON DELETE CASCADE,
            employee_id TEXT NOT NULL REFERENCES hr_employees(id) ON DELETE CASCADE,
            employee_name TEXT NOT NULL,
            role_title TEXT NOT NULL DEFAULT '',
            department TEXT NOT NULL DEFAULT '',
            base_salary_cents INTEGER NOT NULL DEFAULT 0,
            allowances_cents INTEGER NOT NULL DEFAULT 0,
            gross_cents INTEGER NOT NULL DEFAULT 0,
            tax_deduction_cents INTEGER NOT NULL DEFAULT 0,
            other_deduction_cents INTEGER NOT NULL DEFAULT 0,
            advance_deduction_cents INTEGER NOT NULL DEFAULT 0,
            net_pay_cents INTEGER NOT NULL DEFAULT 0,
            payout_account TEXT NOT NULL DEFAULT 'Bank',
            payout_details TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_hr_payslips_run ON hr_payslips(run_id);

        -- 11. Sales CRM & Deal Pipeline (crm_pipeline)
        CREATE TABLE IF NOT EXISTS crm_deals (
            id TEXT PRIMARY KEY,
            deal_code TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            contact_name TEXT NOT NULL DEFAULT '',
            company_name TEXT NOT NULL DEFAULT '',
            owner_name TEXT NOT NULL DEFAULT '',
            stage TEXT NOT NULL DEFAULT 'lead' CHECK (stage IN ('lead', 'qualified', 'proposal', 'negotiation', 'won', 'lost')),
            value_cents INTEGER NOT NULL DEFAULT 0,
            probability_pct INTEGER NOT NULL DEFAULT 20,
            expected_close_date TEXT,
            source TEXT NOT NULL DEFAULT 'Inbound',
            lost_reason TEXT NOT NULL DEFAULT '',
            invoice_id TEXT REFERENCES invoices(id) ON DELETE SET NULL,
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_crm_deals_stage ON crm_deals(stage);

        CREATE TABLE IF NOT EXISTS crm_activities (
            id TEXT PRIMARY KEY,
            deal_id TEXT NOT NULL REFERENCES crm_deals(id) ON DELETE CASCADE,
            activity_type TEXT NOT NULL DEFAULT 'call' CHECK (activity_type IN ('call', 'email', 'meeting', 'demo', 'note')),
            summary TEXT NOT NULL,
            due_date TEXT,
            completed INTEGER NOT NULL DEFAULT 0,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_crm_activities_deal ON crm_activities(deal_id);

        -- 12. Subscriptions & Memberships (subscriptions)
        CREATE TABLE IF NOT EXISTS sub_plans (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            billing_cycle TEXT NOT NULL DEFAULT 'monthly' CHECK (billing_cycle IN ('weekly', 'monthly', 'quarterly', 'yearly')),
            price_cents INTEGER NOT NULL DEFAULT 0,
            grace_days INTEGER NOT NULL DEFAULT 5,
            description TEXT NOT NULL DEFAULT '',
            active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sub_members (
            id TEXT PRIMARY KEY,
            member_code TEXT NOT NULL UNIQUE,
            plan_id TEXT NOT NULL REFERENCES sub_plans(id) ON DELETE RESTRICT,
            plan_name TEXT NOT NULL,
            billing_cycle TEXT NOT NULL,
            price_cents INTEGER NOT NULL DEFAULT 0,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            member_name TEXT NOT NULL,
            phone TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'paused', 'cancelled')),
            start_date TEXT NOT NULL,
            next_billing_date TEXT NOT NULL,
            last_paid_date TEXT,
            total_paid_cents INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_sub_members_status ON sub_members(status, next_billing_date);

        CREATE TABLE IF NOT EXISTS sub_payments (
            id TEXT PRIMARY KEY,
            member_id TEXT NOT NULL REFERENCES sub_members(id) ON DELETE CASCADE,
            member_name TEXT NOT NULL,
            plan_name TEXT NOT NULL,
            amount_cents INTEGER NOT NULL DEFAULT 0,
            periods_paid INTEGER NOT NULL DEFAULT 1,
            payment_summary TEXT NOT NULL DEFAULT 'M-Pesa',
            payments_json TEXT NOT NULL DEFAULT '[]',
            paid_date TEXT NOT NULL,
            new_next_billing_date TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        -- 13. Assets, Fleet & Maintenance (assets)
        CREATE TABLE IF NOT EXISTS fixed_assets (
            id TEXT PRIMARY KEY,
            asset_tag TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT 'Equipment',
            serial_number TEXT NOT NULL DEFAULT '',
            purchase_date TEXT NOT NULL,
            purchase_cost_cents INTEGER NOT NULL DEFAULT 0,
            salvage_value_cents INTEGER NOT NULL DEFAULT 0,
            useful_life_years INTEGER NOT NULL DEFAULT 5,
            custodian_name TEXT NOT NULL DEFAULT '',
            location TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'in_maintenance', 'retired', 'disposed')),
            next_service_date TEXT,
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS asset_maintenance (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL REFERENCES fixed_assets(id) ON DELETE CASCADE,
            asset_tag TEXT NOT NULL,
            asset_name TEXT NOT NULL,
            work_type TEXT NOT NULL DEFAULT 'preventive' CHECK (work_type IN ('preventive', 'repair', 'inspection')),
            description TEXT NOT NULL,
            vendor_name TEXT NOT NULL DEFAULT '',
            scheduled_date TEXT NOT NULL,
            completed_date TEXT,
            cost_cents INTEGER NOT NULL DEFAULT 0,
            account TEXT NOT NULL DEFAULT 'Bank',
            status TEXT NOT NULL DEFAULT 'scheduled' CHECK (status IN ('scheduled', 'in_progress', 'completed')),
            notes TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS asset_checkouts (
            id TEXT PRIMARY KEY,
            asset_id TEXT NOT NULL REFERENCES fixed_assets(id) ON DELETE CASCADE,
            asset_tag TEXT NOT NULL,
            asset_name TEXT NOT NULL,
            custodian_name TEXT NOT NULL,
            checked_out_at TEXT NOT NULL,
            expected_return_date TEXT,
            returned_at TEXT,
            condition_notes TEXT NOT NULL DEFAULT ''
        );

        -- 14. Helpdesk & Support Tickets (helpdesk)
        CREATE TABLE IF NOT EXISTS hd_tickets (
            id TEXT PRIMARY KEY,
            ticket_code TEXT NOT NULL UNIQUE,
            subject TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            customer_name TEXT NOT NULL,
            customer_phone TEXT NOT NULL DEFAULT '',
            customer_email TEXT NOT NULL DEFAULT '',
            category TEXT NOT NULL DEFAULT 'General Support',
            priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low', 'medium', 'high', 'urgent')),
            status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in_progress', 'waiting', 'resolved', 'closed')),
            assignee_name TEXT NOT NULL DEFAULT '',
            sla_due_at TEXT,
            billable_cents INTEGER NOT NULL DEFAULT 0,
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payment_status TEXT NOT NULL DEFAULT 'none' CHECK (payment_status IN ('none', 'unpaid', 'paid')),
            resolved_at TEXT,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_hd_tickets_status ON hd_tickets(status, priority);

        CREATE TABLE IF NOT EXISTS hd_comments (
            id TEXT PRIMARY KEY,
            ticket_id TEXT NOT NULL REFERENCES hd_tickets(id) ON DELETE CASCADE,
            author_name TEXT NOT NULL,
            is_internal INTEGER NOT NULL DEFAULT 0,
            body TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_hd_comments_ticket ON hd_comments(ticket_id);

        -- 15. Clinic & Pharmacy (clinic)
        CREATE TABLE IF NOT EXISTS clinic_patients (
            id TEXT PRIMARY KEY,
            patient_code TEXT NOT NULL UNIQUE,
            full_name TEXT NOT NULL,
            phone TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            date_of_birth TEXT NOT NULL DEFAULT '',
            gender TEXT NOT NULL DEFAULT '',
            blood_group TEXT NOT NULL DEFAULT '',
            allergies TEXT NOT NULL DEFAULT '',
            insurance_provider TEXT NOT NULL DEFAULT '',
            insurance_number TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS pharmacy_batches (
            id TEXT PRIMARY KEY,
            product_id TEXT REFERENCES products(id) ON DELETE SET NULL,
            product_name TEXT NOT NULL,
            batch_no TEXT NOT NULL,
            expiry_date TEXT NOT NULL,
            qty_remaining INTEGER NOT NULL DEFAULT 0 CHECK (qty_remaining >= 0),
            unit_cost_cents INTEGER NOT NULL DEFAULT 0,
            unit_price_cents INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            UNIQUE(product_name, batch_no)
        );
        CREATE INDEX IF NOT EXISTS idx_pharmacy_batches_expiry ON pharmacy_batches(expiry_date);

        CREATE TABLE IF NOT EXISTS clinic_visits (
            id TEXT PRIMARY KEY,
            visit_code TEXT NOT NULL UNIQUE,
            patient_id TEXT NOT NULL REFERENCES clinic_patients(id) ON DELETE RESTRICT,
            patient_name TEXT NOT NULL,
            doctor_name TEXT NOT NULL DEFAULT '',
            visit_date TEXT NOT NULL,
            chief_complaint TEXT NOT NULL DEFAULT '',
            diagnosis TEXT NOT NULL DEFAULT '',
            prescription_notes TEXT NOT NULL DEFAULT '',
            consultation_fee_cents INTEGER NOT NULL DEFAULT 0,
            pharmacy_total_cents INTEGER NOT NULL DEFAULT 0,
            total_cents INTEGER NOT NULL DEFAULT 0,
            insurance_covered_cents INTEGER NOT NULL DEFAULT 0,
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payment_status TEXT NOT NULL DEFAULT 'unpaid' CHECK (payment_status IN ('unpaid', 'partial', 'paid')),
            payments_json TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN ('waiting', 'in_consultation', 'dispensing', 'completed')),
            items_json TEXT NOT NULL DEFAULT '[]',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_clinic_visits_status ON clinic_visits(status, visit_date);

        -- 16. Auto Garage & Workshop (workshop)
        CREATE TABLE IF NOT EXISTS ws_vehicles (
            id TEXT PRIMARY KEY,
            plate_number TEXT NOT NULL UNIQUE COLLATE NOCASE,
            make TEXT NOT NULL,
            model TEXT NOT NULL,
            year INTEGER NOT NULL DEFAULT 2020,
            color TEXT NOT NULL DEFAULT '',
            vin TEXT NOT NULL DEFAULT '',
            owner_name TEXT NOT NULL,
            owner_phone TEXT NOT NULL DEFAULT '',
            mileage_km INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS ws_job_cards (
            id TEXT PRIMARY KEY,
            job_code TEXT NOT NULL UNIQUE,
            vehicle_id TEXT NOT NULL REFERENCES ws_vehicles(id) ON DELETE RESTRICT,
            plate_number TEXT NOT NULL,
            vehicle_label TEXT NOT NULL,
            owner_name TEXT NOT NULL,
            owner_phone TEXT NOT NULL DEFAULT '',
            mechanic_name TEXT NOT NULL DEFAULT '',
            complaint TEXT NOT NULL DEFAULT '',
            diagnosis TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'checked_in' CHECK (status IN ('checked_in', 'diagnosing', 'in_bay', 'ready', 'delivered')),
            lines_json TEXT NOT NULL DEFAULT '[]',
            parts_cents INTEGER NOT NULL DEFAULT 0,
            labor_cents INTEGER NOT NULL DEFAULT 0,
            total_cents INTEGER NOT NULL DEFAULT 0,
            amount_paid_cents INTEGER NOT NULL DEFAULT 0,
            payment_status TEXT NOT NULL DEFAULT 'unpaid' CHECK (payment_status IN ('unpaid', 'partial', 'paid')),
            payments_json TEXT NOT NULL DEFAULT '[]',
            mileage_in INTEGER NOT NULL DEFAULT 0,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            delivered_at TEXT,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_ws_jobs_status ON ws_job_cards(status);

        -- 17. School & Training Academy (academy)
        CREATE TABLE IF NOT EXISTS edu_courses (
            id TEXT PRIMARY KEY,
            code TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            instructor_name TEXT NOT NULL DEFAULT '',
            term_label TEXT NOT NULL DEFAULT 'Term 1',
            fee_cents INTEGER NOT NULL DEFAULT 0,
            capacity INTEGER NOT NULL DEFAULT 30,
            schedule_text TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'completed', 'archived')),
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS edu_students (
            id TEXT PRIMARY KEY,
            student_code TEXT NOT NULL UNIQUE,
            full_name TEXT NOT NULL,
            guardian_name TEXT NOT NULL DEFAULT '',
            phone TEXT NOT NULL DEFAULT '',
            email TEXT NOT NULL DEFAULT '',
            date_of_birth TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'graduated', 'withdrawn')),
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS edu_enrollments (
            id TEXT PRIMARY KEY,
            course_id TEXT NOT NULL REFERENCES edu_courses(id) ON DELETE RESTRICT,
            course_title TEXT NOT NULL,
            term_label TEXT NOT NULL,
            student_id TEXT NOT NULL REFERENCES edu_students(id) ON DELETE RESTRICT,
            student_name TEXT NOT NULL,
            fee_cents INTEGER NOT NULL DEFAULT 0,
            discount_cents INTEGER NOT NULL DEFAULT 0,
            paid_cents INTEGER NOT NULL DEFAULT 0,
            payments_json TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'enrolled' CHECK (status IN ('enrolled', 'completed', 'dropped')),
            enrolled_date TEXT NOT NULL,
            created_at TEXT NOT NULL,
            UNIQUE(course_id, student_id)
        );
        CREATE INDEX IF NOT EXISTS idx_edu_enrollments_course ON edu_enrollments(course_id);

        CREATE TABLE IF NOT EXISTS edu_attendance (
            id TEXT PRIMARY KEY,
            course_id TEXT NOT NULL REFERENCES edu_courses(id) ON DELETE CASCADE,
            course_title TEXT NOT NULL,
            session_date TEXT NOT NULL,
            student_id TEXT NOT NULL REFERENCES edu_students(id) ON DELETE CASCADE,
            student_name TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'present' CHECK (status IN ('present', 'absent', 'late')),
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            UNIQUE(course_id, session_date, student_id)
        );

        -- 18. Events & Venue Ticketing (events)
        CREATE TABLE IF NOT EXISTS ev_events (
            id TEXT PRIMARY KEY,
            event_code TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            venue TEXT NOT NULL DEFAULT '',
            event_date TEXT NOT NULL,
            start_time TEXT NOT NULL DEFAULT '18:00',
            capacity INTEGER NOT NULL DEFAULT 100,
            status TEXT NOT NULL DEFAULT 'on_sale' CHECK (status IN ('draft', 'on_sale', 'live', 'completed', 'cancelled')),
            description TEXT NOT NULL DEFAULT '',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS ev_tiers (
            id TEXT PRIMARY KEY,
            event_id TEXT NOT NULL REFERENCES ev_events(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            price_cents INTEGER NOT NULL DEFAULT 0,
            capacity INTEGER NOT NULL DEFAULT 50,
            sold_count INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            UNIQUE(event_id, name)
        );

        CREATE TABLE IF NOT EXISTS ev_tickets (
            id TEXT PRIMARY KEY,
            ticket_code TEXT NOT NULL UNIQUE,
            event_id TEXT NOT NULL REFERENCES ev_events(id) ON DELETE CASCADE,
            event_title TEXT NOT NULL,
            tier_id TEXT NOT NULL REFERENCES ev_tiers(id) ON DELETE RESTRICT,
            tier_name TEXT NOT NULL,
            attendee_name TEXT NOT NULL,
            attendee_phone TEXT NOT NULL DEFAULT '',
            attendee_email TEXT NOT NULL DEFAULT '',
            quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 1),
            total_cents INTEGER NOT NULL DEFAULT 0,
            payment_summary TEXT NOT NULL DEFAULT 'M-Pesa',
            payments_json TEXT NOT NULL DEFAULT '[]',
            checked_in INTEGER NOT NULL DEFAULT 0,
            checked_in_at TEXT,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_ev_tickets_event ON ev_tickets(event_id);

        CREATE TABLE IF NOT EXISTS ev_expenses (
            id TEXT PRIMARY KEY,
            event_id TEXT NOT NULL REFERENCES ev_events(id) ON DELETE CASCADE,
            category TEXT NOT NULL DEFAULT 'Event Vendor',
            vendor_name TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL,
            amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
            account TEXT NOT NULL DEFAULT 'Bank',
            expense_date TEXT NOT NULL,
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_ev_expenses_event ON ev_expenses(event_id);
    "#,
    },
    Migration {
        version: 6,
        name: "rich_settings_and_document_templates",
        sql: r#"
        ALTER TABLE settings ADD COLUMN preferences_json TEXT NOT NULL DEFAULT '{}';

        CREATE TABLE IF NOT EXISTS document_templates (
            id TEXT PRIMARY KEY,
            doc_type TEXT NOT NULL CHECK (doc_type IN ('invoice', 'pos_receipt', 'quotation', 'waybill', 'payslip', 'ticket_pass')),
            name TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            preset_key TEXT NOT NULL DEFAULT '',
            paper_size TEXT NOT NULL DEFAULT 'A4',
            width_mm REAL NOT NULL DEFAULT 210.0,
            height_mm REAL NOT NULL DEFAULT 297.0,
            orientation TEXT NOT NULL DEFAULT 'portrait' CHECK (orientation IN ('portrait', 'landscape')),
            is_default INTEGER NOT NULL DEFAULT 0,
            layout_json TEXT NOT NULL DEFAULT '{}',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_doc_templates_type_default ON document_templates(doc_type, is_default);
    "#,
    },
    Migration {
        version: 7,
        name: "payment_integrations_and_requests",
        sql: r#"
        CREATE TABLE IF NOT EXISTS payment_integrations (
            provider TEXT PRIMARY KEY CHECK (provider IN ('mpesa', 'paystack', 'flutterwave', 'stripe', 'pesapal')),
            enabled INTEGER NOT NULL DEFAULT 0,
            environment TEXT NOT NULL DEFAULT 'sandbox' CHECK (environment IN ('sandbox', 'live')),
            simulate_locally INTEGER NOT NULL DEFAULT 0,
            public_config_json TEXT NOT NULL DEFAULT '{}',
            secrets_json TEXT NOT NULL DEFAULT '{}',
            last_tested_at TEXT,
            last_test_status TEXT NOT NULL DEFAULT '',
            last_test_message TEXT NOT NULL DEFAULT '',
            updated_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS payment_requests (
            id TEXT PRIMARY KEY,
            reference TEXT NOT NULL UNIQUE,
            provider TEXT NOT NULL CHECK (provider IN ('mpesa', 'paystack', 'flutterwave', 'stripe', 'pesapal')),
            flow TEXT NOT NULL DEFAULT 'checkout_link' CHECK (flow IN ('stk_push', 'checkout_link')),
            environment TEXT NOT NULL DEFAULT 'sandbox' CHECK (environment IN ('sandbox', 'live')),
            simulated INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'processing', 'succeeded', 'failed', 'cancelled', 'expired')),
            amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
            currency_code TEXT NOT NULL DEFAULT 'KES',
            customer_name TEXT NOT NULL DEFAULT '',
            customer_phone TEXT NOT NULL DEFAULT '',
            customer_email TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            source_type TEXT NOT NULL DEFAULT 'standalone',
            source_id TEXT,
            contact_id TEXT REFERENCES contacts(id) ON DELETE SET NULL,
            provider_request_id TEXT NOT NULL DEFAULT '',
            provider_merchant_id TEXT NOT NULL DEFAULT '',
            provider_receipt TEXT NOT NULL DEFAULT '',
            checkout_url TEXT NOT NULL DEFAULT '',
            target_account TEXT NOT NULL DEFAULT 'Mpesa',
            ledger_transaction_id TEXT REFERENCES transactions(id) ON DELETE SET NULL,
            auto_reconcile INTEGER NOT NULL DEFAULT 1,
            failure_reason TEXT NOT NULL DEFAULT '',
            raw_response_json TEXT NOT NULL DEFAULT '{}',
            callback_payload_json TEXT NOT NULL DEFAULT '{}',
            created_by TEXT REFERENCES users(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            completed_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_payment_requests_status ON payment_requests(status, created_at);
        CREATE INDEX IF NOT EXISTS idx_payment_requests_provider_req ON payment_requests(provider, provider_request_id);
        CREATE INDEX IF NOT EXISTS idx_payment_requests_source ON payment_requests(source_type, source_id);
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
