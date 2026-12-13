pub mod api;
pub mod db;
pub mod extractors;
pub mod ui;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}
