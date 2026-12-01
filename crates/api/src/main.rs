use axum::{routing::get, Router};
use tokio::net::TcpListener;

async fn health() -> &'static str {
    "La Rifita API"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(health));
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
