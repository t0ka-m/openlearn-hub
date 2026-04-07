use serde::Deserialize;
use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
pub struct Resource {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub category: String,
}

#[derive(Deserialize)]
pub struct CreateResource {
    pub title: String,
    pub url: String,
    pub category: String,
}
