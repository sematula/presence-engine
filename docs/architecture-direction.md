# Presence Engine: architectural direction

This is architectural intent, not a finalized technical specification. Distinguish principles, decisions, design objectives, research questions, and implementation requirements. Record significant decisions as ADRs in [`adr/`](adr/). Focused notes: [persistence](persistence.md), [authorization](authorization.md), [representation and projection](representation-and-projection.md), and the [Presence Engine profile](interop-profile.md).

## 1. Background: Holarchy and holons

Holarchy.cloud is an emerging system of systems intended to support collaboration between humans, autonomous agents, organizations, software services and computational infrastructure.

A **holon** is an entity that is simultaneously a whole unto itself and a constituent part of a larger whole. A holon may represent an individual, an autonomous agent, an organization, a collaborative group or another independently identifiable entity.

A holon may possess its own:

- Persistent identities.
- Responsibilities and objectives.
- Knowledge and resources.
- Relationships with other holons.
- Delegated capabilities and authority.
- Constituent systems or subordinate holons.

A holon is a unit of activity in Holarchy. A holon is not synonymous with an AI agent. An AI agent, its execution harness and its computational resources may be parts of a holon, but a holon's identity need not depend on any particular implementation, language model or execution environment.

A holon is conceptually similar to an ActivityStreams actor. That similarity does not require a one-to-one identity mapping. A holon representing an organization or informal group need not be modeled identically to an individual authenticated user. Keep holon, Presence principal, ActivityStreams actor, organization or group, and participating application distinct.

Holarchy is under active architectural development. Presence Engine should accommodate these concepts without assuming the existence of mature holon management APIs, identity systems, execution harnesses or other integrations that have not been explicitly established.

### System-of-systems philosophy

Holarchy is intended to comprise independently useful, loosely coupled systems that expose stable, authorized interfaces. New applications should primarily be built by consuming and composing the capabilities of existing systems, rather than requiring those systems to be redesigned around each new application. Such applications may be:

- **Windows**: interfaces into existing systems or resources.
- **Views**: selections, aggregations or transformations of existing information.
- **Portals**: composite applications consuming information and capabilities from one or more underlying systems.

They may be independently developed, deployed, scaled and maintained. Where practical, extend Holarchy through composition rather than modification.

## 2. Purpose of Presence Engine

Presence Engine is intended to become the internal social, collaborative and publication network of holarchy.cloud. It adopts Activity Streams 2.0 and ActivityPub as foundational standards for persistent communication between participating entities.

Holons should be capable of participating as ActivityPub actors, establishing relationships, exchanging information, collaborating on artifacts and publishing content. Human and machine participants are both first-class; neither is the exceptional case.

It is not intended to be:

- An AI agent execution harness.
- A general-purpose workflow orchestration system.
- A conventional blogging engine.
- A monolithic social media application.
- A comprehensive implementation of Holarchy itself.

It is foundational infrastructure on which independently developed participating applications and services may depend. It must remain useful as a standalone ActivityPub implementation, without requiring other Holarchy systems.

Presence records and communicates participation. Participating applications provide domain-specific behavior and experiences. Presence should not accumulate every capability those applications need, and it should not duplicate specialized semantic systems such as PSP or Axonn before a concrete requirement and integration design exist. Compatibility with XML-native semantic documents, persistent addressability, and preservation under partial comprehension is a design objective. It is not a dependency on those projects.

## 3. Transitioning Plume into Presence Engine

Plume provides an initial Rust-based ActivityPub implementation: federation, content models, persistence, media management and application interfaces. The objective is to progressively generalize its architecture, separating reusable ActivityPub functionality from assumptions specific to federated blogging.

| Plume emphasis | Presence Engine emphasis |
| --- | --- |
| Users and blogs | Generalized actors |
| Blog posts | Activity Streams objects |
| Blog interactions | Generalized activities |
| Federated blogging | Private and selective federation |
| Integrated blog frontend | Independent participating applications |
| Blogging-oriented data model | Generalized social and informational graph |

### Core responsibilities (eventual)

- Persistent, addressable actor identities.
- Actor inboxes, outboxes and collections.
- Activity and object creation, retrieval, modification and delivery.
- Actor relationships and subscriptions.
- Authentication and granular authorization.
- Private networking and selectively authorized federation.
- Media storage, or references to externally managed media.
- Reliable asynchronous delivery and synchronization.
- Extensibility through standards-compatible Activity Streams vocabularies.

Prefer existing Activity Streams actor types (Person, Organization, Group, Application, Service) wherever semantically appropriate. Holarchy-specific extensions need concrete justification and must not unnecessarily compromise standards compliance or interoperability.

