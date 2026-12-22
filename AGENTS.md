## Presence Engine

Presence Engine is standalone ActivityPub infrastructure, forked from Plume. It is independent of any consuming application, including fedblog (`sematula/fedblog`, first deployed as seanmatula.com), which is developed alongside it in the parent repository `sematula/dev-seanmatula.com`. Read `docs/architecture-direction.md` before making design decisions; it is intent, not a spec.

Everything about Presence Engine lives in this repository, not the parent: issues, research, ADRs, glossary and agent config.

## Agent skills

### Issue tracker

Issues live as GitHub issues on `sematula/presence`. Pass `-R sematula/presence` to `gh`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one root `GLOSSARY.md` and `docs/adr/`. See `docs/agents/domain.md`.

### Research

Research notes go in `docs/research/`, one Markdown file per question, citing primary sources.

### Commits

Commit and push here first. The parent repository then records the new submodule commit in its own commit. Never edit the parent's files from a Presence task.
