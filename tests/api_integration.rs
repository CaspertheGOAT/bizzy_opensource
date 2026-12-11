use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use bizzy::config::Config;
use bizzy::db::Database;
use bizzy::{AppState, build_router};

fn test_app() -> axum::Router {
    let db = Database::open_in_memory().expect("in-memory db");
    let config = Config {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_path: std::path::PathBuf::from(":memory:"),
        session_ttl_days: 7,
        cookie_secure: false,
        dev_assets_dir: None,
        seed_demo_on_boot: false,
    };
    build_router(AppState::new(db, config))
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = if let Some(json_body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json_body.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test]
async fn full_business_lifecycle_and_financial_dashboard() {
    let app = test_app();

    // 1. Health check works unauthenticated
    let (status, health) = send_json(&app, Method::GET, "/api/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["status"], "ok");
    assert_eq!(health["db"], "ok");

    // 2. Initial auth status requires setup
    let (status, auth_status) = send_json(&app, Method::GET, "/api/auth/status", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(auth_status["needs_setup"], true);
    assert_eq!(auth_status["authenticated"], false);

    // 3. Protected endpoint rejects unauthenticated access
    let (status, _) = send_json(&app, Method::GET, "/api/dashboard", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 4. Complete workspace setup
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Acme Robotics",
            "currency_code": "USD",
            "currency_symbol": "$",
            "default_tax_rate": 10.0,
            "full_name": "Jane Doe",
            "email": "jane@acme.example",
            "password": "supersecretpassword",
            "load_demo_data": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().expect("session token").to_string();
    assert_eq!(setup["user"]["role"], "admin");

    // Second setup attempt must be rejected
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Evil Corp",
            "full_name": "Attacker",
            "email": "evil@example.com",
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 5. Create customer & physical product
    let (status, customer) = send_json(
        &app,
        Method::POST,
        "/api/contacts",
        Some(&token),
        Some(json!({
            "kind": "customer",
            "name": "Orbital Systems",
            "email": "ap@orbital.example",
            "status": "active"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let customer_id = customer["id"].as_str().unwrap().to_string();

    let (status, product) = send_json(
        &app,
        Method::POST,
        "/api/products",
        Some(&token),
        Some(json!({
            "sku": "ROB-100",
            "name": "Sensor Array",
            "kind": "product",
            "category": "Hardware",
            "unit_cost_cents": 20000,
            "unit_price_cents": 50000,
            "stock_qty": 10,
            "reorder_level": 4
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let product_id = product["id"].as_str().unwrap().to_string();

    // 6. Create invoice (2 units @ $500 = $1,000 subtotal + 10% tax = $1,100)
    let today = chrono::Utc::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    let (status, invoice) = send_json(
        &app,
        Method::POST,
        "/api/invoices",
        Some(&token),
        Some(json!({
            "contact_id": customer_id,
            "status": "sent",
            "issue_date": today,
            "due_date": today,
            "tax_rate": 10.0,
            "items": [{
                "product_id": product_id,
                "description": "Sensor Array",
                "quantity": 2.0,
                "unit_price_cents": 50000
            }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(invoice["subtotal_cents"], 100000);
    assert_eq!(invoice["tax_cents"], 10000);
    assert_eq!(invoice["total_cents"], 110000);
    let invoice_id = invoice["id"].as_str().unwrap().to_string();

    // Before payment: Accounts Receivable = $1,100, Revenue = $0
    let (status, dash_before) = send_json(
        &app,
        Method::GET,
        "/api/dashboard?period=this_month",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dash_before["kpis"]["accounts_receivable_cents"], 110000);
    assert_eq!(dash_before["kpis"]["revenue_cents"], 0);

    // 7. Mark invoice paid -> auto-creates income transaction AND deducts 2 units from stock
    let (status, paid_inv) = send_json(
        &app,
        Method::POST,
        &format!("/api/invoices/{invoice_id}/status"),
        Some(&token),
        Some(json!({ "status": "paid", "paid_date": today })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paid_inv["status"], "paid");

    let (status, updated_prod) = send_json(
        &app,
        Method::GET,
        &format!("/api/products/{product_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated_prod["stock_qty"], 8);

    // 8. Record an operating expense ($300)
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/transactions",
        Some(&token),
        Some(json!({
            "kind": "expense",
            "category": "Software & Cloud",
            "description": "Cloud hosting",
            "amount_cents": 30000,
            "tx_date": today,
            "tax_deductible": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // 9. Verify Dashboard financial KPIs and P&L math
    let (status, dash_after) = send_json(
        &app,
        Method::GET,
        "/api/dashboard?period=this_month",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dash_after["kpis"]["revenue_cents"], 110000);
    assert_eq!(dash_after["kpis"]["expenses_cents"], 30000);
    assert_eq!(dash_after["kpis"]["net_profit_cents"], 80000);
    assert_eq!(dash_after["kpis"]["accounts_receivable_cents"], 0);
    assert_eq!(dash_after["profit_and_loss"]["tax_collected_cents"], 10000);
    assert_eq!(
        dash_after["profit_and_loss"]["tax_deductible_expenses_cents"],
        30000
    );

    // 10. Verify embedded Web UI & logo serve cleanly
    let req = Request::builder().uri("/").body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let html = String::from_utf8(
        resp.into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(html.contains("Bizzy"));

    let logo_req = Request::builder()
        .uri("/assets/logo.png")
        .body(Body::empty())
        .unwrap();
    let logo_resp = app.clone().oneshot(logo_req).await.unwrap();
    assert_eq!(logo_resp.status(), StatusCode::OK);
    assert_eq!(
        logo_resp.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    let logo_bytes = logo_resp.into_body().collect().await.unwrap().to_bytes();
    assert!(logo_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[tokio::test]
async fn demo_data_seeder_populates_dashboard() {
    let app = test_app();

    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Demo Studio",
            "full_name": "Admin User",
            "email": "admin@demo.example",
            "password": "password1234",
            "load_demo_data": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().unwrap().to_string();

    let (status, dash) = send_json(
        &app,
        Method::GET,
        "/api/dashboard?period=last_6_months",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(dash["kpis"]["revenue_cents"].as_i64().unwrap() > 0);
    assert!(dash["kpis"]["expenses_cents"].as_i64().unwrap() > 0);
    assert!(dash["kpis"]["overdue_invoice_count"].as_i64().unwrap() >= 1);
    assert!(dash["kpis"]["low_stock_count"].as_i64().unwrap() >= 1);
    assert_eq!(dash["monthly_cash_flow"].as_array().unwrap().len(), 6);
}

#[tokio::test]
async fn all_eight_industry_modules_and_money_accounts_work_end_to_end() {
    let app = test_app();

    // Setup workspace with all 8 industry modules enabled
    let all_mods = json!([
        "retail",
        "wholesale",
        "restaurant",
        "hotel",
        "service",
        "courier",
        "real_estate",
        "manufacturing"
    ]);
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Savannah Group Ltd",
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "primary_module": "retail",
            "enabled_modules": all_mods,
            "full_name": "Wanjiku Owner",
            "email": "owner@savannah.example",
            "password": "password1234",
            "load_demo_data": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().unwrap().to_string();
    assert_eq!(setup["settings"]["primary_module"], "retail");
    assert_eq!(
        setup["settings"]["enabled_modules"]
            .as_array()
            .unwrap()
            .len(),
        8
    );

    // 1. Verify module catalog lists all 18 modules (with the 8 selected enabled)
    let (status, mods) = send_json(&app, Method::GET, "/api/modules", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mods.as_array().unwrap().len(), 18);

    // 2. Retail PoS split payment (Cash + M-Pesa) + atomic stock deduction + return guard
    let (status, prod) = send_json(
        &app,
        Method::POST,
        "/api/products",
        Some(&token),
        Some(json!({
            "sku": "RTL-TEST-1",
            "name": "Wireless Earbuds",
            "kind": "product",
            "unit_cost_cents": 150000,
            "unit_price_cents": 300000,
            "wholesale_price_cents": 250000,
            "pack_size": 10,
            "pack_name": "Carton",
            "price_breaks": [{"min_qty": 20, "unit_price_cents": 220000}],
            "stock_qty": 50,
            "reorder_level": 5
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let prod_id = prod["id"].as_str().unwrap().to_string();

    let (status, retail_sale) = send_json(
        &app,
        Method::POST,
        "/api/modules/retail/sales",
        Some(&token),
        Some(json!({
            "items": [{
                "product_id": prod_id,
                "name": "Wireless Earbuds",
                "quantity": 2,
                "unit_price_cents": 300000
            }],
            "payments": [
                {"account": "Cash", "amount_cents": 200000},
                {"account": "Mpesa", "amount_cents": 400000, "mpesa_code": "UB99TEST01"}
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(retail_sale["payment_summary"], "Split");
    let sale_id = retail_sale["id"].as_str().unwrap().to_string();

    // Return sale once -> succeeds & restores stock; second return -> 409 Conflict
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/retail/sales/{sale_id}/return"),
        Some(&token),
        Some(json!({"refund_account": "Cash", "restock": true, "reason": "Wrong color"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/retail/sales/{sale_id}/return"),
        Some(&token),
        Some(json!({"refund_account": "Cash", "restock": true, "reason": "Duplicate"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 3. Wholesale Bulk PoS price break (20 units -> 220000/u = 4,400,000) + quotation conversion
    let (status, quote) = send_json(
        &app,
        Method::POST,
        "/api/modules/wholesale/quotations",
        Some(&token),
        Some(json!({
            "customer_name": "Kasarani Mart",
            "items": [{
                "product_id": prod_id,
                "name": "Wireless Earbuds",
                "quantity_units": 20,
                "pack_size": 10,
                "pack_name": "Carton"
            }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(quote["total_cents"], 4400000);
    let quote_id = quote["id"].as_str().unwrap().to_string();

    let (status, conv) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/wholesale/quotations/{quote_id}/convert"),
        Some(&token),
        Some(json!({
            "on_credit": false,
            "payments": [{"account": "Bank", "amount_cents": 4400000}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(conv["module"], "wholesale");

    // 4. Money Accounts Transfer (Bank -> Cash) + Overdraft rejection
    let (status, transfer) = send_json(
        &app,
        Method::POST,
        "/api/money/transfer",
        Some(&token),
        Some(json!({
            "from_account": "Bank",
            "to_account": "Cash",
            "amount_cents": 100000,
            "fee_cents": 5000,
            "notes": "Petty cash float"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(transfer["accounts"]["total_cents"].as_i64().unwrap() > 0);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/money/transfer",
        Some(&token),
        Some(json!({
            "from_account": "Cash",
            "to_account": "Bank",
            "amount_cents": 999999999999_i64
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 5. Restaurant Open Tab -> Kitchen Advance -> Settle Tab (idempotent)
    let (status, ord) = send_json(
        &app,
        Method::POST,
        "/api/modules/restaurant/orders",
        Some(&token),
        Some(json!({
            "table_label": "Table 7",
            "waiter_name": "Grace",
            "pay_now": false,
            "items": [{"name": "Nyama Choma", "quantity": 1, "unit_price_cents": 180000}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ord_id = ord["id"].as_str().unwrap().to_string();

    let (status, ord) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/restaurant/orders/{ord_id}/advance"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ord["order_status"], "preparing");

    let (status, settled) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/restaurant/orders/{ord_id}/settle"),
        Some(&token),
        Some(json!({"payments": [{"account": "Mpesa", "amount_cents": 180000, "mpesa_code": "UB55REST01"}]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(settled["payment_status"], "paid");
    // Double settle must fail with 409
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/restaurant/orders/{ord_id}/settle"),
        Some(&token),
        Some(json!({"payments": [{"account": "Cash", "amount_cents": 180000}]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 6. Hotel date-overlap double-booking protection + checkout -> requires_cleaning
    let (status, room) = send_json(
        &app,
        Method::POST,
        "/api/modules/hotel/rooms",
        Some(&token),
        Some(json!({
            "room_number": "404",
            "room_type": "Suite",
            "price_per_night_cents": 1000000
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let room_id = room["id"].as_str().unwrap().to_string();

    let (status, booking) = send_json(
        &app,
        Method::POST,
        "/api/modules/hotel/bookings",
        Some(&token),
        Some(json!({
            "room_id": room_id,
            "guest_name": "Guest One",
            "check_in_date": "2026-12-10",
            "check_out_date": "2026-12-12",
            "check_in_now": true,
            "payments": [{"account": "Bank", "amount_cents": 1000000}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(booking["balance_cents"], 1000000);
    let booking_id = booking["id"].as_str().unwrap().to_string();

    // Overlapping booking must be rejected with 409 Conflict
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/modules/hotel/bookings",
        Some(&token),
        Some(json!({
            "room_id": room_id,
            "guest_name": "Overlapping Guest",
            "check_in_date": "2026-12-11",
            "check_out_date": "2026-12-13",
            "check_in_now": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Checkout with remaining balance settles & sends room to housekeeping
    let (status, co) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/hotel/bookings/{booking_id}/check-out"),
        Some(&token),
        Some(json!({"payments": [{"account": "Mpesa", "amount_cents": 1000000}]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(co["status"], "checked_out");

    // 7. Service Appointment -> Complete & Charge -> logs commission
    let (status, appt) = send_json(
        &app,
        Method::POST,
        "/api/modules/service/appointments",
        Some(&token),
        Some(json!({
            "client_name": "Client A",
            "service_name": "Brake Overhaul",
            "price_cents": 500000,
            "staff_name": "Mechanic Joe",
            "commission_rate": 20.0,
            "scheduled_at": "2026-12-03 09:00"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let appt_id = appt["id"].as_str().unwrap().to_string();
    let (status, completed) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/service/appointments/{appt_id}/complete"),
        Some(&token),
        Some(json!({"payments": [{"account": "Cash", "amount_cents": 500000}]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(completed["appointment"]["status"], "completed");

    // 8. Courier COD Dispatch -> Deliver & Collect COD (idempotent)
    let (status, sh) = send_json(
        &app,
        Method::POST,
        "/api/modules/courier/shipments",
        Some(&token),
        Some(json!({
            "sender_name": "Shop A",
            "recipient_name": "Buyer B",
            "origin": "CBD",
            "destination": "Karen",
            "package_desc": "Shoes",
            "fee_cents": 50000,
            "payment_mode": "pay_on_delivery"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(sh["tracking_id"].as_str().unwrap().starts_with("BZY-COU-"));
    let sh_id = sh["id"].as_str().unwrap().to_string();

    let (status, deliv) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/courier/shipments/{sh_id}/deliver"),
        Some(&token),
        Some(json!({"payments": [{"account": "Mpesa", "amount_cents": 50000, "mpesa_code": "UB77COD01"}]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(deliv["delivery_status"], "delivered");
    assert_eq!(deliv["payment_status"], "paid");

    // 9. Real Estate Property -> Unit -> Lease -> Collect Rent -> Terminate
    let (status, re_ov) = send_json(
        &app,
        Method::GET,
        "/api/modules/real_estate/overview",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let lease_id = re_ov["leases"][0]["id"].as_str().unwrap().to_string();
    let old_paid_until = re_ov["leases"][0]["paid_until"]
        .as_str()
        .unwrap()
        .to_string();
    let rent = re_ov["leases"][0]["monthly_rent_cents"].as_i64().unwrap();
    let (status, collected) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/real_estate/leases/{lease_id}/collect-rent"),
        Some(&token),
        Some(
            json!({"amount_cents": rent, "payments": [{"account": "Bank", "amount_cents": rent}]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(collected["paid_until"].as_str().unwrap(), old_paid_until);

    // 10. Manufacturing MO QC Gate Pass + Quick Log Batch
    let (status, mfg_ov) = send_json(
        &app,
        Method::GET,
        "/api/modules/manufacturing/overview",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let mo_id = mfg_ov["orders"][0]["id"].as_str().unwrap().to_string();
    let (status, done_mo) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/manufacturing/orders/{mo_id}/complete"),
        Some(&token),
        Some(json!({"decision": "pass", "scrap_qty": 0.0, "overhead_account": "Cash"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done_mo["status"], "done");
    assert!(done_mo["unit_cost_cents"].as_i64().unwrap() > 0);
}

#[tokio::test]
async fn realtime_db_driven_workspace_has_zero_static_data() {
    let db = Database::open_in_memory().expect("in-memory db");
    let mut rx = db.subscribe_changes();
    let config = Config {
        host: "127.0.0.1".to_string(),
        port: 0,
        database_path: std::path::PathBuf::from(":memory:"),
        session_ttl_days: 7,
        cookie_secure: false,
        dev_assets_dir: None,
        seed_demo_on_boot: false,
    };
    let app = build_router(AppState::new(db.clone(), config));

    // Setup clean workspace with a custom uploaded PNG logo, Restaurant & Hotel enabled, and zero demo data
    let sample_logo = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Live Coast Hospitality",
            "logo_data_url": sample_logo,
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "primary_module": "restaurant",
            "enabled_modules": ["restaurant", "hotel"],
            "full_name": "Amara Njoroge",
            "email": "amara@livecoast.example",
            "password": "password1234",
            "load_demo_data": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(setup["settings"]["logo_data_url"], sample_logo);
    let token = setup["token"].as_str().unwrap().to_string();

    // Unsafe SVG logo payloads must be rejected
    let (bad_logo_status, _) = send_json(
        &app,
        Method::PUT,
        "/api/settings",
        Some(&token),
        Some(json!({
            "company_name": "Live Coast Hospitality",
            "logo_data_url": "data:image/svg+xml;base64,PHN2Zz48c2NyaXB0Pjwvc2NyaXB0Pjwvc3ZnPg=="
        })),
    )
    .await;
    assert_eq!(bad_logo_status, StatusCode::BAD_REQUEST);

    // Updating settings without logo_data_url must preserve the uploaded logo
    let (preserve_status, preserved) = send_json(
        &app,
        Method::PUT,
        "/api/settings",
        Some(&token),
        Some(json!({
            "company_name": "Live Coast Hospitality"
        })),
    )
    .await;
    assert_eq!(preserve_status, StatusCode::OK);
    assert_eq!(preserved["logo_data_url"], sample_logo);

    // Real-time DB change broadcast should have fired from setup writes
    let seq = rx.try_recv().expect("expected DB change event after setup");
    assert!(seq >= 1);

    // 1. Fresh dashboard must have zero static data everywhere
    let (status, dash) = send_json(&app, Method::GET, "/api/dashboard", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(dash["money_accounts"]["total_cents"], 0);
    assert_eq!(dash["kpis"]["revenue_cents"], 0);
    assert_eq!(dash["kpis"]["expenses_cents"], 0);
    assert_eq!(dash["kpis"]["total_contacts_count"], 0);
    assert_eq!(dash["kpis"]["total_products_count"], 0);
    assert_eq!(dash["kpis"]["total_invoices_count"], 0);
    assert_eq!(dash["kpis"]["total_transactions_count"], 0);
    assert_eq!(dash["module_stats"]["restaurant"]["badge"], "");
    assert_eq!(dash["module_stats"]["hotel"]["badge"], "");

    // 2. Transaction categories start completely empty (no hardcoded static categories)
    let (status, cats) = send_json(
        &app,
        Method::GET,
        "/api/transactions/categories",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cats["income"].as_array().unwrap().len(), 0);
    assert_eq!(cats["expense"].as_array().unwrap().len(), 0);

    // 3. Restaurant tables & menu start empty in DB
    let (status, rest) = send_json(
        &app,
        Method::GET,
        "/api/modules/restaurant/overview",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rest["tables"].as_array().unwrap().len(), 0);
    assert_eq!(rest["menu"].as_array().unwrap().len(), 0);

    // 4. Add a real DB dining table + dish + open-tab order -> live table occupancy & module_stats update
    let (status, tbl) = send_json(
        &app,
        Method::POST,
        "/api/modules/restaurant/tables",
        Some(&token),
        Some(json!({"label": "Terrace 1", "seats": 6, "zone": "Outdoor"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let table_id = tbl["id"].as_str().unwrap().to_string();

    let (status, dish) = send_json(
        &app,
        Method::POST,
        "/api/modules/restaurant/menu",
        Some(&token),
        Some(json!({"name": "Grilled Tilapia", "category": "Seafood", "price_cents": 120000})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _ord) = send_json(
        &app,
        Method::POST,
        "/api/modules/restaurant/orders",
        Some(&token),
        Some(json!({
            "table_label": "Terrace 1",
            "pay_now": false,
            "items": [{
                "product_id": dish["id"],
                "name": "Grilled Tilapia",
                "quantity": 2,
                "unit_price_cents": 120000
            }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, rest_after) = send_json(
        &app,
        Method::GET,
        "/api/modules/restaurant/overview",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rest_after["tables"][0]["label"], "Terrace 1");
    assert_eq!(rest_after["tables"][0]["active_orders"], 1);
    assert_eq!(rest_after["tables"][0]["open_tab_cents"], 240000);

    // 5. Record a real expense with a custom category -> shows up live in /api/transactions/categories
    let today = chrono::Utc::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/transactions",
        Some(&token),
        Some(json!({
            "kind": "expense",
            "category": "Fresh Seafood Supply",
            "description": "Morning fish market",
            "amount_cents": 45000,
            "tx_date": today,
            "account": "Cash",
            "module": "restaurant"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, cats_after) = send_json(
        &app,
        Method::GET,
        "/api/transactions/categories",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cats_after["expense"], json!(["Fresh Seafood Supply"]));

    // 6. Live dashboard module_stats immediately reflects the active restaurant order
    let (status, dash_after) =
        send_json(&app, Method::GET, "/api/dashboard", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        dash_after["module_stats"]["restaurant"]["badge"],
        "1 active"
    );
    assert_eq!(dash_after["kpis"]["total_transactions_count"], 1);
    assert_eq!(dash_after["money_accounts"]["cash_cents"], -45000);

    // 7. Delete table & verify SSE endpoint rejects unauthenticated and opens text/event-stream when authenticated
    let (status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/modules/restaurant/tables/{table_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let unauth_req = Request::builder()
        .uri("/api/events")
        .body(Body::empty())
        .unwrap();
    let unauth_resp = app.clone().oneshot(unauth_req).await.unwrap();
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    let sse_req = Request::builder()
        .uri("/api/events")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let sse_resp = app.clone().oneshot(sse_req).await.unwrap();
    assert_eq!(sse_resp.status(), StatusCode::OK);
    assert!(
        sse_resp
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("text/event-stream")
    );
}

#[tokio::test]
async fn financial_simulator_snapshot_branching_and_evaluation_end_to_end() {
    let app = test_app();

    // 1. Unauthenticated access is rejected
    let (status, _) = send_json(&app, Method::GET, "/api/simulator/snapshot", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 2. Setup a fresh workspace (KES currency, no demo data yet)
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Nairobi Craft Co",
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "primary_module": "retail",
            "enabled_modules": ["retail"],
            "full_name": "Amina Founder",
            "email": "amina@craft.example",
            "password": "password1234",
            "load_demo_data": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().unwrap().to_string();

    // 3. Empty workspace injects sparse-history baseline questions
    let (status, empty_snap) = send_json(
        &app,
        Method::GET,
        "/api/simulator/snapshot",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty_snap["snapshot"]["has_reliable_history"], false);
    assert_eq!(empty_snap["pathways"].as_array().unwrap().len(), 6);

    let (status, sparse_path) = send_json(
        &app,
        Method::POST,
        "/api/simulator/pathway",
        Some(&token),
        Some(json!({ "pathway_id": "car_loan", "answers": {} })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let sparse_ids: Vec<&str> = sparse_path["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["id"].as_str().unwrap())
        .collect();
    assert!(sparse_ids.contains(&"baseline_income"));
    assert!(sparse_ids.contains(&"baseline_expenses"));
    assert!(sparse_ids.contains(&"baseline_cash"));

    // 4. Seed real product + income/rent/payroll/transport transactions in current month
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/products",
        Some(&token),
        Some(json!({
            "sku": "SIM-PROD-1",
            "name": "Artisan Bag",
            "kind": "product",
            "unit_cost_cents": 200000,
            "unit_price_cents": 400000,
            "stock_qty": 25
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let today = chrono::Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let seed_txs = vec![
        json!({
            "kind": "income",
            "category": "Sales",
            "description": "Monthly storefront sales",
            "amount_cents": 350000000, // Ksh 3,500,000
            "tx_date": today,
            "account": "Bank"
        }),
        json!({
            "kind": "expense",
            "category": "Office Rent",
            "description": "Main shop rent",
            "amount_cents": 6000000, // Ksh 60,000
            "tx_date": today,
            "account": "Bank"
        }),
        json!({
            "kind": "expense",
            "category": "Salaries & Payroll",
            "description": "Monthly staff payroll",
            "amount_cents": 12000000, // Ksh 120,000
            "tx_date": today,
            "account": "Bank"
        }),
        json!({
            "kind": "expense",
            "category": "Transport & Fuel",
            "description": "Courier & van fuel",
            "amount_cents": 2000000, // Ksh 20,000
            "tx_date": today,
            "account": "Cash"
        }),
    ];
    for tx in seed_txs {
        let (st, _) =
            send_json(&app, Method::POST, "/api/transactions", Some(&token), Some(tx)).await;
        assert_eq!(st, StatusCode::CREATED);
    }

    // 5. Snapshot auto-detects live revenue, rent, payroll, transport, cash & gross margin (50%)
    let (status, live_snap) = send_json(
        &app,
        Method::GET,
        "/api/simulator/snapshot",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let snap = &live_snap["snapshot"];
    assert_eq!(snap["has_reliable_history"], true);
    assert_eq!(snap["currency_code"], "KES");
    assert_eq!(snap["monthly_income"], 3_500_000.0);
    assert_eq!(snap["monthly_expenses"], 200_000.0);
    assert_eq!(snap["liquid_cash"], 3_300_000.0);
    assert_eq!(snap["detected_rent"], 60_000.0);
    assert_eq!(snap["monthly_payroll"], 120_000.0);
    assert_eq!(snap["detected_transport"], 20_000.0);
    assert_eq!(snap["gross_margin"], 0.5);
    assert_eq!(snap["employee_count"], 1);

    // 6. Dynamic pathway branching: workspace_upgrade prefills rent & unlocks hire branch
    let (status, ws_path) = send_json(
        &app,
        Method::POST,
        "/api/simulator/pathway",
        Some(&token),
        Some(json!({
            "pathway_id": "workspace_upgrade",
            "answers": {
                "ws_hire_more": true,
                "ws_revenue_lift": "moderate"
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ws_qs = ws_path["questions"].as_array().unwrap();
    let rent_q = ws_qs.iter().find(|q| q["id"] == "ws_current_rent").unwrap();
    assert_eq!(rent_q["default_value"], 60_000.0);
    assert!(ws_qs.iter().any(|q| q["id"] == "ws_new_hires"));
    assert!(ws_qs.iter().any(|q| q["id"] == "ws_new_hire_pay"));
    assert!(ws_qs.iter().any(|q| q["id"] == "ws_ramp_months"));
    assert!(!ws_qs.iter().any(|q| q["id"] == "baseline_income"));

    // 7. Evaluate comfortable workspace upgrade -> Safe verdict
    let (status, safe_eval) = send_json(
        &app,
        Method::POST,
        "/api/simulator/evaluate",
        Some(&token),
        Some(json!({
            "pathway_id": "workspace_upgrade",
            "answers": {
                "ws_current_rent": 60000,
                "ws_new_rent": 110000,
                "ws_upfront": 330000,
                "ws_funding": "cash",
                "ws_emp_count": 3,
                "ws_emp_avg_pay": 40000,
                "ws_hire_more": false,
                "ws_utilities_delta": 10000,
                "ws_revenue_lift": "none"
            },
            "stress_income_drop_pct": 20
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(safe_eval["verdict"], "safe");
    assert!(safe_eval["readiness_score"].as_i64().unwrap() >= 72);
    assert_eq!(safe_eval["base_trajectory"].as_array().unwrap().len(), 13);
    assert_eq!(safe_eval["stress_trajectory"].as_array().unwrap().len(), 13);
    assert_eq!(safe_eval["pillars"].as_array().unwrap().len(), 5);
    assert!(!safe_eval["levers"].as_array().unwrap().is_empty());

    // 8. Evaluate overstretched cash car purchase exceeding reserves -> Risky verdict
    let (status, risky_eval) = send_json(
        &app,
        Method::POST,
        "/api/simulator/evaluate",
        Some(&token),
        Some(json!({
            "pathway_id": "car_loan",
            "answers": {
                "car_funding": "cash",
                "car_price": 8000000,
                "car_purpose": "personal",
                "car_running": 45000,
                "car_transport_offset": 20000
            },
            "stress_income_drop_pct": 25
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(risky_eval["verdict"], "risky");
    assert!(risky_eval["cash_after_upfront"].as_f64().unwrap() < 0.0);
    assert!(!risky_eval["warnings"].as_array().unwrap().is_empty());

    // 9. Verify embedded /assets/simulator.js asset serves cleanly
    let sim_req = Request::builder()
        .uri("/assets/simulator.js")
        .body(Body::empty())
        .unwrap();
    let sim_resp = app.clone().oneshot(sim_req).await.unwrap();
    assert_eq!(sim_resp.status(), StatusCode::OK);
    let sim_js = String::from_utf8(
        sim_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(sim_js.contains("BizzySimulator"));
}

#[tokio::test]
async fn all_ten_new_business_and_vertical_modules_work_end_to_end() {
    let app = test_app();

    let new_mods = json!([
        "projects",
        "hr_payroll",
        "crm_pipeline",
        "subscriptions",
        "assets",
        "helpdesk",
        "clinic",
        "workshop",
        "academy",
        "events"
    ]);
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Horizon Enterprise Hub",
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "primary_module": "projects",
            "enabled_modules": new_mods,
            "full_name": "Alex Founder",
            "email": "alex@horizon.example",
            "password": "password1234",
            "load_demo_data": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().unwrap().to_string();
    assert_eq!(setup["settings"]["primary_module"], "projects");
    assert_eq!(setup["settings"]["enabled_modules"].as_array().unwrap().len(), 10);

    // 1. Project Management: create project, milestone, task, time log, bill time, invoice milestone, expense
    let (status, pm_ov) = send_json(&app, Method::GET, "/api/modules/projects/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(pm_ov["projects"].as_array().unwrap().len() >= 2);

    let (status, prj) = send_json(
        &app,
        Method::POST,
        "/api/modules/projects/projects",
        Some(&token),
        Some(json!({
            "name": "Warehouse Automation",
            "client_name": "Kibo Foods",
            "billing_type": "hourly",
            "budget_cents": 2500000,
            "hourly_rate_cents": 500000
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let prj_id = prj["id"].as_str().unwrap();

    let (status, ms) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/projects/projects/{prj_id}/milestones"),
        Some(&token),
        Some(json!({ "title": "Kickoff Architecture", "amount_cents": 800000 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ms_id = ms["id"].as_str().unwrap();

    let (status, inv) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/projects/milestones/{ms_id}/invoice"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(inv["invoice_number"].as_str().unwrap().starts_with("INV-"));

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/projects/projects/{prj_id}/time-logs"),
        Some(&token),
        Some(json!({ "hours": 3.0, "billable": true, "description": "API design" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, billed) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/projects/projects/{prj_id}/bill-time"),
        Some(&token),
        Some(json!({ "payments": [{ "account": "Bank", "amount_cents": 1500000 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(billed["total_cents"], 1500000);

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/projects/projects/{prj_id}/expenses"),
        Some(&token),
        Some(json!({ "description": "Hardware sensor kit", "amount_cents": 120000, "account": "Bank" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // 2. HR & Payroll: generate payroll run & disburse (recovering seeded advance)
    let (status, run) = send_json(
        &app,
        Method::POST,
        "/api/modules/hr_payroll/payroll-runs",
        Some(&token),
        Some(json!({ "pay_period": "2026-12", "deduct_advances": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let run_id = run["id"].as_str().unwrap();
    assert!(run["employee_count"].as_i64().unwrap() >= 3);

    let (status, paid_run) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/hr_payroll/payroll-runs/{run_id}/pay"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paid_run["paid"], true);

    // 3. Sales CRM: create deal, advance stage, convert to invoice
    let (status, deal) = send_json(
        &app,
        Method::POST,
        "/api/modules/crm_pipeline/deals",
        Some(&token),
        Some(json!({
            "title": "Enterprise Cloud License",
            "company_name": "Nairobi Fintech",
            "value_cents": 3200000,
            "stage": "proposal"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let deal_id = deal["id"].as_str().unwrap();
    let (status, deal_inv) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/crm_pipeline/deals/{deal_id}/convert-invoice"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(deal_inv["invoice_id"].as_str().is_some());

    // 4. Subscriptions: create plan, enroll member, renew
    let (status, plan) = send_json(
        &app,
        Method::POST,
        "/api/modules/subscriptions/plans",
        Some(&token),
        Some(json!({ "name": "VIP Gym Monthly", "billing_cycle": "monthly", "price_cents": 450000 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let plan_id = plan["id"].as_str().unwrap();
    let (status, mem) = send_json(
        &app,
        Method::POST,
        "/api/modules/subscriptions/members",
        Some(&token),
        Some(json!({
            "plan_id": plan_id,
            "member_name": "Kevin Njoroge",
            "payments": [{ "account": "Mpesa", "amount_cents": 450000, "mpesa_code": "SUB123" }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let mem_id = mem["id"].as_str().unwrap();
    let (status, renewed) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/subscriptions/members/{mem_id}/renew"),
        Some(&token),
        Some(json!({ "periods": 2, "payments": [{ "account": "Cash", "amount_cents": 900000 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renewed["renewed"], true);

    // 5. Assets & Maintenance: create asset, checkout, maintenance complete & book cost
    let (status, asset) = send_json(
        &app,
        Method::POST,
        "/api/modules/assets/assets",
        Some(&token),
        Some(json!({ "name": "Industrial Printer", "purchase_cost_cents": 9500000, "useful_life_years": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let asset_id = asset["id"].as_str().unwrap();
    let (status, mnt) = send_json(
        &app,
        Method::POST,
        "/api/modules/assets/maintenance",
        Some(&token),
        Some(json!({ "asset_id": asset_id, "work_type": "repair", "description": "Replace printhead", "cost_cents": 450000 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let mnt_id = mnt["id"].as_str().unwrap();
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/assets/maintenance/{mnt_id}/complete"),
        Some(&token),
        Some(json!({ "cost_cents": 480000, "account": "Bank" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // 6. Helpdesk: create ticket, comment, charge support fee
    let (status, tkt) = send_json(
        &app,
        Method::POST,
        "/api/modules/helpdesk/tickets",
        Some(&token),
        Some(json!({ "subject": "Router replacement", "customer_name": "Metro Cafe", "priority": "urgent", "billable_cents": 250000 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let tkt_id = tkt["id"].as_str().unwrap();
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/helpdesk/tickets/{tkt_id}/comments"),
        Some(&token),
        Some(json!({ "body": "Swapped router unit", "is_internal": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, chg) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/helpdesk/tickets/{tkt_id}/charge"),
        Some(&token),
        Some(json!({ "payments": [{ "account": "Mpesa", "amount_cents": 250000 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(chg["payment_status"], "paid");

    // 7. Clinic & Pharmacy: expired batch guard + valid dispense + insurance co-pay settlement
    let (status, cl_ov) = send_json(&app, Method::GET, "/api/modules/clinic/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let visit_id = cl_ov["visits"][0]["id"].as_str().unwrap().to_string();
    let valid_batch_id = cl_ov["batches"][0]["id"].as_str().unwrap().to_string();

    let (status, exp_batch) = send_json(
        &app,
        Method::POST,
        "/api/modules/clinic/batches",
        Some(&token),
        Some(json!({
            "product_name": "Old Antibiotic",
            "batch_no": "EXP-2020",
            "expiry_date": "2020-01-01",
            "qty_remaining": 10,
            "unit_price_cents": 10000
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/clinic/visits/{visit_id}/dispense"),
        Some(&token),
        Some(json!({ "batch_id": exp_batch["id"].as_str().unwrap(), "quantity": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/clinic/visits/{visit_id}/dispense"),
        Some(&token),
        Some(json!({ "batch_id": valid_batch_id, "quantity": 2 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, paid_v) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/clinic/visits/{visit_id}/pay"),
        Some(&token),
        Some(json!({
            "insurance_covered_cents": 200000,
            "payments": [{ "account": "Cash", "amount_cents": 120000 }],
            "mark_completed": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paid_v["status"], "completed");

    // 8. Auto Garage & Workshop: add labor line and pay & deliver job card
    let (status, ws_ov) = send_json(&app, Method::GET, "/api/modules/workshop/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let job_id = ws_ov["jobs"][0]["id"].as_str().unwrap().to_string();
    let (status, updated_job) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/workshop/jobs/{job_id}/lines"),
        Some(&token),
        Some(json!({ "kind": "labor", "description": "Wheel Balancing", "quantity": 1.0, "unit_price_cents": 120000 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let job_total = updated_job["total_cents"].as_i64().unwrap();
    let (status, paid_job) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/workshop/jobs/{job_id}/pay"),
        Some(&token),
        Some(json!({ "payments": [{ "account": "Bank", "amount_cents": job_total }], "mark_delivered": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paid_job["status"], "delivered");

    // 9. School & Training Academy: fee installment + attendance register
    let (status, edu_ov) = send_json(&app, Method::GET, "/api/modules/academy/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let enr_id = edu_ov["enrollments"][0]["id"].as_str().unwrap().to_string();
    let course_id = edu_ov["courses"][0]["id"].as_str().unwrap().to_string();
    let student_id = edu_ov["students"][0]["id"].as_str().unwrap().to_string();
    let (status, fee_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/academy/enrollments/{enr_id}/pay-fee"),
        Some(&token),
        Some(json!({ "payments": [{ "account": "Mpesa", "amount_cents": 1000000 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(fee_res["paid_cents"].as_i64().unwrap() >= 3500000);

    let (status, att_res) = send_json(
        &app,
        Method::POST,
        "/api/modules/academy/attendance",
        Some(&token),
        Some(json!({ "course_id": course_id, "records": [{ "student_id": student_id, "status": "present" }] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(att_res["recorded"], 1);

    // 10. Events & Ticketing: sell ticket, check-in once, block duplicate check-in, book vendor expense
    let (status, ev_ov) = send_json(&app, Method::GET, "/api/modules/events/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let ev_id = ev_ov["events"][0]["id"].as_str().unwrap().to_string();
    let tier_id = ev_ov["events"][0]["tiers"][0]["id"].as_str().unwrap().to_string();
    let tier_price = ev_ov["events"][0]["tiers"][0]["price_cents"].as_i64().unwrap();

    let (status, ticket) = send_json(
        &app,
        Method::POST,
        &format!("/api/modules/events/events/{ev_id}/sell-tickets"),
        Some(&token),
        Some(json!({
            "tier_id": tier_id,
            "attendee_name": "Mercy Wambui",
            "quantity": 2,
            "payments": [{ "account": "Mpesa", "amount_cents": tier_price * 2 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ticket_code = ticket["ticket_code"].as_str().unwrap().to_string();

    let (status, ci1) = send_json(
        &app,
        Method::POST,
        "/api/modules/events/tickets/check-in",
        Some(&token),
        Some(json!({ "ticket_code": ticket_code })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ci1["checked_in"], true);

    // Duplicate check-in must be rejected
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/modules/events/tickets/check-in",
        Some(&token),
        Some(json!({ "ticket_code": ticket_code })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Verify dashboard returns live stats for all 18 modules & new embedded JS bundles serve cleanly
    let (status, dash) = send_json(&app, Method::GET, "/api/dashboard?period=last_6_months", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    let stats = dash["module_stats"].as_object().unwrap();
    for m in [
        "projects", "hr_payroll", "crm_pipeline", "subscriptions", "assets",
        "helpdesk", "clinic", "workshop", "academy", "events",
    ] {
        assert!(stats.contains_key(m), "missing dashboard live stats for {m}");
    }

    for asset_path in ["/assets/modules_business.js", "/assets/modules_verticals.js"] {
        let req = Request::builder().uri(asset_path).body(Body::empty()).unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn rich_settings_and_document_studio_templates_work_end_to_end() {
    let app = test_app();

    // 1. Setup workspace
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Studio Craft Ltd",
            "full_name": "Admin User",
            "email": "studio@bizzy.local",
            "password": "StrongPassword123!",
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "default_tax_rate": 16.0,
            "primary_module": "retail",
            "enabled_modules": ["retail", "courier"],
            "seed_demo": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = setup["token"].as_str().unwrap().to_string();
    assert_eq!(setup["settings"]["preferences"]["appearance"]["accent_preset"], "ocean");
    assert_eq!(setup["settings"]["preferences"]["localization"]["date_format"], "YYYY-MM-DD");

    // 2. Partial deep-merge update via PUT /api/settings/preferences
    let tiny_png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ip1sAAAAASUVORK5CYII=";
    let (status, updated) = send_json(
        &app,
        Method::PUT,
        "/api/settings/preferences",
        Some(&token),
        Some(json!({
            "identity": {
                "legal_name": "Studio Craft Holdings Ltd",
                "signature_data_url": tiny_png,
                "signature_label": "Managing Director"
            },
            "banking": {
                "bank_name": "Equity Bank",
                "account_number": "0123456789",
                "mpesa_paybill": "522522"
            },
            "appearance": {
                "accent_preset": "emerald",
                "density": "compact",
                "radius": "rounded",
                "default_landing": "dashboard"
            },
            "localization": {
                "currency_position": "after",
                "decimal_places": 0,
                "date_format": "DD MMM YYYY"
            },
            "operations": {
                "default_payment_account": "Mpesa",
                "auto_open_receipt": false
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["preferences"]["appearance"]["accent_preset"], "emerald");
    assert_eq!(updated["preferences"]["appearance"]["density"], "compact");
    assert_eq!(updated["preferences"]["banking"]["mpesa_paybill"], "522522");
    assert_eq!(updated["preferences"]["localization"]["date_format"], "DD MMM YYYY");
    assert_eq!(updated["preferences"]["operations"]["default_payment_account"], "Mpesa");
    // Unchanged nested defaults must remain intact
    assert_eq!(updated["preferences"]["numbering"]["receipt_prefix"], "RCP");

    // Reject SVG in signature_data_url
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/settings/preferences",
        Some(&token),
        Some(json!({
            "identity": { "signature_data_url": "data:image/svg+xml;base64,PHN2Zz48L3N2Zz4=" }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 3. Create independent active templates: A4 Invoice AND 80mm PoS Receipt
    let (status, inv_tpl) = send_json(
        &app,
        Method::POST,
        "/api/documents/templates",
        Some(&token),
        Some(json!({
            "doc_type": "invoice",
            "name": "Executive A4 Custom",
            "paper_size": "A4",
            "width_mm": 210.0,
            "height_mm": 297.0,
            "orientation": "portrait",
            "is_default": true,
            "layout": {
                "accentColor": "#059669",
                "elements": [
                    { "id": "logo", "type": "logo", "x": 14, "y": 14, "w": 24, "h": 24 },
                    { "id": "table", "type": "items_table", "x": 14, "y": 82, "w": 182, "h": 92 }
                ]
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let inv_tpl_id = inv_tpl["id"].as_str().unwrap().to_string();
    assert_eq!(inv_tpl["is_default"], true);
    assert_eq!(inv_tpl["paper_size"], "A4");

    let (status, pos_tpl) = send_json(
        &app,
        Method::POST,
        "/api/documents/templates",
        Some(&token),
        Some(json!({
            "doc_type": "pos_receipt",
            "name": "Till Slip 80mm",
            "paper_size": "80mm",
            "width_mm": 80.0,
            "height_mm": 205.0,
            "orientation": "portrait",
            "is_default": true,
            "layout": {
                "fontFamily": "mono",
                "elements": [
                    { "id": "company", "type": "company_info", "x": 4, "y": 6, "w": 72, "h": 22 },
                    { "id": "qr", "type": "qr_code", "x": 28, "y": 160, "w": 24, "h": 24 }
                ]
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let pos_tpl_id = pos_tpl["id"].as_str().unwrap().to_string();
    assert_eq!(pos_tpl["is_default"], true);
    assert_eq!(pos_tpl["paper_size"], "80mm");

    // Verify activating pos_receipt did NOT deactivate invoice
    let (status, inv_check) = send_json(
        &app,
        Method::GET,
        &format!("/api/documents/templates/{inv_tpl_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(inv_check["is_default"], true);

    // Duplicate invoice template, move element to custom position & switch to 80mm thermal invoice, then activate
    let (status, inv_copy) = send_json(
        &app,
        Method::POST,
        &format!("/api/documents/templates/{inv_tpl_id}/duplicate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let inv_copy_id = inv_copy["id"].as_str().unwrap().to_string();
    assert_eq!(inv_copy["is_default"], false);

    let (status, inv_copy_upd) = send_json(
        &app,
        Method::PUT,
        &format!("/api/documents/templates/{inv_copy_id}"),
        Some(&token),
        Some(json!({
            "doc_type": "invoice",
            "name": "Thermal Invoice 80mm",
            "paper_size": "80mm",
            "width_mm": 80.0,
            "height_mm": 210.0,
            "orientation": "portrait",
            "is_default": false,
            "layout": { "elements": [{ "id": "logo", "type": "logo", "x": 30, "y": 5, "w": 20, "h": 20 }] }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(inv_copy_upd["width_mm"], 80.0);

    let (status, activated) = send_json(
        &app,
        Method::POST,
        &format!("/api/documents/templates/{inv_copy_id}/activate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(activated["is_default"], true);

    // Previous invoice default must now be inactive while pos_receipt remains active
    let (_, prev_inv) = send_json(&app, Method::GET, &format!("/api/documents/templates/{inv_tpl_id}"), Some(&token), None).await;
    let (_, still_pos) = send_json(&app, Method::GET, &format!("/api/documents/templates/{pos_tpl_id}"), Some(&token), None).await;
    assert_eq!(prev_inv["is_default"], false);
    assert_eq!(still_pos["is_default"], true);

    // Reject invalid doc_type and invalid paper width
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/documents/templates",
        Some(&token),
        Some(json!({ "doc_type": "invalid_kind", "name": "Bad" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/documents/templates",
        Some(&token),
        Some(json!({ "doc_type": "invoice", "name": "Too Small", "width_mm": 10.0, "height_mm": 20.0 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 4. Full JSON export includes preferences & document_templates
    let (status, exported) = send_json(&app, Method::GET, "/api/settings/export.json", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(exported["document_templates"].as_array().unwrap().len(), 3);
    assert_eq!(exported["settings"]["preferences"]["banking"]["mpesa_paybill"], "522522");

    // 5. Reset preferences & re-import customization bundle
    let (status, reset_res) = send_json(&app, Method::POST, "/api/settings/preferences/reset", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reset_res["preferences"]["appearance"]["accent_preset"], "ocean");

    let (status, imp_res) = send_json(
        &app,
        Method::POST,
        "/api/settings/import-bundle",
        Some(&token),
        Some(json!({
            "preferences": { "appearance": { "accent_preset": "violet" } },
            "document_templates": [{
                "doc_type": "waybill",
                "name": "Imported 4x6 Label",
                "paper_size": "100x150mm",
                "width_mm": 100.0,
                "height_mm": 150.0,
                "orientation": "portrait",
                "is_default": true,
                "layout": { "elements": [] }
            }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(imp_res["imported_templates"], 1);
    assert_eq!(imp_res["settings"]["preferences"]["appearance"]["accent_preset"], "violet");

    // Delete copy template cleanly
    let (status, _) = send_json(&app, Method::DELETE, &format!("/api/documents/templates/{inv_copy_id}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);

    // 6. Verify new embedded frontend assets serve HTTP 200
    for asset_path in ["/assets/doc_studio.js", "/assets/settings_rich.js"] {
        let req = Request::builder().uri(asset_path).body(Body::empty()).unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn payment_integrations_mpesa_stk_push_paystack_and_multi_gateways_end_to_end() {
    use hmac::{Hmac, Mac};
    use sha2::{Sha256, Sha512};

    let app = test_app();

    // 1. Setup workspace as Admin
    let (status, setup) = send_json(
        &app,
        Method::POST,
        "/api/auth/setup",
        None,
        Some(json!({
            "company_name": "Nairobi Tech Shop",
            "currency_code": "KES",
            "currency_symbol": "Ksh ",
            "default_tax_rate": 0.0,
            "full_name": "Amina Admin",
            "email": "amina@nairobi.example",
            "password": "adminpassword123",
            "load_demo_data": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let admin_token = setup["token"].as_str().unwrap().to_string();

    // Create a member (cashier) user to verify RBAC
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/settings/users",
        Some(&admin_token),
        Some(json!({
            "full_name": "Brian Cashier",
            "email": "brian@nairobi.example",
            "role": "member",
            "password": "memberpassword123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, login) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({
            "email": "brian@nairobi.example",
            "password": "memberpassword123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let member_token = login["token"].as_str().unwrap().to_string();

    // Member cannot read/write admin integration secrets
    let (status, _) = send_json(&app, Method::GET, "/api/payments/integrations", Some(&member_token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/mpesa",
        Some(&member_token),
        Some(json!({ "enabled": true, "environment": "sandbox" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Member CAN view safe public provider summaries (5 supported platforms)
    let (status, providers) = send_json(&app, Method::GET, "/api/payments/providers", Some(&member_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(providers.as_array().unwrap().len(), 5);

    // 2. Reject enabling local simulator in live mode
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/mpesa",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "live",
            "simulate_locally": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 3. Configure M-Pesa (Safaricom Daraja) with API keys + webhook secret + sandbox simulator
    let mpesa_secret_key = "mpesa_super_secret_consumer_key_9988";
    let mpesa_wh_token = "mpesa-wh-secret-xyz";
    let (status, mp_cfg) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/mpesa",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": {
                "shortcode": "174379",
                "transaction_type": "CustomerPayBillOnline",
                "account_reference_prefix": "NTS",
                "callback_url": "https://shop.example/api/payments/webhooks/mpesa",
                "settlement_account": "Mpesa"
            },
            "secrets": {
                "consumer_key": mpesa_secret_key,
                "consumer_secret": "mpesa_consumer_secret_5544",
                "passkey": "bfb279f9aa9bdbcf158e97dd71a467cd2e0c893059b10f78e6b72ada1ed2c919",
                "webhook_secret": mpesa_wh_token
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mp_cfg["enabled"], true);
    assert_eq!(mp_cfg["ready"], true);
    assert_eq!(mp_cfg["secret_flags"]["consumer_key"], true);
    assert_eq!(mp_cfg["masked_secrets"]["consumer_key"], "••••••••9988");
    assert!(!mp_cfg.to_string().contains(mpesa_secret_key));

    // Re-saving without secrets preserves existing stored secrets
    let (status, mp_cfg2) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/mpesa",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": {
                "shortcode": "174379",
                "transaction_type": "CustomerPayBillOnline",
                "account_reference_prefix": "NTS2",
                "settlement_account": "Mpesa"
            },
            "secrets": {}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mp_cfg2["masked_secrets"]["consumer_key"], "••••••••9988");

    // Secrets must NEVER appear in /api/settings or /api/settings/export.json
    let (_, settings_res) = send_json(&app, Method::GET, "/api/settings", Some(&admin_token), None).await;
    let (_, export_res) = send_json(&app, Method::GET, "/api/settings/export.json", Some(&admin_token), None).await;
    assert!(!settings_res.to_string().contains(mpesa_secret_key));
    assert!(!export_res.to_string().contains(mpesa_secret_key));

    // 4. Create customer, product & unpaid invoice, then send M-Pesa STK Push
    let (status, customer) = send_json(
        &app,
        Method::POST,
        "/api/contacts",
        Some(&admin_token),
        Some(json!({
            "kind": "customer",
            "name": "Wanjiku Kamau",
            "phone": "0712345678",
            "email": "wanjiku@example.com"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let customer_id = customer["id"].as_str().unwrap().to_string();

    let (status, prod) = send_json(
        &app,
        Method::POST,
        "/api/products",
        Some(&admin_token),
        Some(json!({
            "sku": "STK-PROD-1",
            "name": "POS Thermal Printer",
            "kind": "product",
            "unit_cost_cents": 80000,
            "unit_price_cents": 150000,
            "stock_qty": 10
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let prod_id = prod["id"].as_str().unwrap().to_string();

    let today = chrono::Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let (status, inv) = send_json(
        &app,
        Method::POST,
        "/api/invoices",
        Some(&admin_token),
        Some(json!({
            "contact_id": customer_id,
            "status": "sent",
            "issue_date": today,
            "due_date": today,
            "tax_rate": 0.0,
            "items": [{
                "product_id": prod_id,
                "description": "POS Thermal Printer",
                "quantity": 2.0,
                "unit_price_cents": 150000
            }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let inv_id = inv["id"].as_str().unwrap().to_string();
    assert_eq!(inv["total_cents"], 300000);

    // Invalid phone number rejected
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/payments/mpesa/stk-push",
        Some(&member_token),
        Some(json!({
            "phone": "123",
            "invoice_id": inv_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Valid STK Push sent by cashier/member -> normalizes 0712345678 -> 254712345678
    let (status, stk_res) = send_json(
        &app,
        Method::POST,
        "/api/payments/mpesa/stk-push",
        Some(&member_token),
        Some(json!({
            "phone": "0712345678",
            "invoice_id": inv_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let stk_req_id = stk_res["request"]["id"].as_str().unwrap().to_string();
    let checkout_req_id = stk_res["request"]["provider_request_id"].as_str().unwrap().to_string();
    assert_eq!(stk_res["request"]["customer_phone"], "254712345678");
    assert_eq!(stk_res["request"]["amount_cents"], 300000);
    assert_eq!(stk_res["request"]["status"], "pending");

    // Safaricom Daraja Callback: wrong token must be rejected (401)
    let daraja_cb = json!({
        "Body": {
            "stkCallback": {
                "MerchantRequestID": stk_res["request"]["provider_merchant_id"],
                "CheckoutRequestID": checkout_req_id,
                "ResultCode": 0,
                "ResultDesc": "The service request is processed successfully.",
                "CallbackMetadata": {
                    "Item": [
                        { "Name": "Amount", "Value": 3000 },
                        { "Name": "MpesaReceiptNumber", "Value": "UB88DAR001" },
                        { "Name": "PhoneNumber", "Value": 254712345678_i64 }
                    ]
                }
            }
        }
    });
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/api/payments/webhooks/mpesa?token=wrong-token",
        None,
        Some(daraja_cb.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Valid Daraja Callback reconciles payment -> marks invoice paid, deducts stock, credits M-Pesa account!
    let (status, cb_ack) = send_json(
        &app,
        Method::POST,
        &format!("/api/payments/webhooks/mpesa?token={mpesa_wh_token}"),
        None,
        Some(daraja_cb.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cb_ack["ResultCode"], 0);

    // Re-delivering identical webhook must be 100% idempotent
    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/payments/webhooks/mpesa?token={mpesa_wh_token}"),
        None,
        Some(daraja_cb),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, updated_req) = send_json(&app, Method::GET, &format!("/api/payments/requests/{stk_req_id}"), Some(&admin_token), None).await;
    assert_eq!(updated_req["status"], "succeeded");
    assert_eq!(updated_req["provider_receipt"], "UB88DAR001");
    assert!(updated_req["ledger_transaction_id"].is_string());

    let (_, paid_inv) = send_json(&app, Method::GET, &format!("/api/invoices/{inv_id}"), Some(&admin_token), None).await;
    assert_eq!(paid_inv["status"], "paid");

    let (_, updated_prod) = send_json(&app, Method::GET, &format!("/api/products/{prod_id}"), Some(&admin_token), None).await;
    assert_eq!(updated_prod["stock_qty"], 8);

    let (_, money_after_mpesa) = send_json(&app, Method::GET, "/api/money/accounts", Some(&admin_token), None).await;
    assert_eq!(money_after_mpesa["accounts"]["mpesa_cents"], 300000);

    // Inline PoS STK Push (auto_reconcile = false) should NOT double-credit standalone ledger
    let (status, pos_stk) = send_json(
        &app,
        Method::POST,
        "/api/payments/mpesa/stk-push",
        Some(&member_token),
        Some(json!({
            "phone": "254799112233",
            "amount_cents": 50000,
            "source_type": "pos",
            "auto_reconcile": false
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let pos_stk_id = pos_stk["request"]["id"].as_str().unwrap().to_string();
    let (status, pos_sim) = send_json(
        &app,
        Method::POST,
        &format!("/api/payments/requests/{pos_stk_id}/simulate"),
        Some(&member_token),
        Some(json!({ "outcome": "succeeded", "receipt_code": "UB99POS01" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(pos_sim["request"]["provider_receipt"], "UB99POS01");
    assert!(pos_sim["request"]["ledger_transaction_id"].is_null());

    // M-Pesa ledger balance still 300,000 (PoS checkout itself records the sale)
    let (_, money_still) = send_json(&app, Method::GET, "/api/money/accounts", Some(&admin_token), None).await;
    assert_eq!(money_still["accounts"]["mpesa_cents"], 300000);

    // 5. Paystack Checkout + HMAC-SHA512 signed webhook
    let paystack_secret = "sk_test_paystack_secret_123456";
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/paystack",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": {
                "public_key": "pk_test_paystack_pub",
                "channels": ["card", "mobile_money", "bank"],
                "settlement_account": "Bank"
            },
            "secrets": { "secret_key": paystack_secret }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, ps_col) = send_json(
        &app,
        Method::POST,
        "/api/payments/collect",
        Some(&admin_token),
        Some(json!({
            "provider": "paystack",
            "amount_cents": 250000,
            "customer_name": "Chidi Okafor",
            "customer_email": "chidi@example.com",
            "description": "Annual Retainer"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ps_ref = ps_col["request"]["reference"].as_str().unwrap().to_string();
    assert!(!ps_col["request"]["checkout_url"].as_str().unwrap().is_empty());

    let ps_body = json!({
        "event": "charge.success",
        "data": { "reference": ps_ref, "receipt_number": "PSK-REC-777", "status": "success" }
    })
    .to_string();

    // Bad Paystack signature rejected
    let bad_req = Request::builder()
        .method(Method::POST)
        .uri("/api/payments/webhooks/paystack")
        .header("content-type", "application/json")
        .header("x-paystack-signature", "deadbeef")
        .body(Body::from(ps_body.clone()))
        .unwrap();
    assert_eq!(app.clone().oneshot(bad_req).await.unwrap().status(), StatusCode::UNAUTHORIZED);

    // Valid Paystack HMAC-SHA512 signature accepted & credits Bank balance
    let mut mac512 = Hmac::<Sha512>::new_from_slice(paystack_secret.as_bytes()).unwrap();
    mac512.update(ps_body.as_bytes());
    let valid_sig = hex::encode(mac512.finalize().into_bytes());
    let ok_req = Request::builder()
        .method(Method::POST)
        .uri("/api/payments/webhooks/paystack")
        .header("content-type", "application/json")
        .header("x-paystack-signature", valid_sig)
        .body(Body::from(ps_body))
        .unwrap();
    assert_eq!(app.clone().oneshot(ok_req).await.unwrap().status(), StatusCode::OK);

    // 6. Flutterwave Checkout + verif-hash webhook
    let flw_hash = "flw-verif-hash-secret-99";
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/flutterwave",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": { "public_key": "FLWPUBK_TEST-123", "settlement_account": "Bank" },
            "secrets": { "secret_key": "FLWSECK_TEST-123", "webhook_secret": flw_hash }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, flw_col) = send_json(
        &app,
        Method::POST,
        "/api/payments/collect",
        Some(&admin_token),
        Some(json!({
            "provider": "flutterwave",
            "amount_cents": 150000,
            "customer_name": "Kofi Mensah",
            "customer_email": "kofi@example.com"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let flw_ref = flw_col["request"]["reference"].as_str().unwrap().to_string();

    let flw_payload = json!({
        "event": "charge.completed",
        "data": { "tx_ref": flw_ref, "status": "successful", "flw_ref": "FLW-OK-111" }
    })
    .to_string();
    let bad_flw = Request::builder()
        .method(Method::POST)
        .uri("/api/payments/webhooks/flutterwave")
        .header("content-type", "application/json")
        .header("verif-hash", "wrong")
        .body(Body::from(flw_payload.clone()))
        .unwrap();
    assert_eq!(app.clone().oneshot(bad_flw).await.unwrap().status(), StatusCode::UNAUTHORIZED);

    let ok_flw = Request::builder()
        .method(Method::POST)
        .uri("/api/payments/webhooks/flutterwave")
        .header("content-type", "application/json")
        .header("verif-hash", flw_hash)
        .body(Body::from(flw_payload))
        .unwrap();
    assert_eq!(app.clone().oneshot(ok_flw).await.unwrap().status(), StatusCode::OK);

    // 7. Stripe Checkout + Stripe-Signature HMAC-SHA256 webhook
    let stripe_wh = "whsec_test_stripe_signing_secret_42";
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/stripe",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": { "publishable_key": "pk_test_stripe", "settlement_account": "Bank" },
            "secrets": { "secret_key": "sk_test_stripe", "webhook_secret": stripe_wh }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, st_col) = send_json(
        &app,
        Method::POST,
        "/api/payments/collect",
        Some(&admin_token),
        Some(json!({
            "provider": "stripe",
            "amount_cents": 100000,
            "customer_name": "Global Client",
            "customer_email": "billing@global.example"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let st_ref = st_col["request"]["reference"].as_str().unwrap().to_string();

    let st_body = json!({
        "type": "checkout.session.completed",
        "data": {
            "object": {
                "id": "cs_test_12345",
                "client_reference_id": st_ref,
                "payment_status": "paid",
                "payment_intent": "pi_test_999"
            }
        }
    })
    .to_string();
    let ts = "1730000000";
    let mut mac256 = Hmac::<Sha256>::new_from_slice(stripe_wh.as_bytes()).unwrap();
    mac256.update(format!("{ts}.{st_body}").as_bytes());
    let stripe_sig = format!("t={ts},v1={}", hex::encode(mac256.finalize().into_bytes()));

    let ok_st = Request::builder()
        .method(Method::POST)
        .uri("/api/payments/webhooks/stripe")
        .header("content-type", "application/json")
        .header("stripe-signature", stripe_sig)
        .body(Body::from(st_body))
        .unwrap();
    assert_eq!(app.clone().oneshot(ok_st).await.unwrap().status(), StatusCode::OK);

    // 8. Pesapal setup, connection test & simulated payment
    let (status, _) = send_json(
        &app,
        Method::PUT,
        "/api/payments/integrations/pesapal",
        Some(&admin_token),
        Some(json!({
            "enabled": true,
            "environment": "sandbox",
            "simulate_locally": true,
            "public_config": { "settlement_account": "Bank" },
            "secrets": { "consumer_key": "psp_key", "consumer_secret": "psp_sec" }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, test_res) = send_json(
        &app,
        Method::POST,
        "/api/payments/integrations/pesapal/test",
        Some(&admin_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(test_res["ok"], true);
    assert_eq!(test_res["integration"]["last_test_status"], "ok");

    let (status, psp_col) = send_json(
        &app,
        Method::POST,
        "/api/payments/collect",
        Some(&admin_token),
        Some(json!({
            "provider": "pesapal",
            "amount_cents": 75000,
            "customer_name": "East Africa Co",
            "customer_email": "ea@example.com"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let psp_id = psp_col["request"]["id"].as_str().unwrap().to_string();
    let (status, psp_sim) = send_json(
        &app,
        Method::POST,
        &format!("/api/payments/requests/{psp_id}/simulate"),
        Some(&admin_token),
        Some(json!({ "outcome": "succeeded" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(psp_sim["request"]["status"], "succeeded");

    // Verify cumulative ledger balances:
    // M-Pesa: 300,000 (Invoice STK)
    // Bank: 250,000 (Paystack) + 150,000 (Flutterwave) + 100,000 (Stripe) + 75,000 (Pesapal) = 575,000
    let (_, final_money) = send_json(&app, Method::GET, "/api/money/accounts", Some(&admin_token), None).await;
    assert_eq!(final_money["accounts"]["mpesa_cents"], 300000);
    assert_eq!(final_money["accounts"]["bank_cents"], 575000);

    // Payment requests list & summary reflects all succeeded payments
    let (status, list_res) = send_json(&app, Method::GET, "/api/payments/requests", Some(&admin_token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list_res["summary"]["succeeded_count"], 6); // 5 reconciled + 1 PoS STK

    // Verify embedded /assets/payments.js serves HTTP 200
    let req = Request::builder().uri("/assets/payments.js").body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let js_body = String::from_utf8(resp.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(js_body.contains("BizzyPayments"));
}
