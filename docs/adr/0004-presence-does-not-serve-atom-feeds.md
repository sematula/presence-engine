---
status: accepted
---

# Presence does not serve Atom feeds

Presence Engine is ActivityPub infrastructure. Person and Blog Atom feeds, the `atom_syndication` crate, WebFinger `application/atom+xml` links, and HTML Atom advertisements are inherited Plume public-blog syndication. Consuming applications receive articles and notes over ActivityPub. Considered and rejected: keeping Atom as a Presence HTTP surface beside outboxes. HTTP handlers and the feed crate are already gone with Rocket removal. Remaining leftovers are WebFinger Atom links and template Atom advertisements; inventory is in [the inherited Plume surface note](../research/plume-inherited-surface.md). Removal is tracked in [#10](https://github.com/sematula/presence-engine/issues/10). Other inherited Plume features stay provisional until separately decided.
