use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use bizzy::config::Config;
use bizzy::db::Database;
use bizzy::{AppState, build_router};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("bizzy=info,tower_http=info")),
        )
        .init();

    let config = Config::from_env();
    let addr = config
        .bind_addr()
        .expect("Invalid BIZZY_HOST or BIZZY_PORT configuration");

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        db = %config.database_path.display(),
        "Starting Bizzy Business Management System"
    );

    let db = Database::open(&config.database_path).expect("Failed to initialize SQLite database");
    db.spawn_external_change_watcher();

    // Optional automated seeding when running in quick-demo Docker mode on a fresh database
    if config.seed_demo_on_boot {
        let seeded = db
            .with_conn(|conn| {
                let contact_count: i64 =
                    conn.query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
                let tx_count: i64 =
                    conn.query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))?;
                if contact_count == 0 && tx_count == 0 {
                    bizzy::db::seed::seed_demo_data(conn, None)?;
                    Ok(true)
                } else {
                    Ok(false)
                }
            })
            .await
            .unwrap_or(false);

        if seeded {
            tracing::info!("Seeded initial demo business dataset (BIZZY_SEED_DEMO=true)");
        }
    }

    let state = AppState::new(db, config);
    let app = build_router(state);

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!("Bizzy web UI and API listening on http://{addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server terminated unexpectedly");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Shutdown signal received, stopping Bizzy gracefully...");
}
