# HTTP and app frameworks for Presence

Presence starts from Plume and then iterates toward a publishing application with AI agents, high availability, multiple domains, payments, and registration. That later work sits on an HTTP or app framework. This note records what the maintained Rust frameworks ship as of 21 December 2026, from crates.io, first-party docs, and first-party source. It does not recommend adopting a framework.

The working tree is this repository.

Plume 0.7.2 is a Rocket 0.4 process with Diesel 1.4, Ructe HTML, a Tantivy index, and Riker actors, as recorded in [plume-0.7.2-stack.md](plume-0.7.2-stack.md). The earlier Loco stack note [loco-rs-async-api-crates.md](loco-rs-async-api-crates.md) is `loco-rs` 1.3.1 on 24 November 2026. This fetch is `loco-rs` **1.4.0**.

## Revision read

Fetched on 21 December 2026. crates.io HTTP `Date` was `Mon, 21 Dec 2026 09:33:26 GMT`. Live Rocket, Loco, Actix, Salvo, and docs.rs pages returned HTTP dates of 20 or 21 December 2026.

| Source | What it is |
| --- | --- |
| crates.io API `https://crates.io/api/v1/crates/<name>` | `max_version`, `max_stable_version`, `updated_at`, version `created_at`, `rust_version`, `license` |
| crates.io version JSON and dependency lists for `loco-rs` 1.4.0, `axum` 0.8.9, `rocket` 0.5.4 and 0.6.0-rc.1, `actix-web` 4.24.2, `activitypub_federation` 0.6.6 and 0.7.0-beta.14, `async-stripe` 0.41.0 and 1.0.0-rc.10 | Feature tables and dependency requirements |
| GitHub repository API | `pushed_at`, default branch, `archived` |
| Rocket 0.5 and 0.6-rc programming guides, rocket.rs homepage, API docs | HTTP framework, Tokio, private cookies, fairings, deploying |
| Loco live site and docs at `https://loco.rs/docs/`, plus `master` markdown under `website/src/content/docs/docs/` and `Cargo.toml` / `src/app.rs` / `src/boot.rs` | Rails-like framework. Live docs badge **v1.4.0** |
| Axum 0.8.9 docs.rs, `axum::serve`, `Serve::with_graceful_shutdown`, extractors, WebSockets | Routing library on Tokio / Tower |
| Actix Web 4.24.2 docs.rs `HttpServer`, `guard::Host`; actix.rs; `actix-session` 0.12.2 | HTTP framework |
| `activitypub_federation` docs.rs 0.6.6 and 0.7.0-beta.14; GitHub `Cargo.toml` at `master` | Axum and Actix adapters |
| `async-stripe` README and docs.rs webhook helper; crates.io `stripe-rust` | Stripe HTTP clients |
| Poem, Salvo, Pavex, Warp, ntex crates.io and first-party READMEs | Other maintained HTTP crates |
| Ructe 0.18.2 docs.rs and GitHub `examples/` | Compile-time templates; current examples include Axum and Actix |

Loco GitHub tags listed in this fetch stop at `v1.3.1`. Tag `v1.4.0` returned 404. `master` HEAD `40833bf130248100e069ba17a26f7381ed08ac24` (2026-12-02) has root `Cargo.toml` package version `1.4.0`. crates.io `loco-rs` 1.4.0 was published 2026-11-30. GitHub `pushed_at` for `loco-rs/loco` is 2026-12-20T19:51:57Z.

## crates.io snapshot

| Crate | `max_version` | `max_stable_version` | `updated_at` | Newest publish | `rust_version` | License |
| --- | --- | --- | --- | --- | --- | --- |
| `rocket` | `0.6.0-rc.1` | `0.5.4` | 2026-11-21T17:28:49Z | 0.5.4 on 2026-11-19; 0.6.0-rc.1 on 2026-11-21 | 0.5.4: 1.89; 0.6.0-rc.1: 1.95 | MIT OR Apache-2.0 |
| `loco-rs` | `1.4.0` | `1.4.0` | 2026-11-30T06:29:40Z | 2026-11-30 | 1.94 | Apache-2.0 |
| `loco` | `1.4.0` | `1.4.0` | 2026-11-30T06:30:26Z | 2026-11-30 | 1.94 | Apache-2.0 |
| `axum` | `0.8.9` | `0.8.9` | 2026-04-14T07:55:20Z | 2026-04-14 | 1.80 | MIT |
| `actix-web` | `4.24.2` | `4.24.2` | 2026-12-18T01:01:35Z | 2026-12-18 | 1.89 | MIT OR Apache-2.0 |
| `tower` | `0.5.3` | `0.5.3` | 2026-01-12T18:43:05Z | 2026-01-12 | 1.64.0 | MIT |
| `tower-http` | `0.7.1` | `0.7.1` | 2026-08-31T14:49:25Z | 2026-08-31 | 1.65 | MIT |
| `activitypub_federation` | `0.7.0-beta.14` | `0.6.6` | 2026-10-27T12:27:26Z | 0.6.6 on 2026-10-01; beta.14 on 2026-10-27 | none listed | AGPL-3.0 |
| `stripe-rust` | `0.12.3` | `0.12.3` | 2020-05-17T03:01:52Z | 2020-05-17 | none listed | MIT OR Apache-2.0 |
| `async-stripe` | `1.0.0-rc.10` | `0.41.0` | 2026-10-26T20:49:24Z | 0.41.0 on 2025-04-08; rc.10 on 2026-10-26 | 0.41.0: 1.82.0; rc.10: 1.89.0 | MIT OR Apache-2.0 |
| `poem` | `3.1.12` | `3.1.12` | 2025-07-28T04:39:14Z | 2025-07-28 | 1.85 | MIT OR Apache-2.0 |
| `salvo` | `2.0.0-rc.3` | `1.3.0` | 2026-12-18T16:31:00Z | 1.3.0 on 2026-12-07; 2.0.0-rc.3 on 2026-12-18 | 1.95 | Apache-2.0 |
| `pavex` | `0.2.10` | `0.2.10` | 2025-11-10T08:07:56Z | 2025-11-10 | none listed | Apache-2.0 |

