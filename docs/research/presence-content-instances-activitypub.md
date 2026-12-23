# Presence content, instances, and ActivityPub actors

Historical reading of the Presence tree at `5bfa5ab8` (21 December 2026). Current `main` is Loco-only at `1c916912`. Application is now a separate publication container in the glossary and ADR 0002; that actor is not on the HTTP surface yet.

Presence stores articles and notes in one `content` table. A blog is the required publication container and the ActivityPub `Group`. An organization is an ActivityPub `Organization` actor that content may attach to. An instance is the Fediverse server: one local host, plus remote hosts learned through federation. The tilde in `/~/blog` is the URL prefix for that Group, not an ActivityPub rule.

This note consolidates a reading of the Presence tree and of the ActivityStreams, ActivityPub, Plume, and Mastodon sources listed below. The DocBook editor in this repository stores pages as XML in BaseX; that store is separate from Presence.

## Revision read

Read on 21 December 2026.

| Source | What it is |
| --- | --- |
| This repository, working tree after the content-table, notes, and organizations changes | Working tree. Last commit: `5bfa5ab8`, “Move to Rocket 0.5.4 on stable Rust and add log entries.” |
| Parent repo `b154f2e29fd9f53fdb17d1f85f3172ca04dabb49` | Workspace that vendors Presence |
| [Activity Vocabulary, W3C Recommendation 23 May 2017](https://www.w3.org/TR/activitystreams-vocabulary/#actor-types) | Actor types `Application`, `Group`, `Organization`, `Person`, `Service` |
| [ActivityPub, W3C Recommendation 23 January 2018](https://www.w3.org/TR/activitypub/#actors) | Actor objects, inbox, outbox |
| [How Plume Federates](https://docs.joinplu.me/federation/) | Official Plume federation mapping. Docs last moved 23 February 2023; current code is the source of Presence behavior where they differ |
| [Distant interactions](https://docs.joinplu.me/en-us/guide/distant-interactions/) | Plume `@` and `~` remote URLs |
| [Mastodon ActivityPub](https://docs.joinmastodon.org/spec/activitypub/) | `type` assumed `Person`; `Application` or `Service` treated as a bot flag; instance actor |
| [Mastodon Account entity](https://docs.joinmastodon.org/entities/Account/) | `bot` from `actor_type` `Application` or `Service`; `group` for a Group actor |

## Content storage

Articles and notes share the SQL table `content`. The Diesel module is still named `posts` and maps to that table with `#[sql_name = "content"]`. A `kind` column is `article` or `note`. Comments stay in `comments`.

Migrations: [`migrations/postgres/2026-12-21-220000_unify_content/up.sql`](../../migrations/postgres/2026-12-21-220000_unify_content/up.sql) renamed `posts` to `content`, copied former `log_entries` rows in as notes, and dropped `log_entries`. [`migrations/postgres/2026-12-21-221000_create_organizations/up.sql`](../../migrations/postgres/2026-12-21-221000_create_organizations/up.sql) added organizations and the `content.organization_id` foreign key.

Schema: [`presence-models/src/schema.rs`](../../presence-models/src/schema.rs). Article model: [`presence-models/src/posts.rs`](../../presence-models/src/posts.rs). Note model: [`presence-models/src/notes.rs`](../../presence-models/src/notes.rs).

| Column | Role |
| --- | --- |
| `id`, `blog_id` | Identity, and the owning blog |
| `kind` | `article` or `note` |
| `slug`, `title`, `subtitle` | Public identity and headings. A note stores its statement in `title` and `source` |
| `source` | Markdown for an article; the statement for a note |
| `content` | HTML rendered from that source |
| `published`, `license`, `creation_date` | Publication state |
| `ap_url` | ActivityPub object URL |
| `cover_id` | Optional cover in `medias` |
| `author_id` | Writing person on a note |
| `url` | Optional outbound link on a note |
| `article_id` | Optional article row that a note points at |
| `organization_id` | Optional organization attached to the row |

Article authors live in `post_authors` (`post_id`, `author_id`). Tags live in `tags` keyed by `post_id`. Comments, likes, reshares, mentions, and timeline rows also key off article ids.

Search indexes published `content` rows, including notes, and stores `kind` on each document ([`presence-models/src/search/searcher.rs`](../../presence-models/src/search/searcher.rs)).

### Articles

Article queries filter `kind = "article"`. Existing `/~/blog/slug` article URLs stay. Articles federate as ActivityPub `Article` objects.

### Notes

Note queries filter `kind = "note"`. The blog log at `/~/blog/log` is the note list. A note permalink is `/~/blog/log/<id>`, and that URL is also the ActivityPub id. Notes federate as standalone `Note` objects: outbound `Create`, `Update`, and `Delete`. Inbox `Create` of a `Note` with `inReplyTo` stays a comment. Inbox `Create` of a `Note` without `inReplyTo` is a note. A linked article is stored on `article_id`; it is not put in `inReplyTo`.

```text
blogs
  └── content
        ├── kind = article
        │     ├── post_authors
        │     ├── tags
        │     └── comments, likes, …
        └── kind = note     (optional article_id → content.id)
```

## Blog

A blog is the publication that owns articles and notes. Every `content` row has a required `blog_id`. The blog page shows latest articles, the log, authors, title, and summary ([`templates/blogs/details.rs.html`](../../templates/blogs/details.rs.html)).

A blog is also an ActivityPub actor. Schema columns include `actor_id`, `fqn`, `ap_url`, `inbox_url`, `outbox_url`, keys, icon, banner, and theme ([`presence-models/src/schema.rs`](../../presence-models/src/schema.rs), [`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)).

Ownership is `blog_authors`: `blog_id`, `author_id`, `is_owner`. Creating a blog attaches it to the local instance and records the creating user as owner ([`src/routes/blogs.rs`](../../src/routes/blogs.rs)). Writing an article or note requires being an author of that blog. One author is individual publishing; several authors are a group.

A user is an account. A blog is a publication. One user can author several blogs; one blog can have several authors.

## Organization

An organization is a local ActivityPub `Organization` actor on the same instance. Tables: `organizations`, `organization_members`, `organization_domains` ([`presence-models/src/organizations.rs`](../../presence-models/src/organizations.rs)).

The actor id uses prefix `/o/`, for example `https://example.com/o/acme`. Members may set `organization_id` when they publish an article or note on a blog. The blog remains required.

An aliased hostname in `organization_domains` is an HTML view. Incoming `Host` that matches that hostname shows only that organization's content. The instance domain continues to show instance content, including organization-associated rows. ActivityPub ids, WebFinger, and actor documents stay on the instance domain (`BASE_URL` / `instances.public_domain`). The organization domain is not a second federation host.

## Instance

In Fediverse usage, an instance is a server on a domain that speaks ActivityPub. ActivityPub itself talks about servers, actors, inboxes, and outboxes ([ActivityPub §4](https://www.w3.org/TR/activitypub/#actors)). The `instances` table is that idea stored locally.

### Local instance

One running process has one local instance: `local = true`. `prs instance new` writes that row and creates the local actor user `__instance__` with role `Instance` ([`presence-cli/src/instance.rs`](../../presence-cli/src/instance.rs), [`presence-models/src/instance.rs`](../../presence-models/src/instance.rs)).

The local row holds `public_domain`, display name, registration flag, descriptions, and default license. The homepage is that instance, unless `Host` matches an organization domain ([`src/routes/instance.rs`](../../src/routes/instance.rs)). Nodeinfo advertises `"protocols": ["activitypub"]`.

Login succeeds only for users whose `instance_id` is the local instance ([`presence-models/src/users.rs`](../../presence-models/src/users.rs)). Admin and moderator roles apply to this server.

### Remote instances

Extra `instances` rows are remote servers, `local = false`. They appear when federation first needs them. Fetching a remote user or blog takes the host from the ActivityPub ID, looks up `public_domain`, and inserts a remote row if that domain is new ([`presence-models/src/users.rs`](../../presence-models/src/users.rs), [`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)). For a newly seen remote instance, Presence stores the domain as both `public_domain` and `name`, and leaves descriptions and license empty.

Those rows exist so this server can remember other servers it talks to:

- Remote `users` and `blogs` need an `instance_id`.
- Remote names become `alice@other.example` and `blog@other.example` from that domain.
- Local checks compare `instance_id` with the local instance.
- Moderators list known instances and block a remote one ([`templates/instance/list.rs.html`](../../templates/instance/list.rs.html)). Blocking drops activities whose actor URL starts with `https://{domain}/` ([`presence-models/src/instance.rs`](../../presence-models/src/instance.rs)).

Incoming inbox traffic is verified against a `User` actor, then handled as ActivityPub activities ([`src/inbox.rs`](../../src/inbox.rs)). Federation is ActivityPub, including other Presence or Plume instances and other implementations.

### How instance, user, blog, organization, and content relate

Articles and notes have `blog_id`, not `instance_id`. Organization attachment is optional `organization_id`. The path is:

```text
instance
  ├── users            accounts on this host, or cached remote accounts
  ├── blogs            publications on this host, or cached remote publications
  │     └── content    articles and notes
  └── organizations    local Organization actors
        └── content.organization_id
```

Local FQNs are the bare name. Remote FQNs are `name@domain` ([`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs), [`presence-models/src/users.rs`](../../presence-models/src/users.rs)).

The **Local feed** timeline query is `local`: original articles whose blog is local. The **Federated feed** is `all`: every original article this instance knows ([`migrations/postgres/2019-06-24-101212_use_timelines_for_feed/up.sql`](../../migrations/postgres/2019-06-24-101212_use_timelines_for_feed/up.sql), [`presence-models/src/timeline/query.rs`](../../presence-models/src/timeline/query.rs)).

The instance is the server and federation boundary. Users are accounts on that server. Blogs are publications hosted by that server. Content belongs to a blog, and through the blog to an instance. An organization is an optional association on that content.

## Tilde URLs

ActivityPub actor IDs are URLs. Each program chooses its path layout. Mastodon uses `/@user`. WriteFreely blogs federate as `@blog@instance`. Presence uses `~` as its prefix for blogs and `o` for organizations.

| Kind | Path prefix | Example actor ID | Display |
| --- | --- | --- | --- |
| Person | `/@/` | `https://example.com/@/alice` | `alice` or `alice@other.example` |
| Blog | `/~/` | `https://example.com/~/Notes` | `~Notes` or `~Notes@other.example` |
| Organization | `/o/` | `https://example.com/o/acme` | organization title |

`USER_PREFIX` is `"@"` ([`presence-models/src/users.rs`](../../presence-models/src/users.rs)). `BLOG_PREFIX` is `"~"` ([`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)). Blog pages print `~` plus the FQN ([`templates/blogs/details.rs.html`](../../templates/blogs/details.rs.html)).

Plume’s distant-interaction docs use `https://your.instance/@/name@other.instance` for a person and `https://your.instance/~/name@other.instance` for a blog ([Distant interactions](https://docs.joinplu.me/en-us/guide/distant-interactions/)). Those are local viewing URLs that tell this server to fetch the remote actor. The remote actor ID stays on the other host.

WebFinger does not use `~`. A person is `acct:alice@example.com`. A blog WebFinger subject is also `acct:BlogName@example.com`; the ActivityPub self link points at the `/~/…` URL ([`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)). The `webfinger` crate can resolve a `group:` prefix ([`src/routes/well_known.rs`](../../src/routes/well_known.rs)).

The older web used `~user` for personal home pages. That is a hosting convention. In this codebase, `~` means the actor is a blog.

## ActivityPub Group, and how Presence implements it

ActivityStreams actor types are Object types that can perform activities. `Group` “Represents a formal or informal collective of Actors.” The spec example is “Big Beards of Austin” ([Activity Vocabulary §3.2](https://www.w3.org/TR/activitystreams-vocabulary/#actor-types)).

ActivityPub actors are generally one of those actor types. An actor object MUST have `inbox` and `outbox`. Actors MAY represent a person, a piece of software, or a bot ([ActivityPub §4](https://www.w3.org/TR/activitypub/#actors)). The protocol does not define Group membership, join flow, or follow semantics.

Plume maps `Person` to users and `Group` to blogs ([How Plume Federates](https://docs.joinplu.me/federation/)). Presence still does that. Requesting `/~/name` with an ActivityPub `Accept` header returns the blog as a `CustomGroup` ([`src/routes/blogs.rs`](../../src/routes/blogs.rs)). `Blog::to_activity` builds `ApActor<Group>` with `preferredUsername`, name, inbox, outbox, summary, Markdown source, icon, banner, and public key ([`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)). The unit test expects `"type": "Group"` and `"inbox": "https://plu.me/~/BlogName/inbox"`.

Federated articles list human authors and the blog in `attributedTo`. Incoming articles resolve those URLs to users and a blog; an article with no blog is rejected ([`presence-models/src/posts.rs`](../../presence-models/src/posts.rs), [How Plume Federates](https://docs.joinplu.me/federation/)).

Remote blogs are fetched as `CustomGroup` and stored in `blogs` with the remote `instance_id`.

### Group behavior that is advertised or documented, and current code

| Surface | What exists now |
| --- | --- |
| Actor document | Blog is a `Group` with id, keys, inbox URL, outbox URL |
| Outbox | `/~/name/outbox` is mounted. `get_activities` returns an empty list. The comment says the outbox does not do anything yet ([`presence-models/src/blogs.rs`](../../presence-models/src/blogs.rs)) |
| Inbox | Actor JSON advertises `/~/BlogName/inbox`. There is no blog inbox route. Person inboxes are `/@/name/inbox`. The instance shared inbox is `/inbox` ([`src/routes/user.rs`](../../src/routes/user.rs), [`src/routes/instance.rs`](../../src/routes/instance.rs), [`src/main.rs`](../../src/main.rs)) |
| Follow | Inbox handles `Follow` only for `User` ([`presence-models/src/inbox.rs`](../../presence-models/src/inbox.rs)). Plume’s federation docs say a blog Follow is accepted and otherwise unimplemented ([How Plume Federates](https://docs.joinplu.me/federation/)) |
| Membership | Local authors are `blog_authors` rows. Fetching a remote blog stores the blog; it does not rebuild `blog_authors` from the remote Group |

A Presence blog is a `Group` actor: named collective, ID, keys, articles and notes attributed to it. Followers collections, a populated outbox, and blog inbox delivery are still thin.

## Group, Organization, Application, Service

ActivityPub uses the same actor machinery for every actor type. The `type` field is the label.

| Type | Spec note | Typical Fediverse use | Presence |
| --- | --- | --- | --- |
| `Person` | Represents an individual person | Human accounts | Users, including `__instance__` |
| `Group` | Formal or informal collective of Actors | Community, channel, blog | Blogs |
| `Organization` | Represents an organization | Institution | Local organizations at `/o/<name>` |
| `Application` | Describes a software application | Server or software actor; Mastodon treats this type as a bot flag | Unused |
| `Service` | Represents a service of any kind | Bots and automated feeds; Mastodon treats this type as a bot flag | Unused |

Sources: [Activity Vocabulary §3.2](https://www.w3.org/TR/activitystreams-vocabulary/#actor-types); [Mastodon ActivityPub](https://docs.joinmastodon.org/spec/activitypub/) (`type` assumed `Person`; `Application` or `Service` interpreted as a bot flag); [Mastodon Account](https://docs.joinmastodon.org/entities/Account/) (`bot` from those actor types; `group` when the account represents a Group actor). Mastodon also documents an instance actor at `/actor` that sends `Flag` activities.

`Group` is about a collective of actors. In Presence that collective is the people who author a blog. `Organization` is a separate actor for an institution. Members belong through `organization_members`. Content may attach through `organization_id`. The spec does not give Organization a different inbox or follow model.

`Application` and `Service` are role labels on ordinary actors. Mastodon assumes `Person` unless the type is `Application` or `Service`, in which case it sets the bot flag. Mastodon’s instance actor is a separate system identity used for reports.

Presence publishes three actor types. `User::to_activity` always emits `Person`, including for `__instance__` ([`presence-models/src/users.rs`](../../presence-models/src/users.rs)). Incoming users parse as `CustomPerson`. Incoming blogs parse as `CustomGroup` ([`presence-common/src/activity_pub/mod.rs`](../../presence-common/src/activity_pub/mod.rs)). Organizations emit `Organization` ([`presence-models/src/organizations.rs`](../../presence-models/src/organizations.rs)). `Application` and `Service` are not implemented.

```text
Person         → users, including the __instance__ signing account
Group          → blogs
Organization   → organizations
Application, Service → not implemented
```
