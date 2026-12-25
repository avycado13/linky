use std::sync::Arc;

use crate::{
    AppState,
    db::link::Link,
    extractors::{FormOrJson, HxRequest},
    validators::{sanitize_url, validate_slug},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{Markup, html};
use philiprehberger_slug::slugify;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Connection;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/links", post(create_link))
        .route("/links", get(get_links))
        .route("/links/search", get(search_links))
        .route("/links/validate/slug", post(validate_form_slug))
        .route("/links/{id}", axum::routing::delete(delete_link))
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

#[derive(Deserialize)]
pub struct Pagination {
    page: Option<usize>,
    limit: Option<usize>,
    search: Option<String>,
}

#[derive(Deserialize)]
pub struct SlugCheck {
    slug: String,
}

pub enum AppResponse {
    Html(StatusCode, Markup),
    Json(StatusCode, serde_json::Value),
}

impl IntoResponse for AppResponse {
    fn into_response(self) -> Response {
        match self {
            Self::Html(status, markup) => (status, markup).into_response(),
            Self::Json(status, json) => (status, Json(json)).into_response(),
        }
    }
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
    HxRequest(is_htmx): HxRequest,
    FormOrJson(body): FormOrJson<CreateLinkRequest>,
) -> Result<AppResponse, (StatusCode, Json<ApiResponse>)> {
    let slug = slugify(&body.slug);
    validate_slug(&slug).map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ApiResponse {
                message: format!("failed to create link: {e}"),
            }),
        )
    })?;
    let url = sanitize_url(&body.url).map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ApiResponse {
                message: format!("failed to create link: {e}"),
            }),
        )
    })?;
    let link = Link::create(&state.db, &url, &slug).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("failed to create link: {e}"),
            }),
        )
    })?;
    if is_htmx == true {
        let link_html = html! {
                (crate::ui::link_row(&link))
        };
        Ok(AppResponse::Html(StatusCode::CREATED, link_html))
    } else {
        Ok(AppResponse::Json(StatusCode::CREATED, json!(link)))
    }
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn get_links(
    State(state): State<Arc<AppState>>,
    HxRequest(is_htmx): HxRequest,
) -> Result<AppResponse, (StatusCode, Json<ApiResponse>)> {
    let links = Link::list_all(&state.db).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("failed to fetch links: {e}"),
            }),
        )
    })?;
    if is_htmx {
        let list_html = html! {
            @for link in links {
                (crate::ui::link_row(&link))
            }
        };
        Ok(AppResponse::Html(StatusCode::OK, list_html))
    } else {
        Ok(AppResponse::Json(StatusCode::OK, json!(links)))
    }
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn delete_link(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, Json<ApiResponse>)> {
    if Link::delete(&state.db, id).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse {
                message: format!("failed to delete link: {e}"),
            }),
        )
    })? {
        Ok(StatusCode::OK)
    } else {
        Ok(StatusCode::NOT_FOUND)
    }
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn search_links(
    State(state): State<Arc<AppState>>,
    HxRequest(is_htmx): HxRequest,
    Query(params): Query<Pagination>,
) -> Result<AppResponse, (StatusCode, Json<ApiResponse>)> {
    let search = params.search.as_deref().unwrap_or_default();
    let links: Vec<Link>;
    if search.is_empty() {
        links = Link::list_all(&state.db).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    message: format!("failed to search links: {e}"),
                }),
            )
        })?;
    } else {
        links = Link::search(&state.db, search).await.map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse {
                    message: format!("failed to search links: {e}"),
                }),
            )
        })?;
    }
    if is_htmx {
        let list_html = html! {
            @for link in links {
                (crate::ui::link_row(&link))
            }
        };
        Ok(AppResponse::Html(StatusCode::OK, list_html))
    } else {
        Ok(AppResponse::Json(StatusCode::OK, json!(links)))
    }
}

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn validate_form_slug(
    State(state): State<Arc<AppState>>,
    HxRequest(is_htmx): HxRequest,
    FormOrJson(body): FormOrJson<SlugCheck>,
) -> Result<AppResponse, (StatusCode, Json<ApiResponse>)> {
    let slug = slugify(&body.slug);
    let error = match validate_slug(&slug) {
        Err(e) => Some(e.to_string()),
        Ok(()) => {
            let existing = Link::get_by_slug(&state.db, &slug).await.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse {
                        message: format!("failed to check slug: {e}"),
                    }),
                )
            })?;
            existing.map(|_| "That slug is already taken.".to_string())
        }
    };

    if is_htmx {
        Ok(AppResponse::Html(
            StatusCode::OK,
            html! {
                @if let Some(error) = error.as_deref() {
                    (error)
                } @else {
                    "Slug is available."
                }
            },
        ))
    } else {
        Ok(AppResponse::Json(
            StatusCode::OK,
            json!({ "valid": error.is_none(), "error": error }),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn form_slug_validation() {
        let db = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query("CREATE TABLE links (id INTEGER PRIMARY KEY, url TEXT NOT NULL, slug TEXT NOT NULL UNIQUE, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO links (url, slug) VALUES ('https://example.com', 'taken')")
            .execute(&db)
            .await
            .unwrap();
        let state = Arc::new(AppState { db });

        for (slug, valid, message) in [
            ("!!!", false, Some("Slug cannot be empty")),
            ("API", false, Some("Slug is reserved")),
            ("Taken", false, Some("That slug is already taken.")),
            ("Available", true, None),
        ] {
            let response = validate_form_slug(
                State(state.clone()),
                HxRequest(false),
                FormOrJson(SlugCheck { slug: slug.into() }),
            )
            .await
            .unwrap_or_else(|(status, _)| panic!("slug check failed: {status}"));
            match response {
                AppResponse::Json(StatusCode::OK, body) => {
                    assert_eq!(body["valid"], valid, "slug: {slug}");
                    assert_eq!(body["error"], json!(message), "slug: {slug}");
                }
                _ => panic!("expected JSON response for slug: {slug}"),
            }
        }

        for (slug, expected) in [
            ("taken", "That slug is already taken."),
            ("available", "Slug is available."),
        ] {
            let response = validate_form_slug(
                State(state.clone()),
                HxRequest(true),
                FormOrJson(SlugCheck { slug: slug.into() }),
            )
            .await
            .unwrap_or_else(|(status, _)| panic!("slug check failed: {status}"));
            match response {
                AppResponse::Html(StatusCode::OK, markup) => {
                    assert_eq!(markup.into_string(), expected);
                }
                _ => panic!("expected HTML response"),
            }
        }
    }
}
