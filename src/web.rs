use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::AppState;

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");
const FAVICON_SVG: &str = include_str!("../web/favicon.svg");

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(serve_index))
        .route("/assets/styles.css", get(serve_css))
        .route("/assets/app.js", get(serve_js))
        .route("/favicon.svg", get(serve_favicon))
        .fallback(serve_index)
}

fn serve_asset(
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

async fn serve_index(State(state): State<AppState>) -> Response {
    serve_asset(
        &state,
        "index.html",
        INDEX_HTML,
        "text/html; charset=utf-8",
        "no-cache",
    )
}

async fn serve_css(State(state): State<AppState>) -> Response {
    serve_asset(
        &state,
        "styles.css",
        STYLES_CSS,
        "text/css; charset=utf-8",
        "public, max-age=3600",
    )
}

async fn serve_js(State(state): State<AppState>) -> Response {
    serve_asset(
        &state,
        "app.js",
        APP_JS,
        "application/javascript; charset=utf-8",
        "public, max-age=3600",
    )
}

async fn serve_favicon(State(state): State<AppState>) -> Response {
    serve_asset(
        &state,
        "favicon.svg",
        FAVICON_SVG,
        "image/svg+xml",
        "public, max-age=86400",
    )
}
