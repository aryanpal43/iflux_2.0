use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct Station {
    id: String,
    name: String,
}

pub async fn get_stations() -> Json<Vec<Station>> {
    Json(vec![
        Station { id: "S1".into(), name: "Main Station".into() },
    ])
}