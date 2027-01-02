use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use std::{env, sync::Arc};

use linky::{
    AppState, api,
    db::{create_db, link::Link},
    ui,
};

#[cfg_attr(feature = "profiling", hotpath::measure)]
async fn handle_slug(Path(slug): Path<String>, State(state): State<Arc<AppState>>) -> Response {
    match Link::get_by_slug(&state.db, &slug).await {
        Ok(Some(link)) => Redirect::to(&link.url).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Html("")).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, Html("Link not found")).into_response(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    #[cfg(feature = "profiling")]
    let _hotpath_guard = {
        use tracing_subscriber::prelude::*;
        tracing_subscriber::registry()
            .with(hotpath::sqlx_tracing_layer())
            .init();
        hotpath::tokio_runtime!();
        hotpath::HotpathGuardBuilder::new("main").build()
    };

    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:app.db".to_string());
    let db = create_db(&database_url).await?;

    let state = Arc::new(AppState { db });

    let app = Router::new()
        .merge(ui::router())
        .nest("/ui", ui::router())
        .nest("/api", api::router())
        .route("/health", get(api::health))
        .route("/{slug}", get(handle_slug))
        .with_state(state);

    #[cfg(feature = "profiling")]
    let app = hotpath::axum!(app);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000")
        .await
        .expect("failed to bind");

    println!("listening on http://0.0.0.0:4000");
    axum::serve(listener, app).await.expect("server error");

    Ok(())
}
