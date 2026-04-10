use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct Call {
    id: String,
    status: String,
}

pub async fn get_calls() -> Json<Vec<Call>> {
    Json(vec![
        Call { id: "1".into(), status: "active".into() },
    ])
}