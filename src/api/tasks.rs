use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::TaskItem;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tasks).post(create_task))
        .route("/{id}", get(get_task).put(update_task).delete(delete_task))
}

#[derive(Debug, Deserialize)]
struct TaskFilter {
    status: Option<String>,
    priority: Option<String>,
}

async fn list_tasks(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<TaskFilter>,
) -> AppResult<Json<Vec<TaskItem>>> {
    let tasks = state
        .db
        .with_conn(move |conn| {
            let status = filter
                .status
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);
            let priority = filter
                .priority
                .as_deref()
                .filter(|s| !s.is_empty() && *s != "all")
                .map(ToString::to_string);

            let mut stmt = conn.prepare(
                "SELECT t.id, t.title, t.description, t.status, t.priority, t.due_date,
                        t.assignee_id, u.full_name, t.contact_id, c.name, t.created_at, t.updated_at
                 FROM tasks t
                 LEFT JOIN users u ON u.id = t.assignee_id
                 LEFT JOIN contacts c ON c.id = t.contact_id
                 WHERE (?1 IS NULL OR t.status = ?1)
                   AND (?2 IS NULL OR t.priority = ?2)
                 ORDER BY
                    CASE t.status WHEN 'in_progress' THEN 0 WHEN 'todo' THEN 1 ELSE 2 END ASC,
                    CASE t.priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END ASC,
                    COALESCE(t.due_date, '9999-12-31') ASC",
            )?;

            let rows = stmt.query_map(params![status, priority], map_task_row)?;
            let mut items = Vec::new();
            for r in rows {
                items.push(r?);
            }
            Ok(items)
        })
        .await?;

    Ok(Json(tasks))
}

async fn get_task(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<TaskItem>> {
    let task = state
        .db
        .with_conn(move |conn| fetch_task_by_id(conn, &id))
        .await?
        .ok_or_else(|| AppError::not_found("Task not found."))?;
    Ok(Json(task))
}

#[derive(Debug, Deserialize)]
struct UpsertTaskRequest {
    title: String,
    description: Option<String>,
    status: Option<String>,
    priority: Option<String>,
    due_date: Option<String>,
    assignee_id: Option<String>,
    contact_id: Option<String>,
}

async fn create_task(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertTaskRequest>,
) -> AppResult<(StatusCode, Json<TaskItem>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Task title is required."));
    }
    let status = validate_status(payload.status.as_deref().unwrap_or("todo"))?;
    let priority = validate_priority(payload.priority.as_deref().unwrap_or("medium"))?;
    let due_date = normalize_optional_date(payload.due_date.as_deref())?;
    let assignee_id = payload
        .assignee_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .or(Some(user.id));
    let contact_id = payload
        .contact_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let task = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO tasks (id, title, description, status, priority, due_date, assignee_id, contact_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
                params![
                    id,
                    title,
                    payload.description.unwrap_or_default().trim(),
                    status,
                    priority,
                    due_date,
                    assignee_id,
                    contact_id,
                    now
                ],
            )?;
            fetch_task_by_id(conn, &id)?
                .ok_or_else(|| AppError::internal("Failed to fetch created task"))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(task)))
}

async fn update_task(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpsertTaskRequest>,
) -> AppResult<Json<TaskItem>> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Task title is required."));
    }
    let status = validate_status(payload.status.as_deref().unwrap_or("todo"))?;
    let priority = validate_priority(payload.priority.as_deref().unwrap_or("medium"))?;
    let due_date = normalize_optional_date(payload.due_date.as_deref())?;
    let assignee_id = payload
        .assignee_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let contact_id = payload
        .contact_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let task = state
        .db
        .with_conn(move |conn| {
            let now = Utc::now().to_rfc3339();
            let updated = conn.execute(
                "UPDATE tasks
                 SET title = ?1, description = ?2, status = ?3, priority = ?4, due_date = ?5,
                     assignee_id = ?6, contact_id = ?7, updated_at = ?8
                 WHERE id = ?9",
                params![
                    title,
                    payload.description.unwrap_or_default().trim(),
                    status,
                    priority,
                    due_date,
                    assignee_id,
                    contact_id,
                    now,
                    id
                ],
            )?;
            if updated == 0 {
                return Err(AppError::not_found("Task not found."));
            }
            fetch_task_by_id(conn, &id)?.ok_or_else(|| AppError::not_found("Task not found."))
        })
        .await?;

    Ok(Json(task))
}

async fn delete_task(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let deleted = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Task not found."));
            }
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub fn fetch_upcoming_tasks(conn: &Connection, limit: i64) -> AppResult<Vec<TaskItem>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, t.description, t.status, t.priority, t.due_date,
                t.assignee_id, u.full_name, t.contact_id, c.name, t.created_at, t.updated_at
         FROM tasks t
         LEFT JOIN users u ON u.id = t.assignee_id
         LEFT JOIN contacts c ON c.id = t.contact_id
         WHERE t.status != 'done'
         ORDER BY
            CASE t.priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END ASC,
            COALESCE(t.due_date, '9999-12-31') ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], map_task_row)?;
    let mut items = Vec::new();
    for r in rows {
        items.push(r?);
    }
    Ok(items)
}

fn fetch_task_by_id(conn: &Connection, id: &str) -> AppResult<Option<TaskItem>> {
    let item = conn
        .query_row(
            "SELECT t.id, t.title, t.description, t.status, t.priority, t.due_date,
                    t.assignee_id, u.full_name, t.contact_id, c.name, t.created_at, t.updated_at
             FROM tasks t
             LEFT JOIN users u ON u.id = t.assignee_id
             LEFT JOIN contacts c ON c.id = t.contact_id
             WHERE t.id = ?1",
            params![id],
            map_task_row,
        )
        .optional()?;
    Ok(item)
}

fn map_task_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskItem> {
    Ok(TaskItem {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        status: row.get(3)?,
        priority: row.get(4)?,
        due_date: row.get(5)?,
        assignee_id: row.get(6)?,
        assignee_name: row.get(7)?,
        contact_id: row.get(8)?,
        contact_name: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn normalize_optional_date(date: Option<&str>) -> AppResult<Option<String>> {
    match date.map(str::trim).filter(|s| !s.is_empty()) {
        Some(d) => {
            NaiveDate::parse_from_str(d, "%Y-%m-%d")
                .map_err(|_| AppError::bad_request("Invalid due_date; expected YYYY-MM-DD."))?;
            Ok(Some(d.to_string()))
        }
        None => Ok(None),
    }
}

fn validate_status(status: &str) -> AppResult<String> {
    match status {
        "todo" | "in_progress" | "done" => Ok(status.to_string()),
        _ => Err(AppError::bad_request(
            "Task status must be 'todo', 'in_progress', or 'done'.",
        )),
    }
}

fn validate_priority(priority: &str) -> AppResult<String> {
    match priority {
        "low" | "medium" | "high" => Ok(priority.to_string()),
        _ => Err(AppError::bad_request(
            "Task priority must be 'low', 'medium', or 'high'.",
        )),
    }
}
