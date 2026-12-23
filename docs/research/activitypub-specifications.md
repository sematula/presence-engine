# W3C Social Web protocols as a conformance target for Presence

Historical gap analysis against Presence at Rocket 0.5.4 (`5bfa5ab8`, 22 December 2026). Current `main` is Loco-only at `1c916912`; Rocket routes and HTML negotiation in the tables below are that earlier tree. Spec citations remain the conformance target.

This note is a primary-source reference for moving Presence from the Plume-style ActivityPub it inherited toward a server that implements the W3C Social Web protocols correctly. It reads ActivityPub, Activity Streams 2.0, JSON-LD, HTTP Signatures, Linked Data Notifications, and WebFinger. It then checks the current Presence code against them. Presence is a Plume fork (Rust, Rocket 0.5.4, Diesel; crates `presence-common`, `presence-models`, `presence-api`, `presence-front`, root `src/`). Its domain objects are Instance, Person (actor), Blog (`Group` actor), Organization (`Organization` actor), Article, Note, and Comment (a `Note` with `inReplyTo`); see `GLOSSARY.md`. The prior note on the actor and content model is [`presence-content-instances-activitypub.md`](presence-content-instances-activitypub.md).

Tags used in this file:

- **[spec]**: normative text of a W3C Recommendation or RFC. The section number and an anchor link follow it.
- **[draft]**: text that exists only in the ActivityPub editor's draft (post-Recommendation changelog), not in the Recommendation.
- **[de-facto]**: implementation practice, cited to the implementer's own documentation or to a non-normative report.
- **[proposal]**: my own suggestion for Presence. It is not spec text.

## Revision read

Read on 22 December 2026. Every source below was fetched with `curl` over HTTPS on that date, because the `WebFetch` tool was not available to this task. Text was converted to plain text for reading.

