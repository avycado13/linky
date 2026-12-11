-- Add migration script here
CREATE TABLE IF NOT EXISTS links (
    id INTEGER PRIMARY KEY,
    url TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE
) STRICT
