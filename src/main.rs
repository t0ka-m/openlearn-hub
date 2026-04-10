mod models;
mod routes;

use axum::{Router, routing::get};
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

use routes::categories::get_categories;
use routes::resources::{create_resource, list_resources};

async fn init_db(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS resources (
            id INTEGER PRIMARY KEY,
            title TEXT NOT NULL,
            url TEXT NOT NULL,
            category TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    Ok(())
}

fn api_routes() -> Router<SqlitePool> {
    Router::new()
        .route("/health", get(health_check))
        .route("/categories", get(get_categories))
        .route("/resources", get(list_resources).post(create_resource))
}

fn build_app(pool: SqlitePool) -> Router {
    let cors = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_origin(Any);

    Router::new()
        .merge(api_routes())
        .nest("/api", api_routes())
        .layer(cors)
        .fallback_service(ServeDir::new("frontend").append_index_html_on_directories(true))
        .with_state(pool)
}

async fn health_check() -> &'static str {
    "ok"
}

async fn connect_pool() -> Result<SqlitePool, sqlx::Error> {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:resources.db".to_string());

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = connect_pool().await?;
    init_db(&pool).await?;

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = TcpListener::bind(&bind_addr).await?;
    let app = build_app(pool);

    println!("Server running at http://{bind_addr}");

    axum::serve(listener, app).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use serde_json::json;
    use tower::ServiceExt;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("failed to connect to in-memory database");

        init_db(&pool)
            .await
            .expect("failed to initialize in-memory database");

        pool
    }

    #[tokio::test]
    async fn health_endpoint_returns_ok() {
        let app = build_app(test_pool().await);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("failed to build request"),
            )
            .await
            .expect("request failed");

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");

        assert_eq!(body, "ok");
    }

    #[tokio::test]
    async fn create_resource_persists_and_lists_resource() {
        let pool = test_pool().await;
        let app = build_app(pool.clone());

        let create_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/resources")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": "Rustlings",
                            "url": "https://github.com/rust-lang/rustlings",
                            "category": "Rust"
                        })
                        .to_string(),
                    ))
                    .expect("failed to build request"),
            )
            .await
            .expect("request failed");

        assert_eq!(create_response.status(), StatusCode::CREATED);

        let list_response = app
            .oneshot(
                Request::builder()
                    .uri("/resources?category=Rust")
                    .body(Body::empty())
                    .expect("failed to build request"),
            )
            .await
            .expect("request failed");

        assert_eq!(list_response.status(), StatusCode::OK);
        let body = to_bytes(list_response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");
        let resources: Vec<crate::models::resource::Resource> =
            serde_json::from_slice(&body).expect("failed to deserialize resources");

        assert_eq!(resources.len(), 1);
        assert_eq!(resources[0].title, "Rustlings");
        assert_eq!(resources[0].category, "Rust");

        let categories: Vec<String> =
            sqlx::query_scalar("SELECT category FROM resources ORDER BY category")
                .fetch_all(&pool)
                .await
                .expect("failed to query categories");
        assert_eq!(categories, vec!["Rust"]);
    }

    #[tokio::test]
    async fn create_resource_rejects_empty_fields() {
        let app = build_app(test_pool().await);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/resources")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": " ",
                            "url": "https://example.com",
                            "category": "Rust"
                        })
                        .to_string(),
                    ))
                    .expect("failed to build request"),
            )
            .await
            .expect("request failed");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");

        assert_eq!(body, "Title cannot be empty");
    }

    #[tokio::test]
    async fn root_serves_frontend() {
        let app = build_app(test_pool().await);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("failed to build request"),
            )
            .await
            .expect("request failed");

        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("failed to read response body");
        let html = String::from_utf8(body.to_vec()).expect("response was not valid utf-8");

        assert!(html.contains("OpenLearn Hub"));
    }
}
