DROP INDEX IF EXISTS content_organization_id;

ALTER TABLE content DROP CONSTRAINT IF EXISTS content_organization_id_fkey;

DROP TABLE organization_domains;
DROP TABLE organization_members;
DROP TABLE organizations;
