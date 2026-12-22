---
status: accepted
---

# Presence Engine is independent of its consuming applications

Presence Engine is standalone ActivityPub infrastructure. Applications such as fedblog (first deployed as seanmatula.com) live in their own repositories and consume it through ActivityPub, never through its database or application-specific code inside the engine. The parent development repository includes this repository and fedblog as submodules for convenience, but this repository carries its own planning artifacts (glossary, research, ADRs, issues) and does not depend on that parent. Considered and rejected: keeping Presence planning in the parent or consumer repo, which would tie the engine's direction to one consumer and contradict [the architectural direction](../architecture-direction.md).
