CREATE TABLE applications (
    id SERIAL PRIMARY KEY,
    actor_id VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    summary TEXT NOT NULL,
    outbox_url VARCHAR NOT NULL,
    inbox_url VARCHAR NOT NULL,
    instance_id INTEGER REFERENCES instances(id) ON DELETE CASCADE NOT NULL,
    creation_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    ap_url TEXT NOT NULL,
    private_key TEXT,
    public_key TEXT NOT NULL,
    fqn TEXT NOT NULL UNIQUE,
    summary_html TEXT NOT NULL,
    UNIQUE (actor_id)
);
