CREATE TABLE log_entries (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    blog_id INTEGER REFERENCES blogs(id) ON DELETE CASCADE NOT NULL,
    author_id INTEGER REFERENCES users(id) ON DELETE CASCADE NOT NULL,
    statement VARCHAR(500) NOT NULL,
    url TEXT,
    article_id INTEGER REFERENCES posts(id) ON DELETE SET NULL,
    creation_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX log_entries_blog_id_creation_date
    ON log_entries (blog_id, creation_date DESC);
