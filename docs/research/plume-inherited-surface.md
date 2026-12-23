# Inherited Plume surface after the Loco remount

Presence no longer serves Atom feeds. After Rocket removal, the Atom handlers and the `atom_syndication` crate are gone, while WebFinger links and template advertisements remain.

This note records what the tree currently contains. Atom removal is the accepted design decision; see [ADR 0004](../adr/0004-presence-does-not-serve-atom-feeds.md). Every other prune candidate below is **provisional**. None of those candidates is accepted, ticketed, or scheduled by this note.

## Revision read

Read on 23 December 2026.

| Source | What it is |
| --- | --- |
| This repository, committed `main` `1c916912` | “Remove Rocket and serve Presence as Loco only.” Atom handlers are gone with the Rocket routes |
| [`docs/architecture-direction.md`](../architecture-direction.md) | Presence is standalone ActivityPub infrastructure. Integrated blog frontend belongs to consuming applications |
| [`docs/adr/0001-presence-engine-is-independent-of-consuming-applications.md`](../adr/0001-presence-engine-is-independent-of-consuming-applications.md) | Consumers use ActivityPub, never Presence internals |
| fedblog [`AGENTS.md`](https://github.com/sematula/fedblog/blob/main/AGENTS.md) and [`docs/architecture-direction.md`](https://github.com/sematula/fedblog/blob/main/docs/architecture-direction.md) | Reference consumer. Ingest is ActivityPub with HTML in `content` |
| fedblog working tree, `Cargo.toml` | Workspace members `crates/api` and `crates/editor` only |

## Short answer

1. **Atom.** Committed `main` no longer mounts Atom routes and no longer declares `atom_syndication`. Templates still link `atom.xml`, and WebFinger still advertises `feed.atom`.
2. **Live HTTP.** Loco health routes plus ActivityPub actors, objects, inboxes, outboxes, WebFinger, NodeInfo, and host-meta. Actor and object GETs without an ActivityPub `Accept` return ActivityPub. HTML `Accept` returns 406. `GET /login` returns 404.
3. **fedblog.** The reference consumer has no RSS or Atom implementation and does not fetch Presence feeds. Its documented ingest path is ActivityPub.
4. **Other inherited Plume pieces.** Templates, SCSS, WASM, gettext, CLI, models, search, mail, and several discovery leftovers remain in the tree. Whether to prune them is provisional.

## Atom feeds

### Current tree

`src/routes/` is absent. `src/loco_routes.rs` mounts no `atom.xml` or `feed.atom` path. No `.rs` file imports `atom_syndication`. The crate is gone from `Cargo.toml` and `Cargo.lock`.

### Advertisements that remain

Person and Blog WebFinger documents still emit an `updates-from` link with `application/atom+xml` and path `feed.atom`:

- [`presence-models/src/users.rs`](../../presence-models/src/users.rs) `User::webfinger`
- [`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs) `Blog::webfinger`

HTML templates still advertise a different path, `atom.xml`, and still call the removed `atom_feed` handlers:

- [`templates/users/details.rs.html`](../../templates/users/details.rs.html)
- [`templates/blogs/details.rs.html`](../../templates/blogs/details.rs.html)

`feed.atom` and `atom.xml` already disagreed in the inherited Plume URLs. Neither path is an ActivityPub requirement.

### Distinct leftover: OStatus vocabulary

[`presence-common/src/activity_pub/mod.rs`](../../presence-common/src/activity_pub/mod.rs) still maps `ostatus:atomUri` and `ostatus:inReplyToAtomUri` in the JSON-LD context. That mapping is inbound ActivityPub vocabulary. It is not the Atom feed server. ADR 0004 covers serving feeds. Whether to keep the OStatus context terms is a separate, provisional question.

Person WebFinger also still advertises an OStatus subscribe template at `/remote_interact`. The current tree has no `/remote_interact` route.

## Live HTTP

[`src/app.rs`](../../src/app.rs) boots Loco and merges [`src/loco_routes.rs`](../../src/loco_routes.rs). Mounted paths:

| Path | Role |
| --- | --- |
| `/_ping`, `/_health`, `/_readiness` | Loco health |
| `GET /@/{name}` and `/@/{name}/`, plus `/outbox` and `/followers` with the same slash pair | Person actor, outbox, followers |
| `POST /@/{name}/inbox` and `/inbox`, each with a trailing-slash variant | Person inbox and shared inbox |
| `GET /~/{name}` and `/~/{name}/`, plus `/outbox` with the same slash pair | Blog actor and outbox |
| `GET /~/{blog}/{slug}` and `/~/{blog}/{slug}/` | Published article object |
| `GET /~/{blog}/log/{id}` and the trailing-slash variant | Note object |
| `GET /~/{blog}/{slug}/comment/{id}` and the trailing-slash variant | Comment object |
| `GET /o/{name}` and `/o/{name}/` | Organization actor |
| `GET /a/{name}` and `/a/{name}/` | Application actor |
| `GET /.well-known/webfinger` | WebFinger |
| `GET /.well-known/nodeinfo`, `/nodeinfo/{version}` | NodeInfo |
| `GET /.well-known/host-meta` | host-meta |

[`tests/loco_routes.rs`](../../tests/loco_routes.rs) asserts `GET /login` is 404. No Rust source mounts static files. `build.rs` still writes compiled CSS, icons, images, and the WASM frontend into `static/`.

NodeInfo still reports `localPosts`, `localComments`, and `openRegistrations` ([`src/loco_routes.rs`](../../src/loco_routes.rs)).

## Reference consumer

fedblog consumes Presence over ActivityPub. Its architecture direction stores ingested objects as XML and treats HTML in ActivityStreams `content` as the near-term wire representation. A search of the fedblog tree for Atom or RSS feed implementation found none. The public site crate is not in the fedblog workspace yet. Presence Atom is unused by that consumer.

## Inherited pieces still in the tree

These observations are inventory. Proposed removal of any row other than Atom is provisional.

### Build and frontend

| Piece | Evidence |
| --- | --- |
| Ructe templates | 57 files under `templates/`. `build.rs` still calls `compile_templates("templates")`. Templates still `@use crate::routes::*` and Rocket `uri!` |
| SCSS themes | `assets/themes/`. `build.rs` compiles them with rsass |
| WASM editor | `presence-front/`. Rockcraft and `script/dev.sh wasm` still build it. `build.rs` copies `presence-front/pkg` into `static/` |
| Gettext | `src/lib.rs` still runs `init_i18n!` and `compile_i18n!`. Catalogs live in `po/presence/` and `po/presence-front/` |
| Plume static branding | `assets/icons/`, `assets/images/`, theme fonts |

### HTTP that the current tree no longer serves

Rocket modules for session, users, blogs, articles, notes, comments, likes, reshares, search, tags, timelines, media, notifications, organizations HTML, instance homepage/about/privacy/admin, email signup, static files, and `/api` are gone. Templates and models for the same features remain.

### Runtime still started

[`src/lib.rs`](../../src/lib.rs) still opens Tantivy, starts `SearchActor`, and initializes the mailer. The current tree has no search route and no password-reset or signup route. `prs` still exposes `search` and `timeline`.

### Models, schema, and CLI still present

Comments, likes, reshares, follows, notifications, tags, media, timelines, signups, password-reset requests, email signups, LDAP login, API tokens, apps, themes, and custom CSS remain in `presence-models` and migrations. `prs` still manages instance, users, organizations, search, timelines, and lists.

Inbox processing can still create likes, comments, follows, and notifications. Those paths are protocol and persistence leftovers, distinct from the unserved HTML forms.

### Declared crates with no current HTTP caller

| Crate | Where declared | Current use |
| --- | --- | --- |
| `presence-api` | root and `presence-models` | Crate remains; `src/api/` is gone |

`atom_syndication`, `multipart`, and `validator` left the Presence manifests with Rocket removal.

Markdown-to-HTML through the Plume `pulldown-cmark` fork, syntect, and ammonia still runs in models when content is stored or federated. That path is the ActivityStreams `content` renderer, not the HTML site.

## Provisional prune candidates

The following are candidates only. They are not decisions.

- Ructe templates, rsass themes, WASM frontend, and gettext UI catalogs, if Presence keeps no inherited HTML
- Login, registration, password reset, LDAP bind, admin HTML, and CSRF pages
- Search UI, tag pages, timelines homepage, media gallery, notifications UI
- OStatus `remote_interact` advertisement
- Plume `/api` crate and token tables, if no client API is kept
- Organization aliased-host HTML views
- Process start of Tantivy and SMTP, if no remaining caller needs them
- NodeInfo blog-oriented usage fields
- Schema and models that exist only for the unserved HTML app

Keep unless a later decision says otherwise: WebFinger, NodeInfo, host-meta, inboxes, outboxes, actor documents, article/note/comment object GETs, Markdown-to-HTML for federated `content`, and media storage if objects still attach files.

## Accepted decision

Presence does not serve Atom feeds. HTTP handlers and the feed crate are already gone. Remaining removal covers WebFinger Atom links and template Atom advertisements. Tracking issue: [#10](https://github.com/sematula/presence-engine/issues/10).
