use std::sync::Arc;

use axum::{
    Router,
    extract::{Form, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use maud::{DOCTYPE, Markup, html};
use serde::Deserialize;

use crate::{AppState, db::link::Link};

async fn index(State(state): State<Arc<AppState>>) -> Result<Markup, AppError> {
    let links = Link::list_all(&state.db).await?;

    Ok(html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                title { "Links" }
                script src="https://cdn.jsdelivr.net/npm/htmx.org@4.0.2/dist/htmx.min.js" integrity="sha384-6NzMyCdh08UZ4b4M17SJJKQLdDijx4z2IqqKLKD0Q/PzCFQLpFuk3konY0WgqbTy" crossorigin="anonymous" {}
            }
            body {
                h1 { "Short Links" }

                form action="/ui/links" method="post"
                    hx-post="/ui/links"
                    hx-target="#links-body"
                    hx-swap="beforeend"
                    hx-on::after-request="if(event.detail.successful) this.reset()"
                {
                    label for="link-url" { "Destination URL" }
                    input id="link-url" type="url" name="url" placeholder="https://example.com" required;
                    label for="link-slug" { "Slug" }
                    input id="link-slug" type="text" name="slug" placeholder="custom-slug" required;
                    button type="submit" { "Add Link" }
                }

                table border="1" style="margin-top: 1rem; border-collapse: collapse;" {
                    thead {
                        tr {
                            th scope="col" { "ID" }
                            th scope="col" { "Slug" }
                            th scope="col" { "Destination URL" }
                            th scope="col" { "Action" }
                        }
                    }
                    tbody id="links-body" {
                        @for link in &links {
                            (link_row(link))
                        }
                    }
                }
            }
        }
    })
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(index))
        .route("/links", post(create_link))
        .route("/links/{id}", axum::routing::delete(delete_link))
}

#[derive(Deserialize)]
struct CreateLinkForm {
    url: String,
    slug: String,
}

async fn create_link(
    State(state): State<Arc<AppState>>,
    Form(form): Form<CreateLinkForm>,
) -> Result<Markup, AppError> {
    let link = Link::create(&state.db, &form.url, &form.slug).await?;
    Ok(link_row(&link))
}

async fn delete_link(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    if Link::delete(&state.db, id).await? {
        Ok(StatusCode::OK)
    } else {
        Ok(StatusCode::NOT_FOUND)
    }
}

pub fn link_row(link: &Link) -> Markup {
    html! {
        tr {
            td { (link.id) }
            td { (link.slug) }
            td { a href=(link.url) target="_blank" { (link.url) } }
            td {
                button type="button"
                    hx-delete=(format!("/ui/links/{}", link.id))
                    hx-target="closest tr"
                    hx-swap="outerHTML"
                {
                    "Delete"
                }
            }
        }
    }
}

// Simple error wrapper so `?` works in Axum handlers
#[derive(Debug)]
pub struct AppError(sqlx::Error);

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        eprintln!("UI database error: {}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong").into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    #[tokio::test]
    async fn create_list_and_delete_link() {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query(
            "CREATE TABLE links (id INTEGER PRIMARY KEY, url TEXT NOT NULL, slug TEXT NOT NULL)",
        )
        .execute(&db)
        .await
        .unwrap();
        let state = Arc::new(AppState { db });

        let row = create_link(
            State(state.clone()),
            Form(CreateLinkForm {
                url: "https://example.com".into(),
                slug: "example".into(),
            }),
        )
        .await
        .unwrap()
        .into_string();
        assert!(row.contains("https://example.com"));
        assert!(row.contains("hx-delete=\"/ui/links/1\""));

        let page = index(State(state.clone())).await.unwrap().into_string();
        assert!(page.contains("htmx.min.js"));
        assert!(page.contains("hx-post=\"/ui/links\""));
        assert!(page.contains("example"));

        assert_eq!(
            delete_link(State(state.clone()), Path(1)).await.unwrap(),
            StatusCode::OK
        );
        assert_eq!(
            delete_link(State(state.clone()), Path(1)).await.unwrap(),
            StatusCode::NOT_FOUND
        );
        assert!(
            !index(State(state))
                .await
                .unwrap()
                .into_string()
                .contains("hx-delete=\"/ui/links/1\"")
        );
    }
}
