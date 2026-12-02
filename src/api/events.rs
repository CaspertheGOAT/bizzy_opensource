use std::convert::Infallible;
use std::time::Duration;

use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use chrono::Utc;
use futures_util::stream;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use crate::AppState;
use crate::auth::AuthUser;

pub async fn stream_events(_auth: AuthUser, State(state): State<AppState>) -> impl IntoResponse {
    let rx = state.db.subscribe_changes();
    let initial_seq = state.db.change_seq();
    let db = state.db.clone();

    let stream = stream::unfold(
        (Some(initial_seq), rx, db),
        |(initial, mut rx, db)| async move {
            if let Some(seq) = initial {
                let payload = json!({
                    "seq": seq,
                    "ts": Utc::now().to_rfc3339()
                })
                .to_string();
                let event = Event::default().event("connected").data(payload);
                return Some((Ok::<Event, Infallible>(event), (None, rx, db)));
            }

            match rx.recv().await {
                Ok(seq) => {
                    let payload = json!({
                        "seq": seq,
                        "ts": Utc::now().to_rfc3339()
                    })
                    .to_string();
                    let event = Event::default().event("db_change").data(payload);
                    Some((Ok::<Event, Infallible>(event), (None, rx, db)))
                }
                Err(RecvError::Lagged(_)) => {
                    let seq = db.change_seq();
                    let payload = json!({
                        "seq": seq,
                        "ts": Utc::now().to_rfc3339()
                    })
                    .to_string();
                    let event = Event::default().event("db_change").data(payload);
                    Some((Ok::<Event, Infallible>(event), (None, rx, db)))
                }
                Err(RecvError::Closed) => None,
            }
        },
    );

    let sse = Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("ping"),
    );

    (
        [
            (header::CACHE_CONTROL, "no-cache"),
            (header::HeaderName::from_static("x-accel-buffering"), "no"),
        ],
        sse,
    )
}
