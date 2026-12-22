# Loco.rs async runtime and API crates

Align a Tokio API with **Tokio 1** (requirement `^1.45`, multi-thread scheduler on the binary), **Axum 0.8** (requirement `^0.8.1`, with Axum's default features left on), **Tower 0.5**, and **tower-http 0.6**. Hyper 1 is the server inside that Axum default; it is not a direct `loco-rs` dependency. JSON is `serde` 1 and `serde_json` 1. The framework error type is `loco_rs::Error`, derived with `thiserror` 2.

SeaORM is optional. The database-less starter never turns it on, and the HTTP stack above does not depend on it. Skipping the ORM does not skip the driver Loco uses when a database is on: that driver is **sqlx 0.9** on the **Tokio** runtime, with **rustls**, and with sqlx's **chrono** feature. Postgres and SQLite are the drivers the feature flags compile in. Auth, mail, background queues, Redis, the scheduler, and the CLI are feature-gated and are not required to stay on the async and HTTP stack.

This note does not recommend adopting Loco. It records the crates a later API would collide with.

## Revision read

The library crate is `loco-rs`. The app generator is a separate binary crate, `loco`. Both manifests in the repository are version **1.3.1**, edition **2024**, `rust-version` **1.94**.

| Source | What it says |
| --- | --- |
| Default branch `master` at `0fce092950d4989b9d4add2c70439cf59ee47557` (2026-11-06) | `loco-rs` version `1.3.1`. The root `Cargo.toml` at this commit is identical to tag `v1.3.1` (`3ddc279740eb`) |
| crates.io `loco-rs` 1.3.1, created 2026-11-06, not yanked, `rust_version` 1.94 | Same version. Direct dependency requirements match the manifest |
| Live site `https://loco.rs` and `https://loco.rs/docs/` | The hero and the docs header badge **v1.2.0** and link to the `v1.2.0` release |
| `website/src/lib/versions.ts` at the same commit | The badge is read from the workspace `Cargo.toml` `[package]` version at site build time. A build of this commit would show 1.3.1 |

Tag `v1.2.0` already required Axum `0.8.1`, Tokio `1.45`, SeaORM `2.0`, sqlx `0.9`, Tower `0.5`, and tower-http `0.6.8`. The deployed badge is one release series behind the crate. The dependency tables below are the 1.3.1 manifest and the crates.io metadata for `loco-rs` 1.3.1, not the deployed badge.

`examples/demo/Cargo.lock` at this commit still records package `loco-rs` version `1.1.0`, including `jsonwebtoken`, which is not a dependency of 1.3.1. That lockfile is not a resolution of this revision. Patch versions Cargo would select today are not taken from it. Where a newest crates.io version is named, it is the registry's `max_version` on 24 November 2026, inside Loco's caret requirement, not a lockfile pin.

## App shapes

`loco new` (`loco-new/src/wizard.rs`) asks for one template, then fixes or prompts the database, the worker, and assets.

| Template | Menu label | Database | Background worker | Assets |
| --- | --- | --- | --- | --- |
| `SaasServerSideRendering` (default) | Saas App with server side rendering | prompted: `sqlite`, `postgres`, or `none` | prompted | forced server-rendered views |
| `SaasClientSideRendering` | Saas App with client side rendering | prompted | prompted | forced client assets |
| `RestApi` | Rest API (with DB and user auth) | prompted | prompted | forced `none` |
| `Lightweight` | lightweight-service (minimal, only controllers and views) | forced `none` | forced `Async` (in-process Tokio tasks) | forced `none` |
| `Advanced` | Advanced | prompted | prompted | prompted |

"API app" in Loco's terms is the **Rest API** template: assets off, so there is no server-rendered view layer and no client bundle. Database and worker are still chosen. `Settings::from_wizard` sets `auth` and `mailer` from `db.enable()`, so any generated app whose database is SQLite or Postgres gets the auth and mailer code; `DBOption::None` does not. The lightweight service is the shape with no database: `default-features = false` and features `cli`, `generators`, and `compression` only.

There is no `starters/` tree of prebuilt apps in this revision. The workspace `exclude` list still names `starters`. Generation fills `loco-new/base_template/`. Checked-in examples are `examples/demo` and `examples/reference_spa`. Those example manifests still require `sea-orm` `2.0.0-rc`. The generator template and the framework require `2.0`.

Generated app `Cargo.toml` templates use edition **2021**. The framework crate is edition 2024. The in-repo "Coming from Axum" page says the same thing, and says Loco 1.0 tracks Axum 0.8. The crate under discussion is 1.3.1 and still requires Axum `^0.8.1`.

## Async runtime

The framework depends on Tokio directly:

```toml
tokio = { version = "1.45", default-features = false, features = ["fs", "signal", "time"] }
```

That line does not enable `macros`, `rt`, `rt-multi-thread`, `net`, or `sync`. The generated binary does:

```toml
tokio = { version = "1.45", default-features = false, features = [
  "rt-multi-thread",
] }
```

and its `main` is `#[tokio::main]`. `rt-multi-thread` implies `rt` (Tokio's feature table). `macros` is not on that line.

Axum supplies the rest, because Loco does not set `default-features = false` on Axum. Axum 0.8.1 and Axum 0.8.9 (crates.io's newest Axum) share these defaults: `form`, `http1`, `json`, `matched-path`, `original-uri`, `query`, `tokio`, `tower-log`, `tracing`. The `tokio` feature is `dep:hyper-util`, `dep:tokio`, `tokio/net`, `tokio/rt`, `tower/make`, `tokio/macros`. The `http1` feature is `dep:hyper` plus Hyper's `http1` and `hyper-util`'s `http1`. Loco adds Axum features `macros` (the `axum-macros` crate, used as `debug_handler`) and `multipart`.

`Hooks::serve` binds `tokio::net::TcpListener` and calls `axum::serve`. Axum's `serve` docs show that same listener. The boot path also `tokio::spawn`s the scheduler and, in the in-process worker mode, the queue worker. Shutdown waits on `tokio::signal`. The scheduler sleeps with `tokio::time::sleep`, collects tasks in a `JoinSet`, and runs shell jobs with `spawn_blocking`.

What else on the stack is Tokio-specific when its feature is on:

| Piece | Tokio assumption | When it is compiled in |
| --- | --- | --- |
| Axum `serve` and the default `tokio` feature | Tokio `net`, `rt`, and `macros`; Hyper through `hyper-util` features `tokio` and `server` | Always. Axum is not optional |
| SeaORM `runtime-tokio-rustls` | Enables `sqlx/runtime-tokio` and `sqlx/tls-rustls` | `with-db` (on by default; off for the lightweight app) |
| sqlx 0.9, Loco's direct dependency | Features `json`, `chrono`, `tls-rustls-ring-webpki` only. No runtime feature on this line | `with-db` and `worker` |
| Postgres and SQLite queues | `sqlx::PgPool` and `sqlx::SqlitePool` | `worker` plus `db-postgres` or `db-sqlite` |
| Redis queue | `redis` features `aio`, `tokio-comp`, `script` | `worker_redis` only |
| Mail | `lettre` feature `tokio1-rustls-tls` | `mailer` (on by default; off when the generator disables defaults) |
| Tower 0.5 | Tokio is an optional dependency of Tower. Axum's `tokio` feature turns on `tower/make` | Tower itself is a normal dependency |

SQLx 0.9.0 documents the runtime rule that matters for a shared sqlx: enable `runtime-tokio` or `runtime-async-std`. If both are on, Tokio is used when `tokio::runtime::Handle::try_current()` succeeds. If neither is on, SQLx 0.9 no longer fails at compile time, and nearly any async call panics. `SqlitePool` still needs a runtime for timeouts and its management tasks. SeaORM's `runtime-tokio-rustls` is what turns `sqlx/runtime-tokio` on for a `with-db` build. A `worker` build without `with-db` does not, from Loco's own `sqlx` line, enable that feature.

SeaORM's install page says the async runtime you select is Tokio (`runtime-tokio-native-tls`, `runtime-tokio-rustls`, or `runtime-tokio` for SQLite only) and that async-std has been deprecated. The published `sea-orm` 2.0.0 feature list still contains `runtime-async-std`, `runtime-async-std-native-tls`, and `runtime-async-std-rustls`. Loco does not enable those. It enables `runtime-tokio-rustls`.

## HTTP and API stack

| Crate | Requirement in `loco-rs` 1.3.1 | Role |
| --- | --- | --- |
| `axum` | `^0.8.1`, features `macros`, `multipart`, defaults on | Router, extractors, `axum::serve`. Newest crates.io release in 0.8 is 0.8.9 |
| `axum-extra` | `^0.10`, feature `cookie` | Cookie extractor. Signed and private cookies are extra features (`auth_session`, `auth_session_encrypted`) |
| `tower` | `^0.5` | `Layer` / `Service`. Middleware is not reimplemented. Newest 0.5 on crates.io is 0.5.3 |
| `tower-http` | `^0.6.8`, features `trace`, `catch-panic`, `timeout`, `add-extension`, `cors`, `fs`, `set-header` | Default middleware. `compression` adds `tower-http/compression-gzip`. Newest tower-http on crates.io is **0.7.1**, which is outside `^0.6.8` |
| `hyper` | Not a direct dependency | Axum's default `http1` feature depends on `hyper` `^1.1.0`. Newest Hyper on crates.io is 1.13.0 |
| `hyper-util` | Not a direct dependency | Axum's `tokio` feature depends on `hyper-util` `^0.1.3` with `tokio` and `server` |
| `http` | `^1` | Direct dependency |
| `serde`, `serde_json` | `^1` | Direct. The prelude exports `serde_json::json` as `data`. Axum's default `json` feature also pulls `serde_json` |
| `validator` | `^0.20.0`, feature `derive` | Re-exported. `JsonValidate` / `JsonValidateWithMessage` are in the prelude. Newest validator on crates.io is **0.21.0**, outside `^0.20.0` |
| `thiserror` | `^2` | `loco_rs::Error` |
| `async-trait` | `^0.1.74` | `Hooks`, workers, initializers |

`app.rs` aliases `axum::Router` as `AxumRouter`. Routes are `Routes::new().add(path, get(handler))`, collected into `AppRoutes`, then compiled to `axum::Router<AppContext>`. The "Coming from Axum" page says existing `FromRequest` and `FromRequestParts` extractors still apply, and that `Hooks::after_routes` can return an existing `axum::Router` unchanged. The prelude re-exports Axum's `Form`, `Multipart`, `Path`, `Query`, `State`, and the method routers `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `trace`. Handlers in the project's own examples return `Result<Response>`.

There is no OpenAPI crate in the 67 published dependency rows of `loco-rs` 1.3.1 (no `utoipa`, `aide`, or `okapi`). Generated apps that have a database depend on `ts-rs` 12 for TypeScript bindings of the JSON DTOs. That is a generator-template dependency, not an OpenAPI document.

Auth, when the `auth` feature is on, is RustCrypto: `hmac` `^0.12`, `sha2` `^0.10`, `base64` `^0.22`, and `argon2` `^0.5` for passwords. The manifest comment says JWT is HMAC (HS256/384/512) implemented in the crate, not the `jsonwebtoken` crate. `jsonwebtoken` is not in the published 1.3.1 dependency list. `auth` is a default feature. The Rest API template keeps it whenever a database is selected. `auth_session` and `auth_oauth` are off unless requested. `auth_oauth` adds `reqwest` `^0.12` with `json` and `rustls-tls`.

`Error` is `#[derive(thiserror::Error)]` and `#[non_exhaustive]`. `Result<T>` defaults the error to that type. Client variants (`NotFound`, `Unauthorized`, `BadRequest`, validation, JSON rejection) map to HTTP statuses; the in-repo error page describes the JSON body as `ErrorDetail`. `Error::Any` boxes `dyn std::error::Error + Send + Sync`. `anyhow` is not a dependency. `OrErr::or_err` exists so the method is not named `context` and does not collide with `anyhow::Context` if an application brings anyhow into scope. Infrastructure variants include `sea_orm::DbErr` (`with-db`) and `sqlx::Error` (`worker`).

## Database, if you skip the ORM

Default features include `with-db`, `db-sqlite`, and `db-postgres`. `with-db` turns on `sea-orm` `^2.0` (features `runtime-tokio-rustls` and `macros`), `sea-orm-migration` `^2.0` (default features off, same runtime feature), and `sqlx` `^0.9`. Driver features are `sqlx-sqlite` and `sqlx-postgres` on SeaORM, and `sqlite` / `postgres` on sqlx. There is no `db-mysql` feature. `connect` still has a `DatabaseBackend::MySql` arm for an optional startup statement, next to Postgres; the feature flags never compile a MySQL driver.

`db::connect` builds `sea_orm::ConnectOptions` (`max_connections`, `min_connections`, connect and idle timeouts, sqlx logging) and calls `Database::connect`. The connection type it matches for Postgres is `DatabaseConnectionType::SqlxPostgresPoolConnection`. The pool inside SeaORM is SQLx's pool. SeaORM 2.0.0's published dependency on that path is `sqlx` `^0.9.0`, optional, default features off. Its `runtime-tokio-rustls` feature is `sqlx?/tls-rustls` plus `runtime-tokio`, and `runtime-tokio` is `sqlx?/runtime-tokio`.

SeaORM 2.0.0 default features, which Loco does not disable, include `with-json`, `with-chrono`, `with-time`, `with-rust_decimal`, `with-uuid`, and `macros`. So a `with-db` build compiles both chrono and `time` support into SeaORM. Loco's own public datetime is chrono: the prelude exports `chrono::NaiveDateTime` as `DateTime` and, with `with-db`, SeaORM's `Date`, `DateTimeUtc`, and `DateTimeWithTimeZone`. The queue driver decodes `chrono::DateTime<chrono::Utc>`. The direct chrono requirement is `^0.4` with `serde`. The `time` crate is also in the graph through SeaORM's `with-time` default and through `cookie` (`cookie::time::Duration` for cookie `Max-Age`). `jiff` is not a direct dependency and is not in the published dependency list.

Using sqlx yourself, without SeaORM, stays on this driver when the crate is **sqlx 0.9**, the runtime feature is **`runtime-tokio`**, TLS is **`tls-rustls-ring-webpki`** (what Loco lists; SeaORM's `runtime-tokio-rustls` enables `tls-rustls`, which on sqlx 0.9.0 is an alias of `tls-rustls-ring`), and the database is **Postgres or SQLite**. Enable **`chrono`** if row types should match the queue and the prelude. You do not need `sea-orm`, `sea-orm-migration`, `validator`, or the `with-db` feature to keep that driver. You also do not need them for Axum.

The SQL queue is a second pool, not the SeaORM pool. `bgworker/pg.rs` connects with `sqlx::PgPoolOptions`. `bgworker/sqlt.rs` uses `sqlx::SqlitePool`. Redis cache is a third kind of pool: `bb8` `^0.9` and `bb8-redis` `^0.26`, feature `cache_redis` only. The Redis queue's pool type is `redis::Client`, not bb8 and not a SQLx pool.

## Jobs, mail, config, CLI, tracing

These constrain the runtime only when the feature is on. They are not part of the HTTP type stack.

| Concern | Crate or mechanism | Runtime or API constraint |
| --- | --- | --- |
| In-process jobs | `workers.mode: BackgroundAsync` | `tokio::spawn` in the same process. The lightweight template forces this and does not add the `worker` feature |
| Durable SQL queue | `worker` plus `db-postgres` or `db-sqlite` | Separate `sqlx` 0.9 pool, Tokio. `worker` is a default feature; the lightweight feature list omits it |
| Redis queue | `worker_redis` | `redis` with `tokio-comp`. Not a default feature |
| Scheduler | `scheduler` module, always compiled; `english-to-cron` `0.1.2` | Tokio sleep and `spawn_blocking`; cron times use `chrono::Utc` |
| Mail | `mailer`: `lettre` `^0.11.4`, `tokio1-rustls-tls` | Tokio 1 and rustls. Off when defaults are disabled |
| HTTP client for OAuth and notifications | `reqwest` `^0.12`, `rustls-tls`, no default features | Off unless `auth_oauth` or `notifications` |
| Config | `serde_yaml` renamed from `serde_yaml_ng` `0.10`; files `config/{env}.yaml` | No runtime choice. `Hooks::load_config` is the seam |
| CLI | `clap` `^4.4.7`, feature `derive` | The `cli` feature. The generator keeps it even for the database-less app. The binary entry is `#[tokio::main]` |
| Logging | `tracing` `^0.1.40`; `tracing-subscriber` `^0.3.16` with `env-filter`, `json`, `ansi` | `Hooks::init_logger` can return `Ok(true)` and skip Loco's subscriber. Events are `tracing` events |

## Safe to choose alongside, and what conflicts

"Safe" means the crate is already the one Loco 1.3.1 resolves, or it is not on the HTTP or driver path. "Conflicts" means a second major, a different runtime driving the server or sqlx, or a different HTTP stack than `axum::Router` and `axum::serve`. Cargo will often compile two majors of an unrelated crate in one binary; the conflict here is sharing Loco's router, pool, and runtime, not the mere presence of another crate name.

| Choice | Alongside a Tokio API that could later sit on this stack | Conflicts with Loco's stack |
| --- | --- | --- |
| Async runtime | Tokio 1, `^1.45` or any newer 1.x Cargo unifies with that. Enable `rt-multi-thread` on the binary. Axum's default `tokio` feature already enables `macros`, `rt`, and `net` | Tokio 0.2 or 0.3 as the runtime that runs the server. `async-std` or `smol` as that runtime. SeaORM `runtime-async-std*`. sqlx `runtime-async-std` or `runtime-smol` as the only runtime on the same sqlx 0.9 (SQLx panics async calls if no runtime feature is on, and prefers Tokio when both exist and a Tokio context is present) |
| HTTP | Axum `^0.8.1` with default features. Tower `^0.5`. tower-http `^0.6.8`. Hyper 1 only as Axum's dependency | Axum 0.7 (different `Router`). A future Axum 0.9, which `^0.8.1` will not unify. Actix Web, Rocket, Warp, Poem, or Salvo as the type `Hooks::serve` runs: that function takes `axum::Router` and calls `axum::serve`. tower-http 0.7 (crates.io has 0.7.1; Loco requires 0.6) |
| JSON and validation | `serde` 1, `serde_json` 1, `validator` `^0.20` | `validator` 0.21, which `^0.20.0` excludes. No OpenAPI crate is pinned; adding one is outside this stack, not a second major of a pinned crate |
| Errors | `thiserror` 2, or Loco's `Error` if the crate is in the tree. `anyhow` is not pinned | Treating `anyhow::Error` as Loco's `Result` error. `thiserror` 1 is a second major; 1.3.1 requires `^2` |
| Database | No database. Or sqlx `^0.9` with `runtime-tokio`, `tls-rustls-ring-webpki`, `chrono`, and `postgres` or `sqlite`, held as `PgPool` / `SqlitePool` | sqlx 0.8 (or any sqlx that is not 0.9) as the pool type. Diesel, or another ORM, in place of that driver. SeaORM is the optional ORM on top of this sqlx; skipping it does not require a different driver. MySQL is not a Loco driver feature |
| Pools | SQLx's own pool. Loco's app connection is that pool behind `DatabaseConnection`. A SQL queue opens another `PgPool` or `SqlitePool` | `deadpool` or `bb8` as the application SQL pool. `bb8` is already the Redis cache pool (`cache_redis`), not the SQL pool |
| Time | `chrono` 0.4 with `serde`, which the prelude, the scheduler, and the sqlx `chrono` feature use | `jiff` as the datetime those APIs speak. `time` is already compiled by SeaORM's default `with-time` and by `cookie`; it is not the type Loco's prelude calls `DateTime` |
| Jobs and mail | Omit them. In-process work can be `tokio::spawn` without the `worker` feature, which is what `BackgroundAsync` does | A Redis client that is not Tokio-based, if it must be the same client as `worker_redis` (`tokio-comp`). An SMTP stack other than `lettre` 0.11's `tokio1-rustls-tls`, if it must be Loco's `Mailer` |

The lightweight feature set (`cli`, `generators`, `compression`, defaults off) is the concrete proof that the HTTP stack survives without SeaORM, without sqlx, without auth, and without the queue worker. Compression still pulls `tower-http`'s gzip feature. The server is still Axum on Tokio.

## Sources

**Loco repository, `master` `0fce092950d4989b9d4add2c70439cf59ee47557`, 2026-11-06.** Tag `v1.3.1` is `3ddc279740eb`; the root `Cargo.toml` matches.

- Root manifest, features and dependency tables. https://github.com/loco-rs/loco/blob/0fce092950d4989b9d4add2c70439cf59ee47557/Cargo.toml
- Tag `v1.3.1` manifest (same `Cargo.toml`). https://github.com/loco-rs/loco/blob/v1.3.1/Cargo.toml
- Tag `v1.2.0` manifest, for the deployed-site comparison. https://github.com/loco-rs/loco/blob/v1.2.0/Cargo.toml
- `src/lib.rs` (`Result`, `validator` re-export), `src/prelude.rs`, `src/errors.rs`, `src/app.rs` (`AxumRouter`, `Hooks::serve`, `serve_router`), `src/boot.rs`, `src/db/connect.rs`, `src/bgworker/pg.rs`, `src/bgworker/sqlt.rs`, `src/scheduler.rs`. https://github.com/loco-rs/loco/tree/0fce092950d4989b9d4add2c70439cf59ee47557/src
- Generator: `loco-new/src/wizard.rs`, `loco-new/src/lib.rs` (`LOCO_VERSION` `1.3`), `loco-new/src/settings.rs`, `loco-new/base_template/Cargo.toml.t`, `loco-new/base_template/src/bin/main.rs.t`, `loco-new/Cargo.toml`. https://github.com/loco-rs/loco/tree/0fce092950d4989b9d4add2c70439cf59ee47557/loco-new
- Example manifests that still say `sea-orm` `2.0.0-rc`. https://github.com/loco-rs/loco/blob/0fce092950d4989b9d4add2c70439cf59ee47557/examples/demo/Cargo.toml and https://github.com/loco-rs/loco/blob/0fce092950d4989b9d4add2c70439cf59ee47557/examples/reference_spa/Cargo.toml
- Docs in the repo at that commit: feature flags, architecture, coming from Axum, error model. https://github.com/loco-rs/loco/tree/0fce092950d4989b9d4add2c70439cf59ee47557/website/src/content/docs/docs
- Site version source. https://github.com/loco-rs/loco/blob/0fce092950d4989b9d4add2c70439cf59ee47557/website/src/lib/versions.ts

**Published crates and the live site**

- `loco-rs` 1.3.1 on crates.io, created 2026-11-06, and its dependency list. https://crates.io/crates/loco-rs/1.3.1 and https://crates.io/api/v1/crates/loco-rs/1.3.1/dependencies
- Live homepage and docs shell, badged v1.2.0. https://loco.rs and https://loco.rs/docs/

**Axum, Tower, Hyper, Tokio**

- Axum 0.8.1 features and dependencies. https://crates.io/crates/axum/0.8.1
- Axum 0.8.9 features (newest 0.8 on crates.io as of 2026-04-14) and `axum::serve`. https://crates.io/crates/axum/0.8.9 and https://docs.rs/axum/0.8.9/axum/fn.serve.html
- Tower 0.5.3, tower-http 0.6.8 and the newer 0.7.1 line. https://crates.io/crates/tower and https://crates.io/crates/tower-http
- Tokio 1.52.3 feature table (`rt-multi-thread` implies `rt`; `full` includes `macros`). https://crates.io/crates/tokio/1.52.3
- Hyper 1, newest 1.13.0. https://crates.io/crates/hyper

**SeaORM and SQLx**

- SeaORM install and async runtime (Tokio runtimes; async-std described as deprecated). https://www.sea-ql.org/SeaORM/docs/install-and-config/database-and-async-runtime/
- `sea-orm` 2.0.0 features, including `runtime-tokio-rustls`, the `runtime-async-std*` features, and defaults `with-chrono` and `with-time`. https://crates.io/crates/sea-orm/2.0.0
- `sea-orm` 2.0.0 dependencies (`sqlx` `^0.9.0`). https://crates.io/api/v1/crates/sea-orm/2.0.0/dependencies
- SQLx 0.9.0 runtime and TLS documentation. https://docs.rs/sqlx/0.9.0/sqlx/
- SQLx 0.9.0 features (`runtime-tokio`, `runtime-async-std`, `runtime-smol`, `chrono`, `tls-rustls` as `tls-rustls-ring`). https://crates.io/crates/sqlx/0.9.0
- Registry newest versions used only as caret bounds: sea-orm 2.0.4, sqlx 0.9.1, validator 0.21.0, chrono 0.4.45, thiserror 2.0.21. https://crates.io/crates/sea-orm https://crates.io/crates/sqlx https://crates.io/crates/validator https://crates.io/crates/chrono https://crates.io/crates/thiserror

## Not established by a primary source in this pass

No Cargo.lock for `loco-rs` 1.3.1 was current. `examples/demo/Cargo.lock` still names `loco-rs` 1.1.0, so resolved patch versions of Hyper, Tokio, sqlx, and SeaORM for this revision are not stated. The requirements (`^0.8.1`, `^1.45`, `^0.9`, `^2.0`, `^0.6.8`) are the pins.

`sea-orm` 2.0.4 and `sqlx` 0.9.1 are the newest releases inside those carets. Their feature tables were not re-read. Runtime and TLS feature names above are from `sea-orm` 2.0.0 and `sqlx` 0.9.0.

Whether a `worker` build without `with-db` enables `sqlx/runtime-tokio` through any path other than Loco's `sqlx` dependency line was not established. That line does not list the feature. SQLx 0.9.0 says async calls panic when no runtime feature is enabled.

Whether `connect`'s `MySql` arm can succeed if an application turns on SeaORM's `sqlx-mysql` itself was not established. Loco ships no `db-mysql` feature.

The full documentation diff between the deployed v1.2.0 site and this commit was not taken. The v1.2.0 manifest's HTTP and runtime requirements match the majors above. Feature-flag prose in the repo's feature-flags page collapses `testing` to `axum-test`, `scraper`, and `tree-fs`; the manifest and crates.io also publish the intermediate flags `testing-core` and `testing-html`. The error-model page's source line numbers do not match this commit (`Result` is `src/lib.rs` line 64; the page cites line 52).

`opendal` 0.58.1's dependency on `jiff` was not re-checked against crates.io. `jiff` is not a direct `loco-rs` 1.3.1 dependency. OpenDAL is optional (`storage_opendal` and the cloud storage features) and is off by default.

No source read here says Actix Web, Rocket, Warp, Poem, Salvo, Diesel, `async-std`, or `smol` refuse to be linked into a Rust binary that also links Axum. The conflict is the server type, the runtime context, and the pool type Loco actually constructs.
