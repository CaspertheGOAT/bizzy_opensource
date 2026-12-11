use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::AppState;

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");
const MODULES_JS: &str = include_str!("../web/modules.js");
const MODULES_BUSINESS_JS: &str = include_str!("../web/modules_business.js");
const MODULES_VERTICALS_JS: &str = include_str!("../web/modules_verticals.js");
const SIMULATOR_JS: &str = include_str!("../web/simulator.js");
const DOC_STUDIO_JS: &str = include_str!("../web/doc_studio.js");
const PAYMENTS_JS: &str = include_str!("../web/payments.js");
const SETTINGS_RICH_JS: &str = include_str!("../web/settings_rich.js");
const LOGO_PNG: &[u8] = include_bytes!("../web/logo.png");

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(serve_index))
        .route("/assets/styles.css", get(serve_css))
        .route("/assets/app.js", get(serve_js))
        .route("/assets/modules.js", get(serve_modules_js))
        .route("/assets/modules_business.js", get(serve_modules_business_js))
        .route("/assets/modules_verticals.js", get(serve_modules_verticals_js))
        .route("/assets/simulator.js", get(serve_simulator_js))
        .route("/assets/doc_studio.js", get(serve_doc_studio_js))
        .route("/assets/payments.js", get(serve_payments_js))
        .route("/assets/settings_rich.js", get(serve_settings_rich_js))
        .route("/assets/logo.png", get(serve_logo))
        .route("/favicon.png", get(serve_logo))
        .route("/favicon.ico", get(serve_logo))
        .fallback(serve_index)
}

fn serve_text_asset(
    state: &AppState,
    filename: &str,
    embedded: &'static str,
    content_type: &'static str,
    cache_control: &'static str,
) -> Response {
    if let Some(dir) = &state.config.dev_assets_dir
        && let Ok(disk_content) = std::fs::read_to_string(dir.join(filename))
    {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            disk_content,
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, cache_control),
        ],
        embedded,
    )
        .into_response()
}

fn serve_binary_asset(
    state: &AppState,
    filename: &str,
    embedded: &'static [u8],
    content_type: &'static str,
    cache_control: &'static str,
) -> Response {
    if let Some(dir) = &state.config.dev_assets_dir
        && let Ok(disk_bytes) = std::fs::read(dir.join(filename))
    {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            disk_bytes,
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, cache_control),
        ],
        embedded,
    )
        .into_response()
}

async fn serve_index(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "index.html",
        INDEX_HTML,
        "text/html; charset=utf-8",
        "no-cache",
    )
}

async fn serve_css(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "styles.css",
        STYLES_CSS,
        "text/css; charset=utf-8",
        "no-cache",
    )
}

async fn serve_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "app.js",
        APP_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_modules_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "modules.js",
        MODULES_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_modules_business_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "modules_business.js",
        MODULES_BUSINESS_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_modules_verticals_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "modules_verticals.js",
        MODULES_VERTICALS_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_simulator_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "simulator.js",
        SIMULATOR_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_doc_studio_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "doc_studio.js",
        DOC_STUDIO_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_payments_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "payments.js",
        PAYMENTS_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_settings_rich_js(State(state): State<AppState>) -> Response {
    serve_text_asset(
        &state,
        "settings_rich.js",
        SETTINGS_RICH_JS,
        "application/javascript; charset=utf-8",
        "no-cache",
    )
}

async fn serve_logo(State(state): State<AppState>) -> Response {
    serve_binary_asset(
        &state,
        "logo.png",
        LOGO_PNG,
        "image/png",
        "public, max-age=86400",
    )
}
