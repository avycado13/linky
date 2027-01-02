use linky::db::{link::Link, seed_dev_data};
use sqlx::SqlitePool;

#[sqlx::test(migrations = "./migrations")]
async fn create_link(pool: SqlitePool) {
    let url = "https://hackclub.com";
    let slug = "hack";

    // 1. Create the link and check the returned struct
    let created = Link::create(&pool, url, slug).await.expect(
        "link
 creation failed",
    );
    assert_eq!(created.url, url);
    assert_eq!(created.slug, slug);
}

#[sqlx::test(migrations = "./migrations")]
async fn list_all_links(pool: SqlitePool) {
    assert!(
        Link::list_all(&pool)
            .await
            .expect("listing failed")
            .is_empty()
    );

    let first = Link::create(&pool, "https://hackclub.com", "hack")
        .await
        .expect("first link creation failed");
    let second = Link::create(&pool, "https://example.com", "example")
        .await
        .expect("second link creation failed");

    let links = Link::list_all(&pool).await.expect("listing failed");
    assert_eq!(links, vec![first, second]);
}

#[sqlx::test(migrations = "./migrations")]
async fn get_link_by_id(pool: SqlitePool) {
    let created = Link::create(&pool, "https://hackclub.com", "hack")
        .await
        .expect("link creation failed");

    let saved = Link::get_by_id(&pool, created.id)
        .await
        .expect("lookup failed")
        .expect("created link missing");
    assert_eq!(saved, created);
}

#[sqlx::test(migrations = "./migrations")]
async fn get_link_by_slug(pool: SqlitePool) {
    let created = Link::create(&pool, "https://hackclub.com", "hack")
        .await
        .expect("link creation failed");

    let saved = Link::get_by_slug(&pool, &created.slug)
        .await
        .expect("lookup failed")
        .expect("created link missing");
    assert_eq!(saved, created);
}

#[sqlx::test(migrations = "./migrations")]
async fn get_link_by_slug_not_found(pool: SqlitePool) {
    let result = Link::get_by_slug(&pool, "nonexistent")
        .await
        .expect("query failed");

    assert!(result.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn get_link_by_id_not_found(pool: SqlitePool) {
    let result = Link::get_by_id(&pool, 0).await.expect("query failed");

    assert!(result.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_link(pool: SqlitePool) {
    let created = Link::create(&pool, "https://hackclub.com", "hack")
        .await
        .expect("link creation failed");

    Link::delete(&pool, created.id)
        .await
        .expect("link deletion failed");

    let result = Link::get_by_id(&pool, created.id)
        .await
        .expect("lookup failed");

    assert!(result.is_none());

    let links = Link::list_all(&pool).await.expect("listing failed");

    assert!(links.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn update_link(pool: SqlitePool) {
    let created = Link::create(&pool, "https://hackclub.com", "hack")
        .await
        .expect("link creation failed");

    let updated = Link::update(&pool, created.id, "https://example.com", "example")
        .await
        .expect("link update query failed")
        .expect("link not found");

    assert_eq!(updated.id, created.id);
    assert_eq!(updated.url, "https://example.com");
    assert_eq!(updated.slug, "example");

    // Verify persistence
    let saved = Link::get_by_id(&pool, created.id)
        .await
        .expect("lookup failed")
        .expect("updated link missing");

    assert_eq!(saved, updated);
}

#[sqlx::test(migrations = "./migrations")]
async fn search_links(pool: SqlitePool) {
    seed_dev_data(&pool).await.expect("db seed failed");
    let search_results = Link::search(&pool, "hack").await.expect("search failed");

    assert!(!search_results.is_empty());

    for link in &search_results {
        assert!(
            link.slug.contains("hack") || link.url.contains("hack"),
            "unexpected search result: {:?}",
            link
        );
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn search_links_no_query(pool: SqlitePool) {
    let search_results = Link::search(&pool, "").await.expect("search failed");

    assert!(search_results.is_empty());
}
