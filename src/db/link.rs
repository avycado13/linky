use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Link {
    pub id: i64,
    pub url: String,
    pub slug: String,
}

impl Link {
    pub async fn create(pool: &SqlitePool, url: &str, slug: &str) -> Result<Self, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "INSERT INTO links (url, slug) VALUES (?1, ?2) RETURNING id, url, slug",
        )
        .bind(url)
        .bind(slug)
        .fetch_one(pool)
        .await
    }
    pub async fn get_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT id, url, slug FROM links WHERE id = ?1")
            .bind(id)
            .fetch_optional(pool)
            .await
    }
    pub async fn get_all(pool: &SqlitePool) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT id, url, slug FROM links")
            .fetch_optional(pool)
            .await
    }
    pub async fn get_by_slug(pool: &SqlitePool, slug: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT id, url, slug FROM links WHERE slug = ?1")
            .bind(slug)
            .fetch_optional(pool)
            .await
    }
    pub async fn list_all(pool: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT id, url, slug FROM links ORDER BY id ASC")
            .fetch_all(pool)
            .await
    }
    pub async fn update(
        pool: &SqlitePool,
        id: i64,
        url: &str,
        slug: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "UPDATE links SET url = ?1, slug = ?2 WHERE id = ?3 RETURNING id, url, slug",
        )
        .bind(url)
        .bind(slug)
        .bind(id)
        .fetch_optional(pool)
        .await
    }
    pub async fn delete(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM links WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
