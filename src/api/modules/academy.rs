use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::api::money::{normalize_payment_parts, record_split_transactions};
use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::PaymentPart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/overview", get(overview))
        .route("/courses", post(create_course))
        .route("/courses/{id}", delete(delete_course))
        .route("/students", post(create_student))
        .route("/students/{id}", delete(delete_student))
        .route("/enrollments", post(create_enrollment))
        .route("/enrollments/{id}/pay-fee", post(pay_enrollment_fee))
        .route("/attendance", post(record_attendance))
}

#[derive(Debug, Clone, Serialize)]
pub struct EduCourse {
    pub id: String,
    pub code: String,
    pub title: String,
    pub instructor_name: String,
    pub term_label: String,
    pub fee_cents: i64,
    pub capacity: i64,
    pub enrolled_count: usize,
    pub schedule_text: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EduStudent {
    pub id: String,
    pub student_code: String,
    pub full_name: String,
    pub guardian_name: String,
    pub phone: String,
    pub email: String,
    pub date_of_birth: String,
    pub status: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EduEnrollment {
    pub id: String,
    pub course_id: String,
    pub course_title: String,
    pub term_label: String,
    pub student_id: String,
    pub student_name: String,
    pub fee_cents: i64,
    pub discount_cents: i64,
    pub net_fee_cents: i64,
    pub paid_cents: i64,
    pub balance_cents: i64,
    pub status: String,
    pub enrolled_date: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EduAttendance {
    pub id: String,
    pub course_id: String,
    pub course_title: String,
    pub session_date: String,
    pub student_id: String,
    pub student_name: String,
    pub status: String,
    pub notes: String,
}

async fn overview(_auth: AuthUser, State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(|conn| {
            let enrollments = fetch_enrollments(conn)?;
            let courses = fetch_courses(conn, &enrollments)?;
            let students = fetch_students(conn)?;
            let attendance = fetch_attendance(conn)?;

            let active_courses = courses.iter().filter(|c| c.status == "active").count();
            let active_students = students.iter().filter(|s| s.status == "active").count();
            let total_billed_cents: i64 = enrollments.iter().map(|e| e.net_fee_cents).sum();
            let total_collected_cents: i64 = enrollments.iter().map(|e| e.paid_cents).sum();
            let outstanding_fees_cents: i64 = enrollments.iter().map(|e| e.balance_cents).sum();

            Ok(json!({
                "kpis": {
                    "active_courses": active_courses,
                    "active_students": active_students,
                    "total_enrollments": enrollments.len(),
                    "total_billed_cents": total_billed_cents,
                    "total_collected_cents": total_collected_cents,
                    "outstanding_fees_cents": outstanding_fees_cents
                },
                "courses": courses,
                "students": students,
                "enrollments": enrollments,
                "attendance": attendance
            }))
        })
        .await?;

    Ok(Json(data))
}

#[derive(Debug, Deserialize)]
struct CreateCourseRequest {
    code: Option<String>,
    title: String,
    instructor_name: Option<String>,
    term_label: Option<String>,
    fee_cents: i64,
    capacity: Option<i64>,
    schedule_text: Option<String>,
}

async fn create_course(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateCourseRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::bad_request("Course title is required."));
    }
    let code = payload
        .code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| super::gen_code("CRS"));

