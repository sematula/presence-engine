DROP TABLE application_follows;
DROP TABLE application_authorized_followers;

ALTER TABLE applications
    DROP CONSTRAINT applications_instance_id_actor_id_key;

ALTER TABLE applications
    DROP CONSTRAINT applications_ap_url_key;

ALTER TABLE applications
    ADD CONSTRAINT applications_actor_id_key UNIQUE (actor_id);
