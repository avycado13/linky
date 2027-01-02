use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, FromRow, Serialize, PartialEq)]
pub struct Link {
    pub id: i64,
    pub url: String,
    pub slug: String,
    pub created_at: String,
}

impl Link {
    pub async fn create(pool: &SqlitePool, url: &str, slug: &str) -> Result<Self, sqlx::Error> {
        sqlx::query_as!(
            Self,
            "INSERT INTO links (url, slug)
             VALUES (?, ?)
             RETURNING id, url, slug, created_at",
            url,
            slug
        )
        .fetch_one(pool)
        .await
    }
    pub async fn get_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            Self,
            "SELECT id, url, slug, created_at
             FROM links
             WHERE id = ?1",
            id
        )
        .fetch_optional(pool)
        .await
    }

    pub async fn get_by_slug(pool: &SqlitePool, slug: &str) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            Link,
            "SELECT id, url, slug, created_at
             FROM links
             WHERE slug = ?",
            slug
        )
        .fetch_optional(pool)
        .await
    }
    pub async fn list_all(pool: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as!(
            Self,
            "SELECT id, url, slug, created_at
             FROM links
             ORDER BY id ASC"
        )
        .fetch_all(pool)
        .await
    }
    pub async fn update(
        pool: &SqlitePool,
        id: i64,
        url: &str,
        slug: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as!(
            Self,
            "UPDATE links
             SET url = ?1, slug = ?2
             WHERE id = ?3
             RETURNING id, url, slug, created_at",
            url,
            slug,
            id
        )
        .fetch_optional(pool)
        .await
    }
    pub async fn delete(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!("DELETE FROM links WHERE id = ?", id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn search(pool: &SqlitePool, query: &str) -> Result<Vec<Self>, sqlx::Error> {
        let fts_query: String = query
            .split_whitespace()
            .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" ");

        if fts_query.is_empty() {
            return Ok(Vec::new());
        }

        sqlx::query_as!(
            Self,
            "
             SELECT links.id, links.url, links.slug, links.created_at
             FROM links_fts
             JOIN links ON links.id = links_fts.rowid
             WHERE links_fts MATCH ?1
             ORDER BY rank",
            fts_query
        )
        .fetch_all(pool)
        .await
    }
}
