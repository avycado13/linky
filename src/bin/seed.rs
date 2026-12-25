use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{env, str::FromStr};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let db_url = env::var("DATABASE_URL")?;
    let options = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;

    // Ensure tables exist before seeding
    sqlx::migrate!("./migrations").run(&pool).await?;

    seed_dev_data(&pool).await?;
    println!("Local dev database seeded.");
    Ok(())
}

async fn seed_dev_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    let links = [
        ("https://rust-lang.org", "rust"),
        ("https://docs.rs", "docs"),
        ("https://github.com", "github"),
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
