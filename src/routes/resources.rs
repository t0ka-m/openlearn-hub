use axum::{
    extract::{Json, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::models::resource::{CreateResource, Resource};

#[derive(Deserialize)]
pub struct ResourceQuery {
    pub category: Option<String>,
}

pub async fn list_resources(
    State(pool): State<SqlitePool>,
    Query(query): Query<ResourceQuery>,
) -> Result<Json<Vec<Resource>>, (StatusCode, String)> {
    let resources = match query.category.as_deref() {
        Some(category) if !category.trim().is_empty() => {
            sqlx::query_as::<_, Resource>(
                "SELECT id, title, url, category FROM resources WHERE category = ? ORDER BY id",
            )
            .bind(category.trim())
            .fetch_all(&pool)
            .await
        }
        _ => {
            sqlx::query_as::<_, Resource>(
                "SELECT id, title, url, category FROM resources ORDER BY id",
            )
            .fetch_all(&pool)
            .await
        }
    }
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
    })?;

    Ok(Json(resources))
}

pub async fn create_resource(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateResource>,
) -> Result<(StatusCode, Json<Resource>), (StatusCode, String)> {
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
    let title = payload.title.trim().to_string();
    let url = payload.url.trim().to_string();
    let category = payload.category.trim().to_string();

    let result = sqlx::query("INSERT INTO resources (title, url, category) VALUES (?, ?, ?)")
        .bind(&title)
        .bind(&url)
        .bind(&category)
        .execute(&pool)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", e),
            )
        })?;

    Ok((
        StatusCode::CREATED,
        Json(Resource {
            id: result.last_insert_rowid(),
            title,
            url,
            category,
        }),
    ))
}
