pub mod migrations;
pub mod seed;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rusqlite::Connection;
use tokio::sync::broadcast;

use crate::error::{AppError, AppResult};

/// Lightweight, thread-safe SQLite database handle backed by bundled SQLite in WAL mode.
/// Operations execute via `tokio::task::spawn_blocking` so async workers are never blocked.
/// Every database write automatically increments `change_seq` and broadcasts a real-time
/// notification to connected SSE subscribers.
#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
    path: PathBuf,
    change_tx: broadcast::Sender<u64>,
    change_seq: Arc<AtomicU64>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> AppResult<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && path.to_str() != Some(":memory:")
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| AppError::internal(format!("Failed to create DB directory: {e}")))?;
        }

        let mut conn = Connection::open(&path)?;
        configure_connection(&conn)?;
        migrations::run(&mut conn)?;

        let (change_tx, _) = broadcast::channel(256);

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            path,
            change_tx,
            change_seq: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn open_in_memory() -> AppResult<Self> {
        let mut conn = Connection::open_in_memory()?;
        configure_connection(&conn)?;
        migrations::run(&mut conn)?;
        let (change_tx, _) = broadcast::channel(256);
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            path: PathBuf::from(":memory:"),
            change_tx,
            change_seq: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn change_seq(&self) -> u64 {
        self.change_seq.load(Ordering::Relaxed)
    }

    pub fn subscribe_changes(&self) -> broadcast::Receiver<u64> {
        self.change_tx.subscribe()
    }

    pub fn notify_change(&self) -> u64 {
        let seq = self.change_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = self.change_tx.send(seq);
        seq
    }

    /// Watches SQLite's `PRAGMA data_version` on file-backed databases so even external writes
    /// made by another process trigger real-time UI updates.
    pub fn spawn_external_change_watcher(&self) {
        if self.path.to_str() == Some(":memory:") {
            return;
        }
        let db = self.clone();
        tokio::spawn(async move {
            let mut last_version: Option<i64> = None;
            let mut interval = tokio::time::interval(Duration::from_secs(2));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                let ver = db
                    .with_conn(|conn| {
                        let v: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
                        Ok(v)
                    })
                    .await;
                if let Ok(v) = ver {
                    if let Some(prev) = last_version
                        && v != prev
                    {
                        db.notify_change();
                    }
                    last_version = Some(v);
                }
            }
        });
    }

    pub async fn with_conn<F, T>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&mut Connection) -> AppResult<T> + Send + 'static,
        T: Send + 'static,
    {
        let conn = self.conn.clone();
        let change_tx = self.change_tx.clone();
        let change_seq = self.change_seq.clone();
        tokio::task::spawn_blocking(move || {
            let mut guard = conn
                .lock()
                .map_err(|_| AppError::internal("Database mutex poisoned"))?;
            let before = guard.total_changes();
            let result = f(&mut guard);
            let after = guard.total_changes();
            drop(guard);
            if after > before {
                let seq = change_seq.fetch_add(1, Ordering::Relaxed) + 1;
                let _ = change_tx.send(seq);
            }
            result
        })
        .await
        .map_err(|e| AppError::internal(format!("Database task failed: {e}")))?
    }
}

fn configure_connection(conn: &Connection) -> rusqlite::Result<()> {
    conn.busy_timeout(Duration::from_secs(10))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA temp_store = MEMORY;
         PRAGMA cache_size = -16000;",
    )?;
    Ok(())
}
