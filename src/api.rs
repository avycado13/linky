use std::sync::Arc;

use crate::{AppState, db::link::Link};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::Connection;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/links", post(create_link))
}

#[derive(Serialize)]
pub struct ApiResponse {
    message: String,
}

#[derive(Deserialize)]
pub struct CreateLinkRequest {
    url: String,
    slug: String,
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
pub async fn health(
    State(state): State<Arc<AppState>>,
    _headers: HeaderMap,
) -> Result<Json<ApiResponse>, (StatusCode, Json<ApiResponse>)> {
    println!("health checked");
    let mut conn = state.db.acquire().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("pool error: {e}"),
            }),
        )
    })?;
    let tx = conn.begin_with("BEGIN IMMEDIATE").await.map_err(|e| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiResponse {
                message: format!("database write-lock/readonly error: {e}"),
            }),
        )
    })?;

    tx.rollback().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("rollback error: {e}"),
            }),
        )
    })?;

    Ok(Json(ApiResponse {
        message: "ok".to_string(),
    }))
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
pub async fn create_link(
    State(state): State<Arc<AppState>>,
    _headers: HeaderMap,
    Json(body): Json<CreateLinkRequest>,
) -> Result<(StatusCode, Json<Link>), (StatusCode, Json<ApiResponse>)> {
    let link = Link::create(&state.db, &body.url, &body.slug)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    message: format!("failed to create link: {e}"),
                }),
            )
        })?;
    Ok((StatusCode::CREATED, Json(link)))
}