Related crates used below: `rocket_dyn_templates` stable `0.3.0` (2026-11-18) and `0.4.0-rc.1` (2026-11-21); `rocket_sync_db_pools` stable `0.2.0` (2026-11-18); `rocket_db_pools` stable `0.3.0` (2026-11-18, rustc 1.94); `rocket_ws` stable `0.2.0` (2026-11-18); `axum-extra` `0.12.6` (2026-04-14); `actix-session` `0.12.2` (2026-12-15); `ructe` `0.18.2` (2025-02-06); `tera` `2.4.0` (2026-09-11); `warp` `0.4.4` (2026-11-13); `ntex` `4.13.3` (2026-12-20, rustc 1.97).

## GitHub push times

| Repository | `pushed_at` | Archived | Default branch |
| --- | --- | --- | --- |
| `rwf2/Rocket` | 2026-11-21T17:41:49Z | no | `master` |
| `loco-rs/loco` | 2026-12-20T19:51:57Z | no | `master` |
| `tokio-rs/axum` | 2026-12-17T09:01:50Z | no | `main` |
| `actix/actix-web` | 2026-12-20T07:52:00Z | no | `main` |
| `tower-rs/tower` | 2026-06-22T13:58:59Z | no | `master` |
| `tower-rs/tower-http` | 2026-12-19T12:31:57Z | no | `main` |
| `LemmyNet/activitypub-federation-rust` | 2026-11-21T15:56:09Z | no | `main` |
| `wyyerd/stripe-rs` | 2023-07-23T23:56:31Z | no | `master` |
| `arlyon/async-stripe` | 2026-12-21T06:05:13Z | no | `master` |
| `poem-web/poem` | 2026-12-18T00:22:27Z | no | `master` |
| `salvo-rs/salvo` | 2026-12-20T18:22:18Z | no | `main` |
| `LukeMathWalker/pavex` | 2026-10-14T07:27:41Z | no | `main` |
| `kaj/ructe` | 2026-06-01T22:39:47Z | no | `main` |
| `seanmonstar/warp` | 2026-11-30T13:59:34Z | no | `master` |
| `ntex-rs/ntex` | 2026-12-20T07:38:44Z | no | `main` |

GitHub license field on `rwf2/Rocket` is `NOASSERTION`. crates.io lists Rocket as `MIT OR Apache-2.0`. The Rocket README states the same dual license.

Axum GitHub `main` HEAD at fetch was `b04b2988591c79793d964ebdac2b50e88eccc648` (2026-12-17), after the 0.8.9 crates.io publish. Actix Web `main` HEAD was `8b0126c9aadad5491990b6fb9600e645ff186567` (2026-12-20), after 4.24.2.

## Short facts

1. **HTTP vs full stack.** Rocket, Axum, Actix Web, Poem, Salvo, Warp, and ntex are HTTP frameworks. Loco is a Rails-inspired app framework whose HTTP layer is Axum 0.8. Pavex describes itself as an API/backend framework; its README still says closed beta.
2. **Versions.** Rocket stable is 0.5.4; 0.6.0-rc.1 exists. Loco is 1.4.0. Axum is 0.8.9. Actix Web is 4.24.2. Salvo stable is 1.3.0; 2.0.0-rc.3 exists. Poem’s last crates.io publish is 3.1.12 (2025-07-28); GitHub `poem/Cargo.toml` on `master` is version `4.0.0` and the README points at a Poem 4 migration guide.
3. **Federation adapters.** `activitypub_federation` 0.6.6 and 0.7.0-beta.14 expose `actix-web` and `axum` features only. Default features are those two. There is no Rocket, Loco, Poem, or Salvo feature.
4. **Axum generation.** Stable `activitypub_federation` 0.6.6 depends on Axum `^0.7.5`. Beta 0.7.0-beta.14 depends on Axum `^0.8.9`. Current Axum on crates.io is 0.8.9.
5. **Stripe.** `stripe-rust` last published in 2020. Maintained bindings are `async-stripe`. Stable line is 0.41.0. Newest is 1.0.0-rc.10. Webhook verification takes payload, signature, and secret. Loco’s `SignedWebhook` extractor documents a Stripe `timestamped` scheme. None of the HTTP frameworks ship a Stripe Checkout or subscription product.
6. **HA.** None of these crates document a clustering protocol that removes process-local state. Rocket’s deploying guide tells operators to put Rocket behind a load balancer or reverse proxy. Loco documents running more than one instance, splitting server / worker / scheduler processes, and shared queue, cache, and session stores. Loco also documents two in-process limits: default `InMem` cache, and Turbo Stream broadcasts that stay inside one process.
7. **Multi-site.** Actix Web documents `guard::Host` for virtual hosting. Axum-extra 0.12.6 still has a `Host` extractor and marks it deprecated. Loco’s optional `multi-tenancy` feature is Sea-ORM row filters. Loco’s generated nginx config proxies wildcard subdomains to one app. Federation config in `activitypub_federation` takes one `domain`.
8. **Plume leftovers.** Ructe compiles templates to Rust and is independent of the HTTP crate. Ructe’s GitHub examples include Axum and Actix. Diesel 2 is a synchronous ORM. Rocket ships `rocket_sync_db_pools` for Diesel and other blocking drivers. Loco’s default database stack is Sea-ORM 2 on sqlx 0.9. Keeping Plume’s Ructe HTML, Diesel models, and URL paths is application work on every candidate; Loco’s generators and defaults assume Sea-ORM and Tera.

