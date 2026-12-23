ALTER TABLE applications
    DROP CONSTRAINT applications_actor_id_key;

ALTER TABLE applications
    ADD CONSTRAINT applications_ap_url_key UNIQUE (ap_url);

ALTER TABLE applications
    ADD CONSTRAINT applications_instance_id_actor_id_key UNIQUE (instance_id, actor_id);

CREATE TABLE application_authorized_followers (
    id SERIAL PRIMARY KEY,
    application_id INTEGER REFERENCES applications(id) ON DELETE CASCADE NOT NULL,
    follower_id TEXT NOT NULL,
    UNIQUE (application_id, follower_id)
);

CREATE TABLE application_follows (
    id SERIAL PRIMARY KEY,
    application_id INTEGER REFERENCES applications(id) ON DELETE CASCADE NOT NULL,
    follower_id TEXT NOT NULL,
    follower_inbox TEXT NOT NULL,
    instance_id INTEGER REFERENCES instances(id) ON DELETE CASCADE NOT NULL,
    ap_url TEXT NOT NULL,
    UNIQUE (application_id, follower_id)
);
