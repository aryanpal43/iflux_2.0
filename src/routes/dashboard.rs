use axum::{extract::State, response::Html};
use askama::Template;
use sqlx::PgPool;

#[derive(Template)]
#[template(path = "dashboard.html")]
pub struct DashboardTemplate {
    pub db_status: &'static str,
}

pub async fn dashboard(State(pool): State<Option<PgPool>>) -> Html<String> {
    let db_status = if pool.is_some() { "Connected" } else { "Offline" };
    let template = DashboardTemplate { db_status };
    match template.render() {
        Ok(html) => Html(html),
        Err(_) => Html("Error rendering template".to_string()),
    }
}