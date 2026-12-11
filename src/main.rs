use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqlitePool;
use std::{env, sync::Arc};

mod api;
mod db;

#[derive(Clone)]
pub struct AppState {
    db: SqlitePool,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:app.db".to_string());
    let db = SqlitePool::connect(&database_url)
        .await
        .expect("failed to connect to SQLite");
    sqlx::migrate!();

    let state = Arc::new(AppState { db });


    let app = Router::new()
        .nest("/api", api::router())
        .route("/health", get(api::health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000")
        .await
        .expect("failed to bind");

    println!("listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.expect("server error");
}
