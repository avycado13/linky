-- Add migration script here
CREATE VIRTUAL TABLE links_fts USING fts5(
    url,
    slug,
    content='links',
    content_rowid='id'
);
INSERT INTO links_fts(links_fts) VALUES('rebuild');

-- Triggers for staying up to date
-- Sync on INSERT
CREATE TRIGGER links_ai AFTER INSERT ON links BEGIN
    INSERT INTO links_fts(rowid, url, slug)
    VALUES (new.id, new.url, new.slug);
END;

-- Sync on DELETE
CREATE TRIGGER links_ad AFTER DELETE ON links BEGIN
    INSERT INTO links_fts(links_fts, rowid, url, slug)
    VALUES ('delete', old.id, old.url, old.slug);
END;

-- Sync on UPDATE
CREATE TRIGGER links_au AFTER UPDATE ON links BEGIN
    INSERT INTO links_fts(links_fts, rowid, url, slug)
    VALUES ('delete', old.id, old.url, old.slug);
    INSERT INTO links_fts(rowid, url, slug)
    VALUES (new.id, new.url, new.slug);
END;
