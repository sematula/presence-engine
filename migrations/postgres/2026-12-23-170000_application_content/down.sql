DROP INDEX IF EXISTS content_kind_application_id_creation_date;
DROP INDEX IF EXISTS content_application_id_slug;

ALTER TABLE content
    DROP CONSTRAINT IF EXISTS content_owner;

DELETE FROM content WHERE application_id IS NOT NULL;

ALTER TABLE content
    DROP COLUMN application_id;

ALTER TABLE content
    ALTER COLUMN blog_id SET NOT NULL;
