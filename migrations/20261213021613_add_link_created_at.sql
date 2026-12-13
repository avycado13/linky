-- Add migration script here
ALTER TABLE links
ADD COLUMN created_at TEXT NOT NULL DEFAULT (datetime('now'));
