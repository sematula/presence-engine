# Loco mid-term integration

Historical plan, saved 21 December 2026. Presence now boots as Loco 1.4 and Rocket is gone (`1c916912`). Diesel stayed. SeaORM, inherited HTML, login, and OIDC from this checklist were not this increment. The investigation below is the original mid-term plan.

Bring Loco into Presence as a mid-term application framework, after the short-term [Rocket 0.5.4 bump](plume-rocket-0.5-activitypub.md). Loco is Axum 0.8 with pre-wired application pieces: sessions, mail, jobs, storage, cache, JWT, and optional OAuth/OIDC sign-in. That kit is what mid-term Presence can use while it iterates from the inherited Plume tree toward a larger content-publication platform.

Work in this repository. Short-term, that tree stays on Rocket so the running application remains stable. Mid-term integration means Presence boots as a Loco app: `Hooks`, `AppContext`, YAML config, and an Axum router. Loco and Axum are compatible. Loco’s HTTP layer is Axum; an existing Axum router can be mounted from `Hooks::after_routes`.

Target `loco-rs` **1.4.0**, crates.io `max_stable_version` on 21 December 2026, published 2026-11-30, `rust_version` 1.94. Loco 1.4.0 depends on Axum `^0.8.1`. The fedblog API (a separate repository) already uses Axum 0.8 and can move onto the same router later.

Yugabyte YSQL stays the SQL store. Local Compose already runs `yugabytedb/yugabyte:2026.1.3.3-b3` and points `DATABASE_URL` at port 5433.

## Sequence

1. **Short-term.** Rocket 0.5.4 on the current Presence process, for compiler, HTTP, and patch-line stability. See [plume-rocket-0.5-activitypub.md](plume-rocket-0.5-activitypub.md).
2. **Mid-term.** Loco as the application framework around Presence’s publishing, federation, and later platform features.
3. **Later platform work.** Multi-site domains, payments and subscriptions, AI agents, and full HA. Loco supplies some of the plumbing for those features. The product behavior, federation, search, and HA topology remain Presence work.

ActivityPub replacement can land on either Rocket 0.5 or Loco. `activitypub_federation` ships Axum and Actix adapters. Stable `0.6.6` depends on Axum `^0.7.5`; Loco 1.4.0 tracks Axum 0.8. A Loco integration should pin a federation crate that matches the Axum version Loco actually compiles, or wrap the receive path on Loco’s router.

## What Loco adds

Loco 1.4.0 default features are `auth`, `cli`, `with-db`, `cache_inmem`, `worker`, `db-sqlite`, `db-postgres`, `compression`, `generators`, and `mailer`. Optional features cover sessions, OAuth/OIDC, Redis, cloud storage, notifications, and row-level multi-tenancy.

| Presence need | What Loco already ships | What Presence still owns |
| --- | --- | --- |
| HTTP | Axum 0.8 router, Tower middleware, graceful shutdown, health routes | Remount inherited URL paths, HTML and ActivityPub `Accept` negotiation |
| Registration and login | Generated register, login, verify, forgot, reset, magic link, current user | Instance `open_registrations`, email blocklist, LDAP bind, admin and moderator roles, ActivityPub actors |
| Browser session | Optional `auth_session`: signed or encrypted cookies; `database` or `redis` store; remember-me; sign out everywhere | Map onto current private `user_id` cookie behavior during cutover |
| OIDC / social login | Optional `auth_oauth`: GitHub and Google presets, generic OAuth2/OIDC providers, PKCE, `Identity` | Upsert local users and actors; keep Presence’s Mastodon-style `/api/oauth2` token grant as a separate protocol |
| Mail | Lettre 0.11, Tera mail templates, delivery through the job queue | Existing password-reset and signup mail content |
| Jobs | Durable queue on Postgres, SQLite, or Redis; worker process split | Federation delivery, remote fetch, search indexing, media processing |
| Scheduler | Cron or English schedules; `cargo loco scheduler` or `start --all` | Which Presence tasks run on that schedule |
| Files | Local, memory, S3, Azure Blob, GCS | Media URL layout and current optional S3 path |
| Cache | In-process by default; Redis optional | Shared cache choice for more than one app process |
| API tokens | `ApiToken` extractor | Current app/token/scopes tables and JSON API |
| Multi-site | Optional SeaORM `in_tenant` filters | Host-to-site mapping, membership, roles. Helpers do not provide membership or subscriptions |
| Payments | Stripe `timestamped` webhook signature check | Checkout, customers, subscriptions |
| Ops | `cargo loco` CLI, YAML config, request tests, `/_health` `/_ping` `/_readiness` | Rockcraft image, Compose, Yugabyte topology |

Presence already implements several of those jobs in Plume form: password and email signup, password reset, private cookies, CSRF, SMTP, optional LDAP, optional S3, API tokens, and an admin UI. Loco replaces those implementations with its own and also brings SeaORM, Tera, and its config model.