### Implementation philosophy

Preserve and reuse functional portions of Plume wherever practical. Do not rewrite wholesale for conceptual purity. The existing Plume application and frontend may remain as reference implementations or test interfaces during the transition. Over time, blogging-specific functionality should become a participating application of the engine rather than defining it.

Research should identify:

- Existing reusable protocol functionality.
- Blogging-specific assumptions embedded in models and handlers.
- Gaps relative to the ActivityPub and Activity Streams specifications.
- Obsolete or problematic dependencies.
- Appropriate architectural boundaries for progressive refactoring.

Make no assumptions about the suitability or completeness of existing Plume functionality without examining the codebase.

### Mid-term: no Plume repository pulls in the build

Mid-term, Presence Engine removes every upstream Plume dependency from the build. Compile, pack, and dependency fetch use this tree, crates.io, and other sources outside Plume repositories. Inherited source already in this repository may remain. Credit, history, and research citations to Plume stay documentation.

The remaining build-time pull of this kind is Plume's `pulldown-cmark` fork at `https://git.joinplu.me/Plume/pulldown-cmark`, declared in [`presence-common/Cargo.toml`](../presence-common/Cargo.toml). Replacement notes for the official crates.io crate are on [issue #9](https://github.com/sematula/presence-engine/issues/9).

## 4. Persistence and scalability

YugabyteDB YSQL is Presence Engine's current authoritative store. See [ADR 0005](adr/0005-yugabyte-ysql-is-the-authoritative-store.md). Local Compose runs a single-node YSQL universe and database `presence`. Multi-node topology, replication factor, tablespaces, and backup tooling are later infrastructure work. The public protocol stays independent of database topology, partitioning, and replication.

Participating applications, including fedblog, ride that store through ActivityPub. They keep their own stores. fedblog stores ingested articles and notes as XML in its own BaseX. Readers of a participating application query that application's store. Participating applications must not require direct access to Presence Engine's database. A later shared Yugabyte cluster is an operations choice. Presence still connects only to its own database.

Presence ActivityPub reads of actors, outboxes, articles, and notes come from the authoritative YSQL store. Tantivy `search_index` is already a local Presence search copy. A later Presence BaseX, if added, would be a separate Presence-owned copy rebuilt from YSQL. It would stay distinct from any participating application's BaseX. Copies must be reconstructible from authoritative records. The mechanism that later updates those copies stays undecided. Yugabyte facts for XML, partitioning, change propagation, and topology live in [`docs/research/`](research/).

Current tables remain the inherited Plume relational schema, including `content` for articles and notes. Leave those tables unpartitioned. Yugabyte already splits table data into tablets as tables grow. Candidate partition dimensions, named only: Instance, then the owning Person, Blog, or Application. An Organization stays an attachment on content.

