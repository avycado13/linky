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

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn index() -> Result<Markup, StatusCode> {
    Ok(html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                title { "Links" }
                script src="https://cdn.jsdelivr.net/npm/htmx.org@4.0.2/dist/htmx.min.js" integrity="sha384-6NzMyCdh08UZ4b4M17SJJKQLdDijx4z2IqqKLKD0Q/PzCFQLpFuk3konY0WgqbTy" crossorigin="anonymous" {}
            }
            body {
                h1 { "linky" }

                form action="/api/links" method="post"
                    hx-post="/api/links"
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
                search {
                    form action="/api/links/search" method="get"
                        hx-get="/api/links/search"
                        hx-trigger="input changed delay:300ms from:#link-search,
                submit"
                        hx-target="#links-body"
                        hx-swap="innerHTML"
                    {
                        label for="link-search" { "Search links" }
                        input id="link-search" type="search" name="search"
                            placeholder="URL or slug"
                            autocapitalize="none" spellcheck="false";
                        button type="submit" { "Search" }
                    }
                }
                table border="1" style="margin-top: 1rem; border-collapse: collapse;" id="table" {
                    thead {
                        tr {
                            th scope="col" { "ID" }
                            th scope="col" { "Slug" }
                            th scope="col" { "Destination URL" }
                            th scope="col" { "Created At" }
                            th scope="col" { "Action" }
                        }
                    }
                    tbody id="links-body" hx-get="/api/links" hx-trigger="load" hx-swap="innerHTML" {
                        tr {
                            td colspan="5" {
                                "Loading rows..."
                            }
                        }
                    }
                }
            }
        }
    })
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/", get(index))
}

pub fn link_row(link: &Link) -> Markup {
    html! {
        tr {
            td { (link.id) }
            td { (link.slug) }
            td { a href=(link.url) target="_blank" { (link.url) } }
            td { (link.created_at) }
            td {
                button type="button"
                    hx-delete=(format!("/api/links/{}", link.id))
                    hx-target="closest tr"
                    hx-swap="outerHTML"
                {
                    "Delete"
                }
            }
        }
    }
}