## What each framework is

### Rocket

Rocket’s homepage and 0.5 overview describe an HTTP framework: routing, request preprocessing, handlers, and response postprocessing. The 0.5 introduction says templates, serialization, sessions, and similar pieces are optional and pluggable. The 0.5 FAQ says the goal is for templating, sessions, and ORMs to live outside Rocket, naming `rocket_dyn_templates` and `rocket_db_pools`.

| Surface | What first-party sources ship |
| --- | --- |
| Routing | Route attributes, mounts, request guards, typed URIs |
| Templates | `rocket_dyn_templates` 0.3.0: Handlebars, Tera, MiniJinja. Guide: `.hbs`, `.tera`, `.j2` |
| Cookies / sessions | Cookie jar. Private cookies need the `secrets` feature and `secret_key`. No official session crate in the Rocket repo contrib list fetched here |
| CSRF | Guide pages fetched here do not document a built-in CSRF token. Plume 0.7.2 uses a third-party `rocket_csrf` git pin, recorded in the 0.7.2 stack note |
| Auth | Request guards. No built-in registration or login product |
| Mail | Not part of Rocket |
| Background jobs / scheduler | Not part of Rocket |
| CLI | Not part of Rocket |
| Multi-tenancy / host routing | Guide pages fetched here do not document a host-routing API |
| WebSockets | `rocket_ws` contrib |
| Graceful shutdown | Deploying guide: `Shutdown` future, shutdown fairings, SIGTERM by default; Kubernetes SIGTERM is named |

**0.5 vs 0.6.** rocket.rs on this fetch names latest release `0.6.0-rc.1` (21 Nov 2026). crates.io `max_stable_version` remains `0.5.4`. The 0.6-rc guide says 0.6 is a release candidate, crates carry `-rc` versions, breaking changes may occur between RCs, and an RC dependency must use an exact `=` requirement. 0.6 and its contrib crates require Rust 1.95. 0.6 routing changes can 404 without a compile error; `AdHoc::uri_normalizer()` is documented as a stop-gap.

**Fairings.** 0.6-rc fairings guide: structured middleware with ignite, liftoff, request, response, and shutdown callbacks. Attach order matters.

**Private cookies.** 0.5 requests guide: `add_private` / `get_private` / `remove_private`; authenticated encryption; `secrets` feature; release builds error at launch if `secret_key` is missing. Plume 0.7.2 stores `user_id` with `add_private`, recorded in the 0.7.2 stack note.

**Companion crates.** `rocket_dyn_templates` 0.3.0 docs: Handlebars, Tera, MiniJinja; templates from a configurable directory; debug builds reload. `rocket_sync_db_pools` 0.2.0 docs: r2d2 pools, Diesel 2 SQLite/Postgres/MySQL features, a `run()` method for blocking work. `rocket_db_pools` 0.3.0 docs: async pools for deadpool, sqlx 0.9, mongodb, and Diesel 2 via `diesel-async` (`AsyncPgConnection`). 0.3.0 Diesel features listed on crates.io are `diesel_mysql` and `diesel_postgres`. The 0.5 state guide says `rocket_db_pools` is preferred for async ORMs and `rocket_sync_db_pools` is the path for synchronous ORMs such as Diesel. The same guide’s example sentence says the Diesel blog example uses `rocket_sync_db_pools`.

**Async and blocking.** 0.5 and 0.6-rc overview: Rocket uses Tokio. Handlers may be `async fn`. Futures must not block. Blocking work uses `tokio::task::spawn_blocking`. Configuration: `workers` defaults to CPU count; `max_blocking` default 512. Rocket 0.5 config says `rocket_sync_db_pools` runs on blocking threads.

**HA.** 0.5 and 0.6-rc deploying guides: production sits behind a load balancer or reverse proxy such as HAProxy or NGINX; Rocket is agnostic to the deployment environment. Managed state must be `Send + Sync` and is process-wide. Private cookies decrypt with the process `secret_key`. The fetched Rocket guides do not document a cluster membership protocol, a shared session store, or a job queue.

**Plume keep.** Closest HTTP surface to Plume 0.7.2: route attributes, fairings, private cookies, request guards. A fork still leaves Rocket 0.4 (`decl_macro`, nightly). Ructe is not a `rocket_dyn_templates` engine. Diesel 1.4 models are a separate upgrade from the HTTP crate. URL paths can stay if routes are remounted; 0.6 URI normalization is a documented behavior change.

### Loco.rs

Loco’s homepage: “The one-person framework for Rust”, batteries-included, Rails-inspired, badge **v1.4.0**. README: Axum controllers, ORM models, views, background jobs, scheduler, mailers, storage, cache. `loco-rs` 1.4.0 crates.io features and the live feature-flags page list the same defaults: `auth`, `cli`, `with-db`, `cache_inmem`, `worker`, `db-sqlite`, `db-postgres`, `compression`, `generators`, `mailer`.