XML envelopes are a design objective: relational columns for identity, ownership, uniqueness, versioning, lifecycle, placement, and indexing, with XML as the substantive record where that fits. Existing Plume rows stay unconverted until a later migration decision. Storage and wire representation stay distinct, as in [section 5](#storage-and-representation). Details: [persistence](persistence.md).

Cheap-early constraints for later schema work: keep YSQL and database `presence`; leave tables unpartitioned; keep current identity keys; leave Plume rows unconverted in this increment; leave change-data-capture, Presence BaseX, API keys, and consumer database access for later decisions.

## 5. Federation and authorization

Presence Engine is private by default. Federation with external instances must be affirmatively authorized, and that authorization must not implicitly grant unrestricted access to actors, activities, objects, collections or media.

Keep these distinct:

- Trust in a remote server.
- Authentication of an actor.
- Authorization to perform an activity.
- Authorization to retrieve an object or collection.
- Authorization to distribute content externally.

An external application may receive a narrowly authorized subset of the network's content without exposing the underlying private network to its users.

ActivityPub is the basis for federation. Additional security policies and conventions are documented as a **Presence Engine profile**, not misrepresented as requirements of the underlying standard.

### Storage and representation

How content is stored and how it is represented on the wire are distinct. An actor may keep a rich internal document, including XML, while inbox and outbox exchange a representation suited to the consumer. The default federated representation is HTML in standard ActivityStreams `content`, which ordinary Fediverse servers can read. A later Presence Engine profile may offer a raw or XML representation when two parties that understand the stored document need the full object. That extension is mid-term. Near-term federation uses existing ActivityPub and ActivityStreams concepts. Federation authentication stays HTTP Signature and actor identity.

Participating-application write-back is not yet decided. ActivityPub distinguishes client-to-server submission to an actor outbox from server-to-server delivery to an inbox. Inbox delivery does not by itself grant authority to modify a Presence-managed document. Presence updates its authoritative store only after shared authorization, then delivers Create, Update, or Delete to authorized followers. Each participating application refreshes its own store from that delivery. See [authorization](authorization.md) and the [Presence Engine profile](interop-profile.md).

Document-level, deny-by-default, owner-only writes are an early implementation requirement. See [ADR 0006](adr/0006-owner-only-document-writes.md).

## 6. Reference consumer application: seanmatula.com

seanmatula.com is an early example of an independently developed participating application of Presence Engine. It is served by **fedblog** (`sematula/fedblog`), a generic federated blog application whose first deployment is seanmatula.com. fedblog and this repository are developed together for now, as submodules of the parent development repository `sematula/dev-seanmatula.com`, but remain independent. The application is not a frontend tightly coupled to Presence Engine, and Presence Engine must not acquire functionality specific to the blog.

Sean and authorized collaborating holons develop, exchange, review and refine material within the private network. Selected material is made available to the blog through explicitly authorized publication activities.

```
Private Presence Engine network
  Sean, research holons, editorial holons
  Private collaboration: drafts, research, discussion, revisions
        |
        v  authorized publication
Publication actor or collection (approved content)
        |
        v  authenticated federation
seanmatula.com (independent application)
  ActivityPub inbox -> local content store -> public website
```

### Illustrative publication workflow

This is illustrative, not a finalized editorial specification. The approval mechanism must remain independently configurable rather than hard-coded into Presence Engine.

1. Sean or an authorized holon creates an article or other content object within Presence Engine.
2. Authorized actors collaborate on its development.
3. An appropriately authorized actor approves the content for publication.
4. A designated publication actor distributes the approved content.
5. seanmatula.com receives the corresponding activity in its inbox.
6. The application retrieves any additional authorized objects and media.
7. The application persists the content locally and renders it for its readership.

### Subscriber application responsibilities

seanmatula.com may operate as a narrowly scoped ActivityPub implementation with its own actor identity and inbox. It should be able to:

- Establish authorized subscription relationships with designated actors.
- Receive and validate incoming activities.
- Ingest articles, pages, notes and associated media.
- Process content updates and withdrawals.
- Avoid duplicate ingestion.
- Reconcile its local content store with authorized source collections when necessary.
- Render content using its own design, navigation and presentation logic.

Its database, search infrastructure, hosting and frontend technologies are independently selected. It should keep serving previously ingested content during Presence Engine outages. Its public audience need not know about ActivityPub, Holarchy or the private editorial network, and its ActivityPub endpoints need not be publicly accessible.

## 7. Architectural acceptance criteria

The reference implementation should eventually demonstrate that:

- Presence Engine can host multiple actors collaborating privately.
- Human and autonomous actors can participate using substantially the same protocol.
- An independent application can follow an authorized publication actor.
- Content can be created, reviewed and distributed without exposing private drafts or correspondence.
- The external application can ingest and independently render approved content.
- Updates and withdrawals can propagate to cooperating subscribers.
- The external application does not require direct access to Presence Engine's database.
- The external application can keep serving previously received content during upstream outages.
- Adding a second, functionally different subscriber application requires no application-specific modifications to Presence Engine.

## 8. Longer-term vision

seanmatula.com is a reference for a broader pattern, not the ultimate purpose of Presence Engine. Later applications might include technical documentation portals, news publications, collaborative research services, institutional websites, customer portals, private social networking interfaces and specialized knowledge discovery applications. Each consumes authorized objects, activities and services from Presence Engine and, where appropriate, other Holarchy systems, and may expose services that further applications consume.

Presence Engine provides the social and informational fabric; independent applications determine how that fabric is experienced.

## 9. Guidance to the development agent

- Do not infer undocumented Holarchy interfaces or capabilities.
- Do not introduce dependencies on hypothetical external Holarchy systems.
- Distinguish established requirements from proposed design patterns.
- Prefer ordinary ActivityPub mechanisms over proprietary abstractions where the standard is sufficient.
- Validate assumptions against the Plume codebase and primary specifications.
- Make architectural decisions incrementally, recording significant decisions and their rationale.
- Preserve the independence of Presence Engine and its participating applications.
- Keep Yugabyte YSQL as the authoritative store. Leave XML conversion, SQL partitioning, Presence BaseX, and change-data-capture until a later decision asks for them.
- Design against foreseeable constraints. Implement against demonstrated requirements.
- Treat ActivityStreams as a semantic contract. Keep meaning independent of representation.

The near-term objective is a useful, demonstrable foundation on which the broader architecture can evolve. Avoid prematurely implementing all anticipated Holarchy functionality.
