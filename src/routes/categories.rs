use axum::Json;

pub async fn get_categories() -> Json<Vec<String>> {
    let categories = vec![
        "Rust".to_string(),
        "Python".to_string(),
        "Linux".to_string(),
    ];

    Json(categories)
}