| Surface | What first-party sources ship |
| --- | --- |
| Routing | `Routes` compiling to `axum::Router<AppContext>`. Existing Axum routers can be returned from `Hooks::after_routes` |
| Templates | Tera `ViewEngine`. `ViewRenderer` is the swap seam. Default Tera reads `assets/views` from disk |
| Cookies / sessions | Optional `auth_session`: signed cookies, `Session`, `CurrentUser`. Stores: `cookie` (default), `database`, `redis` |
| CSRF | `forgery_protection` middleware, added in 1.4.0. Header mode or token mode with `auth_session` |
| Auth | Default `auth`: HMAC JWT and argon2. Optional OAuth (`auth_oauth`, off by default). Generator enables auth scaffolding when a DB is selected |
| Mail | `mailer` feature, Lettre 0.11, default on |
| Background jobs | `BackgroundQueue` (Redis / Postgres / SQLite), `BackgroundAsync` (`tokio::spawn`), `ForegroundBlocking` |
| Scheduler | Cron or English schedules; `cargo loco scheduler` or `start --all` |
| CLI | Generator crate `loco` 1.4.0; runtime `cargo loco` |
| Multi-tenancy / host | Optional `multi-tenancy` Sea-ORM helpers. Tenant resolution is application policy, including subdomain as a possible source |
| WebSockets | Docs: no built-in websocket layer; mount an Axum-compatible crate |
| Graceful shutdown | Default `Hooks::serve` calls `axum::serve(...).with_graceful_shutdown` after Ctrl+C or Unix terminate |

**Default stack on 1.4.0.** Root `Cargo.toml` at `master` `40833bf1…` and crates.io dependency list: Axum `^0.8.1` with `macros` and `multipart`; axum-extra `^0.10` with `cookie`; Tower `^0.5`; tower-http `^0.6.8`; Sea-ORM `^2.0` behind `with-db`; sqlx `^0.9`; Tera `^2.1`. Coming-from-Axum: “Loco is Axum 0.8 with pre-wired decisions”; “Loco 1.0 tracks Axum 0.8”. Workspace comment: MSRV 1.94 because Sea-ORM 2.0 declares rustc 1.94.

**Without Sea-ORM.** Feature flags: `default-features = false` and a listed subset. Lightweight generator emits `cli`, `generators`, `compression`. `with-db` is what turns Sea-ORM on. `worker` can be enabled without `with-db`; both share sqlx. Diesel does not appear in Loco’s root `Cargo.toml`, README, `src/lib.rs`, or `DEVELOPMENT.md` fetched from `master`. Tenant helpers require `with-db` and Sea-ORM.

**Worker backends.** Queue how-to: Redis (`worker_redis`, not default), Postgres (`FOR UPDATE SKIP LOCKED`), SQLite (lock table). `BackgroundAsync` is not durable. Architecture: `StartMode` can run server, worker, and scheduler in separate processes; “for anything beyond a single-dyno deployment you usually want them separate”. Deploy: more than one instance should set `DB_AUTO_MIGRATE=false`. SQLite production how-to: do not run two app servers against one SQLite file; web plus worker on one machine is described as fine.

**HA / multi-instance.** Documented: multiple instances, migrate-once, process split, durable queues, `cache.kind: Database` or Redis as shared caches, `auth.session.store: database` or `redis`. Documented in-process pieces: default `cache_inmem`; Turbo `Broadcaster` “Single process only”; Redis session store “needs a single Redis node; Redis Cluster is not supported”. No page titled high availability was in the docs index fetched here.

**SaaS template.** CLI reference templates: `SaasServerSideRendering` (default), `SaasClientSideRendering`, `RestApi` (“with DB and user auth”), `Lightweight`, `Advanced`. README `loco new` example chooses “Saas App with client side rendering”. Multi-tenancy how-to: helpers “do not … provide membership, role, or subscription management”.

**Host / tenant.** Multi-tenancy how-to: resolve tenant from authenticated data; a resolver “might use a URL slug, subdomain, JWT claim, or API-key relationship”. Deploy: generated nginx proxies “both the bare domain and wildcard subdomains to your app”. Production requires `HOST`, described as the public URL outgoing mail links use.

**Payments.** Verify-webhooks how-to and configuration: `SignedWebhook` with Stripe `timestamped` scheme (`Stripe-Signature: t=<secs>,v1=<hex>`). That verifies inbound webhooks. It does not create Checkout sessions or subscriptions.

**Plume keep.** Handlers become Axum handlers. Ructe can implement `ViewRenderer` in principle; Loco’s built-in engine is Tera. Diesel models are outside Loco’s Sea-ORM generators. URL paths can be remounted on `Routes` or a raw Axum router. ActivityPub federation adapters are Axum-shaped, which matches Loco’s router, with the Axum 0.7 vs 0.8 crate-version gap on stable `activitypub_federation` 0.6.6.

The 1.3.1 stack note’s HTTP majors still match 1.4.0: Axum `^0.8.1`, Sea-ORM `^2.0`, sqlx `^0.9`, tower-http `^0.6.8`. Live docs now badge 1.4.0. The earlier note recorded a v1.2.0 badge on 24 November 2026.

CLI reference markdown on `master` still says `LOCO_VERSION` is currently `1.1`. `loco-new/src/lib.rs` at the same `master` fetch sets `LOCO_VERSION` to `"1.4"`. crates.io `loco` is 1.4.0.

### Axum

Axum 0.8.9 docs: “an HTTP routing and request-handling library” on Tokio and Hyper. Runtime independence is not a goal. Middleware is `tower::Service`, including tower-http. Handlers are async functions taking extractors and returning `IntoResponse`.

| Surface | What first-party sources ship |
| --- | --- |
| Routing | `Router::route`, `nest`, `merge`, `fallback`, `with_state` |
| Templates | None in Axum |
| Cookies / sessions | None in core Axum. Cookies live in `axum-extra` |
| CSRF / auth / mail / jobs / scheduler / CLI / multi-tenancy | None in Axum |
| WebSockets | `extract::ws`, crate feature `ws` (off by default) |
| Graceful shutdown | `Serve::with_graceful_shutdown` |
| Extractors | `Path`, `Query`, `Json`, `Form`, `State`, `Multipart` (feature), `ConnectInfo`, `OriginalUri`, `MatchedPath`, `WebSocketUpgrade` |
| Host routing | Core extractor list on 0.8.9 does not include `Host`. `axum-extra` 0.12.6 `Host` resolves `Forwarded`, `X-Forwarded-Host`, `Host`, then URI authority, and is marked deprecated for removal in the next version, citing axum issue 3442 |

