CREATE TABLE organizations (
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
    fqn TEXT NOT NULL,
    summary_html TEXT NOT NULL
);

CREATE TABLE organization_members (
    id SERIAL PRIMARY KEY,
    organization_id INTEGER REFERENCES organizations(id) ON DELETE CASCADE NOT NULL,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE NOT NULL,
    is_owner BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (organization_id, user_id)
);

CREATE TABLE organization_domains (
    id SERIAL PRIMARY KEY,
    organization_id INTEGER REFERENCES organizations(id) ON DELETE CASCADE NOT NULL,
    hostname VARCHAR NOT NULL UNIQUE
);

ALTER TABLE content
    ADD CONSTRAINT content_organization_id_fkey
    FOREIGN KEY (organization_id) REFERENCES organizations(id) ON DELETE SET NULL;

CREATE INDEX content_organization_id ON content (organization_id);
