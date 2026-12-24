# Presence Engine

Presence Engine is a Collaboration Network: a social network focused on collaborative, productive efforts. An instance hosts people, blogs, organizations, and applications. People share articles and notes on blogs. An application is a publication container for its own articles and notes. Organizations can be attached to that content. Comments are replies on articles. Participating applications such as fedblog consume Presence over ActivityPub.

## Language

**Collaboration Network**:
A social network focused on collaborative, productive efforts.
_Avoid_: Publishing application, blogging engine, conventional social media

**Instance**:
The Fediverse server that hosts local accounts and publications, identified by one public domain. It tracks other instances so inboxes and outboxes can interact.
_Avoid_: Site, tenant, node, server (when meaning this host)

**Person**:
An account that can write, follow, and receive ActivityPub activities.
_Avoid_: User (when meaning the account as an actor), profile

**Blog**:
A publication container for articles and notes. One author is individual publishing; several authors are collaboration. The blog is also the ActivityPub `Group` actor.
_Avoid_: Channel, site, group product

**Group**:
The people who author a blog.
_Avoid_: Team, organization, community product

**Organization**:
An ActivityPub `Organization` actor on the instance. Members may attach it to articles and notes. An aliased domain was an inherited HTML view of that organization's content; that HTML is not served while GUI is out.
_Avoid_: Tenant, company account, second instance

**Holarchy**:
The envisioned ecosystem of independently developed but interoperable systems through which holons participate. Presence docs also use the name Holarchy.cloud.
_Avoid_: platform, social network (when meaning the whole ecosystem)

**Holon**:
A unit of activity in Holarchy that is a whole unto itself and a constituent of a larger whole. It may be a person, software agent, organization, or informal group.
_Avoid_: AI agent, actor (when meaning the holon itself), user

**Participating application**:
An independently developed program that participates with Presence through published contracts. It may host an Application actor.
_Avoid_: consuming application, application (when meaning the program), client, frontend

**Application**:
An ActivityPub `Application` actor on the instance. It has its own inbox, outbox, articles, and notes.
_Avoid_: Publication actor, content bucket, app actor, application (when meaning a participating application such as fedblog)

**Article**:
Long-form published content on a blog or an application. It federates as an ActivityPub `Article`.
_Avoid_: Post (when distinguishing from a note), page

**Note**:
A short update on a blog or an application. It federates as a standalone ActivityPub `Note`. The blog log is the list of notes.
_Avoid_: Log entry, status, toot

**Comment**:
A reply on an article. It federates as an ActivityPub `Note` with `inReplyTo`.
_Avoid_: Note (when meaning a reply), response

**Presence Engine profile**:
The living interoperability profile for Presence conventions that sit beside ActivityStreams and ActivityPub. It governs participation across system boundaries.
_Avoid_: spec (when meaning the W3C Recommendations), Presence API, Holarchy protocol

**Owner**:
The Presence principal recorded in authoritative state as allowed to modify or delete a Presence-managed document. Distinct from author, `attributedTo`, and Application identity.
_Avoid_: author, attributedTo, blog author (when meaning write authority)

**Projection**:
A derived representation of authoritative information constructed for a particular consumer, purpose, or environment.
_Avoid_: cache (when meaning a semantic projection), replica (when the copy is selective)