**tower-http.** crates.io 0.7.1. Docs: HTTP middleware on `http` / `http-body`, usable with Hyper, Tonic, Warp. Loco 1.4.0 still requires tower-http `^0.6.8`.

**Async and blocking.** Handlers are async. Tokio `spawn_blocking` runs a closure on a blocking thread. Axum docs do not add a separate blocking-handler mode.

**HA.** Axum documents a single `serve` loop and graceful shutdown. Process count, session storage, and queues are application choices. Managed `State` is whatever the application puts in the router.

**Plume keep.** Closest to a thin HTTP swap: keep Diesel behind `spawn_blocking`, keep Ructe by implementing `IntoResponse` around rendered bytes, remount Plume paths on `Router`. ActivityPub adapters exist for Axum. Registration, payments, jobs, mail, and multi-domain routing are application code.

`activitypub_federation` 0.6.6’s documented inbox example uses `axum::Router` and `axum::serve`.

### Actix Web

Actix Web 4.24.2 docs: “a powerful, pragmatic, and extremely fast web framework”. `#[actix_web::main]` or `#[tokio::main]`. `HttpServer::new` starts worker threads, default `std::thread::available_parallelism()`. Each worker has its own blocking thread pool. `shutdown_timeout` default 30 seconds. `shutdown_signal` accepts a future.

| Surface | What first-party sources ship |
| --- | --- |
| Routing | Resources, scopes, guards, extractors |
| Templates | Not in `actix-web` itself |
| Cookies | Default feature `cookies` |
| Sessions | Companion `actix-session` 0.12.2: cookie, memory, or Redis stores; custom `SessionStore` |
| CSRF / registration / mail / jobs / scheduler / CLI | Not in `actix-web` |
| Host routing | `actix_web::guard::Host`: match `Host` header or request-target host; docs call this virtual hosting |
| WebSockets | Default feature `ws` |
| Graceful shutdown | `HttpServer` shutdown signal and timeout |
| Static files | Companion `actix-files` 0.7.10 |

**Async and blocking.** Handlers are async. Blocking work uses the per-worker blocking pool (`worker_max_blocking_threads`, default 512 divided by available parallelism).

**HA.** `HttpServer` is multi-worker inside one process. The factory is instantiated per worker. In-memory session store is process-local; Redis store is the documented shared option. No clustering protocol in the fetched Actix pages.

**Plume keep.** Ructe has an Actix example. Diesel still needs a blocking pool. `activitypub_federation` ships `actix_web` utilities. URL paths remount on `App` / `Scope`. Sessions would replace Plume’s Rocket private cookie unless the cookie scheme is reimplemented.

### Other maintained HTTP crates

**Salvo.** crates.io stable 1.3.0 (2026-12-07), newest 2.0.0-rc.3 (2026-12-18), rustc 1.95, Apache-2.0. GitHub `pushed_at` 2026-12-20. README: Hyper and Tokio, HTTP/1–3, ACME, OpenAPI, WebSocket. Docs.rs 1.3.0 feature table: cookie and `server-handle` graceful shutdown on by default; `csrf`, `session`, `websocket`, `oapi` off by default. `activitypub_federation` has no Salvo module.

**Poem.** crates.io 3.1.12 on 2025-07-28, rustc 1.85. GitHub `pushed_at` 2026-12-18. `master` `poem/Cargo.toml` version `4.0.0`. README rustc badge 1.94.0+. Features on 3.1.12 include `cookie`, `csrf`, `session`, `redis-session`, `websocket`, `sse`. Session module: cookie session, memory storage, Redis storage. Poem is maintained on GitHub; the published crate is 3.1.12.

**Pavex.** crates.io 0.2.10 on 2025-11-10. GitHub `pushed_at` 2026-10-14. docs.rs 0.2.10: Blueprint, router, cookies, server, graceful-shutdown types appear in later GitHub commits. README still says closed beta and “Last update: This month in Pavex #10 [April 2024]”. Fetch of `https://pavex.dev/` redirected to the GitHub repository. Public docs site content was not established in this pass.

**Warp.** crates.io 0.4.4 on 2026-11-13, MIT. GitHub `pushed_at` 2026-11-30. HTTP filter framework. Ructe has a warp03 feature and example.

**ntex.** crates.io 4.13.3 on 2026-12-20, rustc 1.97. GitHub `pushed_at` 2026-12-20. crates.io description: composable network services.

Tide last crates.io update is 2021-12-06 (`0.17.0-beta.1` / stable `0.16.0`). It is not treated as maintained in Dec 2026.

`activitypub_federation` feature tables name only Axum and Actix among these HTTP crates.

## Async model and blocking work

| Framework | Runtime | Blocking work |
| --- | --- | --- |
| Rocket 0.5 / 0.6-rc | Tokio, started by `#[launch]` or `#[rocket::main]` | Overview: use `spawn_blocking`. `rocket_sync_db_pools` uses blocking threads |
| Loco 1.4.0 | Tokio; default `Hooks::serve` uses `axum::serve` | Same Tokio rule as Axum. Scheduler docs: shell jobs run as subprocesses |
| Axum 0.8.9 | Tokio required for `serve` | Tokio `spawn_blocking` |
| Actix Web 4.24.2 | `actix-rt` / Tokio | Per-worker blocking thread pool |
| Poem 3.1.12 | Tokio (`#[tokio::main]` in crate docs) | Tokio blocking APIs; Poem docs fetched here do not add a separate blocking handler type |
| Salvo 1.3.0 | Tokio | Tokio blocking APIs; Salvo README names Hyper and Tokio |

