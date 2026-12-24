# Representation and projection

Meaning stays independent of representation. ActivityStreams JSON is a participation and transport vocabulary. It is not required to be the authoritative storage format. XML persistence, if adopted, does not require every participating application to use XML internally.

## Distinctions

Keep these separate:

- Semantic model
- Authoritative persistence
- Transport serialization
- Query projection
- Editable representation
- Presentation rendering

A **projection** is a derived representation for a particular consumer, purpose, or environment. See [`GLOSSARY.md`](../GLOSSARY.md). Not every projection is lossless, reversible, or suitable for write-back.

## Decisions

- Default federated representation remains HTML in ActivityStreams `content`.
- Storage and wire representation stay distinct. See [architecture direction](architecture-direction.md).
- Participating applications materialize selectively. A complete replica of the Presence corpus is not assumed.
- Presence UI and participating applications may retrieve objects directly when materialization is unnecessary.

## Design objectives

- Editable, preservation-oriented projections keep unrecognized elements, attributes, and namespaces.
- Lossy projections must not be treated as complete replacements of authoritative state.
- XML round-trip preservation is a property of parser, schema, transform, and tests. XML alone does not guarantee it.
- ActivityPub `source` conveys the source from which `content` was derived, for provenance or later editing ([ActivityPub §3.3](https://www.w3.org/TR/activitypub/#the-source-property)). It is not a dump of Presence's internal persistence document.

## Current representations

Presence stores article and note bodies as Markdown `source` and HTML `content`, and federates HTML `content` with Markdown `source`. fedblog stores DocBook XML in BaseX and currently edits a narrow hello-page model. Those facts are recorded in the assessment notes.

## Research questions

- Content negotiation and authorized retrieval of structured source documents.
- Whether a native XML activity transport is ever justified.
- Projection lifecycle: change delivery, idempotent updates, deletion, access revocation, and rebuild.
- Revision-aware replacement versus targeted mutation, once demonstrated requirements exist.
