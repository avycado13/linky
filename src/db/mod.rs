use std::str::FromStr;

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

pub mod link;

pub async fn create_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let connect_options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(std::time::Duration::from_secs(5))
        .pragma("cache_size", "-64000")
        .pragma("mmap_size", "268435456")
        .pragma("temp_store", "memory");

    let db = SqlitePoolOptions::new()
        .max_connections(10)
        .connect_with(connect_options)
        .await?;

    sqlx::migrate!().run(&db).await?;

    Ok(db)
}

pub async fn seed_dev_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    let links = [
        ("https://rust-lang.org", "rust"),
        ("https://docs.rs", "docs"),
        ("https://github.com", "github"),
        ("https://hackclub.com", "hack"),
        ("https://example.com", "example"),
    ];

    for (url, slug) in links {
        sqlx::query!(
            "INSERT OR IGNORE INTO links (url, slug) VALUES (?1, ?2)",
            url,
            slug
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}
