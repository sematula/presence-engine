## Presence Engine

Presence Engine is standalone ActivityPub infrastructure, forked from Plume. It is independent of any participating application, including fedblog (`sematula/fedblog`, first deployed as seanmatula.com), which is developed alongside it in the parent repository `sematula/dev-seanmatula.com`. Read `docs/architecture-direction.md` before making design decisions; it is intent, not a spec. Then read the focused note that matches the change: `docs/persistence.md`, `docs/authorization.md`, `docs/representation-and-projection.md`, or `docs/interop-profile.md`.

Issues, research, ADRs, and the glossary live in this repository, not the parent. Project skills for this workspace live in the parent `.agents/skills/` tree.

## Agent skills

### Issue tracker

Issues live as GitHub issues on `sematula/presence-engine`. Pass `-R sematula/presence-engine` to `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one root `GLOSSARY.md` and `docs/adr/`. See `docs/agents/domain.md`.

### Semantic architecture

When this repository is opened on its own, load the parent skill that matches the change: `../.agents/skills/semantic-modeling`, `activitypub-conformance`, `application-boundary-review`, `representation-and-projection`, or `semantic-authorization`. Skip them for routine work with no semantic, federation, persistence-boundary, representation, or authorization consequence.

### Research

Research notes go in `docs/research/`, one Markdown file per question, citing primary sources.

### Release maturity

Presence Engine is alpha. Load the parent skill `../.agents/skills/release-maturity` before changing version numbers, tags, GitHub Releases, changelogs, README maturity text, `SECURITY.md` supported versions, or crates.io publish flags, and before judging whether Presence is ready to leave alpha, beta, or RC. Policy: `../docs/release-maturity.md`.

### Commits

Commit and push here first. The parent repository then records the new submodule commit in its own commit. Never edit the parent's files from a Presence task.

<!-- postman-note-start -->
## Postman

This repository keeps its API work as Postman files under `postman/`: specs, collections, environments, flows and mocks, beside the code, reviewable in Git and runnable in CI. Build on them instead of ad-hoc requests or one-off scripts, so tests, mocks and docs stay reusable and nobody redoes the work next session.

For API work, look at the project first, then load the `postman:` skill that fits before writing code. `postman:api-engineer` is the entry point when no narrower one fits. Pure questions and one-line edits don't need one. If another workflow skill (planning, TDD, debugging) also applies, load it first, then the Postman skill.
<!-- postman-note-end -->