## OIDC

OIDC sign-in is optional Loco batteries. `auth_oauth` is off by default. The Loco how-to covers GitHub, Google, or any OAuth2/OpenID Connect provider. `cargo loco generate oauth <provider>` writes the controller, YAML, and feature flag. The flow sets an encrypted state cookie, redirects with PKCE, exchanges the code, fetches the profile, and calls `OAuthHandler::on_sign_in` with a normalized `Identity`.

Google and generic providers request `openid email profile`. A generic provider needs `authorize_url`, `token_url`, and `userinfo_url`. Presence still maps `(provider, uid)` onto a local user, and links by email only when `email_verified` is true.

The 1.4.0 provider code reads `access_token` from the token response and then loads userinfo over HTTP. Discovery documents, JWKS, and ID-token verification sit outside that path. Callback URLs use one public origin: `auth.oauth.base_url`, or `server.host`. Multi-domain Presence will need an explicit callback origin per site, or one auth host.

Presence’s inherited `/api/oauth2` route issued a client token from username and password. That HTTP module is gone with Rocket; the `presence-api` crate remains.

## Integration shape

Treat this as an application move, not a crate dropped beside Rocket.

1. **Boot a Loco app** that reads Presence’s current environment: listen port 7878, `DATABASE_URL` on Yugabyte YSQL, media and search paths, mail, LDAP, S3, `BASE_URL`. Production Loco requires one `HOST` public URL. Keep `BASE_URL` as the federation host until multi-site routing exists.
2. **Database.** Loco’s `with-db` feature is SeaORM 2 on sqlx 0.9. Diesel does not appear in Loco’s manifests. Mid-term Presence either moves models and migrations onto SeaORM, or keeps Diesel behind application state on `AppContext` and forgoes Loco’s model generators. Pick one path before rewriting handlers. Point sqlx at YSQL through the Postgres driver. Diesel’s current `pq-sys` path and Loco’s sqlx path are both Postgres-wire clients; Yugabyte’s Rust smart driver remains unavailable to Diesel.
3. **HTTP.** Convert Rocket routes, request guards, CSRF, i18n, and responders to Axum handlers. Keep public URL shapes (`/@/user/`, `/~/blog/`, inbox, WebFinger, NodeInfo). `activitypub_federation` can mount on that router once the Axum versions match.
4. **Views.** Loco’s built-in engine is Tera. Ructe can implement `ViewRenderer` if Presence keeps compiled templates. Choose Tera or a Ructe `ViewRenderer` before rewriting HTML routes.
5. **Auth cutover.** Keep password, email signup, LDAP, and private-cookie login working, then add `auth_session` and `auth_oauth`. Use the database session store when more than one app process must share login state.
6. **Jobs.** Move federation `broadcast`, remote fetch, mail, and search updates onto Loco workers. Yugabyte documents `FOR UPDATE SKIP LOCKED` for queue consumers, and documents that `SKIP LOCKED` is unsupported under Serializable isolation. Run the queue on an isolation and concurrency mode that supports `SKIP LOCKED`. Advisory locks, which Loco’s database session store uses at startup, are available and enabled by default on Yugabyte v2025.1 and later; local Compose is 2026.1.3.3. Confirm Loco’s Postgres queue and session migrations against YSQL before relying on them.
7. **Process split.** For more than one instance, set `DB_AUTO_MIGRATE=false`, use shared session/cache/queue stores, and run worker and scheduler as separate processes. Default in-memory cache and Turbo broadcasts stay inside one process.
8. **Verify.** Existing login, CSRF form, inbox, JSON API, and ActivityPub negotiation, then Loco health routes, a queued mail send, and an OIDC login against a test provider.

## Out of scope for the Rocket bump

The Rocket 0.5.4 slice does not start this integration. Loco 1.4.0 needs rustc 1.94 and SeaORM’s stack; that is a later toolchain and dependency move. This mid-term plan also leaves full HA unfinished: Yugabyte can replicate SQL, while the app process, Tantivy writer, media volume, and federation delivery still need shared stores and replica-safe workers.

## Implementation checklist

- [ ] Finish and verify the Rocket 0.5.4 bump
- [ ] Boot Presence as a Loco 1.4.0 app on Yugabyte YSQL, with current listen port, media, search, and mail settings
- [ ] Choose SeaORM migration or Diesel-on-`AppContext`, then remount Presence routes on Loco’s Axum router
- [ ] Keep inherited public URLs, HTML, and ActivityPub negotiation working
- [ ] Cut sessions, CSRF, mail, and registration onto Loco equivalents while preserving LDAP and instance registration policy
- [ ] Enable `auth_oauth` and map `Identity` onto local users; keep `/api/oauth2` as the client-token grant
- [ ] Move federation delivery, mail, and search updates onto a durable queue that YSQL can run
- [ ] Verify health routes, login, inbox, JSON API, queued mail, and a test OIDC provider
