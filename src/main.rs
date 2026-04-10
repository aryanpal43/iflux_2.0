use axum::{routing::get, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod routes;
mod services;
mod db;

#[tokio::main]
async fn main() {
    let pool = db::connect_db().await;

    // build our application with a route
    let app = Router::new()
        .route("/", get(routes::dashboard::dashboard))
        .route("/api/stations", get(routes::stations::get_stations))
        .route("/api/calls", get(routes::calls::get_calls))
        .with_state(pool);

    // run it
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("Server running on http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}