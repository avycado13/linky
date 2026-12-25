pub mod api;
pub mod db;
pub mod extractors;
pub mod ui;
pub mod validators;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}