    let res = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO edu_courses (id, code, title, instructor_name, term_label, fee_cents, capacity, schedule_text, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'active', ?9)",
                params![
                    id,
                    code,
                    title,
                    payload.instructor_name.unwrap_or_default().trim(),
                    payload.term_label.as_deref().unwrap_or("Term 1").trim(),
                    payload.fee_cents.max(0),
                    payload.capacity.unwrap_or(30).max(1),
                    payload.schedule_text.unwrap_or_default().trim(),
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(json!({ "id": id, "code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

async fn delete_course(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let enrolled: i64 = conn.query_row(
                "SELECT COUNT(*) FROM edu_enrollments WHERE course_id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            if enrolled > 0 {
                return Err(AppError::bad_request(
                    "Cannot delete a course that has enrolled students.",
                ));
            }
            let deleted = conn.execute("DELETE FROM edu_courses WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Course not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateStudentRequest {
    full_name: String,
    guardian_name: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    date_of_birth: Option<String>,
    notes: Option<String>,
}

async fn create_student(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateStudentRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let full_name = payload.full_name.trim().to_string();
    if full_name.is_empty() {
        return Err(AppError::bad_request("Student full name is required."));
    }
    let res = state
        .db
        .with_conn(move |conn| {
            let id = Uuid::new_v4().to_string();
            let code = super::gen_code("STU");
            conn.execute(
                "INSERT INTO edu_students (id, student_code, full_name, guardian_name, phone, email, date_of_birth, status, notes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'active', ?8, ?9)",
                params![
                    id,
                    code,
                    full_name,
                    payload.guardian_name.unwrap_or_default().trim(),
                    payload.phone.unwrap_or_default().trim(),
                    payload.email.unwrap_or_default().trim(),
                    payload.date_of_birth.unwrap_or_default().trim(),
                    payload.notes.unwrap_or_default().trim(),
                    Utc::now().to_rfc3339()
                ],
            )?;
            Ok(json!({ "id": id, "student_code": code }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

async fn delete_student(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state
        .db
        .with_conn(move |conn| {
            let enrolled: i64 = conn.query_row(
                "SELECT COUNT(*) FROM edu_enrollments WHERE student_id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            if enrolled > 0 {
                return Err(AppError::bad_request(
                    "Cannot delete a student with existing course enrollments.",
                ));
            }
            let deleted = conn.execute("DELETE FROM edu_students WHERE id = ?1", params![id])?;
            if deleted == 0 {
                return Err(AppError::not_found("Student not found."));
            }
            Ok(())
        })
        .await?;
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Debug, Deserialize)]
struct CreateEnrollmentRequest {
    course_id: String,
    student_id: String,
    discount_cents: Option<i64>,
    #[serde(default)]
    payments: Vec<PaymentPart>,
}

async fn create_enrollment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateEnrollmentRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let course: Option<(String, String, i64, i64)> = tx
                .query_row(
                    "SELECT title, term_label, fee_cents, capacity FROM edu_courses WHERE id = ?1",
                    params![payload.course_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let (course_title, term_label, fee_cents, capacity) =
                course.ok_or_else(|| AppError::not_found("Course not found."))?;
            let current_enrolled: i64 = tx.query_row(
                "SELECT COUNT(*) FROM edu_enrollments WHERE course_id = ?1 AND status != 'dropped'",
                params![payload.course_id],
                |r| r.get(0),
            )?;
            if current_enrolled >= capacity {
                return Err(AppError::bad_request("Course has reached maximum capacity."));
            }

            let student: Option<(String, String)> = tx
                .query_row(
                    "SELECT student_code, full_name FROM edu_students WHERE id = ?1",
                    params![payload.student_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (stu_code, student_name) =
                student.ok_or_else(|| AppError::not_found("Student not found."))?;

            let discount = payload.discount_cents.unwrap_or(0).max(0).min(fee_cents);
            let net_fee = (fee_cents - discount).max(0);
            let (parts, _, paid_sum) = normalize_payment_parts(&payload.payments, None)?;
            if paid_sum > net_fee && net_fee > 0 {
                return Err(AppError::bad_request(
                    "Initial payment exceeds net course fee.",
                ));
            }

            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO edu_enrollments (id, course_id, course_title, term_label, student_id, student_name, fee_cents, discount_cents, paid_cents, payments_json, status, enrolled_date, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'enrolled', ?11, ?12)",
                params![
                    id,
                    payload.course_id,
                    course_title,
                    term_label,
                    payload.student_id,
                    student_name,
                    fee_cents,
                    discount,
                    paid_sum,
                    serde_json::to_string(&parts).unwrap_or_else(|_| "[]".to_string()),
                    today,
                    now
                ],
            )?;

            if paid_sum > 0 {
                record_split_transactions(
                    &tx,
                    "income",
                    "academy",
                    "Tuition & Course Fees",
                    &format!("Enrollment fee: {student_name} — {course_title}"),
                    &today,
                    &stu_code,
                    None,
                    &parts,
                    Some(&user.id),
                )?;
            }

            tx.commit()?;
            Ok(json!({ "id": id, "paid_cents": paid_sum, "balance_cents": (net_fee - paid_sum).max(0) }))
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

#[derive(Debug, Deserialize)]
struct PayFeeRequest {
    payments: Vec<PaymentPart>,
    tx_date: Option<String>,
}

async fn pay_enrollment_fee(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<PayFeeRequest>,
) -> AppResult<Json<Value>> {
    let tx_date = payload
        .tx_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let res = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, i64, i64, i64)> = tx
                .query_row(
                    "SELECT course_title, student_name, fee_cents, discount_cents, paid_cents
                     FROM edu_enrollments WHERE id = ?1",
                    params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let (course_title, student_name, fee, discount, prev_paid) =
                row.ok_or_else(|| AppError::not_found("Enrollment not found."))?;
            let balance = ((fee - discount).max(0) - prev_paid).max(0);
            if balance == 0 {
                return Err(AppError::bad_request("Tuition fees are already fully paid."));
            }
            let (parts, summary, sum) = normalize_payment_parts(&payload.payments, None)?;
            if sum <= 0 {
                return Err(AppError::bad_request("Fee payment must be greater than zero."));
            }
            if sum > balance {
                return Err(AppError::bad_request(
                    "Fee payment exceeds outstanding balance.",
                ));
            }

            let new_paid = prev_paid + sum;
            tx.execute(
                "UPDATE edu_enrollments SET paid_cents = ?1 WHERE id = ?2",
                params![new_paid, id],
            )?;
            record_split_transactions(
                &tx,
                "income",
                "academy",
                "Tuition & Course Fees",
                &format!("Fee installment: {student_name} — {course_title}"),
                &tx_date,
                "EDU-FEE",
                None,
                &parts,
                Some(&user.id),
            )?;
            tx.commit()?;
            Ok(json!({
                "paid_cents": new_paid,
                "balance_cents": (balance - sum).max(0),
                "payment_summary": summary
            }))
        })
        .await?;

    Ok(Json(res))
}

#[derive(Debug, Deserialize)]
struct AttendanceRecordInput {
    student_id: String,
    status: String,
    notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RecordAttendanceRequest {
    course_id: String,
    session_date: Option<String>,
    records: Vec<AttendanceRecordInput>,
}

async fn record_attendance(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<RecordAttendanceRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if payload.records.is_empty() {
        return Err(AppError::bad_request("Provide at least one student attendance entry."));
    }
    let session_date = payload
        .session_date
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().date_naive().format("%Y-%m-%d").to_string());

    let count = state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let course_title: Option<String> = tx
                .query_row(
                    "SELECT title FROM edu_courses WHERE id = ?1",
                    params![payload.course_id],
                    |r| r.get(0),
                )
                .optional()?;
            let course_title =
                course_title.ok_or_else(|| AppError::not_found("Course not found."))?;
            let now = Utc::now().to_rfc3339();
            let mut saved = 0_usize;

            for rec in &payload.records {
                let st = match rec.status.trim() {
                    "present" | "absent" | "late" => rec.status.trim(),
                    _ => return Err(AppError::bad_request("Attendance status must be present, absent, or late.")),
                };
                let stu_name: Option<String> = tx
                    .query_row(
                        "SELECT full_name FROM edu_students WHERE id = ?1",
                        params![rec.student_id],
                        |r| r.get(0),
                    )
                    .optional()?;
                let Some(stu_name) = stu_name else {
                    continue;
                };
                tx.execute(
                    "INSERT INTO edu_attendance (id, course_id, course_title, session_date, student_id, student_name, status, notes, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT(course_id, session_date, student_id)
                     DO UPDATE SET status = excluded.status, notes = excluded.notes",
                    params![
                        Uuid::new_v4().to_string(),
                        payload.course_id,
                        course_title,
                        session_date,
                        rec.student_id,
                        stu_name,
                        st,
                        rec.notes.as_deref().unwrap_or("").trim(),
                        now
                    ],
                )?;
                saved += 1;
            }
            tx.commit()?;
            Ok(saved)
        })
        .await?;

    Ok((StatusCode::CREATED, Json(json!({ "recorded": count }))))
}

fn fetch_courses(conn: &Connection, enrollments: &[EduEnrollment]) -> AppResult<Vec<EduCourse>> {
    let mut stmt = conn.prepare(
        "SELECT id, code, title, instructor_name, term_label, fee_cents, capacity, schedule_text, status
         FROM edu_courses ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        Ok(EduCourse {
            enrolled_count: enrollments
                .iter()
                .filter(|e| e.course_id == id && e.status != "dropped")
                .count(),
            id,
            code: r.get(1)?,
            title: r.get(2)?,
            instructor_name: r.get(3)?,
            term_label: r.get(4)?,
            fee_cents: r.get(5)?,
            capacity: r.get(6)?,
            schedule_text: r.get(7)?,
            status: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_students(conn: &Connection) -> AppResult<Vec<EduStudent>> {
    let mut stmt = conn.prepare(
        "SELECT id, student_code, full_name, guardian_name, phone, email, date_of_birth, status, notes
         FROM edu_students ORDER BY full_name ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(EduStudent {
            id: r.get(0)?,
            student_code: r.get(1)?,
            full_name: r.get(2)?,
            guardian_name: r.get(3)?,
            phone: r.get(4)?,
            email: r.get(5)?,
            date_of_birth: r.get(6)?,
            status: r.get(7)?,
            notes: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_enrollments(conn: &Connection) -> AppResult<Vec<EduEnrollment>> {
    let mut stmt = conn.prepare(
        "SELECT id, course_id, course_title, term_label, student_id, student_name,
                fee_cents, discount_cents, paid_cents, status, enrolled_date
         FROM edu_enrollments ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let fee: i64 = r.get(6)?;
        let disc: i64 = r.get(7)?;
        let paid: i64 = r.get(8)?;
        let net = (fee - disc).max(0);
        Ok(EduEnrollment {
            id: r.get(0)?,
            course_id: r.get(1)?,
            course_title: r.get(2)?,
            term_label: r.get(3)?,
            student_id: r.get(4)?,
            student_name: r.get(5)?,
            fee_cents: fee,
            discount_cents: disc,
            net_fee_cents: net,
            paid_cents: paid,
            balance_cents: (net - paid).max(0),
            status: r.get(9)?,
            enrolled_date: r.get(10)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

fn fetch_attendance(conn: &Connection) -> AppResult<Vec<EduAttendance>> {
    let mut stmt = conn.prepare(
        "SELECT id, course_id, course_title, session_date, student_id, student_name, status, notes
         FROM edu_attendance ORDER BY session_date DESC, created_at DESC LIMIT 150",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(EduAttendance {
            id: r.get(0)?,
            course_id: r.get(1)?,
            course_title: r.get(2)?,
            session_date: r.get(3)?,
            student_id: r.get(4)?,
            student_name: r.get(5)?,
            status: r.get(6)?,
            notes: r.get(7)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
