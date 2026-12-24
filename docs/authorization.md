# Authorization

This note records Presence authorization architecture. Deny-by-default, owner-only writes are an accepted early requirement: [ADR 0006](adr/0006-owner-only-document-writes.md). Current code does not yet implement that model.

## Principles

- Authority must be positively established.
- Access to an object, possession of a projection, application registration, or inbox delivery does not grant write authority.
- Authorization is enforced in shared Presence processing. A write denied on one interface stays denied on every other interface.
- Ownership is validated against Presence state, not against ownership values asserted by a submitted document.
- Authorization checks and the accepted mutation belong in one transactional boundary.

## Decisions

- **Owner** is the Presence principal recorded as allowed to modify or delete a document. See [`GLOSSARY.md`](../GLOSSARY.md).
- Author, `attributedTo`, blog collaboration, and Application identity are not ownership.
- Read access is governed separately from write access.
- Ownership transfer and policy administration are denied unless an authorized operation explicitly supports them.
- Inbox authorization and object authorization are distinct checks. An application may be allowed to submit to an inbox and still be forbidden to modify a particular document.
- An application acting for a participant does not acquire that participant's ownership.

## Early implementation requirement

Authorized principals may create documents. Presence assigns or validates ownership. Only the owner, or an authenticated representative authorized for that owner, may modify or delete the document.

A participant may reply, react, or publish a related object without gaining permission to modify the original document.

System-managed collection maintenance and indexing need separately defined system authority. That authority must not silently bypass document ownership.

## Current code, not the target model

Federated Post Create currently accepts without an author check (`presence-models/src/posts.rs`). Update and Delete check authorship. Application CLI publishing can leave `author_id` empty (`presence-models/src/applications.rs`). Those are assessment findings. Follow-up work: [owner-only write verification](https://github.com/sematula/presence-engine/issues/16), [federated Create author check](https://github.com/sematula/presence-engine/issues/17), and [shared write-path authorization](https://github.com/sematula/presence-engine/issues/18).

## Design objectives

Later authorization may consider the authenticated participant, the mediating application, any Presence-hosted integration actor, representative capacity, and the targeted resource. Granular element or subtree authority, revision-aware transitions, locks, and leases are anticipated capabilities. They are not approved implementations.

Locks, leases, and revision tokens are not substitutes for authorization.

## Research questions

- How collaborative blogs and Applications record a single owner without collapsing authorship into ownership.
- How a representative acts for an owner without acquiring ownership.
- NACM and XACML as prior art before any Holarchy-specific authorization vocabulary.
- Hierarchical inheritance, policy precedence, inline versus external ACLs, and confidentiality of partial projections.
- How incomplete or redacted submissions are refused as full replacements.
