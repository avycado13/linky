-- Add migration script here
CREATE INDEX idx_links_slug on links(slug,url)