| Source | Revision / date | Status |
| --- | --- | --- |
| [ActivityPub (REC)](https://www.w3.org/TR/2018/REC-activitypub-20180123/) | W3C Recommendation, 23 January 2018. HTTP `Last-Modified` of `/TR/activitypub/` is 16 February 2022. | Normative. Used for all `AP §` cites unless marked [draft]. |
| [ActivityPub (editor's draft)](https://w3c.github.io/activitypub/) | Living draft. HTTP `Last-Modified` 18 December 2026. Its "Since 23 January 2018" changelog lists the changes against the Recommendation. The ReSpec header (date, status) was not in the fetched HTML, so the draft's own revision date is unknown. | Not a Recommendation. Used only for [draft] notes. |
| ActivityPub errata (`https://www.w3.org/wiki/ActivityPub/Errata`) | **Not fetched**: HTTP 429, then a Cloudflare challenge page, then 403 for `action=raw`. | Substitute: the open issues labelled `Needs errata` in the Working Group repo, read through the GitHub API (see "Errata substitute" below). |
| [Activity Streams 2.0 Core](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/) | W3C Recommendation, 23 May 2017 | Normative. `AS2C §`. |
| [Activity Vocabulary](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/) | W3C Recommendation, 23 May 2017 | Normative. `AS2V §`. |
| [AS2 JSON-LD context](https://www.w3.org/ns/activitystreams) | HTTP `Last-Modified` 3 September 2025. 149 entries in `@context`, including `"@vocab": "_:"`. | Normative context document. |
| [JSON-LD 1.1](https://www.w3.org/TR/2020/REC-json-ld11-20200716/) | W3C Recommendation, 16 July 2020. `/TR/json-ld/` and `/TR/json-ld11/` serve the same document. | Normative. `JLD11 §`. |
| [JSON-LD 1.1 Processing Algorithms and API](https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/) | W3C Recommendation, 16 July 2020 | Normative. `JLD11API §`. |
| [JSON-LD 1.0](https://www.w3.org/TR/2014/REC-json-ld-20140116/) | W3C Recommendation, 16 January 2014 | Superseded by 1.1, but AS2 Core §2.1 still names the 1.0 algorithms. Pointer only. |
| [ActivityPub and HTTP Signatures](https://swicg.github.io/activitypub-http-signature/) | Social Web Incubator Community Group report. HTTP `Last-Modified` 2 December 2026. Its survey section dates from March 2024. | Non-normative ("This document is non-normative"). `SWICG-SIG`. |
| [RFC 9421, HTTP Message Signatures](https://www.rfc-editor.org/rfc/rfc9421.html) | IETF Standards Track, February 2024 | Normative for RFC 9421 only. |
| [draft-cavage-http-signatures-12](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12) | Internet-Draft, "Expired & archived", "Expires: April 22, 2020" | The draft the fediverse still signs with. `Cavage §`. |
| [Social Web Protocols](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/) | W3C Working Group Note, 25 December 2017 | Non-normative. `SWP §`. |
| [Linked Data Notifications](https://www.w3.org/TR/2017/REC-ldn-20170502/) | W3C Recommendation, 2 May 2017. The latest-version page shows two in-place link fixes (22 May and 5 September 2017). | Normative. `LDN §`. |
| [ActivityPub Miscellaneous Terms](https://swicg.github.io/miscellany/) | SWICG report, status `CG-FINAL`, publish date 28 August 2026 | Documents `Hashtag`, `manuallyApprovesFollowers`, `movedTo`, `sensitive`. |
| [Security Vocabulary v1 context](https://w3id.org/security/v1) | Redirects to `w3c-ccg.github.io/security-vocab/contexts/security-v1.jsonld`. HTTP `Last-Modified` 15 July 2022. | Defines `publicKey`, `owner`, `publicKeyPem`. |
| [RFC 7033, WebFinger](https://www.rfc-editor.org/rfc/rfc7033.html) | IETF Standards Track, September 2013 | Normative. |
| [Mastodon: ActivityPub](https://docs.joinmastodon.org/spec/activitypub/), [WebFinger](https://docs.joinmastodon.org/spec/webfinger/), [Security](https://docs.joinmastodon.org/spec/security/) | Pages "Last updated" 30 March 2026, 30 March 2026, and 20 July 2026 | **De-facto practice**. One implementer's documentation. |
| [How Plume Federates](https://docs.joinplu.me/federation/) | Undated page, fetched 22 December 2026 | De-facto practice of the code Presence forked. |
| `crates.io` metadata and `docs.rs` pages | Fetched 22 December 2026 | Rust crate versions, dates, licenses. |
| Presence working tree, `presence/` | Last commit `5bfa5ab8`, "Move to Rocket 0.5.4 on stable Rust and add log entries." The working tree has uncommitted changes. | Code read for the gap analysis. |

Not fetched and not used: the ActivityPub Primer (`https://www.w3.org/wiki/ActivityPub/Primer`, HTTP 429), the `purl.archive.org/miscellany` context document, RFC 9530 (Digest fields), RFC 3230.

### Errata substitute

The errata wiki page could not be read, so no claim in this file rests on the errata list. As a partial substitute, the GitHub API gave the open and closed issues labelled `Needs errata` in `w3c/activitypub` (11 issues on 22 December 2026). The ones that bear on Presence:

- [#404](https://github.com/w3c/activitypub/issues/404), open: revisit whether `https://www.w3.org/ns/activitystreams#Public`, `as:Public`, and `Public` are equivalent, and what guidance to give.
- [#478](https://github.com/w3c/activitypub/issues/478), open: Section 7 appears to describe delivering to non-addressed actors.
- [#482](https://github.com/w3c/activitypub/issues/482), open: resolved errata make it possible to claim the "Federated Server" profile while doing nothing.
- [#489](https://github.com/w3c/activitypub/issues/489), open: Section 6 does not describe the side effects of `Accept` or `Reject` in a client-to-server context.
- [#528](https://github.com/w3c/activitypub/issues/528), open: wording of "reduce the number of receiving actors" for shared inbox delivery.

These are open issues, not adopted errata. They show where the text is contested. They do not change a requirement.

## Summary

- ActivityPub (REC) defines two profiles: client-to-server (C2S, outbox `POST`) and server-to-server (S2S, inbox `POST`). Presence needs only S2S plus actor and collection retrieval to be a "Federated Server". C2S is optional ([AP §2.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#specification-profiles)).
- The REC does not specify how an inbox `POST` is authenticated. It points to a Community Group report ([AP §B.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#authorization)). In practice every server verifies draft-cavage-12 HTTP Signatures. RFC 9421 support is growing but optional ([SWICG-SIG](https://swicg.github.io/activitypub-http-signature/#survey-of-standards-compliance), [Mastodon](https://docs.joinmastodon.org/spec/security/#http-message-signatures)).
- Delivery targets come from `to`, `bto`, `cc`, `bcc`, and `audience`, with collection expansion, de-duplication, and removal of `bto`/`bcc` ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery), [AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#remove-bto-bcc-before-delivery)).
- AS2 does not require JSON-LD processing, but the JSON must match what compaction would produce with the AS2 context ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld)). Consumers that skip JSON-LD must still accept `Public`, `as:Public`, and the full IRI ([AP §5.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#public-addressing)).
- Presence verifies the signature with the key of the activity's `actor`, ignores `keyId`, and enforces no minimum set of signed headers.
- Presence addresses every activity to one user per known instance, whatever the activity's `to` and `cc`. It has no retry, no `bto`/`bcc` handling, and no collection expansion.
- Blog (`Group`) and Organization actors advertise an `inbox` that no route serves. Outbox and followers collections serialize `items` where `orderedItems` is required.
- Handlers exist for `Create`, `Update`, `Delete`, `Follow`, `Like`, `Announce`, and `Undo`. `Accept`, `Reject`, `Block`, `Flag`, `Add`, and `Remove` are not handled.
- The serialization crate `activitystreams` is pinned at `=0.7.0-alpha.20` (31 March 2022, GPL-3.0). Its last release was alpha.25 on 6 July 2023.

## 1. ActivityPub

Base for links: [REC](https://www.w3.org/TR/2018/REC-activitypub-20180123/). The editor's draft keeps the same short anchors (`#delivery`, `#inbox-forwarding`, and so on).

### 1.1 Conformance classes

[AP §2.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#specification-profiles) **[spec]** defines three classes: *ActivityPub conformant Client*, *Server* (client-to-server portion), and *Federated Server* (the federation protocol). A Federated Server needs the S2S sections only. Everything in the REC that is not marked non-normative is normative ([AP §2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#conformance)).

### 1.2 Actors and required properties

[AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects) **[spec]**:

- Actors MUST have `id`, `type`, `inbox`, and `outbox`.
- `inbox` and `outbox` MUST be `OrderedCollection`s ([AP §5.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#outbox), [AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)).
- `following` and `followers` SHOULD be provided. `liked` MAY be. Each of `followers`, `following`, `liked` MUST be a `Collection` or an `OrderedCollection` ([AP §5.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#followers) to [§5.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#liked)).
- `endpoints.sharedInbox` MAY be given. If it is, it SHOULD be a publicly readable `OrderedCollection`, and reading it MUST NOT expose objects not addressed to `Public` ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#endpoints)).
- Actors need not be one of the five AS2 actor types ([AP §4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actors)).
- `preferredUsername`, `name`, `summary`, `icon`, `url` are optional AS2 properties ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#as2-actor-properties)).

**[de-facto]** The key material is not in the REC. Mastodon documents `publicKey` with `id`, `owner`, and `publicKeyPem`, using the `https://w3id.org/security/v1` context ([Mastodon ActivityPub: Public key](https://docs.joinmastodon.org/spec/activitypub/#publicKey)). The `security-v1` context defines `publicKey` (`@type: @id`), `owner` (`@type: @id`), and `publicKeyPem` under the `https://w3id.org/security#` namespace (read from the context document on 22 December 2026). SWICG says to match the key object's `id` to the `keyId`, including the fragment, and to confirm `owner` ([SWICG-SIG: How to obtain a signature's public key](https://swicg.github.io/activitypub-http-signature/#how-to-obtain-a-signature-s-public-key)).

### 1.3 Object identifiers

[AP §3.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj-id) **[spec]**:

- Objects distributed by ActivityPub MUST have unique global identifiers, unless intentionally transient.
- Identifiers fall into two groups: publicly dereferenceable URIs whose authority belongs to the originating server (publicly facing content SHOULD use HTTPS), or the JSON `null` for an anonymous object.
- Activities posted in S2S communication MUST have an identifier unless transient. Elsewhere ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)) an activity sent over the network SHOULD have an `id`.
- For C2S, a server receiving an object with no `id` SHOULD allocate one in the actor's namespace.

**[draft]** The editor's draft replaces `null` identifiers with permission to omit identifiers for transient or anonymous objects, allows schemes other than HTTPS, removes the "allocate in the actor's namespace" requirement, and adds a compatibility note recommending HTTPS ([changelog](https://w3c.github.io/activitypub/#changelog-changed)).

### 1.4 Retrieving objects, content negotiation, and tombstones

[AP §3.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#retrieving-objects) **[spec]**:

- A server MUST present the AS2 representation in response to `application/ld+json; profile="https://www.w3.org/ns/activitystreams"`, and SHOULD also do so for `application/activity+json`.
- A client MUST send the `ld+json` profile `Accept` value. Servers MAY implement other behaviour for other requests, for example HTML on the same URI.
- Servers MAY require authorization. Failures SHOULD return the appropriate error code. A server that wants to hide existence SHOULD return 403 where existence is private, and MAY return 404.

S2S additionally ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)): `POST` MUST use `Content-Type: application/ld+json; profile="https://www.w3.org/ns/activitystreams"`, and servers SHOULD treat `application/activity+json` as equivalent. [AS2C §8.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#media-type) registers `application/activity+json`, and says implementations SHOULD treat the `ld+json` profile form as equivalent. HTTP caching mechanisms SHOULD be respected ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)). **[draft]** Updates the caching reference from RFC 7234 to RFC 9111.

Deleted objects ([AP §6.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delete-activity-outbox)) **[spec]**: the server MAY replace the object with a `Tombstone`. If a deleted object is requested, the server SHOULD respond with HTTP 410 Gone when a `Tombstone` is the body, and otherwise 404. [AS2V `Tombstone`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-tombstone) has `formerType` and `deleted`. **[de-facto]** SWICG relies on 410 versus 404 to decide whether a `Delete` of an actor that can no longer be fetched is genuine ([SWICG-SIG: Handling Deletes of actors](https://swicg.github.io/activitypub-http-signature/#handling-deletes-of-actors)).

The `source` property ([AP §3.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#source-property)) **[spec]** carries the markup the `content` was derived from, as an object with `content` and `mediaType`. Clients convert from `source` to `content`, not the reverse.

### 1.5 Client-to-server (outbox `POST`)

This section only matters if Presence adds C2S. All of it is **[spec]**, [AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions) unless noted.

- Authentication: the request MUST be authenticated with the credentials of the outbox owner. The REC does not pick a mechanism ([AP §B.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#authorization)).
- Body: a single `Activity`, or a single non-`Activity` object that the server wraps in `Create` ([AP §6.2.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#object-without-create)). The server MUST attach an `id` to both the `Create` and the wrapped object unless transient. The addressing fields on the object MUST be copied onto the `Create`.
- If the client supplies an `id`, the server MUST ignore it and generate a new one. The server MUST return `201 Created` with a `Location` header holding the new `id`, unless the activity is transient.
- The server MUST remove `bto` and `bcc` before delivery, but MUST use them to determine recipients. It MUST add the activity to the outbox. The activity might appear in the outbox only after a delay.
- Clients MUST provide `object` for `Create`, `Update`, `Delete`, `Follow`, `Add`, `Remove`, `Like`, `Block`, `Undo`, and `target` for `Add` and `Remove` ([AP §6.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-addressing)).
- A server that does not implement C2S SHOULD answer `405 Method Not Allowed` ([AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)).
- Federated servers MUST perform delivery on all activities posted to the outbox ([AP §6.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-outbox-delivery)). **[draft]** Changes the C2S and outbox delivery requirements from MUST to SHOULD, to allow filtering for privacy or abuse.
- Per-activity side effects ([AP §6.2 to §6.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#create-activity-outbox)):
  - `Create`: the actor SHOULD be copied onto the object's `attributedTo`. The server SHOULD copy recipients both ways between `Create` and object.
  - `Update` is a partial update: top-level keys replace existing values, and `null` removes a key. **[draft]** Removes the `null` rule.
  - `Delete`: the server MAY replace the object with a `Tombstone`.
  - `Follow`: the server SHOULD add the object to `following` when and only when an `Accept` of that `Follow` arrives.
  - `Add` and `Remove`: SHOULD modify the `target` collection unless the target is not owned by this server.
  - `Like`: SHOULD add the object to `liked`.
  - `Block`: the server SHOULD prevent the blocked actor from interacting with the blocker's objects, and SHOULD NOT deliver the `Block` to its object.
  - `Undo`: the `Undo` and the undone activity MUST have the same actor. Side effects should be undone to the extent possible.

### 1.6 Server-to-server (inbox `POST` and delivery)

All **[spec]**, [AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions) and [§7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery) unless noted.

**Inbox endpoint.** An inbox accepts `POST` of one activity. The receiving server adds it to the inbox `OrderedCollection`. A non-federated server SHOULD answer `405` ([AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)). The REC does not define the response status for success. LDN says a receiver MUST answer `201 Created` with a `Location` header ([LDN §receiver](https://www.w3.org/TR/2017/REC-ldn-20170502/#receiver)), and a sender can expect `201` or `202 Accepted` ([LDN §sender](https://www.w3.org/TR/2017/REC-ldn-20170502/#sender)). The Mastodon pages fetched do not state an inbox success status, so no de-facto status is recorded here.

**De-duplication.** The server MUST de-duplicate activities returned from the inbox, by comparing `id` and dropping those already seen ([AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)).

**Addressing and recipients.**

- Targets are found in `to`, `bto`, `cc`, `bcc`, and `audience`.
- The inbox is found by retrieving the target actor's representation and reading `inbox`.
- If a recipient is a `Collection` or `OrderedCollection`, the server MUST dereference it (with the user's credentials) and find inboxes for each item. It MUST limit the number of layers of indirection, which MAY be one.
- The server MUST de-duplicate the final recipient list, and MUST exclude the activity's own actor.
- If no recipients are specified, the recommendation is that the object stays private. If the object is only addressed to `Public`, it is not delivered to any actor but is viewable in the outbox.
- The delivery `POST` is made with the submitting user's authorization.
- Delivery SHOULD be asynchronous, and SHOULD retry on network error. Same-origin delivery may use any internal mechanism.
- Servers MUST provide `object` (and `target` for `Add` and `Remove`) in activities delivered to other servers, for the same list of types as in C2S ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)).
- AS2 Vocabulary: a server that receives an object with `bto` or `bcc` MUST remove them before redistributing ([AS2V §5.1](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#audienceTargeting)).
- **[draft]** Delivery to additional inboxes, including `sharedInbox`, is explicitly allowed for publicly addressed objects. An object addressed only to `Public` "may remain viewable in the outbox without delivery, rather than prohibiting delivery to actors".

**Public addressing** ([AP §5.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#public-addressing)): the identifier is `https://www.w3.org/ns/activitystreams#Public`. The REC says implementations MUST NOT deliver to the public collection itself, since it cannot receive activities, but actors MAY have a `sharedInbox`. A note says that compaction may give `Public` or `as:Public`, and that implementations treating AS2 as plain JSON "should be prepared to accept all three representations". **[draft]** Normalizes the examples to `as:Public`. Open issue [#404](https://github.com/w3c/activitypub/issues/404) revisits the equivalence.

**Shared inbox** ([AP §7.1.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#shared-inbox-delivery)): when delivering to the originator's followers, a server MAY group followers by `sharedInbox`. For public objects it MAY deliver to all known `sharedInbox` endpoints. Origin servers sending to a `sharedInbox` MUST still deliver to addressed actors and collections that have no `sharedInbox`. **[draft]** Changes "all known endpoints" to "additional endpoints".

**Forwarding from the inbox, the "ghost replies" fix** ([AP §7.1.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox-forwarding)): the server MUST forward to the values of `to`, `cc`, and `audience` when all hold: it is the first time the server has seen the activity; those values contain a collection owned by the server; and `inReplyTo`, `object`, `target`, or `tag` are objects owned by the server. The server MUST target only the addressees on the original activity. **[draft]** Clarifies that forwarding uses the addressees on the original activity.

**Loop prevention.** The REC's mechanism is "first time the server has seen this Activity" in forwarding, plus de-duplication by `id`. Nothing else in the REC addresses loops. Mastodon documents a "follower synchronization mechanism" via a `Collection-Synchronization` header ([de-facto](https://docs.joinmastodon.org/spec/activitypub/#follower-synchronization-mechanism)). Presence can ignore it.

**Validation of received content** ([AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj), example 7) **[spec]**: servers SHOULD validate the content they receive to avoid spoofing, "at least as robust as checking that the object appears as received at its origin", so a `Like` of a `Note` that claims to be by Alice must be dereferenced.

### 1.7 Side effects when received in an inbox

| Activity | Spec text | Draft change |
| --- | --- | --- |
| `Create` ([§7.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#create-activity-inbox)) | "Surprisingly few side effects"; the server will likely store the object. | none |
| `Update` ([§7.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#update-activity-inbox)) | SHOULD replace its copy of the object of the same `id` with the supplied copy. This is a full replacement. The server MUST take care that the update is authorized, "at minimum ... the Update and its object are of same origin". | none |
| `Delete` ([§7.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delete-activity-inbox)) | Assuming the object is owned by the sending actor or server, SHOULD remove its copy and MAY replace it with a `Tombstone`. | none |
| `Follow` ([§7.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#follow-activity-inbox)) | SHOULD generate an `Accept` or `Reject` with the `Follow` as `object`, delivered to the follower. It MAY be automatic or manual. A server MAY not send a `Reject`. | The draft removes the incorrect Accept/Reject processing text from the `Follow` section. |
| `Accept` ([§7.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#accept-activity-inbox)) | If the object is a `Follow` the receiver sent, SHOULD add the actor to the receiver's `following`. | none |
| `Reject` ([§7.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#reject-activity-inbox)) | If the object is a `Follow` the receiver sent, MUST NOT add the actor to `following`. | none |
| `Add`, `Remove` ([§7.8](https://www.w3.org/TR/2018/REC-activitypub-20180123/#add-activity-inbox), [§7.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#remove-activity-inbox)) | SHOULD add or remove the object in `target`, unless the target is not owned by the receiver. | none |
| `Like` ([§7.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#like-activity-inbox)) | SHOULD add the activity to the object's `likes` collection, if present. | The draft corrects the `liked` versus `likes` note. |
| `Announce` ([§7.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#announce-activity-inbox)) | SHOULD add the activity to the object's `shares` collection, if present. | none |
| `Undo` ([§7.12](https://www.w3.org/TR/2018/REC-activitypub-20180123/#undo-activity-inbox)) | Same scope and restrictions as in C2S: same actor, undo side effects. | none |

The REC has no inbox section for `Block` or `Flag`. `Block` is C2S only ([AP §6.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#block-activity-outbox)): "Servers SHOULD NOT deliver Block Activities to their object." **[de-facto]** Mastodon sends `Block` to the blocked actor's server anyway, as a hint ("Not guaranteed") ([Mastodon: Remote blocking](https://docs.joinmastodon.org/spec/activitypub/#Block)), and uses `Flag` for reports ([Mastodon: Reports](https://docs.joinmastodon.org/spec/activitypub/#Flag)).

### 1.8 Collections

[AP §5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#collections) **[spec]**:

- An `OrderedCollection` MUST be presented consistently in reverse chronological order, with newer items first. **[draft]** Limits that requirement to collections defined in the ActivityPub specification.
- The outbox contains activities the user has published, filtered by the requester's permissions. An unauthenticated request SHOULD get the public posts ([§5.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#outbox)).
- The inbox SHOULD filter content according to the requester's permission ([§5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)).
- `likes` and `shares` MAY exist on any object ([§5.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#likes), [§5.8](https://www.w3.org/TR/2018/REC-activitypub-20180123/#shares)).

AS2 serialization of collections ([AS2C §4.6](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#collections), [§4.6.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#paging)) **[spec]**:

- Ordered items MUST be serialized under `orderedItems`, unordered under `items`. This follows from "In the JSON serialization, the unordered items of a Collection are represented using the items property while ordered items are represented using the orderedItems property".
- A large collection is divided into `CollectionPage` or `OrderedCollectionPage` objects. Pages carry `partOf`, `next`, `prev`. The collection carries `first`, `last`, `current`. `OrderedCollectionPage` may carry `startIndex`.
- Values of `first`, `last`, `next`, `prev`, `current` can be a page or a `Link`.
- Paging an `OrderedCollection` with `Collection`-typed pages gives consumers "no reliable means of reconstructing the appropriate ordering".

### 1.9 Authentication and authorization of inbox `POST`s

The REC leaves authentication open ([AP §B.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#authorization), non-normative): "at the time of standardization, there are no strongly agreed upon mechanisms". [AP §B.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-verification) (non-normative) says servers "should be careful to verify that new content is really posted by the actor that claims to be posting it, and that the actor has permission to update the resources it claims to". SWICG describes the authorization model as same-origin: "an actor can generally only create, update, or delete objects with itself as actor or attributedTo" ([SWICG-SIG: Introduction](https://swicg.github.io/activitypub-http-signature/#introduction)). Section 5 of this file covers the HTTP Signatures profile.

### 1.10 Security considerations (REC Appendix B, non-normative)

| Topic | Text | Link |
| --- | --- | --- |
| Localhost and private resources | Permitting requests to localhost in production "can be dangerous". If allowed for development, make it a configuration option "which defaults to off". The REC does not mention private address ranges. | [B.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-localhost) |
| URI schemes | Libraries may fetch undesirable schemes such as `file`; consider allow-listing `http` and `https`. | [B.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-uri-schemes) |
| Recursive objects | Servers "should set a limit on how deep to recurse while resolving objects". | [B.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-recursive-objects) |
| Spam | Filter incoming content from local untrusted users and remote users. | [B.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-spam) |
| Federation DoS | Rate limiting, especially around activities with side effects. Servers SHOULD NOT overload other servers, "for example by using an exponential backoff strategy". | [B.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-federation-dos) |
| Response size | Limit collection page sizes. Clients should limit response sizes and time out. | [B.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-c2s-response-dos) |
| Sanitizing | Sanitize markup fields rendered for browsers to prevent XSS. | [B.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-sanitizing-content) |
| `bto`, `bcc` display | Omit them on display too. | [B.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-not-displaying-bto-bcc) |
| Spoofing, re-fetch | See §1.6 above and [AS2C §7](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#security-considerations): consumers "should be aware of the potential for spoofing attacks", and consumers that re-emit ingested content MUST take reasonable measures against malicious input. | [AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj) |

SSRF is not named in the REC. Its B.3 and B.4 are the nearest text. Blocking private address ranges, redirects to private targets, and DNS rebinding is **[proposal]**, not spec.

### 1.11 What the editor's draft changes, in one place

Source: the draft's [changelog](https://w3c.github.io/activitypub/#changelog) ("Since 23 January 2018", read on 22 December 2026).

- Outbox and C2S delivery: MUST becomes SHOULD, with filtering allowed.
- Reverse-chronological ordering applies only to collections defined by the specification.
- `null` identifiers are replaced by "omit the identifier for transient or anonymous objects". Non-HTTPS schemes are allowed with guidance. The "allocate in the actor's namespace" requirement is removed.
- The `null`-removes-a-property rule in partial updates is removed.
- Public delivery to additional inboxes, including `sharedInbox`, is explicitly allowed.
- Fixes: the JSON-LD context text now says the Activity Streams context, not an "ActivityPub context". `inbox` is an `OrderedCollection`. The `followers` description refers to actors who follow, not those who sent a `Follow`. The `liked` versus `likes` note is corrected. Accept and Reject processing text is removed from the Follow section. Inbox forwarding uses the original activity's addressees. `Public` in examples is `as:Public`.

## 2. Activity Streams 2.0 Core

Base: [AS2 Core REC](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/). All **[spec]** unless noted.

- **Serialization** ([§2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#syntaxconventions)): the syntax "conforms to a subset of JSON-LD syntax constraints but does not require JSON-LD processing". Documents MUST be UTF-8. Absent properties are either omitted or `null`, and these are equivalent. An empty array MUST be omitted or `null`. The media type is `application/activity+json`.
- **Relationship to JSON-LD** ([§2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld)): the serialized form "MUST be consistent with what would be produced by the standard JSON-LD 1.0 Processing Algorithms and API Compaction Algorithm using, at least, the normative JSON-LD `@context`" of AS2. Producers SHOULD include `"https://www.w3.org/ns/activitystreams"` (or the `http` form) in `@context`, as a string, object, or array.
- **IRIs** ([§2.2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#urls)): relative IRIs SHOULD NOT be used.
- **Dates** ([§2.3](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#dates)): `date-time` per RFC 3339, seconds may be omitted, uppercase `T`, uppercase `Z` when there is no offset.
- **Model** ([§4](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#object)): every JSON object is an `Object` or a `Link`. An object is a `Link` if its `type` includes `Link` or a subtype such as `Mention`. `type` can therefore be a list.
- **Collections and paging**: see §1.8.
- **Natural language values** ([§4.7](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#naturalLanguageValues)): language maps such as `contentMap` and `nameMap`, a default language context, and bidirectional text.
- **Extensibility** ([§5](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extensibility)):
  - Consumers that meet unfamiliar extensions "MUST NOT stop processing or signal an error and MUST continue processing the items as if those properties were not present".
  - Implementations that publish extension properties SHOULD provide a `@context` definition for all of them. The text warns that the JSON-LD algorithms "will silently ignore any property not defined in a `@context`".
  - Implementations that want to fully support extensions MUST support Compact URI expansion ([§5.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#compact-uris)). Compact URIs SHOULD be avoided except in property names and `type` values.
  - An implementation that expands then reserializes SHOULD preserve the original `@context` ([§5.2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extension-round-trip)).
- **Security** ([§7](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#security-considerations)): publishers should keep malicious markup out of published data. Consumers that re-emit ingested content MUST take reasonable measures against malicious input. Consumers should expect spoofing, and should limit SEO abuse, for example with `rel="nofollow"`.
- **Conformance for consumers** ([§9.2.2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#consumers)): consumers "must ignore properties or types that are not applicable to their application domain".

## 3. Activity Vocabulary and the Presence mapping

Base: [Activity Vocabulary REC](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/). Two spec points matter before the table.

- **Audience targeting** ([AS2V §5.1](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#audienceTargeting)) **[spec]**: `to`, `cc`, `bto`, `bcc` MAY be used to identify the primary and secondary audiences. An intermediary that gets an object with `bto` or `bcc` MUST remove those values before redistributing it. Audience information "only describes the intent of the object creator"; how it is used is left to the implementation. This is why "visibility" is a Presence policy, not a vocabulary property.
- **Inverse activities** ([AS2V §5.5](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#inverse), non-normative): `Accept`/`Reject`, `Create`/`Delete`, and `Like`/`Dislike` are semantic inverses, not "undo" operations. `Undo` is the explicit retraction.
- **Microsyntaxes** ([AS2V §5.6](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#microsyntaxes), non-normative): implementations SHOULD NOT be required to parse `content` to find mentions or hashtags. Publishers SHOULD use `Mention` and tag terms.

### Mapping proposal (not spec text)

This table is my proposal. The left two columns summarise the vocabulary. The right column is what Presence could use each term for, given the domain in `GLOSSARY.md` and the current code.

| Vocabulary term | Spec meaning | Proposed Presence use [proposal] |
| --- | --- | --- |
| [`Person`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-person) | Actor type | A Person (`User`) actor. Already emitted. |
| [`Group`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-group) | "A formal or informal collective of Actors" | A Blog. Already emitted. Give it a working `inbox` or stop advertising one. |
| [`Organization`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-organization) | Actor type | An Organization. Already emitted, but without `publicKey`. |
| [`Service`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-service), [`Application`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-application) | Actor types | The instance actor (signing identity for authorized fetch). Also what remote bots send, so the actor parser must accept them. |
| [`Create`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-create) | An actor created the object | Publishing an Article, a Note, or a Comment. |
| [`Update`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-update) | An actor updated the object | Editing an Article, Note, Comment, or actor profile (S2S: whole replacement). |
| [`Delete`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-delete) | An actor deleted the object | Deleting content or an account. Followed by a `Tombstone` (see below). |
| [`Follow`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-follow) | Subscribe | Person follows Person. Next: Person follows Blog or Organization. |
| [`Accept`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-accept), [`Reject`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-reject) | Accept or reject an object, here a `Follow` | Reply to a `Follow`. Also needed inbound, to confirm Presence's own `Follow`. |
| [`Undo`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-undo) | Undo an earlier activity | Unfollow, unlike, un-announce, and later un-block. |
| [`Like`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-like) | Appreciation | Like of an Article. Extend to Note and Comment. |
| [`Announce`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-announce) | Calls the target's attention to the object | A reshare of an Article. |
| [`Add`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-add), [`Remove`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-remove) | Add or remove an object in a `target` | Only if Presence adds a featured or pinned collection. Otherwise ignore with a logged no-op. |
| [`Block`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-block) | Subtype of `Ignore` | Per-actor block, kept separate from the instance-level blocklist in `Instance::is_blocked`. |
| [`Flag`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-flag) | Flag an object as inappropriate | A report to the instance moderators (see Mastodon's use in [Mastodon: Reports](https://docs.joinmastodon.org/spec/activitypub/#Flag)). |
| [`Article`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-article) | An article | An Article. |
| [`Note`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-note) | A short written work | A Note (blog log entry). A Comment is a `Note` with `inReplyTo`. |
| [`Image`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-image), [`Document`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-document), [`Page`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-page) | Media and page objects (`Page` is "a Web Page") | `Image` for icon and cover. `Document` for downloadable attachments. Accept an inbound `Page` as a link preview only. |
| [`Mention`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-mention) | "A specialized Link that represents an @mention" | Entries in `tag`. Also a target for delivery. |
| `Hashtag` ([Misc Terms](https://swicg.github.io/miscellany/#Hashtag)) | A metadata tag; defined as `as:Hashtag`, not in the AS2 context | Entries in `tag` for article tags. |
| [`Tombstone`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-tombstone) | A deleted object (`formerType`, `deleted`) | The 410 response body for a deleted Article, Note, Comment, or actor. |
| [`Collection`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-collection), [`OrderedCollection`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-orderedcollection), [`CollectionPage`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-collectionpage), [`OrderedCollectionPage`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-orderedcollectionpage) | Collection types | `outbox`, `inbox`, `followers`, `following`, `likes`, `shares`, blog article lists. |
| [`Link`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-link) | Reference to a resource | Links to media and to the HTML URL (`url`). |
| `attributedTo` | Who the object is attributed to | Article: author Person(s) plus the Blog, as Plume does. Note: author plus Blog. Comment: the commenting Person. |
| `to`, `cc`, `bto`, `bcc`, `audience` | Audience targeting (AS2V §5.1) | Compute from Presence visibility. Public content: `to=[Public]`, `cc=[followers]`. Never emit `bto`/`bcc` to a third party. |
| `inReplyTo` | The object this one replies to | Comment parent: the Article, or another Comment. |
| `published`, `updated` | Timestamps (RFC 3339) | Creation and edit times. Emit `updated` after edits (not emitted today for Notes). |
| `content`, `source` | HTML content; AP's `source` holds the markup it came from | `content` = sanitized HTML; `source` = `{content, mediaType: "text/markdown"}`. |
| `url` | Link to the object's web page | HTML page URL. Keep distinct from `id`. |
| `tag` | Tags and mentions | Hashtags and Mentions. |
| `icon`, `image` | Actor avatar; object image | Avatar and cover image. |
| `preferredUsername`, `endpoints.sharedInbox` | Actor naming; shared delivery endpoint | Already emitted for Person. Add for Blog and Organization. |
| `publicKey` | Security vocabulary, not AS2 | On every actor that can sign (Person, Blog, Organization, instance actor). |
| `manuallyApprovesFollowers`, `sensitive`, `movedTo` | Documented in [Misc Terms](https://swicg.github.io/miscellany/#properties) | Only if the feature exists. `manuallyApprovesFollowers` is needed if Follow approval is added. |
| `replies`, `likes`, `shares` | Collections on an object | Optional. Add `likes` and `shares` with `Like` and `Announce` side effects. |

## 4. JSON-LD and the `@context`

### 4.1 What the specs require

- [AS2C §2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#syntaxconventions) **[spec]**: AS2 "does not require JSON-LD processing". [§2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld): output must match what compaction against the AS2 context would produce.
- [AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj) **[spec]**: implementers SHOULD include the AS2 context and MAY include more. **[draft]** Corrects the text to say the AS2 context, not an "ActivityPub context".
- [JSON-LD 1.1 §3.1](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x3-1-the-context) defines the context. [§4.10](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x4-10-loading-documents) (non-normative) describes the `documentLoader` hook for caching remote contexts, for custom retrieval, for statically caching well-known contexts, and for reducing the online fingerprint.
- [JSON-LD 1.1 IANA section](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x11-security-considerations) points to the media-type security text. That text warns that remote contexts are followed automatically (a privacy leak to context hosts), that contexts loaded over plain HTTP can be altered by an attacker so a critical application should "vet and cache the remote context", and that term substitution "may expand considerably when processed".
- [JSON-LD 1.1 API §9.4](https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/#x9-4-remote-document-and-context-retrieval) covers remote document and context retrieval. The context-processing algorithm has a processor-defined limit that raises a context-overflow error ([JLD11API §4.1](https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/#x4-1-context-processing-algorithm)).

### 4.2 The AS2 context file, as read on 22 December 2026

Measured from `https://www.w3.org/ns/activitystreams`:

- `"@vocab": "_:"`. Any term not defined in the context expands to a blank-node IRI, so JSON-LD processors drop it (the behaviour [AS2C §5](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extensibility) warns about).
- `Public` is defined as `{"@id": "as:Public", "@type": "@id"}`. `source` is `as:source`. `id` is `@id` and `type` is `@type`.
- The context does **not** define `Hashtag`, `manuallyApprovesFollowers`, `sensitive`, `movedTo`, `publicKey`, or any `toot:` term.

[Misc Terms](https://swicg.github.io/miscellany/#context) says these terms "are defined in the default namespace for Activity Streams 2.0" and are not in the AS2 context, and defines a context at `https://purl.archive.org/miscellany` for them. That URL was not fetched.

### 4.3 Extension terms Presence will meet

| Term or prefix | Source | Presence declares it today (`presence-common/src/activity_pub/mod.rs:47-69`) |
| --- | --- | --- |
| `as:Hashtag`, `as:manuallyApprovesFollowers`, `as:movedTo`, `as:sensitive` | [Misc Terms](https://swicg.github.io/miscellany/), [Mastodon: `as:`](https://docs.joinmastodon.org/spec/activitypub/#as) **[de-facto]** | All four. |
| `toot:` (`http://joinmastodon.org/ns#`): `Emoji`, `featured`, `focalPoint`, `discoverable`, `indexable`, `blurhash`, `suspended`, `memorial`, `votersCount`, `attributionDomains`, `featuredTags`, `IdentityProof` | [Mastodon: `toot:`](https://docs.joinmastodon.org/spec/activitypub/#toot) **[de-facto]** | `Emoji`, `featured`, `focalPoint`. |
| `schema:` (Schema.org), for `PropertyValue` profile fields | [Mastodon: `schema:`](https://docs.joinmastodon.org/spec/activitypub/#schema) **[de-facto]** | None. |
| `sec:` (`https://w3id.org/security#`): `publicKey`, `owner`, `publicKeyPem` | [security-v1 context](https://w3id.org/security/v1) | The whole `https://w3id.org/security/v1` context is listed. |
| `ostatus:` (`atomUri`, `inReplyToAtomUri`, `conversation`) | Legacy OStatus terms that Mastodon still emits | Declared. |

Presence's own `license` property (the `Licensed` extension struct in `presence-common/src/activity_pub/mod.rs:461-483`, built on `activitystreams-ext`) is not in this context. By [AS2C §5](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extensibility) a JSON-LD consumer drops it silently. A plain-JSON consumer sees it.

### 4.4 The fixed-context shortcut, and what ignoring JSON-LD risks

What Presence does: it treats every incoming document as plain JSON through typed `serde` structures, and overwrites `@context` on every outgoing document with one fixed array (`mod.rs:82`, `mod.rs:146`). [AS2C §2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#syntaxconventions) permits consuming AS2 without JSON-LD processing. The shortcut is therefore legal, but it has costs:

1. **Value forms.** A JSON-LD-compacted document can legally use `Public`, `as:Public`, or the full IRI ([AP §5.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#public-addressing)). Code that compares to the full IRI only will treat a public document as private. `type` may be a list ([AS2C §4](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#object)). Typed `serde` enums with one string variant (as in the `activitystreams-kinds` crate) reject such documents. Values may be scalar or array.
2. **Redefinition.** A document can carry its own inline context that remaps a core term (`content`, `inReplyTo`, `attributedTo`). A plain-JSON reader ignores that and reads the term as AS2. A JSON-LD reader would not. The mismatch can be used for spoofing ([AS2C §7](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#security-considerations)). This is a theoretical risk. Real servers send the same few contexts.
3. **Round trip.** Storing a document and re-emitting it with a different context breaks extension terms ([AS2C §5.2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extension-round-trip)). Presence rebuilds documents from database rows, so this applies only to the (not implemented) forwarding of received activities.
4. **Signatures over JSON-LD.** Linked Data Signatures need canonicalization (URDNA2015) and so a real processor. Presence's own implementation signs a non-canonicalized `to_string()` of the JSON (`sign.rs:52-120`), so it cannot match a verifier that canonicalizes first (see §5.8). Mastodon's documentation says "it is not advised to implement support for LD Signatures" ([Mastodon: LD Signatures](https://docs.joinmastodon.org/spec/security/#ld)).

### 4.5 What a real server needs (proposal)

| Tier | Contents | Needs a JSON-LD library |
| --- | --- | --- |
| 0. Tolerant plain-JSON reader | Accept scalar or array for any multi-valued property. Accept `Public`, `as:Public`, and the full IRI. Accept `type` as a list. Read `id` from a string or an object. Ignore unknown properties and types. Never fetch `@context` URLs. | No |
| 1. Context guard | Reject or flag documents whose inline `@context` object redefines a core term (`id`, `type`, `actor`, `object`, `to`, `cc`, `content`, `inReplyTo`, `attributedTo`, `publicKey`). Allow-list context URLs: the AS2 context, `security/v1`, and Mastodon-style inline term maps. | No |
| 2. Emit a correct context | Define in `@context` every term Presence emits. Keep the list in one place. Add `license` (or drop the property). | No |
| 3. Expansion on demand | Only if Presence adopts LD Signatures verification, RDF export, or LDN's other RDF formats. Use a static document loader that never touches the network ([JLD11 §4.10](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x4-10-loading-documents)). | Yes |

### 4.6 Rust crates

Versions and dates are from `crates.io`, read on 22 December 2026. "Maintenance" is judged from release dates only. The repositories' commit activity was not checked: the `git.asonix.dog` page sat behind a proof-of-work challenge, and the other repositories were not opened.

| Crate | Version (date) | License | What it is, and maintenance signal |
| --- | --- | --- | --- |
| `activitystreams` | **Locked in Presence: `0.7.0-alpha.20` (31 March 2022).** Latest: `0.7.0-alpha.25` (6 July 2023). Latest non-prerelease: `0.6.2` (14 May 2020). | GPL-3.0 | Typed AS2 structs and traits. Never left alpha. No release in over 3 years. 138,233 downloads in total, 3,550 recent. Presence pins it with `=0.7.0-alpha.20` in `presence-common/Cargo.toml`. |
| `activitystreams-kinds` | `0.3.0` (7 December 2022) | GPL-3.0 | The one-variant-enum `type` markers (`kind!` macro). Locked here at `0.2.1` by the `activitystreams` pin. |
| `activitystreams-ext` | `0.1.0-alpha.3` (7 December 2022) | GPL-3.0 | Extension wrappers (`Ext1`, `Ext2`). Presence requires `0.1.0-alpha.2`. |
| `activitypub_federation` | `0.5.12` (22 October 2026), `0.6.6` (1 October 2026), `0.7.0-beta.14` (27 October 2026) | AGPL-3.0 | The Lemmy project's framework: queue, signatures, fetch, traits. 220,096 downloads in total, 29,340 recent. Its modules on `docs.rs` (0.6.6) are `activity_queue`, `activity_sending`, `actix_web`, `axum`, `config`, `error`, `fetch`, `http_signatures`, `protocol`, `traits`. There is no Rocket integration. Adopting it means replacing Presence's inbox, delivery, and signing together, not one piece. |
| `webfinger` | Locked in Presence: `0.4.1`. Latest: `0.5.1` (12 June 2022) | GPL-3.0 | Plume's WebFinger crate. 34,943 downloads in total. No release since 2022. |
| `http-signature-normalization` | `0.7.1` (17 June 2026) | AGPL-3.0 | Cavage-style signing-string builder. Companion crates `-reqwest` `0.14.1` (13 January 2026) and `-actix` `0.12.0` (7 July 2026). Active. |
| `httpsig`, `httpsig-hyper` | `0.0.27` (17 November 2026) | MIT | "Implementation of IETF RFC 9421". 321,460 downloads in total, 205,083 recent. A `0.0.x` version number. Active. Does RFC 9421 only. |
| `json-ld` | `0.23.0` (17 November 2026); its sub-crates are `0.21.4` (19 February 2026) | MIT/Apache-2.0 | Full JSON-LD processor. 811,842 downloads in total, 208,033 recent. `rust-version` `1.96.0`, which the repo toolchain `1.100.1` meets. API and loader features not evaluated. |
| `jsonld` | `0.31.0` (18 December 2026) | MIT OR Apache-2.0 | Created 4 August 2026. 5,054 downloads. Very new. Not evaluated. |
| `sophia_jsonld` | `0.10.0` (19 May 2026) | Apache-2.0 / CECILL-B | JSON-LD parser and serializer inside the Sophia RDF toolkit. RDF-oriented. Not evaluated for AS2 compaction. |

Presence's own license is AGPL-3.0 (`presence/LICENSE`). Whether each crate's license combines with it was not analysed.

## 5. HTTP Signatures

Presence is the sender and the receiver here. Several sources overlap, so each claim carries its tag.

### 5.1 Which spec

- **[de-facto]** Every fediverse server sends and verifies draft-cavage-12 signatures. SWICG's survey (as of 2024-03-16, 16 projects covering 96% of registered users): "[draft-cavage-http-signatures] aka cavage-12 is still the most commonly supported version in the fediverse by far", and all 16 projects support HTTP Signatures ([SWICG-SIG: Survey of standards compliance](https://swicg.github.io/activitypub-http-signature/#survey-of-standards-compliance)). The report's own abstract says the fediverse "mostly uses RFC9421". The two statements disagree within the report. The survey text is the more specific.
- **[spec]** `draft-cavage-http-signatures-12` is an expired Internet-Draft ("Expires: April 22, 2020", "Expired & archived"). RFC 9421 is its Standards Track successor (February 2024) and is not wire-compatible.
- **[de-facto]** Mastodon's status: 4.4.0 can verify RFC 9421 `rsa-v1_5-sha256` signatures behind a flag. 4.5.0 enables it by default. 4.7.0 (unreleased when read) adds `ed25519` verification and an RFC 9421 outbound fallback when a cavage-signed request gets `400` or `401`. Mastodon calls cavage "still required for compatibility with older Mastodon versions ... and other fediverse implementations" and says it "intends to eventually move away" ([Mastodon: Security](https://docs.joinmastodon.org/spec/security/#http-message-signatures)).

### 5.2 The signing string (cavage-12)

[Cavage §2.3](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.3) **[spec]**:

- The string to sign is each header named in the `headers` parameter, in that order. Each is a lower-cased name, `": "`, and the value, joined by newlines.
- `(request-target)` is the lower-cased method, a space, and the path plus query, for example `(request-target): get /foo`.
- Implementers SHOULD include `(request-target)` and `date` when the algorithm starts with `rsa`, `hmac`, or `ecdsa`.
- If `headers` is absent, the signature covers `(created)` only ([§2.1.6](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.6)). [Mastodon's docs](https://docs.joinmastodon.org/spec/security/#http-signatures) say Mastodon "assumes Date: header if none are provided". Presence should not depend on either default and should reject a signature without `headers` **[proposal]**.
- `algorithm` is RECOMMENDED. Implementers SHOULD derive the signature algorithm from the key metadata found through `keyId`, and if `algorithm` is present and differs from that metadata, the implementation MUST produce an error ([§2.1.3](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.3)). The draft's examples use the placeholder `hs2019`, which defers to the key. SWICG: treat `hs2019` as `rsa-sha256` ([SWICG-SIG: How to verify a signature](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)).

**[de-facto]** Typical fediverse profile. For a `POST`: `(request-target) host date digest` (Mastodon requires the `Digest` header and that it is signed) ([Mastodon: Signing POST requests](https://docs.joinmastodon.org/spec/security/#digest)). SWICG's sender recipe uses five headers: `(request-target)`, `host`, `date`, `digest`, `content-type`. For a `GET`: `(request-target) host date`. Parameters: `keyId`, `algorithm`, `headers`, `signature`. The header value is `Signature: keyId="...",algorithm="...",headers="...",signature="..."`.

### 5.3 Digest

**[de-facto]** The sender computes `Digest: SHA-256=<base64 of the SHA-256 of the body>` (RFC 3230 form, which was not fetched). Most servers reject a `POST` whose signature does not cover `Digest`, and reject one whose body does not match it. SWICG says that "most fediverse software will reject GET requests without signed `(request-target)`, and POST requests without signed `Digest`, in order to prevent replay attacks" ([SWICG-SIG: How to verify a signature](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)). RFC 9421 replaces this with `Content-Digest` ([RFC 9421 §7.2.8](https://www.rfc-editor.org/rfc/rfc9421.html#section-7.2.8)); RFC 9530, which defines that field, was not fetched.

### 5.4 `keyId` lookup

**[de-facto]** ([SWICG-SIG: How to obtain a signature's public key](https://swicg.github.io/activitypub-http-signature/#how-to-obtain-a-signature-s-public-key)):

1. Take the `keyId` (a URL). Drop the fragment when fetching. Use the local cache first.
2. If the document is an actor, read `publicKey` (an object, an id, or a list). Choose the entry whose `id` equals the `keyId`, fragment included. A missing `publicKey` or `publicKeyPem` is a "key not found" error.
3. If the document is a bare key object, use its `owner` (or `controller`) as the new key id and repeat, so the key is confirmed to belong to the actor that claims it.
4. Decode `publicKeyPem` (PKCS#1 or SPKI).

Mastodon says the same: the `keyId` is a URI for the key object, whose `owner` is an actor that must point back at the same key ([Mastodon: Security, footnote on keyId](https://docs.joinmastodon.org/spec/security/#http-signatures)). Cavage-12 [§2.1.1](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.1) says an implementation MUST be able to discover the key from `keyId`.

### 5.5 Clock skew and replay

- Cavage-12 defines `created` and `expires` parameters. A signature with a future `created` or a past `expires` MUST be rejected ([§2.1.4](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.4), [§2.1.5](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.5)). It gives no `Date` window.
- **[de-facto]** Mastodon: "Use the `Date:` header to check that the signed request was made within the past 12 hours." SWICG: "an hour plus a few minutes buffer in either direction may be a good value".
- RFC 9421 [§7.2.2](https://www.rfc-editor.org/rfc/rfc9421.html#section-7.2.2) **[spec]**: a signature over too little of the message can be replayed. The signer should cover enough of the message, and the `nonce` parameter allows replay detection. [§3.2.1](https://www.rfc-editor.org/rfc/rfc9421.html#section-3.2.1) lets an application require a set of covered fields and a maximum signature age. Such application requirements, once an application defines them, MUST be enforced.

### 5.6 Key rotation

**[de-facto]** ([SWICG-SIG: Key rotation](https://swicg.github.io/activitypub-http-signature/#key-rotation)): keys rotate in two ways. *Signed*: the actor sends an `Update` of itself with the new key to followers. *Blind*: no announcement. A verifier that fails with a cached key SHOULD re-fetch the actor and try once more (step 10 of "How to verify").

### 5.7 Authorized fetch, instance actor, and caching

**[de-facto]** *Authorized fetch* (Mastodon "secure mode") requires a signature on every `GET`. Public data is usually still served; the signature identifies the requester so blocked servers can be refused. Non-public data is checked against the requester ([SWICG-SIG: Authorized fetch](https://swicg.github.io/activitypub-http-signature/#authorized-fetch), [Mastodon: Secure mode](https://docs.joinmastodon.org/spec/activitypub/#secure-mode)). Two servers that both require it can deadlock fetching each other's keys, so each signs its fetches with a server-level *instance actor* whose own document is served without a signature ([SWICG-SIG: Instance actor](https://swicg.github.io/activitypub-http-signature/#instance-actor)). There is no standard way to find another server's instance actor. Responses that depend on a signature SHOULD carry `Signature` in `Vary` ([SWICG-SIG: HTTP caching](https://swicg.github.io/activitypub-http-signature/#compatibility-with-http-caching)).

### 5.8 Legacy Plume and Mastodon behaviour (what Presence inherited)

- **[de-facto]** Plume's documentation: "Plume checks that each incoming Activity has been signed with the actor's keypair", with the `Signature` header ([How Plume Federates: HTTP Signatures](https://docs.joinplu.me/federation/#http-signatures)).
- In code, Presence signs with `rsa-sha256`, keys `…#main-key`, 2048-bit RSA (`request.rs:145-189`, `sign.rs:7-8`). It signs every header it sends. For a `POST` that includes `content-type`, `accept`, `user-agent`, `date`, `host`, `digest`, and `(request-target)`.
- It also attaches an old-style Linked Data Signature (`RsaSignature2017`, a `signature` property) to every activity it sends (`mod.rs:146-148`, `sign.rs:52-75`) and accepts that signature on receipt as an alternative to the HTTP signature (`src/inbox.rs:35`). This signature is not computed over a canonical form (it hashes `Value::to_string()`), so a verifier that canonicalizes the JSON-LD first cannot reproduce it. I did not test it against another server. Mastodon expects the `RsaSignature2017` type and documents its own implementation of it as outdated ([Mastodon: LD Signatures](https://docs.joinmastodon.org/spec/security/#ld)).

### 5.9 RFC 9421, in brief

[RFC 9421](https://www.rfc-editor.org/rfc/rfc9421.html) **[spec]**:

- Two header fields, `Signature-Input` ([§4.1](https://www.rfc-editor.org/rfc/rfc9421.html#section-4.1)) and `Signature` ([§4.2](https://www.rfc-editor.org/rfc/rfc9421.html#section-4.2)), each a structured-field dictionary keyed by a label (for example `sig1`).
- Covered components are HTTP fields and derived components such as `@method`, `@target-uri`, `@authority`, `@path` ([§2](https://www.rfc-editor.org/rfc/rfc9421.html#section-2)). Parameters include `created`, `expires`, `nonce`, `alg`, `keyid`, and `tag` ([§2.3](https://www.rfc-editor.org/rfc/rfc9421.html#section-2.3)).
- Algorithms: `rsa-pss-sha512`, `rsa-v1_5-sha256`, `hmac-sha256`, `ecdsa-p256-sha256`, `ecdsa-p384-sha384`, `ed25519` ([§3.3](https://www.rfc-editor.org/rfc/rfc9421.html#section-3.3)).
- Verification and application requirements: [§3.2](https://www.rfc-editor.org/rfc/rfc9421.html#section-3.2), [§3.2.1](https://www.rfc-editor.org/rfc/rfc9421.html#section-3.2.1). Appendix A explains how to detect HTTP message signatures on a request.

**[de-facto]** Mastodon's requirements for RFC 9421 on its inbox: a single signature; `created` present; `@method` and `@target-uri` signed; `Content-Digest` present and signed; only `rsa-v1_5-sha256` (until 4.7.0). SWICG recommends "double-knocking" when versions differ: try one signature version, and on `401` retry with the other. Detect a version by the presence of `Signature-Input`, by `hs2019`, and by `(request-target)`, `(created)`, or `(expires)` ([SWICG-SIG: How to upgrade supported versions](https://swicg.github.io/activitypub-http-signature/#how-to-upgrade-supported-versions)).

## 6. WebFinger (RFC 7033)

[RFC 7033](https://www.rfc-editor.org/rfc/rfc7033.html) **[spec]**:

- Path `/.well-known/webfinger` with a `resource` query parameter ([§4.1](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.1)). A request without `resource` MUST get `400`. A resource the server cannot match MUST get `404` ([§4.2](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.2)).
- Clients MUST query over HTTPS only. A redirect MUST only go to an `https` URI ([§4.2](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.2)).
- The response is a JRD (`application/jrd+json`) with `subject`, optional `aliases` and `properties`, and `links`. Each link has a required `rel`, and optional `type`, `href`, `titles`, `properties` ([§4.4](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.4)). A client MUST ignore unknown members.
- Servers SHOULD support the `rel` parameter ([§4.3](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.3)).
- Servers MUST include `Access-Control-Allow-Origin` in responses ([§5](https://www.rfc-editor.org/rfc/rfc7033.html#section-5)).

**[de-facto]** Mastodon ([WebFinger](https://docs.joinmastodon.org/spec/webfinger/)): WebFinger is "required for fully interoperating with Mastodon". The `acct:` lookup must return a `links` entry with `rel: "self"` and `type` of `application/activity+json` (or the `ld+json` profile). The actor's `preferredUsername` and domain must agree with the requested `acct:`. Mastodon's own response also carries `profile-page` and an `ostatus.org/schema/1.0/subscribe` template link.

**[proposal]** One resolver for all actor kinds: `acct:` for Person, Blog, and Organization, returning `self` with `application/activity+json`. The Plume-specific `group:` prefix can stay as an alias.

## 7. Social Web Protocols and Linked Data Notifications

[SWP](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/) is a non-normative Note. It lists the Social Web Working Group's six specifications ([SWP §2.3](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/#swwg-specs)): ActivityPub, Activity Streams 2.0, LDN, Micropub, Webmention, and WebSub. Its summary of how they relate ([SWP §2.3.2](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/#how-do-the-specs-relate-to-each-other)): "ActivityPub specialises LDN as the mechanism for delivery of notifications by requiring that payloads are AS2. Inbox endpoint discovery is the same. LDN receivers can understand requests from ActivityPub federated servers, but ActivityPub servers can't necessarily understand requests from generic LDN senders."

| Spec | Where it fits for Presence | Can Presence ignore it? |
| --- | --- | --- |
| ActivityPub | The federation protocol (S2S) and the optional client API (C2S). | No |
| AS2 Core and Vocabulary | The payload syntax and vocabulary. | No |
| LDN | The ancestor of AP's inbox and delivery model. AP §7.1 has a note on the relationship. LDN receivers MUST answer `201 Created` with a `Location` header ([LDN §receiver](https://www.w3.org/TR/2017/REC-ldn-20170502/#receiver)). Senders discover inboxes through a `Link` header or RDF with `http://www.w3.org/ns/ldp#inbox` ([LDN §discovery](https://www.w3.org/TR/2017/REC-ldn-20170502/#discovery)). | Yes for the RDF serializations and generic senders. Optional **[proposal]**: advertise the `ldp:inbox` `Link` header on actor responses, and return `201` with `Location` from inbox `POST`s. |
| Webmention, Micropub, WebSub | Bridges to the IndieWeb. [SWP §6.5](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/#delivery-interop) describes bridging Webmention, ActivityPub, and LDN. | Yes for now. |

What LDN influenced in ActivityPub: the `inbox` property and the delivery `POST` are shared ([AP §7.1 note](https://www.w3.org/TR/2018/REC-activitypub-20180123/#ldn-relationship)). Authentication is out of scope in both. SWP says so for the whole group: authentication and authorization "were out of scope for the Social Web WG" ([SWP §7.2](https://www.w3.org/TR/2017/NOTE-social-web-protocols-20171225/#x7-2-authentication-authorization-and-access-control)).

## 8. Implementation checklist

Each row is one atomic, testable requirement. The "Level" column is the level in the cited source (MUST, SHOULD, MAY). Where the source is **[de-facto]** or **[proposal]**, the level is the level I recommend for Presence and the tag says so. Section references use `AP` (ActivityPub REC), `AS2C`, `AS2V`, `Cavage`, `SWICG`, `JLD11`, `RFC9421`, `RFC7033` as defined in "Revision read". "Applies to" uses: inbox, outbox, delivery, actor, object, collections, auth. Sections B.x of the REC are non-normative; rows that rest on them say so and use SHOULD. The fetched SWICG HTML has no `id` attributes on its headings, so the SWICG anchors below are slugs of the heading text (the anchor may not resolve; the link text names the heading).

### Actors

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| A-01 | Actor has `id`, `type`, `inbox`, `outbox` ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects)) | MUST | actor | For each actor kind (Person, Blog, Organization, instance actor) `GET` with `Accept: application/activity+json` and assert the four members are present. |
| A-02 | `inbox` and `outbox` dereference to `OrderedCollection` objects ([AP §5.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#outbox), [§5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)) | MUST | collections | `GET` each URL and assert 200 and `type == "OrderedCollection"`. |
| A-03 | Advertised `inbox` URL accepts `POST` ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects), [§5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)) | MUST | inbox, actor | For every actor kind, `POST` a valid signed `Like` to its advertised `inbox` and assert a non-404, non-405 response. |
| A-04 | `followers` is present ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects), [§5.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#followers)) | SHOULD | actor | Assert the member exists and its URL returns a collection. |
| A-05 | `following` is present ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects), [§5.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#following)) | SHOULD | actor | Same as A-04. |
| A-06 | `followers`, `following`, `liked` are `Collection` or `OrderedCollection` ([AP §5.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#followers) to [§5.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#liked)) | MUST | collections | Assert `type` is one of the two. |
| A-07 | `endpoints.sharedInbox`, if advertised, SHOULD be a publicly readable `OrderedCollection`; reading it MUST NOT present objects not addressed to `Public` ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects), `endpoints`) | SHOULD / MUST NOT | inbox, actor | `POST` a delivery to it. If it serves `GET`, create a followers-only item and assert it is absent. |
| A-08 | `publicKey` has `id` (actor id plus `#main-key`), `owner` (actor id), `publicKeyPem`; `@context` includes `https://w3id.org/security/v1` ([SWICG key lookup](https://swicg.github.io/activitypub-http-signature/#how-to-obtain-a-signature-s-public-key), [Mastodon](https://docs.joinmastodon.org/spec/activitypub/#publicKey)). **[de-facto]** | MUST | actor, auth | Load the actor, resolve `publicKey.id` through the SWICG steps, and assert the PEM parses and `owner` equals the actor `id`. |
| A-09 | Every actor that signs requests (Person, Blog, Organization, instance actor) exposes `publicKey`. **[proposal]** | SHOULD | actor | Loop over actor kinds and assert `publicKey` is present. |
| A-10 | On ingest, accept every AS2 actor type (`Person`, `Group`, `Organization`, `Service`, `Application`) ([AP §4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actors) lists actors generally; AS2V defines the five types). **[proposal]** | SHOULD | actor | Fetch fixtures of each type and assert the actor is stored with its type. |
| A-11 | The actor's `preferredUsername` and domain agree with the `acct:` that led to it ([Mastodon: WebFinger](https://docs.joinmastodon.org/spec/webfinger/#mastodons-requirements-for-webfinger)). **[de-facto]** | SHOULD | actor | Resolve `acct:`, fetch the `self` link, and assert username and host match. |

### Objects and retrieval

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| O-01 | Objects distributed by ActivityPub have unique global identifiers: publicly dereferenceable URIs whose authority belongs to the originating server. Public content SHOULD use HTTPS ([AP §3.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj-id)) | MUST / SHOULD (HTTPS) | object | Crawl a seeded instance. Assert every `id` is `https://<own domain>/…` and unique. |
| O-02 | Activities posted in server-to-server communication MUST have an `id` unless intentionally transient ([AP §3.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj-id)) | MUST | delivery | Capture outbound bodies for each activity type and assert `id` is present. |
| O-03 | `GET` with `Accept: application/ld+json; profile="https://www.w3.org/ns/activitystreams"` returns the AS2 representation ([AP §3.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#retrieving-objects)) | MUST | object | Request every object kind with that header. Assert 200 and a JSON body with `id` equal to the URL. |
| O-04 | The same for `Accept: application/activity+json` ([AP §3.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#retrieving-objects)) | SHOULD | object | As O-03. Also test `Accept` lists with several media types and with `q` parameters. |
| O-05 | AP §7 says HTTP caching mechanisms SHOULD be respected ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)). **[proposal]**: send `Vary: Accept` when one URL serves both HTML and AS2 (the SWICG report gives the same advice, [SWICG: Compatibility with HTTP caching](https://swicg.github.io/activitypub-http-signature/#compatibility-with-http-caching)) | SHOULD | object | Assert the header on both the HTML and AS2 response. |
| O-06 | An object the requester may not see returns 403, or 404 to hide existence ([AP §3.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#retrieving-objects)) | SHOULD | object, auth | Create a private comment. Fetch it unauthenticated and assert 403 or 404. |
| O-07 | After `Delete`, a request for the object SHOULD return 410 if a `Tombstone` is the body, otherwise 404 ([AP §6.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delete-activity-outbox)) | SHOULD | object | Delete an Article, Note, Comment, and account. Fetch each and assert 410 with `type == "Tombstone"`, or 404. |
| O-08 | AS2 responses use `Content-Type: application/activity+json` (or the `ld+json` profile) ([AS2C §8.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#media-type)) | SHOULD | object | Assert the response header. |
| O-09 | Dates are RFC 3339 `date-time`, uppercase `T`, `Z` or an offset ([AS2C §2.3](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#dates)) | MUST | object | Validate `published` and `updated` of every emitted object with a regex. |
| O-10 | Documents are UTF-8 ([AS2C §2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#syntaxconventions)) | MUST | object | Round-trip a post with non-ASCII text. |
| O-11 | No relative IRIs ([AS2C §2.2](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#urls)) | SHOULD NOT | object | Assert every IRI-valued property parses as an absolute IRI. |
| O-12 | `source` carries the markup the `content` was derived from, with `mediaType`; clients do the conversion from `source` to `content` ([AP §3.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#source-property)). **[proposal]**: `content` is sanitized HTML, `source` holds the Markdown | SHOULD | object | Publish a Note written in Markdown. Assert `content` is HTML and `source.mediaType` is `text/markdown`. |
| O-13 | On `Create`, the activity `actor` SHOULD be copied to the object's `attributedTo` ([AP §6.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#create-activity-outbox)) | SHOULD | object | Assert `object.attributedTo` includes `actor`. |
| O-14 | A server SHOULD copy recipients between a `Create` and its object on initial distribution ([AP §6.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#create-activity-outbox)) | SHOULD | object, delivery | Assert `to` and `cc` are equal on both. |
| O-15 | `likes` and `shares` collections on objects ([AP §5.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#likes), [§5.8](https://www.w3.org/TR/2018/REC-activitypub-20180123/#shares)) | MAY | collections | If provided, a `Like` increments `likes.totalItems`. |

### Inbox (receiving)

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| I-01 | Senders MUST `POST` with `Content-Type: application/ld+json; profile="https://www.w3.org/ns/activitystreams"` ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)). A receiver has to accept it. **[proposal]** for the receiver side | MUST (sender) | inbox | Signed `POST` with that exact header returns 2xx. |
| I-02 | Servers SHOULD interpret `application/activity+json` as equivalent for server-to-server ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)) | SHOULD | inbox | Same activity with the other header returns 2xx. |
| I-03 | Reject a request with a missing or invalid signature with 401 ([SWICG verify](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)) **[de-facto]** | SHOULD | inbox, auth | Unsigned `POST` returns 401, and nothing is stored. |
| I-04 | Malformed JSON returns 400. A body over the limit returns 413. **[proposal]** | SHOULD | inbox | Send `{`, then a 5 MiB body, and assert the codes. |
| I-05 | Ignore unknown extension properties and types without error ([AS2C §5](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extensibility)) | MUST | inbox | Send a `Create` of a `Note` with a made-up property, and a `Create` of an unknown object type. Assert there is no 5xx. |
| I-06 | The server MUST de-duplicate activities returned by the inbox, by comparing `id` ([AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)) | MUST | inbox, collections | Deliver the same `Like` twice. Assert one inbox entry and one stored like. |
| I-07 | Re-delivered activities have no second side effect: no second notification, no second counter increment. **[proposal]** (compare the "first time the server has seen this Activity" condition in [AP §7.1.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox-forwarding)) | SHOULD | inbox | Deliver the same `Follow` and the same `Announce` twice. Assert one notification each. |
| I-08 | Every actor that advertises an `inbox` serves it ([AP §4.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#actor-objects)) | MUST | inbox | Same as A-03. |
| I-09 | A non-federated server SHOULD return 405 to an inbox `POST` ([AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)). Only relevant if Presence adds a mode or an actor kind that does not process deliveries; otherwise do not advertise the inbox (see A-03) | SHOULD | inbox | In such a mode, `POST` returns 405, not 404. |
| I-10 | Inbox `GET` returns an `OrderedCollection` filtered by the requester's permission ([AP §5.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox)) | SHOULD | inbox, collections | Unauthenticated `GET` returns no private activities. |
| I-11 | Forward an inbox activity to its `to`/`cc`/`audience` values if and only if it is the first time seen, those values contain a Collection owned by the server, and `inReplyTo`/`object`/`target`/`tag` reference objects owned by the server. Only the original addressees; recurse with a limit ([AP §7.1.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#inbox-forwarding)) | MUST (when conditions hold) | inbox, delivery | A remote reply addressed to a local followers collection, replying to a local Article, is forwarded once to the followers. A second delivery is not forwarded. |
| I-12 | Protect against federation denial-of-service, for example by rate-limiting, especially for activities with side effects ([AP §B.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-federation-dos), non-normative) | SHOULD | inbox | 1,000 signed `Like`s in a minute from one actor start returning 429. |
| I-13 | Drop activities from blocked instances before fetching the actor or doing other work. **[proposal]** (spam filtering is recommended in [AP §B.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-spam), non-normative) | SHOULD | inbox | With a blocked domain, assert no outbound HTTP request is made. |
| I-14 | Servers SHOULD validate received content against spoofing: at least check that the object appears as received at its origin ([AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj), [§B.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-verification)). For `Update`, same origin is the stated minimum (U-11) | SHOULD | inbox, auth | A `Create` from `a.example` embedding a `Note` whose `id` is on `b.example` is not stored from the embedded copy. |
| I-15 | Failed processing returns a non-2xx status that the sender can see **[proposal]** | SHOULD | inbox | An activity that fails its authorization check returns 4xx, not 200. |

### Authentication and authorization of inbox `POST`s

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| U-01 | Verify the HTTP Signature on every inbox `POST`. AP leaves the mechanism open ([AP §B.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#authorization)); ([AP §B.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-verification), [SWICG verify](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)) **[de-facto]** | MUST | auth | Unsigned `POST` returns 401. |
| U-02 | Select the key by `keyId`; the key's owner MUST be the activity's `actor` ([SWICG key lookup](https://swicg.github.io/activitypub-http-signature/#how-to-obtain-a-signature-s-public-key)) **[de-facto]** | MUST | auth | Sign with actor A's key but send `actor: B`. Assert 401. Sign with A's key under `keyId` of B's key. Assert 401. |
| U-03 | For `POST`, require `digest` to be signed, and `(request-target)` for `GET`. Also require `host` and `date` signed to bind the request to a time and host. ([SWICG: How to verify a signature](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature): most software rejects `POST` without signed `Digest`; [Mastodon: Digest](https://docs.joinmastodon.org/spec/security/#digest)). **[de-facto]** for `digest`; **[proposal]** for `host` and `date` | SHOULD | auth | Signatures that omit `(request-target)`, `host`, `date`, or `digest` each return 401. |
| U-04 | `Digest` equals SHA-256 of the raw body, and the header is covered by the signature ([SWICG verify](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)) **[de-facto]** | MUST | auth | Valid signature, modified body. Assert 401. A `Digest` label other than `SHA-256` returns 401. |
| U-05 | Reject a `Date` outside a window: about 1 hour plus buffer (SWICG) or 12 hours (Mastodon) ([SWICG verify](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature), [Mastodon](https://docs.joinmastodon.org/spec/security/#http-signatures)) **[de-facto]** | SHOULD | auth | Valid signature with `Date` 13 hours old returns 401. Pick the window and test both edges. |
| U-06 | If verification fails with a cached key, re-fetch the actor once and retry ([SWICG step 10](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)) | SHOULD | auth | Rotate a remote test actor's key. The next delivery succeeds after one refetch, not two. |
| U-07 | The key object's `id` equals the `keyId` (fragment included) and its `owner` points back to the actor ([SWICG key lookup](https://swicg.github.io/activitypub-http-signature/#how-to-obtain-a-signature-s-public-key)) **[de-facto]** | MUST | auth | A `keyId` that does not match any `publicKey.id` is rejected. |
| U-08 | Derive the signature algorithm from the key. A conflicting `algorithm` is an error. Treat `hs2019` as RSA-SHA256 ([Cavage §2.1.3](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1.3), [SWICG](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature)) | MUST | auth | `algorithm="hs2019"` with an RSA key verifies. `algorithm="ed25519"` with an RSA key is rejected. |
| U-09 | Parse the `Signature` header as comma-separated parameters, tolerating whitespace and any parameter order; reject duplicates ([Cavage §2.1](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-2.1), [§4.1](https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12#section-4.1)) **[proposal]** | SHOULD | auth | A header with `, ` separators and reordered parameters verifies. A duplicated `signature=` is rejected. |
| U-10 | A `Delete` whose object is an actor is accepted when signed by the actor's key, by that server's instance actor, or when the actor's key fetch returns 410. A 404 is not enough ([SWICG deletes](https://swicg.github.io/activitypub-http-signature/#handling-deletes-of-actors)) **[de-facto]** | SHOULD | auth, inbox | Account `Delete` for a known remote actor whose document now returns 410 is applied. With 404 it is not. |
| U-11 | `Update` is applied only when the update and its object have the same origin and the actor owns the object ([AP §7.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#update-activity-inbox)) | MUST | auth | Actor A sends `Update` for B's Article. Assert no change. |
| U-12 | `Delete` is applied only to objects owned by the sending actor ([AP §7.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delete-activity-inbox)) | SHOULD | auth | Actor A sends `Delete` for B's Comment. Assert it still exists. |
| U-13 | `Create` stores the object only if `attributedTo` includes the actor; for an Article it also checks that the actor may publish to the named Blog ([AP §B.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-verification)) | SHOULD | auth | A `Create` of an Article attributed to someone else is rejected. A `Create` whose `url` equals an existing Article's URL does not modify that Article. |
| U-14 | Accept RFC 9421 signatures (`Signature-Input`, `Signature`) when present ([RFC 9421 §3.2](https://www.rfc-editor.org/rfc/rfc9421.html#section-3.2), [Mastodon](https://docs.joinmastodon.org/spec/security/#http-message-signatures)) | MAY | auth | Mastodon-profile signature (`@method`, `@target-uri`, `content-digest`, `created`) verifies. |
| U-15 | Do not accept or emit non-canonical home-made Linked Data Signatures ([Mastodon LD Signatures](https://docs.joinmastodon.org/spec/security/#ld)) **[de-facto]** | SHOULD NOT | auth | Outbound activities carry no `signature` property. An activity with only a `signature` property and no HTTP signature returns 401. |
| U-16 | When authorized fetch is on, unsigned `GET`s of non-public objects return 401. Responses depending on the signature carry `Vary: Signature` ([SWICG](https://swicg.github.io/activitypub-http-signature/#authorized-fetch)) | MAY | auth, object | Fetch a followers-only item unsigned (401), signed by a follower (200), signed by a stranger (403 or 404). |

### Delivery (sending)

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| D-01 | Targets come from `to`, `bto`, `cc`, `bcc`, `audience` ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | MUST | delivery | A `Create` addressed to one remote actor is posted to that actor's inbox only, not to unrelated instances. |
| D-02 | Resolve each target actor and read its `inbox` ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | MUST | delivery | Mock a remote actor with a distinct `inbox`. Assert the `POST` goes there. |
| D-03 | Expand collection recipients with a depth limit ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | MUST | delivery | Address a local followers collection with three remote followers. Assert three inboxes, or fewer with a shared inbox. A nested collection beyond the limit is not expanded. |
| D-04 | De-duplicate the recipient list ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | MUST | delivery | Address an actor directly and through followers. Assert one `POST`. |
| D-05 | Exclude the activity's own actor ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | MUST | delivery | Author follows themselves. Assert no `POST` to their own inbox. |
| D-06 | Implementations MUST NOT deliver to the `Public` special collection ([AP §5.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#public-addressing)) | MUST NOT | delivery | Assert no request is made to `https://www.w3.org/ns/activitystreams`. |
| D-07 | Remove `bto` and `bcc` from the body before delivery, but use them for targeting ([AP §6, client-to-server intro](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)). The REC states this for activities posted to an outbox. **[proposal]**: apply it to every S2S delivery Presence performs (see also [AP §B.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-not-displaying-bto-bcc)) | MUST (C2S); proposal for S2S | delivery | Send with `bcc: [X]`. Assert X receives the activity and no delivered body contains `bcc`. |
| D-08 | Delivered activities include `object` (and `target` for `Add` and `Remove`) ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)) | MUST | delivery | Schema check on every activity type Presence sends. |
| D-09 | Delivery is asynchronous and retried on network error ([AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery)) | SHOULD | delivery | Remote returns 503 then 200. Assert a second attempt and that the user's request did not wait. |
| D-10 | Servers SHOULD take care not to overload others, for example with exponential backoff ([AP §B.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-federation-dos), non-normative) | SHOULD | delivery | A dead remote sees increasing gaps between attempts and a cap on attempts. |
| D-11 | If a `sharedInbox` is used, still deliver to addressees without one ([AP §7.1.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#shared-inbox-delivery)) | MUST | delivery | Followers split between a shared and a personal inbox. Assert one shared `POST` and one personal `POST`. |
| D-12 | Delivery `POST` uses `Content-Type: application/ld+json; profile="https://www.w3.org/ns/activitystreams"` ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)) | MUST | delivery | Assert the header on captured requests. |
| D-13 | Sign `(request-target) host date digest` ([SWICG sign](https://swicg.github.io/activitypub-http-signature/#how-to-sign-a-request), [Mastodon](https://docs.joinmastodon.org/spec/security/#http-signatures)) **[de-facto]** | MUST | delivery, auth | Verify captured requests with an independent verifier. |
| D-14 | Non-public activities (followers-only, direct) go only to the actors the addressing selects. Follows from the target rule of [AP §7.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delivery). **[proposal]** to test it explicitly | MUST | delivery | A followers-only Note reaches the follower instance and no other. |
| D-15 | `Block` is not delivered to its object ([AP §6.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#block-activity-outbox)) | SHOULD NOT | delivery | Local block of a remote actor makes no `POST`. |
| D-16 | After a long period of failed delivery (the REC gives six months as "reasonable"), a server MAY remove the subscriber from followers ([AP §7.5 note](https://www.w3.org/TR/2018/REC-activitypub-20180123/#follow-activity-inbox)) | MAY | delivery | After N days of failures the follower is dropped. |

### Side effects

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| S-01 | `Follow` received: generate `Accept` or `Reject` with the `Follow` as `object`, delivered to the follower ([AP §7.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#follow-activity-inbox)) | SHOULD | inbox, delivery | Follow a local actor from a mock. Assert an `Accept` whose `object` has the original Follow's `id`, `actor`, `object`. |
| S-02 | `Accept` of a `Follow` we sent: add the actor to `following` ([AP §7.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#accept-activity-inbox)) | SHOULD | inbox | Send `Follow`, deliver `Accept`, and assert the follow is active. |
| S-03 | If the object of a received `Reject` is a `Follow` we sent, the server MUST NOT add the actor to `following` ([AP §7.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#reject-activity-inbox)) | MUST NOT | inbox | Deliver `Reject`. Assert the follow is not active and is shown as rejected. |
| S-04 | An outbound `Follow` becomes a follow after `Accept` ([AP §7.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#accept-activity-inbox)). **[proposal]**: keep a "pending" state until then | SHOULD | outbox | Click follow. Assert state is "pending". No `Accept` means no timeline entries. |
| S-05 | `Follow` of a Blog (`Group`) and an Organization is accepted and recorded. **[proposal]** | SHOULD | inbox | Mock `Follow` to the Blog `id`. Assert `Accept` and a followers entry. |
| S-06 | `Undo` has the same actor as the undone activity ([AP §6.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#undo-activity-outbox)) | MUST | inbox, auth | A's `Undo` of B's `Like` is rejected. |
| S-07 | `Undo` reverses the side effects "to the extent possible" ([AP §6.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#undo-activity-outbox), applied to S2S by [§7.12](https://www.w3.org/TR/2018/REC-activitypub-20180123/#undo-activity-inbox)) | SHOULD | inbox | For `Follow`, `Like`, `Announce`, `Block`: apply then undo. Assert counters and follower rows return to the start. |
| S-08 | `Create` received: the server will likely store the activity and its object; no further side effects are mandated ([AP §7.2](https://www.w3.org/TR/2018/REC-activitypub-20180123/#create-activity-inbox)) | MAY | inbox | `Create` of Article, Note, Comment. Assert each is stored. |
| S-09 | `Update`: replace the stored object with the supplied full object ([AP §7.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#update-activity-inbox)) | SHOULD | inbox | Update of Article, Note, Comment, and the actor profile. Assert changed fields. |
| S-10 | `Delete`: remove the object or keep a `Tombstone` ([AP §7.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#delete-activity-inbox)) | SHOULD | inbox | After `Delete`, the local copy is gone and a lookup of its `id` does not return it. |
| S-11 | `Like`: count it, and add it to the object's `likes` if present ([AP §7.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#like-activity-inbox)) | SHOULD | inbox | Like of Article, Note, Comment. Assert counts. |
| S-12 | `Announce`: count it, and add it to `shares` if present ([AP §7.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#announce-activity-inbox)) | SHOULD | inbox | Announce of Article, Note. Assert counts. |
| S-13 | `Add` and `Remove` change the `target` collection only if the receiver owns it ([AP §7.8](https://www.w3.org/TR/2018/REC-activitypub-20180123/#add-activity-inbox), [§7.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#remove-activity-inbox)) | SHOULD | inbox | `Add` to a foreign collection is ignored with a 2xx or 4xx, never a 5xx. |
| S-14 | After a local `Block`, the server SHOULD prevent the blocked actor from interacting with the blocker's objects ([AP §6.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#block-activity-outbox)) | SHOULD | inbox, outbox | After a local block, a `Like`, a `Follow`, and a reply from that actor are ignored. |
| S-15 | `Flag`: create a moderation report ([AS2V `Flag`](https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/#dfn-flag), [Mastodon Reports](https://docs.joinmastodon.org/spec/activitypub/#Flag)) **[de-facto]** | MAY | inbox | `Flag` of a local Article shows up in the admin queue. |
| S-16 | Replies, `Like`, `Announce` target any Presence content kind (Article, Note, Comment). **[proposal]** | SHOULD | inbox | Like a Note. Assert a like. |
| S-17 | Profile `Update` of a Person or Group replaces the stored actor, including a rotated key ([SWICG key rotation](https://swicg.github.io/activitypub-http-signature/#key-rotation)) **[de-facto]** | SHOULD | inbox, auth | `Update` with a new key, then a delivery signed with it, succeeds without a refetch. |

### Collections

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| C-01 | Ordered collections present newest first ([AP §5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#collections)) | MUST | collections | Create three items. Assert the first page lists them newest first. |
| C-02 | In the JSON serialization, unordered items use `items` and ordered items use `orderedItems` ([AS2C §4.6](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#collections)). Inbox, outbox are `OrderedCollection` by AP §5.1/§5.2 | MUST (via AP §5.1, §5.2) | collections | The outbox page has `orderedItems`, not `items`. |
| C-03 | If paging is used: root has `first`; pages are `CollectionPage` / `OrderedCollectionPage` with `partOf`, `next`, `prev` as needed ([AS2C §4.6.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#paging)) | MAY (paging optional) | collections | Walk `first` to the end through `next`. Assert every item once and no loops. |
| C-04 | `totalItems` matches the logical collection size ([AS2C §4.6](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#collections)) | MAY | collections | Assert it equals the number of items across pages. |
| C-05 | A request without authorization to the outbox should get the Public posts; contents are filtered by the reader's permission ([AP §5.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#outbox)) | SHOULD | collections, auth | Add a private item. Assert it is missing for an anonymous caller. |
| C-06 | Followers and following are served as collections and may be filtered by privilege ([AP §5.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#followers), [§5.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#following)) | MUST | collections | Both URLs return a typed collection. |
| C-07 | Servers should limit the size of collection pages ([AP §B.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-c2s-response-dos), non-normative) | SHOULD | collections | A collection of 10,000 items serves pages of at most the page limit. |
| C-08 | The collection's own `id` equals the URL it was served from. **[proposal]** | SHOULD | collections | Compare the `id` with the request URL. |

### Serialization and JSON-LD

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| J-01 | Include the AS2 context in `@context` ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld), [AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj)) | SHOULD | object | Assert the context on every emitted document. |
| J-02 | Implementations MAY add context definitions but MUST NOT override the normative context ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld)). **[proposal]**: define every emitted extension term, so JSON-LD consumers do not see blank nodes | SHOULD | object | Expand each fixture with a JSON-LD processor in CI. Assert no term maps to a blank node `_:…`. |
| J-03 | Output equals what compaction against the context would give ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld)) | MUST | object | In CI, expand then compact each fixture with the declared context and compare. |
| J-04 | Accept `Public`, `as:Public`, and the full IRI ([AP §5.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#public-addressing)) | SHOULD | inbox | Three `Create`s with each form are all treated as public. |
| J-05 | AS2 output must match JSON-LD compaction ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld)), which may yield a single value or an array for any property, so consumers accept both | MUST | inbox | `to` as a string and as an array both work. Same for `tag`, `attachment`, `attributedTo`. |
| J-06 | A document that is valid compacted AS2 may carry `type` as a list ([AS2C §2.1](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#jsonld), JSON-LD compaction). **[proposal]**: pick the first known type | SHOULD | inbox | `"type": ["Note", "Foo"]` is parsed as a `Note`. |
| J-07 | Unknown properties and types do not stop processing ([AS2C §5](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#extensibility)) | MUST | inbox | Same as I-05. |
| J-08 | Natural-language properties may be a string or a language map (`contentMap`, `nameMap`) ([AS2C §4.7](https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/#naturalLanguageValues)). **[proposal]**: accept both | SHOULD | inbox | A `Note` with only `contentMap` is stored with the text. |
| J-09 | Never fetch a remote `@context` over the network on the inbox path; use a static allow-list ([JLD11 §4.10](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x4-10-loading-documents)) **[proposal]** | SHOULD | inbox | A document with `@context` pointing to a mock server makes no request. |
| J-10 | A document whose inline `@context` redefines a core term is rejected or flagged. **[proposal]** | SHOULD | inbox | `{"@context": [AS2, {"content": "https://evil.example/x"}]}` is not read as a normal `content`. |
| J-11 | `@context` expansion, if used, enforces a processor limit on contexts and expansion size ([JLD11API §4.1](https://www.w3.org/TR/2020/REC-json-ld11-api-20200716/#x4-1-context-processing-algorithm), [IANA text](https://www.w3.org/TR/2020/REC-json-ld11-20200716/#x11-security-considerations)) | SHOULD | inbox | A nested context bomb is rejected within a time limit. |

### WebFinger

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| W-01 | `GET /.well-known/webfinger?resource=acct:…` returns a JRD (`application/jrd+json`) ([RFC 7033 §4.2](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.2), [§4.4](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.4)) | MUST | actor | Request for each actor kind. Assert the media type and `subject`. |
| W-02 | Missing `resource` returns 400. An unknown resource returns 404 ([RFC 7033 §4.2](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.2)) | MUST | actor | Assert both codes. |
| W-03 | Include `Access-Control-Allow-Origin` ([RFC 7033 §5](https://www.rfc-editor.org/rfc/rfc7033.html#section-5)) | MUST | actor | Assert the header on 200 and on 404. |
| W-04 | The JRD has a `rel: "self"` link of type `application/activity+json` to the actor `id` ([Mastodon](https://docs.joinmastodon.org/spec/webfinger/#mastodons-requirements-for-webfinger)) **[de-facto]** | MUST | actor | Assert the link and its `href`. |
| W-05 | Support the `rel` filter parameter ([RFC 7033 §4.3](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.3)) | SHOULD | actor | `?rel=self` returns only that link. |
| W-06 | A WebFinger client queries over HTTPS only and does not retry over HTTP; redirects only to `https` URIs ([RFC 7033 §4.2](https://www.rfc-editor.org/rfc/rfc7033.html#section-4.2)) | MUST | actor | Resolver refuses an `http://` redirect. |
| W-07 | `acct:` resolves Person, Blog, and Organization actors. **[proposal]** | SHOULD | actor | `acct:` for a Blog and an Organization returns their `self` link. |
| W-08 | The resolver checks that the actor found through `self` agrees with the requested `acct:` ([Mastodon](https://docs.joinmastodon.org/spec/webfinger/#mastodons-requirements-for-webfinger)) **[de-facto]** | SHOULD | actor | A JRD whose `self` actor has another `preferredUsername` is rejected. |

### Fetch and general security

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| X-01 | Fetch only `http` and `https`, preferably HTTPS ([AP §B.4](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-uri-schemes), non-normative; [§3.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj-id)) | SHOULD | auth | An `id` of `file:///etc/passwd` or `ftp://…` is refused before any I/O. |
| X-02 | Do not request localhost URIs in production unless a configuration option, default off, allows it ([AP §B.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-localhost), non-normative). **[proposal]**: extend this to private address ranges | SHOULD | auth | `id` of `http://127.0.0.1:…`, `http://[::1]/`, `http://169.254.169.254/`, and a hostname that resolves to a private address are refused. |
| X-03 | Redirects are limited and are not followed to a target X-01/X-02 would refuse. **[proposal]** | SHOULD | auth | A public URL redirecting to `127.0.0.1` is refused. |
| X-04 | Clients should time out and limit response size ([AP §B.9](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-c2s-response-dos), [§B.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-federation-dos), non-normative). **[proposal]** for fixed limits | SHOULD | auth | A server that trickles bytes, and a 1 GiB response, are cut off in bounded time and memory. |
| X-05 | Servers should limit recursion depth when resolving objects ([AP §B.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-recursive-objects), non-normative) | SHOULD | inbox | A reply chain of depth 1,000 does not trigger 1,000 fetches. |
| X-06 | Dereference an embedded object's `id` to check it exists and is not misrepresented ([AP §3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#obj), the `Like` example). A fetched document's `id` must equal the URL requested. **[proposal]** for the second sentence | SHOULD | inbox, auth | A URL that serves a document with another `id` is not stored under either. |
| X-07 | A fetch response with a non-2xx status or a non-AS2 `Content-Type` is rejected **[proposal]** | SHOULD | auth | A 404 JSON body and an HTML 200 body are not parsed as objects. |
| X-08 | Sanitize inbound markup before rendering ([AP §B.10](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-sanitizing-content), non-normative) | SHOULD | object | `<script>`, `onerror=`, `javascript:` in `content`, `summary`, `name` are stripped in every rendering path. |
| X-09 | Servers should omit `bto` and `bcc` when displaying ([AP §B.11](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-not-displaying-bto-bcc), non-normative) | SHOULD | object | A stored object received with `bcc` is served without it. |
| X-10 | Remote input never causes a panic ([AP §B.5](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-recursive-objects), [§B.7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-federation-dos)) **[proposal]** | MUST | inbox | Fuzz the inbox and the fetch paths. Assert no `expect`/`unwrap` panic and no 5xx caused by input. |
| X-11 | Filter incoming content with some spam filter ([AP §B.6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-spam), non-normative) | SHOULD | inbox | A blocked-word rule drops a `Create` before storing. |

### Client-to-server (only if Presence adds it)

| ID | Requirement | Level | Applies to | Suggested conformance test |
| --- | --- | --- | --- | --- |
| P-01 | Outbox `POST` is authenticated as the outbox owner ([AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)) | MUST | outbox, auth | Anonymous `POST` returns 401 or 403. |
| P-02 | Return `201 Created` with `Location` set to the new activity's `id` ([AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)) | MUST | outbox | Assert status and header. |
| P-03 | Ignore a client-supplied activity `id` and generate a new one ([AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)) | MUST | outbox | Post with `id: "https://x/1"`. Assert a different `id`. |
| P-04 | Wrap a non-activity object in `Create`, with an `id` on both, and copy addressing to the `Create` ([AP §6.2.1](https://www.w3.org/TR/2018/REC-activitypub-20180123/#object-without-create)) | MUST | outbox | Post a bare `Note`. Assert wrapper, ids, addressing. |
| P-05 | A delivered `Create`, `Update`, `Delete`, `Follow`, `Add`, `Remove`, `Like`, `Block`, `Undo` has `object`; `Add`/`Remove` also have `target` ([AP §7](https://www.w3.org/TR/2018/REC-activitypub-20180123/#server-to-server-interactions)). **[proposal]**: validate this on C2S submission | MUST (S2S delivery) | outbox | Missing `object` returns 400. |
| P-06 | A server without C2S answers `405` to outbox `POST` ([AP §6](https://www.w3.org/TR/2018/REC-activitypub-20180123/#client-to-server-interactions)) | SHOULD | outbox | Assert 405 today. |
| P-07 | Rate-limit client submissions ([AP §B.8](https://www.w3.org/TR/2018/REC-activitypub-20180123/#security-c2s-ratelimiting)) | SHOULD | outbox | 100 posts a minute start returning 429. |

Row count: 135.


## 9. Gap analysis against current Presence

Method: I read the code named in each row. Paths are relative to `presence/`. Line ranges are from the working tree on 22 December 2026. Status words: **implemented**, **partial**, **missing**, **diverges** (it does something other than the spec or the de-facto practice). "Rows" are checklist IDs from §8. Items I did not run are marked "by code reading". I ran no tests and sent no requests to any server.

### 9.1 Inbox and signatures

| Area | Rows | Status | Evidence | Notes |
| --- | --- | --- | --- | --- |
| User inbox route | I-01, I-02 | implemented | `src/routes/user.rs:548-558` | `POST` handler `inbox` calls `handle_incoming`. |
| Shared inbox route | A-07 | partial | `src/routes/instance.rs:455-461` | `POST` only. Whether a `GET` is served and what it shows: not checked. |
| Blog and Organization inbox | A-03, I-08 | missing | Advertised in `presence-models/src/blogs.rs:174-175` (`ApActor::new(self.inbox_url…)`) and `presence-models/src/organizations.rs:245-248`. No route: the inbox mounts are only at `src/main.rs:168` and `src/main.rs:248` (mount list `src/main.rs:135-257`). | A remote `Follow` or reply sent to a Blog or Organization `inbox` gets a 404. |
| Content-Type | I-01, I-02 | missing | `src/inbox.rs:71-106` (data guard `SignedJson`) | The guard reads the body as JSON. It does not check `Content-Type`. Lenient, so both media types work. |
| Body limit and bad JSON | I-04 | partial | `src/inbox.rs:71-92` | 1 MiB limit. Error codes not individually checked. |
| Status codes | I-03, I-15 | diverges | `src/inbox.rs:51-52` (bad signature returns 400 `BadRequest`, not 401); `src/inbox.rs:56-60` (blocked sender returns 200 with an empty body); `src/inbox.rs:62-67` (handler error returns 200 with text `Error: …`). | A sender cannot tell failure from success. |
| Unknown actor | X-10 | diverges | `src/inbox.rs:33-34`: `User::from_id(...).expect("instance::shared_inbox: user error")` | A signed or unsigned activity naming an actor that cannot be fetched or parsed panics the request thread. By code reading. |
| Key lookup | U-02, U-07 | diverges | `src/inbox.rs:27-35`; `presence-common/src/activity_pub/sign.rs:137-214` | The actor is taken from the activity's `actor`. `keyId` is read but ignored. The key used is the actor's stored key. `keyId` is not compared with anything. The key used is the stored key of the actor named in the activity, so only that actor's key can verify. The gap is that a mismatching `keyId` is not an error (U-02, U-07). By code reading, no test run. |
| Signature header parsing | U-09 | diverges | `sign.rs:152-157`: `split(',')` plus `starts_with("keyId=")` | A header with a space after a comma does not parse. Order-dependent. `algorithm` is ignored (U-08). |
| Required signed headers | U-03 | missing | `sign.rs:152-214` | No list of required headers. A signature that covers only `digest` is accepted as `Valid`. If `date` is not signed the function returns `Valid` without a date check (`sign.rs:195`). |
| Digest | U-04 | partial | `sign.rs:137-214`; `presence-common/src/activity_pub/request.rs:40-113` | A missing `Digest` yields `ValidNoDigest`, which is not "secure", so it fails unless the LD signature passes. `verify_header` compares only the decoded hash value, so the label before `=` is ignored (`request.rs:71-73`). |
| Date window | U-05 | partial | `sign.rs:207-211` | 12 hours, matching Mastodon's documented window. Applied only when `date` is signed (see above). |
| Linked Data Signature | U-15 | diverges | `src/inbox.rs:35` (`verify_http_headers(..).is_secure() \|\| act.verify(&actor)`); `sign.rs:52-120` | The LD signature (`RsaSignature2017`) is accepted as an alternative to the HTTP signature. It hashes `Value::to_string()`, which is not a canonical form. Outbound: every `broadcast` adds one (`presence-common/src/activity_pub/mod.rs:146-148`). |
| Key refresh | U-06 | implemented | `src/inbox.rs:36-48` | One refetch and retry. |
| Block check order | I-13 | partial | `src/inbox.rs:56-60`; `presence-models/src/instance.rs:141-149` | The check runs after the signature check, which may already have fetched the actor. `is_blocked` is a prefix match of the actor id against `https://<domain>/` for each blocked instance. |
| Idempotency and dedupe | I-06, I-07 | not verified | | I did not find a store of received activity ids. Not exhaustively searched. |
| Inbox forwarding | I-11 | missing | grep of `presence/` for forwarding logic found none | Replies to local posts that address a local followers collection are not forwarded. |
| Rate limiting | I-12 | missing | grep for rate-limit code found none | |
| Authorization of handlers | U-11, U-12, U-13 | partial | Delete: `presence-models/src/posts.rs:964-975`, `notes.rs:433-440`, `comments.rs:367+`, `users.rs:1087-1096`. Update of an Article: `posts.rs:1056-1064` (checks `is_author`). | Update of a Note: see 9.3. |
| `Create` of an Article | U-13 | partial / suspected hole | `posts.rs:799-866` (update branch), `posts.rs:954-961` (`// TODO: check that _actor is actually one of the author?`) | `ap_url` is taken from `url`, else `id` (`posts.rs:799-802`). `Post::from_db(conn, &ap_url)` finds an existing post by that value and updates it. So a `Create` whose Article `url` equals an existing local or stored post's `ap_url` takes the update branch, with no author check. **By code reading; needs a test.** |
| Embedded object origin | I-14, X-06 | partial | `presence-common/src/activity_pub/inbox.rs:286-304` (`is_spoofed_activity`) | Only checks an embedded object's `attributedTo` against the actor. No same-origin check on `object.id`. |
| Object fetch checks | X-06, X-07 | missing | `presence-common/src/activity_pub/inbox.rs:346-377` (`from_id`, `deref`) | No check that the returned `id` equals the requested URL, no HTTP status check, no `Content-Type` check. |

### 9.2 Fetching and delivery

| Area | Rows | Status | Evidence | Notes |
| --- | --- | --- | --- | --- |
| Outbound fetch hardening | X-01 to X-04 | missing | `presence-common/src/activity_pub/request.rs:191-213` | Only a 5 s connect timeout. No total timeout, no size cap, `reqwest`'s default redirect policy (not set in the code), no address checks. `reqwest` itself only speaks `http` and `https`. |
| User-triggered fetch | X-02 | diverges | `src/routes/instance.rs:465-487` (`remote_interact`) | The `target` parameter is a user-supplied URL that the server fetches through the `Post`/`Comment` `from_id` path. Reachable without a session (the guard is `Option<User>`). SSRF vector. By code reading. |
| Signing of fetches | U-13 (outbound), D-13 | partial | `request.rs:145-189`, `request.rs:191-213`; `presence-models/src/posts.rs:949-951`, `notes.rs:407-409` | Fetches are signed with the local instance user (`Instance::get_local_instance_user`, `instance.rs:97-113`). `Host` header drops the port (`request.rs:197`, `host_str`). |
| Signed headers | D-13 | diverges | `request.rs:145-189` | Signs every header in the map: `content-type`, `accept`, `user-agent` as well as `date`, `host`, `digest`, `(request-target)`. Algorithm string `rsa-sha256`. Works with Mastodon (its inbox requires a subset). A proxy that rewrites one of those headers breaks it. |
| Recipient selection | D-01, D-02, D-14 | diverges | `presence-models/src/users.rs:130-135` (`User::one_by_instance`, its filter is a tautology and returns all users); `presence-common/src/activity_pub/mod.rs:129-224` (`broadcast`) | `broadcast` keeps remote users and de-duplicates by inbox. Every activity goes to every known remote instance, regardless of `to`/`cc`. Call sites: `src/routes/posts.rs:365,375,575,634`, `src/routes/comments.rs:89`, `src/routes/notes.rs:138-146`. A `Follow` goes only to its target (`src/routes/user.rs:100-141`). |
| Collection expansion | D-03 | missing | `mod.rs:129-224` | Collections in `to`/`cc` are not dereferenced. |
| `bto`/`bcc` | D-07 | missing | grep of `presence/` | Presence neither emits nor strips them on delivery. It reads `bto`/`bcc` on received comments (`comments.rs:249-251`, `comments.rs:322-323`). |
| De-duplication, self exclusion | D-04, D-05 | partial | `mod.rs:137` (`!u.is_local()`), `mod.rs:143` (`.unique()`) | De-duplicates by inbox URL. Local recipients are skipped, so the sender's own server is never `POST`ed to. |
| Shared inbox | D-11 | partial | `mod.rs:129-224` | Uses `shared_inbox_url` when present, otherwise `inbox_url`. Followers without a shared inbox are covered because every user is a target. |
| Retry and backoff | D-09, D-10 | missing | `mod.rs:166-189` | Single attempt. Failures are logged. No queue. |
| Asynchrony | D-09 | partial | `mod.rs:129-224`; `worker.execute(...)` at the call sites | Work is off the request thread. Call sites hand it to `worker.execute(...)`, for example `src/routes/posts.rs:577`, `src/routes/comments.rs:90`, `src/api/posts.rs:206`. A new Tokio runtime per call, 6 workers, 500 ms sleep (`mod.rs:166-177`). |
| Panics in delivery | X-10 | diverges | `mod.rs:146-148`, `mod.rs:213-216` (`.expect`) | |
| Content-Type of delivery | D-12 | not verified | | Not read in `request.rs` this session. |
| Block delivery | D-15 | not verified | | No `Block` activity exists (9.3). |

### 9.3 Activity handling

Registry: `presence-models/src/inbox.rs:51-69`.

| Activity | Rows | Status | Evidence |
| --- | --- | --- | --- |
| `Create` of Article, Note, Comment | S-08, U-13 | implemented (see U-13 gap above) | `inbox.rs:51-69`; `posts.rs:799-866`, `notes.rs:361-398`, `comments.rs` |
| `Update` of Article | S-09, U-11 | implemented | `posts.rs:1056-1064` |
| `Update` of Note | S-09 | diverges | `notes.rs:361-372` returns the existing row; `notes.rs:421-431` re-reads it. The new content is never applied. |
| `Update` of Comment | S-09 | missing | not in the registry |
| `Update` of actor (profile, key) | S-09, S-17 | missing | not in the registry; the only refresh is `refetch` on signature failure |
| `Delete` of Article, Note, Comment, User | S-10, U-12 | implemented | `posts.rs:964-975`, `notes.rs:433-440`, `comments.rs:367+`, `users.rs:1087-1096` |
| `Follow` of a User | S-01 | implemented | `follows.rs:83-111` (`accept_follow`) |
| `Follow` of a Blog or Organization | S-05 | missing | `inbox.rs:59` registers `Follow` for `User` only |
| `Accept`, `Reject` | S-02, S-03 | missing | no handler. Outbound follow is stored at once (`src/routes/user.rs:121-135`), with no pending state (S-04). |
| `Undo` of `Follow`, `Like`, `Announce` | S-06, S-07 | implemented | `follows.rs:205-222` checks `follower_id == actor.id`. |
| `Like`, `Announce` of an Article | S-11, S-12 | implemented | registry |
| `Like`, `Announce` of a Note or Comment | S-16 | missing | registry covers `Post` only |
| `Block`, `Flag`, `Add`, `Remove`, `Move` | S-13, S-14, S-15 | missing | no handler, no emitter |
| `Accept` of a `Follow` (outbound) | S-01 | diverges | `follows.rs:153-163` builds a `Follow` with no `id` whose `object` is set to the `Follow`'s own id. The `Accept` therefore embeds an id-less `Follow`. `follows.rs:97-103` stores `ap_url` from the `object` field. |

### 9.4 Actors, objects, collections

| Area | Rows | Status | Evidence | Notes |
| --- | --- | --- | --- | --- |
| Person actor | A-01, A-04, A-05, A-08 | partial | `presence-models/src/users.rs:792-828` | Sets `inbox`, `outbox`, `followers`, `publicKey`, `endpoints.sharedInbox`. No `following`, no `liked`. |
| Blog (`Group`) actor | A-04, A-07 | partial | `blogs.rs:174-233` | Sets `inbox`, `outbox`, `publicKey`, `icon`, `image`, `source`. No `followers`, no `sharedInbox`. The `inbox` has no route. |
| Organization actor | A-08, A-09 | partial | `organizations.rs:245-252` | `id`, `inbox`, `outbox`, `name`, `summary`. No `publicKey`, no `followers`, no `url`. |
| Ingest of other actor types | A-10 | diverges | `users.rs:280-283` (`serde_json::from_str::<CustomPerson>`); the `activitystreams-kinds` types are one-variant serde enums | `type` must equal the exact string, so a `Service` or `Application` actor fails to parse as a `User`. By code reading of the crate source; not run. |
| Outbox | A-02, C-02, C-03 | diverges | `users.rs:475-525`, `users.rs:609-633`; `src/routes/user.rs:559-577` | `OrderedCollection` / page typed, but items are written with `set_many_items`, which serializes as `items`. No `orderedItems` anywhere in the repository. The outbox lists only published Articles as `Create`. The Blog outbox is empty (`blogs.rs:290-299`). |
| Followers collection | A-06, C-01 | partial | `src/routes/user.rs:559-577` (`ap_followers`) | Uses `items`. Order not checked. |
| `following`, `liked`, `likes`, `shares` | A-05, O-15 | missing | | |
| Content negotiation | O-03, O-04, O-05 | partial | `mod.rs:93-125` (`ApRequest`) | Matches four exact `Accept` strings. No `q` values, no whitespace tolerance, no `Vary` header anywhere in the repository. |
| Response `Content-Type` | O-08 | implemented | `mod.rs:71-91` (`ActivityStream`) | `application/activity+json`. The responder overwrites `@context` with the fixed array (see below). |
| Tombstone / 410 | O-07 | missing | `Tombstone` appears only inside `Delete` activities: `posts.rs:700`, `notes.rs:294`, `comments.rs:200`, `users.rs:831` | A `GET` of a deleted object returns 404. |
| Private objects | O-06 | partial | `comments.rs:317-333` (`can_see`) | Not exhaustively checked for every kind. |
| Note serialization | O-12, O-14 | diverges | `notes.rs:245-264` | `content` is the raw Markdown source, no `source`, no `updated`, `to` is `[Public]`, no `cc`. Articles are better (`posts.rs:473-545`: `source` near line 503, `cc` near line 535). |
| Sanitization | X-08 | partial | `presence-models/src/safe_string.rs`; `posts.rs:821-826` | Article content goes through `SafeString`. A Note's `statement` is stored from `content` as is (`notes.rs:380-398`). Whether it is sanitized at render time: not checked. |

### 9.5 JSON-LD and context

| Area | Rows | Status | Evidence | Notes |
| --- | --- | --- | --- | --- |
| Emitted `@context` | J-01, J-02, J-03 | partial | `mod.rs:47-69` | One fixed array. Defines `manuallyApprovesFollowers`, `sensitive`, `movedTo`, `Hashtag`, ostatus terms, `toot:Emoji`, `focalPoint`, `featured`. No `schema:`. No definition for `license`, which Presence emits (see §4.3 for the extension-term table). Not checked with a JSON-LD processor. |
| `Public` forms | J-04 | diverges | `mod.rs` (`PUBLIC_VISIBILITY` is the full IRI); `comments.rs:240-247` compares exactly | `Public` and `as:Public` are not recognized. |
| Context handling on ingest | J-09 to J-11 | implemented by omission | no JSON-LD processor in the dependency tree | Presence reads the JSON directly, so there is no remote-context fetch. It also means compaction differences (`type` list, single vs array, `Public`) are handled by serde types only. |
| Collections with `Public` in `cc` only | J-04 | not verified | | |

### 9.6 WebFinger

| Area | Rows | Status | Evidence | Notes |
| --- | --- | --- | --- | --- |
| Error status | W-02 | diverges | `src/routes/well_known.rs:62-78` | Errors return HTTP 200 with `text/plain`. RFC 7033 §4.2 requires 400 and 404. |
| CORS | W-03 | missing | grep of the repository | No `Access-Control-Allow-Origin`. |
| Blogs and Organizations | W-07 | diverges | `well_known.rs:46-58`; `blogs.rs:311-343` | The resolver finds a Blog only through the `group:` prefix, while the Blog's own JRD `subject` is `acct:`. Organizations are not resolvable. |
| `self` link, JRD | W-01, W-04 | partial | `users.rs:855-893` for Person | Present for Person. |
| `rel` filter | W-05 | not verified | | |
| `host-meta` | | observation | `well_known.rs:27-40` | The XML output starts with a newline and indentation before `<?xml`. I did not fetch the XML 1.0 specification, so I do not claim a spec violation. |
| Resolver | W-06, W-08 | not verified | | `webfinger` crate 0.4.1 (`Cargo.lock`); latest is 0.5.1 (2022-06-12). Whether it forces HTTPS: not checked. |

### 9.7 Serialization crate

- `presence-common/Cargo.toml` pins `activitystreams = "=0.7.0-alpha.20"`. `Cargo.lock` has `0.7.0-alpha.20`, released 2022-03-31, licensed GPL-3.0. `activitystreams-ext` is `0.1.0-alpha.2`.
- crates.io on 22 December 2026: the latest release is `0.7.0-alpha.25` (2023-07-06). The latest stable is `0.6.2` (2020-05-14). The newest alpha is more than three years old. The repository page (`git.asonix.dog`) sat behind a bot challenge, so I could not check recent repository activity. By release dates, it is not maintained in any visible way.
- Presence is AGPL-3.0. Whether each crate's licence combines with it was not analysed (§4.6).
- Consequence for conformance: the typed kinds reject other `type` values (9.4), `set_many_items` writes `items` (9.4), and there is no hook to produce a `type` list or `orderedItems` without bypassing the typed API.

### 9.8 Summary table by checklist area

| Area (checklist prefix) | Overall |
| --- | --- |
| Actors (A) | partial: Person good; Blog and Organization lack inbox route, keys, collections |
| Objects and retrieval (O) | partial: negotiation exact-match, no Tombstone/410, no `Vary`, Note serialization diverges |
| Inbox (I) | partial: route exists for users only; status codes diverge; no forwarding, no rate limit |
| Auth and signatures (U) | diverges: `keyId` ignored, no required headers, LD signature accepted, parser brittle, panic on unknown actor |
| Delivery (D) | diverges: recipients ignore addressing, no retry, no `bto`/`bcc` |
| Side effects (S) | partial: no `Accept`, `Reject`, `Block`, `Flag`; `Update` of a Note not applied |
| Collections (C) | diverges: `items` instead of `orderedItems`; missing `following`, `liked`, `likes`, `shares` |
| JSON-LD (J) | partial: fixed context, exact `Public` match |
| WebFinger (W) | diverges: 200 on error, no CORS, Blog/Organization subjects |
| Fetch security (X) | missing: no address, redirect, size, time limits; open fetch trigger |
| C2S (P) | not applicable today; no outbox `POST` route found |

## 10. Suggested iteration order (proposal)

This section is my proposal, not a source claim. Each slice is meant to ship alone. Order follows the priority in the brief: inbox and signature correctness first, then actor and collection conformance, then JSON-LD and context, then new activity types, then C2S and wider features. I put fetch hardening second because it changes the same code paths and closes the largest abuse surface.

| # | Slice | Goal | Spec sections | Files likely touched | How to verify |
| --- | --- | --- | --- | --- | --- |
| 1 | Inbox signature correctness | Bind the key to `keyId`. Require signed `(request-target)`, `digest`, `host`, `date` on `POST`. Tolerant header parser. Remove the panic at `src/inbox.rs:33-34`. Return 401 for bad signatures, and 4xx for failed handlers. | [SWICG verify](https://swicg.github.io/activitypub-http-signature/#how-to-verify-a-signature), Cavage §2.1, §2.5, AP §B.2 (U-01 to U-09, I-03, I-15, X-10) | `src/inbox.rs`, `presence-common/src/activity_pub/sign.rs` | Unit tests with crafted signatures (missing header, wrong `keyId`, skewed date, spaces in header, bad digest). Interop check: a Mastodon-signed fixture still verifies. |
| 2 | Authorization of `Create`/`Update` | Stop a `Create` from updating an existing post; add an author check to `AsObject<User, Create> for Post`; apply `Update` of a Note. | AP §7.2, §7.3, §B.2 (U-11, U-13, S-09) | `presence-models/src/posts.rs`, `notes.rs` | Write the failing test for the `url` collision first (9.1). Then fix. |
| 3 | Fetch hardening | Scheme allow-list, private-address block (with an opt-in), total timeout, size cap, redirect policy, status and `Content-Type` check, `id` equals URL. Rate-limit or auth-gate `remote_interact`. | AP §3, §B.3 to §B.5, §B.7 (X-01 to X-07) | `presence-common/src/activity_pub/request.rs`, `inbox.rs` (`from_id`, `deref`), `src/routes/instance.rs` | Local mock server tests: redirect to `127.0.0.1`, slow body, 1 GiB body, wrong `id`. |
| 4 | Delivery by addressing | Derive recipients from `to`, `cc`, `audience`, `bto`, `bcc`; expand local followers; strip `bto`/`bcc`; do not use `one_by_instance`. Keep a persisted retry queue with backoff. | AP §7.1, §7.1.3, §5.6 (D-01 to D-12, D-14) | `presence-common/src/activity_pub/mod.rs`, `presence-models/src/users.rs`, routes that call `broadcast` | Mock remote inboxes: a followers-only Note reaches only followers' instances; 503 then 200 shows a retry. |
| 5 | Inbox behaviour | Block check before actor fetch; dedupe by activity `id`; forwarding for replies to local threads. | AP §5.2, §7.1.2 (I-06, I-07, I-11, I-13) | `src/inbox.rs`, a small table for seen ids | Deliver the same activity twice; reply with a local collection in `cc`. |
| 6 | Blog and Organization actors | Serve inbox routes, add `publicKey` to Organization, `followers` and `sharedInbox` where applicable, accept `Follow` and answer `Accept`. | AP §4.1, §5.2, §7.5 (A-01, A-03, A-08, A-09, S-01, S-05, I-08) | `blogs.rs`, `organizations.rs`, `src/routes/blogs.rs`, `src/routes/organizations.rs`, `src/main.rs` | A mock `Follow` of a Blog returns an `Accept`; `GET` actor shows the keys. |
| 7 | Collections | `orderedItems`; `following`, `liked`, `likes`, `shares`; Blog outbox; stable newest-first order. | AP §5, AS2C §4.6 (C-01 to C-08, A-05, A-06) | `users.rs`, `blogs.rs`, `src/routes/user.rs`, the serialization layer | Compare output to AS2 examples; walk pages. |
| 8 | Retrieval | `410` with `Tombstone`; `Vary: Accept`; `Accept` parsing with `q` values; Note serialization with `source` and `cc`. | AP §3.2, §6.4, §3.3 (O-03 to O-08, O-12, O-14) | `presence-common/src/activity_pub/mod.rs`, `notes.rs`, `posts.rs`, `comments.rs` | `curl` with several `Accept` forms; delete then fetch. |
| 9 | WebFinger | 400 and 404, CORS, `acct:` for Blogs and Organizations, optional `rel` filter. Decide the fate of the `group:` prefix. | RFC 7033 §4.2, §4.3, §5 (W-01 to W-08) | `src/routes/well_known.rs`, `blogs.rs`, `organizations.rs` | Request each actor kind; assert status codes and headers. |
| 10 | Follow handshake | Pending state until `Accept`; handle `Accept` and `Reject`; give the built `Follow` a real `id`; `Undo` of a pending follow. | AP §6.5, §7.5 to §7.7 (S-01 to S-04) | `follows.rs`, `src/routes/user.rs`, `presence-models/src/inbox.rs` | Mock remote: `Accept`, `Reject`, and silence. |
| 11 | JSON-LD and context tiers | Public forms; test the emitted context against a JSON-LD processor in CI; define every emitted term; decide the tier (§4.5). | AS2C §2.1, §5; AP §5.6 (J-01 to J-08) | `mod.rs`, `comments.rs`, test crate | CI expands and compacts the fixtures. |
| 12 | More activities | `Update` of actor and Comment, `Like`/`Announce` of Notes and Comments, `Block`, `Flag`. | AP §6.9, §7.3, §7.10, §7.11; AS2V `Flag` (S-09, S-11 to S-16) | `presence-models/src/inbox.rs`, models, admin UI | Fixtures from Mastodon for `Flag` and `Block`. |
| 13 | Signature modernization (optional) | Drop LD signature emission and acceptance; add RFC 9421 verification; optional double-knocking; instance actor and authorized fetch mode. | RFC 9421; SWICG upgrade and authorized fetch (U-14 to U-16) | `sign.rs`, `request.rs`, instance actor code | Interop test against a Mastodon version that supports RFC 9421. |
| 14 | Serialization crate decision | Replace or fork `activitystreams`, or add a lenient layer for ingest. | n/a | `presence-common`, `presence-models` | A fork or replacement passes the whole §8 suite. |
| 15 | C2S (only if wanted) | Outbox `POST`, auth, `201` and `Location`. | AP §6 (P-01 to P-07) | new routes and auth | Conformance tests in §8, P rows. |

## 11. Open questions for Sean

1. Is client-to-server (outbox `POST`) a goal, or is Presence server-to-server only? Presence has no C2S route today (§8, P rows).
2. Do you want RFC 9421 support, and by when? Mastodon 4.5.0 turns on verification by default; cavage-12 is still needed for older servers ([Mastodon: Security](https://docs.joinmastodon.org/spec/security/#http-message-signatures)).
3. Should the instance support an authorized-fetch mode (signed `GET`s required), and should it be on, off, or per-actor? This needs an instance actor that is publicly fetchable.
4. Drop LD signatures (`RsaSignature2017`), both emit and accept? Keeping them costs nothing on the wire but keeps a non-canonical verify path.
5. Should deliveries be limited to addressed recipients (followers, mentions) as the spec requires, or do you want to keep "known instances" for public posts, as the shared-inbox section allows ([AP §7.1.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#shared-inbox-delivery))?
6. What does following a Blog mean: receive its Articles? And what does an Organization do on the network (actor that posts, or only a profile)? The answer sets slice 6.
7. Replace or fork the `activitystreams` crate, adopt `activitypub_federation` (AGPL, no Rocket module), or keep the current stack and add a lenient ingest layer?
8. Should Presence accept `Service` and `Application` actors (bots, instance actors)?
9. Retire the `group:` WebFinger prefix and move Blogs to `acct:` only?
10. Notes: keep raw Markdown in `content`, or send HTML in `content` with Markdown in `source`?
11. Private and direct content: is followers-only or direct addressing in scope, or are all Presence posts public?
12. How far up the JSON-LD tiers in §4.5 should Presence go? Tiers 0 to 2 need no JSON-LD library. Tier 3 (expansion on demand) only matters if you keep LD Signatures or want RDF features.
13. Should `Block` and `Flag` be handled, and who sees `Flag` reports?
14. Is account migration (`Move`, `movedTo`) in scope?

## 12. Sources

Fetched on 22 December 2026. Revision and date for each are in the "Revision read" table.

- ActivityPub: `https://www.w3.org/TR/activitypub/`, `https://www.w3.org/TR/2018/REC-activitypub-20180123/`, `https://w3c.github.io/activitypub/`
- ActivityStreams: `https://www.w3.org/TR/activitystreams-core/` and `https://www.w3.org/TR/activitystreams-vocabulary/` (the 2017-05-23 REC URLs), `https://www.w3.org/ns/activitystreams`
- JSON-LD: `https://www.w3.org/TR/json-ld11/`, `https://www.w3.org/TR/json-ld11-api/`, `https://www.w3.org/TR/2014/REC-json-ld-20140116/`
- Security vocabulary: `https://w3id.org/security/v1`
- Social Web Protocols Note: `https://www.w3.org/TR/social-web-protocols/`
- Linked Data Notifications: `https://www.w3.org/TR/ldn/`
- SWICG: `https://swicg.github.io/activitypub-http-signature/`, `https://swicg.github.io/miscellany/`
- IETF: `https://www.rfc-editor.org/rfc/rfc9421.html`, `https://www.rfc-editor.org/rfc/rfc7033.html`, `https://datatracker.ietf.org/doc/html/draft-cavage-http-signatures-12`
- Mastodon documentation (de-facto practice): `https://docs.joinmastodon.org/spec/activitypub/`, `https://docs.joinmastodon.org/spec/webfinger/`, `https://docs.joinmastodon.org/spec/security/`
- Plume federation documentation (de-facto practice): `https://docs.joinplu.me/federation/`
- GitHub: `https://api.github.com/repos/w3c/activitypub/labels`, `https://api.github.com/repos/w3c/activitypub/issues?labels=Needs%20errata&state=all`, `https://raw.githubusercontent.com/LemmyNet/activitypub-federation-rust/main/README.md`
- docs.rs: `activitypub_federation/0.6.6` (index and `http_signatures` module); root pages of `activitystreams/0.7.0-alpha.25`, `json-ld/0.23.0`, `jsonld/0.31.0`, `sophia_jsonld/0.10.0`
- crates.io API (`https://crates.io/api/v1/crates/<name>`): `activitystreams`, `activitystreams-ext`, `activitystreams-kinds`, `activitypub_federation`, `activitypub_federation_derive`, `activitypub`, `activitypub_types`, `apub-core`, `http-message-signatures`, `http-signature-normalization`, `http-signature-normalization-actix`, `http-signature-normalization-reqwest`, `httpsig`, `httpsig-hyper`, `sfv`, `json-ld`, `json-ld-core`, `json-ld-syntax`, `json-ld-context-processing`, `json-ld-expansion`, `json-ld-compaction`, `jsonld`, `sophia_jsonld`, `webfinger`

Sources I could not fetch:

- `https://www.w3.org/wiki/ActivityPub/Errata`: HTTP 429 and a Cloudflare challenge, then 403. Substitute: the 11 GitHub issues labelled `Needs errata`.
- `https://www.w3.org/wiki/ActivityPub/Primer`: HTTP 429.
- `https://purl.archive.org/miscellany` (the SWICG context document): not fetched. The terms are taken from the report text at `https://swicg.github.io/miscellany/`.
- RFC 9530 (`Content-Digest`), RFC 3230 (`Digest`), XML 1.0: not fetched.
- `https://git.asonix.dog/asonix/activitystreams`: returned a bot challenge, so repository activity was not checked.

Local files read for §9: `presence/src/inbox.rs`, `src/main.rs`, `src/routes/{user,instance,well_known,posts,comments,notes}.rs`, `presence-common/src/activity_pub/{mod,inbox,request,sign}.rs`, `presence-common/Cargo.toml`, `presence-models/src/{inbox,posts,notes,comments,users,blogs,organizations,follows,instance,safe_string,lib}.rs`, `Cargo.lock`.
