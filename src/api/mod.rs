pub mod auth;
pub mod contacts;
pub mod dashboard;
pub mod documents;
pub mod events;
pub mod invoices;
pub mod modules;
pub mod money;
pub mod payments;
pub mod products;
pub mod settings;
pub mod simulator;
pub mod tasks;
pub mod transactions;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::AppState;
use crate::error::AppResult;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_check))
        .route("/events", get(events::stream_events))
        .nest("/auth", auth::router())
        .nest("/dashboard", dashboard::router())
        .nest("/documents", documents::router())
        .nest("/money", money::router())
        .nest("/payments", payments::router())
        .nest("/modules", modules::router())
        .nest("/contacts", contacts::router())
        .nest("/products", products::router())
        .nest("/invoices", invoices::router())
        .nest("/transactions", transactions::router())
        .nest("/tasks", tasks::router())
        .nest("/simulator", simulator::router())
        .nest("/settings", settings::router())
}

async fn health_check(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let db_ok = state
        .db
        .with_conn(|conn| {
            let v: i64 = conn.query_row("SELECT 1", [], |r| r.get(0))?;
            Ok(v == 1)
        })
        .await?;

    Ok(Json(json!({
        "status": if db_ok { "ok" } else { "degraded" },
        "service": "bizzy",
        "version": env!("CARGO_PKG_VERSION"),
        "db": if db_ok { "ok" } else { "error" },
        "uptime_seconds": state.started_at.elapsed().as_secs()
    })))
}
