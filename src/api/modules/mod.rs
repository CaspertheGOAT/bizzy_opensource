pub mod courier;
pub mod hotel;
pub mod manufacturing;
pub mod real_estate;
pub mod restaurant;
pub mod retail;
pub mod service;
pub mod wholesale;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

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
