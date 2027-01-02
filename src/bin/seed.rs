use linky::db::seed_dev_data;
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
