mod models;
mod routes;

use axum::{
    Router,
    routing::{get, post},
};
use sqlx::SqlitePool;
use tokio::net::TcpListener;

use routes::categories::get_categories;
use routes::resources::create_resource;

#[tokio::main]
async fn main() {
    let pool = SqlitePool::connect("sqlite:resources.db").await.unwrap();

    let app = Router::new()
        .route("/categories", get(get_categories))
        .route("/resources", post(create_resource))
        .with_state(pool); // ✅ correct way

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("🚀 Server running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
