# Persistence

This note records Presence persistence boundaries. It is intent, not a schema migration plan. Yugabyte YSQL as the authoritative store is an accepted decision: [ADR 0005](adr/0005-yugabyte-ysql-is-the-authoritative-store.md).

## Decisions

- Presence is the exclusive application-level mediator of its Yugabyte data. Participating applications consume Presence over published contracts, never through Presence tables. See [ADR 0001](adr/0001-presence-engine-is-independent-of-consuming-applications.md).
- Native Presence interfaces share the same persistence abstractions and business logic.
- A shared physical Yugabyte cluster, if chosen later, remains an operations choice. Logical authority stays with Presence.

## Current store

Authoritative records today are the inherited Plume relational schema on YSQL database `presence`, including `content` for articles and notes. Tantivy `search_index` is a reconstructible local search copy.

## Design objective: XML-centric records

XML documents as the substantive record, with relational columns for identity, ownership, uniqueness, versioning, lifecycle, placement, and indexing, remain a design objective. Existing Plume rows stay unconverted until a later migration decision.

Yugabyte 2026.1 can store YSQL `xml`. That surface is Early Access. Facts live in [`research/yugabyte-xml-support.md`](research/yugabyte-xml-support.md). Application-side schema validation remains necessary. Direct indexes on `xml` are not available; extracted relational fields used for lookup must stay consistent with the document.

Extract relational metadata only for legitimate database concerns: identification, uniqueness, lookup, candidate discovery, revision and concurrency, partitioning, and operational metadata. Do not decompose an entire semantic document into tables without justification.

## Participating application stores

Each participating application chooses its own persistence. fedblog's BaseX store is an application choice, not a Holarchy-wide requirement. A later Presence BaseX, if added, would be a Presence-owned projection rebuilt from YSQL, distinct from any participating application's BaseX.

## Research questions

- When XML conversion of current `content` rows should start.
- Which relational fields must be extracted once documents become XML.
- Whether Early Access YSQL `xml` is acceptable for the first conversion, or whether `text`/`bytea` should hold documents until that surface matures.
