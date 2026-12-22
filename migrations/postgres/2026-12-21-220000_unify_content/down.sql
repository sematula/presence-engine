CREATE TABLE log_entries (
    id SERIAL PRIMARY KEY,
    blog_id INTEGER REFERENCES blogs(id) ON DELETE CASCADE NOT NULL,
    author_id INTEGER REFERENCES users(id) ON DELETE CASCADE NOT NULL,
    statement VARCHAR(500) NOT NULL,
    url TEXT,
    article_id INTEGER REFERENCES content(id) ON DELETE SET NULL,
    creation_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO log_entries (blog_id, author_id, statement, url, article_id, creation_date)
SELECT blog_id, author_id, source, url, article_id, creation_date
FROM content
WHERE kind = 'note';

DELETE FROM content WHERE kind = 'note';

DROP INDEX IF EXISTS content_kind_blog_id_creation_date;

ALTER TABLE content
    DROP COLUMN organization_id,
    DROP COLUMN article_id,
    DROP COLUMN url,
    DROP COLUMN author_id,
    DROP COLUMN kind;

ALTER TABLE content RENAME TO posts;
