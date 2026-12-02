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

    // 10. Verify embedded Web UI serves cleanly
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