Diesel queries in Plume are synchronous. Rocket’s sync pool crate is the only fetched framework companion that documents Diesel connection guards. Other frameworks need `spawn_blocking` or `diesel-async` if the models stay on Diesel 2.

## Federation and payments crates

### `activitypub_federation`

License AGPL-3.0. Docs: high-level ActivityPub framework. HTTP example uses Axum. Modules on docs.rs 0.6.6: `actix_web`, `axum`. Features on 0.6.6: `actix-web`, `axum`, default both, plus optional `diesel` (`diesel` 2.2.1, `postgres`). Features on 0.7.0-beta.14: `actix-web`, `axum`, `axum-original-uri`; no `diesel` feature. GitHub `master` `Cargo.toml` is version `0.7.0-beta.14` and matches those beta features.

Stable 0.6.6 optional Axum dependency: `axum` `^0.7.5`. Beta optional Axum: `axum` `^0.8.9`. Actix optional dependency: `^4.8.0` on 0.6.6, `^4.18.1` on beta.14. Config builder docs take one `domain("example.com")`.

Plume 0.7.2 uses `activitystreams` 0.7.0-alpha and its own inbox, recorded in the 0.7.2 stack note. Switching to `activitypub_federation` is a federation-stack change on every HTTP framework.

### Stripe

`stripe-rust` 0.12.3 depends on Hyper 0.13 and Tokio 0.2. Last publish 2020-05-17. GitHub `wyyerd/stripe-rs` `pushed_at` 2023-07-23.

`async-stripe` README: async Stripe HTTP API bindings, generated from Stripe OpenAPI. Stable 0.41.0 docs: `Webhook::construct_event(payload, sig, secret)`. 0.41.0 crates.io dependency list includes `axum`, `actix-web`, and optional `rocket` 0.4; those rows were not separated into normal vs dev in this pass, so framework coupling of 0.41.0 is recorded as present in the published dependency list, not as a required HTTP stack.

1.0.0-rc README: client crate `async-stripe`; resource crates published on crates.io as `async-stripe-core`, `async-stripe-billing`, `async-stripe-webhook` at `1.0.0-rc.10`. Names `stripe-core` and `stripe-webhook` are absent from crates.io. Webhook example: `Webhook::construct_event(payload, sig, secret)` with no HTTP framework type. Feature flags on 1.0.0-rc.10 select TLS and runtime (`default-tls`, rustls, `async-std-surf`, `blocking`). No Rocket/Axum/Actix feature appears on that RC feature table.

Loco `SignedWebhook` with `scheme: timestamped` verifies Stripe signatures. Checkout, customer, and subscription API calls remain the Stripe client’s job on every framework.

## Multi-process and HA implications

| Topic | Rocket | Loco | Axum | Actix Web |
| --- | --- | --- | --- | --- |
| In-process state | Managed state is per process | `AppContext`, `SharedStore` (`DashMap`), default in-memory cache, Turbo broadcaster | Router `State` is per process | `App` data is per worker/process; session memory store is in-process |
| Sessions | Private cookie + shared `secret_key` if several processes must accept the cookie | Cookie store, or database/redis server-side stores | Application | Cookie, memory, or Redis via `actix-session` |
| Jobs across nodes | None shipped | `BackgroundQueue` on Redis/Postgres/SQLite; SQLite docs forbid two app servers on one file | None shipped | None shipped |
| Scheduler | None shipped | Separate process supported; no HA election documented | None shipped | None shipped |
| Multiple HTTP instances | Deploying guide: load balancer / reverse proxy | Deploy: more than one instance; `DB_AUTO_MIGRATE=false` | Application + reverse proxy | Application + reverse proxy |
| Documented HA / no SPOF | Not in fetched guides | Not as a product claim. Several shared-store options and several remaining single-process pieces are documented | Not in Axum docs | Not in fetched Actix pages |

Loco Turbo docs: broadcasts stay inside one process; Redis pub/sub is “planned” and “not built yet”. Loco cache `InMem` is a process map. Loco `HOST` is one public URL string in the production env table.

Tantivy and Riker in Plume 0.7.2 are in-process, recorded in the stack note. None of the HTTP frameworks replace that search or actor topology.

## Local Presence tree couplings

This repository is Presence `0.7.3-dev`, inherited from Plume. These couplings are properties of that process. Changing the HTTP crate does not remove them.

| Coupling | Where | HA / multi-site effect |
| --- | --- | --- |
| One `BASE_URL` | `plume-models/src/config.rs` | Process-wide domain. Federation URLs are `https://` plus that host |
| One local instance cache | `Instance::get_local` in `instance.rs` | Routes, login, and registration read one cached local instance. Admin updates recache only the process that handled the form |
| Host header unused for site selection | `src/routes/well_known.rs` `instance_domain` returns `CONFIG.base_url` | Incoming `Host` does not pick an instance |
| Tantivy mmap, exclusive writer | `search/searcher.rs`; startup panic if the index is locked | One Plume process may hold the search writer. `SearchActor` updates the local index from in-process `POST_CHAN` |
| Riker actors | `plume-models/src/lib.rs` | Search updates and remote fetch run in the process that received the event |
| Outbound federation | `ScheduledThreadPool` in `src/main.rs`; `broadcast` in `plume-common` | Delivery is scheduled on the process that handled the user action. There is no durable outbox |
| Media | default `static/media`; optional S3 feature | Local files are not shared across hosts. S3 is the shared-object path when configured |
| Sessions | private cookie `user_id` | Cross-process login needs a shared secret. Cookies are host-only |
| Password reset | `password_reset_requests` table | Tokens are DB-backed. `src/main.rs` still manages an unused `Arc<Mutex<Vec<ResetRequest>>>` |
| Registration | `SIGNUP` password or email; `open_registrations` | Present, instance-global. Mail links use `CONFIG.base_url` |
| Payments | tree grep of `*.rs` / `*.toml` | No payment, Stripe, subscription, or billing code |
| Rocket in models | `plume-models` request guards, `PlumeRocket`, `CONFIG.rocket` | A framework swap is not confined to `src/routes` |

