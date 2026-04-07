use axum::{
    extract::{Json, State},
    http::StatusCode,
};
use sqlx::SqlitePool;

use crate::models::resource::CreateResource;

pub async fn create_resource(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateResource>,
) -> Result<&'static str, (StatusCode, String)> {
    // 🔒 Basic validation
    if payload.title.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Title cannot be empty".into()));
    }

    if payload.url.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "URL cannot be empty".into()));
    }

    if payload.category.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Category cannot be empty".into()));
    }

    // Insert into DB
    sqlx::query("INSERT INTO resources (title, url, category) VALUES (?, ?, ?)")
        .bind(payload.title)
        .bind(payload.url)
        .bind(payload.category)
        .execute(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
        })?;

    Ok("Resource created successfully")
}
