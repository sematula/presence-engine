# Architecture handoff assessment: Presence

Bounded reading of the Presence tree against the architectural handoff reconciled on 24 December 2026. This note does not authorize refactoring. Current Application-publication tickets stay on their own track.

Classification: **confidence** high/medium; **significance** high/medium/low; **consequence** follow-up, later, or none.

## Alignment

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| Presence is independent of participating applications and consumes nothing from their databases. [ADR 0001](../adr/0001-presence-engine-is-independent-of-consuming-applications.md) | high | high | none |
| Yugabyte YSQL is the authoritative store. [ADR 0005](../adr/0005-yugabyte-ysql-is-the-authoritative-store.md) | high | high | none |
| Application is a publication-container actor. [ADR 0002](../adr/0002-application-is-a-publication-container.md), `presence-models/src/applications.rs` | high | high | none |
| Application Follow is allowlisted. `presence-models/src/application_follows.rs` | high | medium | none |
| Storage and federated HTML `content` are already treated as distinct in architecture direction. | high | medium | none |
| Holarchy and holons were already documented as intent, not runtime APIs. `docs/architecture-direction.md` | high | medium | none |

## Discrepancies and gaps

| Finding | Confidence | Significance | Consequence |
| --- | --- | --- | --- |
| Authoritative bodies are Markdown/HTML in relational `content`, not XML documents. `presence-models/src/schema.rs`, `applications.rs` | high | high | later, after a conversion decision |
| Owner-only writes are not implemented. Update/Delete check authorship; owner is not a recorded document principal. [ADR 0006](../adr/0006-owner-only-document-writes.md) | high | high | follow-up |
| Federated Post Create accepts without an author check. `presence-models/src/posts.rs` `AsObject<User, Create>` | high | high | follow-up |
| Application CLI publishing stores `author_id: None`. `presence-models/src/applications.rs` | high | high | follow-up, with owner model |
| Article `attributedTo` includes the blog or Application actor URL beside authors. `presence-models/src/posts.rs` `to_activity` | high | high | later semantic correction; `generator` is the closer vocabulary for a generating application ([Activity Vocabulary](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-generator)) |
| Architecture direction previously said participating applications write back to the Presence inbox. That named one ActivityPub surface without distinguishing client-to-server submission from server-to-server delivery. [ActivityPub §6](https://www.w3.org/TR/activitypub/#client-to-server-interactions) | high | high | write-back surface left open; inbox delivery is not write authority |
| Inbox processing is signature-based. There is no shared owner-only enforcement across CLI publish and federated write paths. | high | high | follow-up |
| Errors are plain HTTP status and text. No RFC 9457 problem details. `src/loco_routes.rs`, `src/inbox.rs` | high | medium | later |
| No client-to-server outbox POST surface is mounted in current Loco routes. `src/loco_routes.rs` | high | medium | later |
| Blog, slug, comment, like, and timeline leftovers keep Plume blogging assumptions. [`plume-inherited-surface.md`](plume-inherited-surface.md) | high | medium | later, incremental |
| Organization actors have documents but no inbox/outbox routes. | high | low | later |
| No RFC 9457, revision tokens, or lock/lease machinery. | high | medium | research / later |

## Follow-up

Prioritize [owner-only write verification](https://github.com/sematula/presence-engine/issues/16), [the federated Create author-check gap](https://github.com/sematula/presence-engine/issues/17), and [shared authorization behind current write paths](https://github.com/sematula/presence-engine/issues/18). Leave XML conversion, PE-hosted application-actor submission, RFC 9457, and granular ACLs until those early checks exist.

## Research to plan

NACM, XACML, RFC 9457 adoption, revision tokens on ActivityPub submissions, XML `source` or content negotiation, and hierarchical authorization. Existing notes already cover ActivityPub conformance history and Yugabyte XML support.