Postgres can be shared. SQLite, local media, and the Tantivy writer cannot serve several identical processes without further work.

## Keeping Plume’s Ructe, Diesel, and URLs

Ructe 0.18.2 docs: templates compile to Rust included from `OUT_DIR`. GitHub examples: `actix`, `axum`, `gotham`, `tide`, `warp03`. No `rocket` example directory on `main` in this fetch. Plume 0.7.2 wraps Ructe output in a Rocket `Responder`. Any other framework needs an equivalent responder. Ructe syntax is independent of Rocket’s `uri!` helpers used inside current templates.

Diesel: Plume models are Diesel. Rocket 0.5 documents Diesel via `rocket_sync_db_pools`. Loco default models are Sea-ORM. Axum and Actix do not ship an ORM.

URLs: all four main candidates can mount arbitrary paths. Plume’s current route attributes are Rocket 0.4. Rocket 0.5/0.6 keep route attributes with later syntax and, on 0.6, stricter URI matching. Axum, Actix, and Loco need the path table rewritten onto their routers. Federation and HTML sharing one path is an application routing choice; `activitypub_federation`’s example uses `Accept: application/activity+json` on the same path as the HTML profile.

## Sources

**crates.io, 21 December 2026**

- `https://crates.io/api/v1/crates/rocket` and versions `0.5.4`, `0.6.0-rc.1`
- `https://crates.io/api/v1/crates/loco-rs` and `1.4.0`, `https://crates.io/api/v1/crates/loco-rs/1.4.0/dependencies`
- `https://crates.io/api/v1/crates/loco` and `1.4.0`
- `https://crates.io/api/v1/crates/axum` and `0.8.9`
- `https://crates.io/api/v1/crates/actix-web` and `4.24.2`
- `https://crates.io/api/v1/crates/tower`, `tower-http`
- `https://crates.io/api/v1/crates/activitypub_federation`, versions `0.6.6` and `0.7.0-beta.14`, and their dependency lists
- `https://crates.io/api/v1/crates/stripe-rust`, `async-stripe`, `async-stripe-webhook`, `async-stripe-core`, `async-stripe-billing`
- `https://crates.io/api/v1/crates/poem`, `salvo`, `pavex`, `warp`, `ntex`, `ructe`, `tera`, `diesel`
- Companion crates: `rocket_dyn_templates`, `rocket_sync_db_pools`, `rocket_db_pools` `0.3.0` features, `rocket_ws`, `axum-extra`, `actix-session`, `actix-identity`, `actix-files`, `actix-ws`

**GitHub API**

- `https://api.github.com/repos/` for the repositories in the push table
- Loco tags: `https://api.github.com/repos/loco-rs/loco/tags`
- Loco `master` commit: `https://api.github.com/repos/loco-rs/loco/commits/master`

**Rocket**

- https://rocket.rs/
- https://rocket.rs/guide/v0.5/ and https://rocket.rs/guide/v0.6-rc/
- https://rocket.rs/guide/v0.5/overview/ https://rocket.rs/guide/v0.5/requests/ https://rocket.rs/guide/v0.5/state/ https://rocket.rs/guide/v0.5/configuration/ https://rocket.rs/guide/v0.5/deploying/ https://rocket.rs/guide/v0.5/responses/ https://rocket.rs/guide/v0.5/fairings/ https://rocket.rs/guide/v0.5/faq/ https://rocket.rs/guide/v0.5/introduction/
- https://rocket.rs/guide/v0.6-rc/overview/ https://rocket.rs/guide/v0.6-rc/upgrading/ https://rocket.rs/guide/v0.6-rc/fairings/ https://rocket.rs/guide/v0.6-rc/deploying/ https://rocket.rs/guide/v0.6-rc/configuration/
- https://docs.rs/rocket_dyn_templates/0.3.0/rocket_dyn_templates/
- https://docs.rs/rocket_sync_db_pools/0.2.0/rocket_sync_db_pools/
- https://docs.rs/rocket_db_pools/0.3.0/rocket_db_pools/
- https://api.rocket.rs/v0.5/rocket/http/struct.CookieJar.html
- https://github.com/rwf2/Rocket README

**Loco**

- https://loco.rs/ and https://loco.rs/docs/
- Live docs: feature flags, configuration, views, coming from Axum, FAQ, upgrades, SQLite in production
- Markdown at `master` `40833bf1…`:  
  https://raw.githubusercontent.com/loco-rs/loco/master/website/src/content/docs/docs/how-to/multi-tenancy.md  
  `choose-queue-backend.md`, `deploy.md`, `forgery-protection.md`, `jwt-auth.md`, `oauth-sign-in.md`, `websockets.md`, `schedule-jobs.md`, `run-sqlite-in-production.md`, `verify-webhooks.md`, `render-views.md`, `use-cache.md`, `live-updates.md`  
  `explanation/architecture.md`, `background-processing-model.md`, `coming-from-axum.md`, `views-and-assets.md`  
  `reference/feature-flags.md`, `configuration.md`, `cli.md`, `middleware.md`  
  `resources/faq.md`
