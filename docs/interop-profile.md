# Presence Engine profile

This is the living interoperability profile for Presence. It records Presence conventions beside ActivityStreams and ActivityPub. It does not redefine those Recommendations, and it does not prescribe storage technology for participating applications.

Normative sources: [ActivityStreams Core](https://www.w3.org/TR/activitystreams-core/), [ActivityStreams Vocabulary](https://www.w3.org/TR/activitystreams-vocabulary/), [ActivityPub](https://www.w3.org/TR/activitypub/). Drafts, FEPs, and implementation habits are not W3C requirements.

## Decisions

- ActivityStreams is a semantic contract. Choose types and properties by intended meaning.
- ActivityPub is a first-class participation and federation protocol. It is not the exclusive application interface.
- Prefer established ActivityPub surfaces before adding Presence-specific protocols.
- Client-to-server submission posts to an actor outbox. Server-to-server federation posts to an inbox ([ActivityPub §6](https://www.w3.org/TR/activitypub/#client-to-server-interactions), [§7](https://www.w3.org/TR/activitypub/#server-to-server-interactions)).
- Inbox delivery does not transfer authoritative control of a Presence-managed document.
- Default federated representation is HTML in `content`. Federation authentication stays HTTP Signatures and actor identity.

## Identity

Keep these distinct:

- Holon
- Authenticated Presence principal
- ActivityStreams actor
- Organization or group
- Participating application
- Application actor

A participating application may host its own Application actor. Presence may host a corresponding Application actor as an optional governed integration context. Those identities are not the same object. An Application remains a publication container ([ADR 0002](adr/0002-application-is-a-publication-container.md)). A Presence-hosted Application actor does not automatically own submitted objects.

An application acting in its own capacity stays distinguishable from an application acting for a participant. A person acting for an organization stays distinguishable from that person acting personally.

## Provenance

Use vocabulary by meaning ([Activity Vocabulary](https://www.w3.org/TR/activitystreams-vocabulary/)):

| Property | Meaning |
| --- | --- |
| `actor` | Entity performing an activity |
| `attributedTo` | Attribution of an object |
| `generator` | Entity that generated an object, for example an application |
| `instrument` | Object used in performing an activity |
| `context` | Logical context |
| `audience` | Entities for whom the object is relevant |

Do not put a mediating application in `attributedTo` merely because that field can hold more than one value. Application provenance must not permanently bind portable information to one application.

## Authorization at the boundary

Submitting to an inbox and modifying an authoritative object are separate checks. Both use shared Presence enforcement. See [authorization](authorization.md).

## Representations

`source` is for the source from which `content` was derived ([ActivityPub §3.3](https://www.w3.org/TR/activitypub/#the-source-property)). Alternative XML exchange, if added later, is a Presence convention and must be labeled as such. See [representation and projection](representation-and-projection.md).

## Operational and semantic responses

Immediate HTTP failures should keep ordinary status semantics. [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) problem details are the preferred structured error format to investigate. Do not invent new HTTP status meanings. Error details must not disclose protected contents or the existence of inaccessible resources.

Receipt, acceptance for processing, authoritative commitment, rejection, and processing failure are distinct outcomes. An HTTP acknowledgment is not commitment. `Accept` and `Reject` may later communicate semantic outcomes and must correlate to the original submission. `Note` is not a protocol error.

## Unresolved interoperability questions

- Presence conventions for expected revision on ActivityPub submissions.
- Whether and when `generator` is emitted for participating-application mediation.
- Correlation, retry, and idempotency for asynchronous document operations.
- PE-hosted Application actor submission semantics beyond standard ActivityPub, if a demonstrated requirement appears.
- Which ActivityPub surface a participating application uses to write back to Presence: client-to-server outbox submission, server-to-server inbox delivery under an explicit Presence convention, or both for different application roles.
