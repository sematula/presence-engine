ALTER TABLE content
    ALTER COLUMN blog_id DROP NOT NULL;

ALTER TABLE content
    ADD COLUMN application_id INTEGER REFERENCES applications(id) ON DELETE CASCADE;

ALTER TABLE content
    ADD CONSTRAINT content_owner CHECK (
        (blog_id IS NOT NULL AND application_id IS NULL)
        OR (blog_id IS NULL AND application_id IS NOT NULL)
    );

CREATE UNIQUE INDEX content_application_id_slug
    ON content (application_id, slug);

CREATE INDEX content_kind_application_id_creation_date
    ON content (kind, application_id, creation_date DESC);