- https://raw.githubusercontent.com/loco-rs/loco/master/Cargo.toml
- https://raw.githubusercontent.com/loco-rs/loco/master/CHANGELOG.md
- https://raw.githubusercontent.com/loco-rs/loco/master/src/app.rs
- https://raw.githubusercontent.com/loco-rs/loco/master/src/boot.rs
- https://raw.githubusercontent.com/loco-rs/loco/master/loco-new/src/wizard.rs
- https://raw.githubusercontent.com/loco-rs/loco/master/loco-new/src/lib.rs
- https://raw.githubusercontent.com/loco-rs/loco/master/README.md
- https://docs.rs/loco-rs/1.4.0/loco_rs/

**Axum, Tower, Tokio**

- https://docs.rs/axum/0.8.9/axum/
- https://docs.rs/axum/0.8.9/axum/fn.serve.html
- https://docs.rs/axum/0.8.9/axum/serve/struct.Serve.html
- https://docs.rs/axum/0.8.9/axum/extract/index.html
- https://docs.rs/axum/0.8.9/axum/extract/ws/index.html
- https://docs.rs/axum/0.8.9/axum/struct.Router.html
- https://docs.rs/axum-extra/0.12.6/axum_extra/extract/struct.Host.html
- https://docs.rs/tower-http/0.7.1/tower_http/
- https://docs.rs/tokio/1.55.0/tokio/task/fn.spawn_blocking.html

**Actix**

- https://actix.rs/docs/
- https://docs.rs/actix-web/4.24.2/actix_web/
- https://docs.rs/actix-web/4.24.2/actix_web/struct.HttpServer.html
- https://docs.rs/actix-web/4.24.2/actix_web/guard/fn.Host.html
- https://docs.rs/actix-session/0.12.2/actix_session/

**Federation, Stripe, templates, other frameworks**

- https://docs.rs/activitypub_federation/0.6.6/activitypub_federation/
- https://docs.rs/activitypub_federation/0.7.0-beta.14/activitypub_federation/
- https://docs.rs/activitypub_federation/0.6.6/activitypub_federation/axum/index.html
- https://docs.rs/activitypub_federation/0.6.6/activitypub_federation/actix_web/index.html
- https://raw.githubusercontent.com/LemmyNet/activitypub-federation-rust/main/Cargo.toml
- https://raw.githubusercontent.com/LemmyNet/activitypub-federation-rust/main/README.md
- https://docs.rs/async-stripe/0.41.0/stripe/struct.Webhook.html
- https://raw.githubusercontent.com/arlyon/async-stripe/master/README.md
- https://docs.rs/ructe/0.18.2/ructe/
- https://raw.githubusercontent.com/kaj/ructe/main/README.md
- https://api.github.com/repos/kaj/ructe/contents/examples
- https://docs.rs/poem/3.1.12/poem/ and session module
- https://raw.githubusercontent.com/poem-web/poem/master/README.md
- https://raw.githubusercontent.com/poem-web/poem/master/poem/Cargo.toml
- https://salvo.rs/ https://docs.rs/salvo/1.3.0/salvo/
- https://raw.githubusercontent.com/salvo-rs/salvo/main/README.md
- https://docs.rs/pavex/0.2.10/pavex/
- https://raw.githubusercontent.com/LukeMathWalker/pavex/main/README.md
- https://docs.rs/diesel/2.4.1/diesel/

**Prior notes in this repo**

- [plume-0.7.2-stack.md](plume-0.7.2-stack.md)
- [loco-rs-async-api-crates.md](loco-rs-async-api-crates.md)

## Not established in this pass

Resolved patch versions a Cargo build would select today for Loco’s caret requirements were not taken from a `loco-rs` 1.4.0 lockfile. Requirements (`^0.8.1`, `^2.0`, `^0.9`, `^0.6.8`) are the pins.

Whether crates.io `async-stripe` 0.41.0 `axum` / `actix-web` / `rocket` dependency rows are normal or dev dependencies was not separated. The 1.0.0-rc.10 feature table has no HTTP-framework features.

`activitypub_federation` 0.6.6 tag `Cargo.toml` was not on GitHub (`v0.6.6` raw URL 404). Features and dependencies for 0.6.6 are from crates.io.

Pavex’s public documentation site was not readable: `https://pavex.dev/` redirected to GitHub. Pavex crate docs.rs is the API reference fetched here.

Poem 4 is on GitHub `master` and is unpublished on crates.io as of this fetch. Poem 4 APIs were not inventoried.

No GitHub code search for “diesel” inside `loco-rs/loco` completed: the search API required authentication. Absence of Diesel in the fetched Loco manifests and docs is what this note records.

Loco generated SaaS template source for registration, email verification, and password reset was not opened file by file. CLI docs say auth scaffolding is enabled when a database is selected, and the Rest API template label is “with DB and user auth”.

Rocket host-based routing was not found as a named API on the fetched guide pages. A custom request guard can read headers; that general guard mechanism is documented. A first-class Rocket `Host` router was not established.

Whether several Rocket processes can share private cookies by configuring the same `secret_key` follows from the documented encryption key. That multi-process cookie setup was not demonstrated in a Rocket deploying example in this fetch.

AI-agent runtimes, payment provider accounts, and multi-region database failover are outside these framework crates. No fetched framework document describes an AI-agent product feature.

The local Presence tree was read for process, domain, search, media, session, registration, and payment couplings. Those facts are in the Local Presence tree couplings section. A running multi-process deploy of that tree was not tested.
