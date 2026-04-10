use axum::{Json, extract::State, http::StatusCode};
use sqlx::SqlitePool;

pub async fn get_categories(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let categories = sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT category FROM resources ORDER BY category",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
    })?;

    Ok(Json(categories))
}
