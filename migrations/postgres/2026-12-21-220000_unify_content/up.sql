ALTER TABLE posts RENAME TO content;

ALTER TABLE content
    ADD COLUMN kind VARCHAR NOT NULL DEFAULT 'article',
    ADD COLUMN author_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    ADD COLUMN url TEXT,
    ADD COLUMN article_id INTEGER REFERENCES content(id) ON DELETE SET NULL,
    ADD COLUMN organization_id INTEGER;

INSERT INTO content (
    kind, blog_id, author_id, slug, title, subtitle, source, content,
    published, license, creation_date, ap_url, url, article_id
)
SELECT
    'note',
    blog_id,
    author_id,
    'note-' || id,
    LEFT(statement, 500),
    '',
    statement,
    statement,
    TRUE,
    '',
    creation_date,
    '',
    url,
    article_id
FROM log_entries;

DROP TABLE log_entries;

CREATE INDEX content_kind_blog_id_creation_date
    ON content (kind, blog_id, creation_date DESC);
