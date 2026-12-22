# Plume 0.7.2 core stack

Plume 0.7.2 is a Rocket 0.4 HTTP server on nightly Rust, with Diesel 1.4 and an r2d2 pool for Postgres or SQLite, Ructe templates, and a wasm-bindgen frontend built by wasm-pack. Federation uses `activitystreams` 0.7.0-alpha types, reqwest 0.11, and WebFinger. Search is Tantivy 0.13, driven by Riker actors. Mail is Lettre 0.9. Themes compile with rsass. Translations compile with gettext.

Most of those cores are significantly behind crates.io as of 21 December 2026: Rocket 0.4 versus 0.5.4, Diesel 1.4 versus 2.4.1, Tantivy 0.13 versus 0.27, Lettre 0.9 versus 0.11, reqwest 0.11 versus 0.13, Clap 2 versus 4. Unreleased `main` (`0.7.3-dev`) still sits on Rocket 0.4 and Diesel 1.4.

This note covers the last tagged release, **0.7.2**. It records high-level crates and frameworks. It is not an inventory of every package in `Cargo.lock`. Transitive dependencies of Rocket, Diesel, and the rest stay out unless Plume programs against them. Presence inherits this stack. The working tree is this repository. This note does not recommend adopting Plume.

## Revision read

Fetched on 21 December 2026. crates.io and git.joinplu.me HTTP `Date` headers were 21 December 2026.

| Source | What it is |
| --- | --- |
| Canonical git `https://git.joinplu.me/Plume/Plume` | Repository API `default_branch` `main`, `updated_at` 2025-04-08T19:40:53Z. Tags API lists `0.7.2` first |
| Annotated tag `0.7.2`, object `ff4243d8176fa4f1fc68179730cb137adbeb6836`, tagger 2022-05-11T19:29:48Z | Points at commit `9a824f06c3bc7e38309138212baa9857cd44a8a1` |
| Tag commit `9a824f06c3bc7e38309138212baa9857cd44a8a1`, 2022-05-12 04:29:46 +0900 | Message `(cargo-release) version {{version}}`. Workspace crates `0.7.2` |
| Gitea release `0.7.2` | Published 2022-05-11T19:29:48Z, marked prerelease. Assets `plume-postgres.tar.gz` and `plume-sqlite.tar.gz` |
| Tag `Cargo.lock` | Present. Cargo lockfile format `version = 3`. Resolved versions below |
| GitHub mirror `Plume-org/Plume` | Same tag object SHA. Description names git.joinplu.me as canonical and GitHub as a mirror. `pushed_at` 2025-04-08T19:40:59Z |
| Unreleased `main` HEAD `befea20fdfb279c30cf2e61a98a2d52ed17752d8`, 2025-04-08T19:12:31Z | Root crate `0.7.3-dev`. Compared only where a core framework pin changes |
| crates.io API | Current `max_version` / `max_stable_version` and publish dates on 21 December 2026 |

The user-supplied facts match this fetch: latest tag `0.7.2`, commit `9a824f06…`, canonical host git.joinplu.me, tag `Cargo.toml` requiring `rocket` `0.4.6`, `diesel` `1.4.5`, `dotenv` `0.15.0`. `Cargo.lock` resolves several of those requirements to later patches in the same series.

`main` after 0.7.2 still requires Diesel `1.4.5` and Tantivy `0.13.3`. It bumps Rocket to `0.4.11`, Ructe to `0.15.0`, rsass to `0.26`, ldap3 to `0.11.1`, and pins `activitystreams` to `=0.7.0-alpha.20`. Those are later patches or minors of the same cores. `main` also adds optional S3 (`rust-s3`). The lock on `main` still resolves Diesel `1.4.8` and Tantivy `0.13.3`.

## Short answer

1. **Cores.** Rocket 0.4 (with `rocket_contrib` JSON), Diesel 1.4 + r2d2, Ructe 0.14, wasm-bindgen / web-sys / wasm-pack, rsass, `activitystreams` 0.7.0-alpha, reqwest 0.11 + Tokio 1, WebFinger, Tantivy 0.13, Riker, Lettre 0.9, Clap 2, dotenv, gettext / `rocket_i18n`, serde, tracing. LDAP via ldap3 is optional login. Nightly `2022-01-27` is the compiler pin Rocket 0.4 needs.
2. **Wiring.** `src/main.rs` builds the pool, search index, and actors, then `rocket::custom(...).mount`. Models talk SQL through Diesel. `build.rs` compiles Ructe templates and SCSS. `plume-front` is a `cdylib` wasm-pack builds into `static/`. ActivityPub types live in `plume-common` and `plume-models`. Tantivy is opened in process and updated by `SearchActor`.
3. **Age.** Significant gaps: Rocket, `rocket_contrib`, Diesel, Tantivy, Lettre, reqwest, Clap, dotenv (unmaintained), Riker (no publish since 2020), `activitystreams` (stalled alpha), Ructe, rsass, ldap3, wasm-bindgen/web-sys patch lag, nightly rustc. serde 1, tracing 0.1, r2d2 0.8, scheduled-thread-pool 0.2, and gettext 0.4 are same-line or frozen at the crates.io latest.

## Workspace and toolchain

Root `Cargo.toml` at tag `0.7.2` is package `plume` version `0.7.2`, edition 2018. Workspace members: `plume-api`, `plume-cli`, `plume-models`, `plume-common`, `plume-front`, `plume-macro`. Default feature is `postgres`. `sqlite` and `search-lindera` are optional. There is no `s3` feature on this tag.

`rust-toolchain` is `nightly-2022-01-27`. That channel’s rustc is `1.60.0-nightly (6abb6385b 2022-01-26)`. The 0.7.2 changelog says “Bump Rust to nightly 2022-01-26”; the file in the tag is `nightly-2022-01-27`. `src/main.rs` enables `#![feature(decl_macro, proc_macro_hygiene)]`. `plume-models/src/lib.rs` enables `never_type`, `proc_macro_hygiene`, and `box_patterns`. `plume-front/src/lib.rs` enables the same Rocket-era features even though the frontend crate does not depend on Rocket.

The 0.7.2 README states the stack in one sentence: Rust, Rocket, Diesel, Ructe templates, WASM, and SCSS.

`Dockerfile` at the tag uses `rust:1-buster`, runs `cargo install wasm-pack` with no version pin, builds `plume-front`, then `cargo install --path ./ --force --no-default-features --features postgres` and the same for `plume-cli`. Runtime image is `debian:buster-slim`. `EXPOSE 7878`.

## Manifest requirement versus lockfile

`Cargo.lock` is in the tag tree. Requirements below are the 0.7.2 manifests. Resolved versions are the lockfile.

| Crate | Manifest requirement | Lockfile |
| --- | --- | --- |
| `rocket` | `0.4.6` (root, `plume-models`, `plume-common`) | `0.4.10` |
| `rocket_contrib` | `{ version = "0.4.5", features = ["json"] }` | `0.4.10` |
| `rocket_i18n` | `0.4.1` | `0.4.1` |
| `diesel` | `1.4.5`, features `r2d2`, `chrono` | `1.4.8` |
| `r2d2` | not a direct dependency; Diesel `r2d2` feature | `0.8.9` |
| `ructe` | `0.14.0` (build-dependency) | `0.14.0` |
| `rsass` | `0.24` (build-dependency) | `0.24.0` |
| `tantivy` | `0.13.3` (`plume-models`) | `0.13.3` |
| `activitystreams` | `0.7.0-alpha.18` | `0.7.0-alpha.20` |
| `activitystreams-ext` | `0.1.0-alpha.2` (`plume-common`) | `0.1.0-alpha.2` |
| `reqwest` | `0.11.10` | `0.11.10` |
| `tokio` | `{ version = "1.18.2", features = ["full"] }` (`plume-common`) | `1.18.2` |
| `lettre` | `0.9.6` | `0.9.6` |
| `lettre_email` | `0.9.2` | `0.9.4` |
| `clap` | `2.33` | `2.34.0` |
| `dotenv` | `0.15.0` (root); `0.15` (`plume-cli`) | `0.15.0` |
| `gettext` | `0.4.0` | `0.4.0` |
| `serde` | `1.0` | `1.0.137` (also a leftover `0.8.23`) |
| `serde_json` | `1.0.81` (root / models); `1.0` (`plume-front`) | `1.0.81` |
| `wasm-bindgen` | `0.2.80` | `0.2.80` |
| `web-sys` | `0.3.57` | `0.3.57` |
| `ldap3` | `0.10.4` | `0.10.4` |
| `scheduled-thread-pool` | `0.2.2` | `0.2.5` |
| `riker` | `0.4.2` | `0.4.2` |
| `tracing` | `0.1.34` | `0.1.34` |
| `tracing-subscriber` | `0.3.10` | `0.3.11` |
| `webfinger` | `0.4.1` | `0.4.1` |
| `atom_syndication` | `0.11.0` | `0.11.0` |
| `rocket_csrf` | git `https://github.com/fdb-hiroshima/rocket_csrf` rev `29910f2829e7e590a540da3804336577b48c7b31` | `0.1.0` at that rev |

The lockfile also contains `reqwest` `0.9.24` (dependency of `webfinger` `0.4.1`), `reqwest` `0.10.10` (via `lindera-ipadic`), and a second `tantivy` `0.14.0` (via optional `lindera-tantivy` `0.7.2`). Plume’s own crates depend on reqwest `0.11.10` and Tantivy `0.13.3`. The extra copies are transitive.

`wasm-pack` is a build tool, not a Cargo dependency of `plume-front`. The Dockerfile installs whatever `cargo install wasm-pack` resolves at image build time. The newest wasm-pack on crates.io on or before 12 May 2022 was `0.10.2` (2021-12-16). The 0.7.2 tarball rebuild itself was not unpacked in this pass.

## How each core is used

### Nightly Rust

Rocket 0.4’s `decl_macro` routes need a nightly compiler. The pin in `rust-toolchain` is what a source build of this tag follows. On 21 December 2026 the stable channel file dates 2026-11-27 and names rustc `1.100.1 (20ddd0171 2026-11-25)`. The nightly channel file dates 2026-12-21 and names `1.103.0-nightly (47a8f579a 2026-12-20)`.

### Rocket

Role: HTTP server, routing, request guards, cookies, forms, JSON, static files.

`init_rocket` in `src/main.rs` loads `.env`, initializes `tracing_subscriber`, parses Clap args, opens the Diesel pool, starts Tantivy and the Riker actors, then calls `rocket::custom(CONFIG.rocket.clone().unwrap())`. HTML, ActivityPub, NodeInfo, and WebFinger routes mount at `/`. A small OAuth and posts API mounts at `/api/v1`. Managed state includes the mailer, the pool, the worker pool, the searcher, and the i18n catalogs. A CSRF fairing from `rocket_csrf` is attached, with inbox and `/api` exceptions. `main` calls `rocket.launch()`.

`rocket_contrib::json::Json` is the JSON guard and responder (`src/inbox.rs`, `src/api/mod.rs`). Inbox bodies also use a custom `SignedJson` wrapper.

`plume-models/src/db_conn.rs` implements Rocket `FromRequest` for `DbConn` against managed `State<DbPool>`. `users.rs` implements `FromRequest` for `User` by reading the private cookie `user_id`. Login writes that cookie with `cookies.add_private`. Session cookies therefore depend on Rocket’s private-cookie support and `ROCKET_SECRET_KEY`.

Request guards `User`, `PlumeRocket`, and page types are Rocket 0.4 `FromRequest` impls. `PlumeRocket` pulls `rocket_i18n::I18n`, the optional user, flash, searcher, and worker pool.

Rocket 0.4 docs describe the split as core `rocket` plus optional `rocket_contrib` for JSON, templating, and static files. Plume uses Ructe for HTML, so contrib is present for JSON (`features = ["json"]`).

The process speaks HTTP on port 7878. TLS is a reverse-proxy concern, as recorded in the configuration note.

### Diesel and r2d2

Role: ORM and query builder; connection pool.

`plume-models` sets `Connection` to `diesel::PgConnection` or `diesel::SqliteConnection` from the `postgres` / `sqlite` features, and `compile_error!`s unless exactly one is on. `schema.rs` is Diesel `table!` output; `diesel.toml` points `print_schema` at that file. Models use `Queryable` / `Insertable` and the query DSL (`posts.rs`, `users.rs`).

`src/main.rs` `init_pool` builds `diesel::r2d2::ConnectionManager` and `DbPool`. SQLite connections run `PRAGMA foreign_keys = on`. Startup panics if compiled-in migrations are pending. `plume-macro` `import_migrations!` embeds `migrations/postgres` or `migrations/sqlite`. `plm migration run` applies them.

r2d2 is not named in Plume’s manifests. It arrives through Diesel’s `r2d2` feature and is the pool type in `db_conn.rs`.

### Ructe

Role: compile-time HTML templates.

`build.rs` calls `Ructe::from_env().compile_templates("templates")`. `src/main.rs` `include!`s the generated `templates.rs`. Handlers return `crate::template_utils::Ructe`, a Rocket `Responder` around rendered bytes, with ETag handling for GET responses that contain no `<form`. Templates such as `templates/base.rs.html` use Ructe’s `@` syntax and call into Rust (`i18n!`, `uri!`).

Ructe 0.14.0 docs: templates compile to Rust source included in the binary.

### wasm-bindgen, web-sys, wasm-pack

Role: browser-side Rust for the parts of the UI that are not server HTML.

`plume-front` is `crate-type = ["cdylib"]`. Dependencies are `wasm-bindgen` `0.2.80`, `js-sys` `0.3.57`, and `web-sys` `0.3.57` with DOM features. `#[wasm_bindgen(start)]` `main` sets a panic hook, then wires the mobile menu, search-form cleanup, and `editor::init()`. `script/plume-front.sh` runs `wasm-pack build --target web --release plume-front`. `build.rs` copies `plume-front/pkg/plume_front_bg.wasm` and `plume_front.js` into `static/`. `.cargo/config.toml` sets `web_sys_unstable_apis` for the wasm32 target.

Most pages stay Ructe HTML. The WASM module is progressive enhancement plus the post editor.

### rsass

Role: SCSS theme compiler at build time.

The same `build.rs` walks `assets/themes`, and for each non-underscore `.scss` / `.sass` writes compressed CSS with `rsass::compile_scss_path` to `static/css/<theme>/theme.css`. Shipped themes include `default-light` and `default-dark`.

### activitystreams

Role: ActivityPub / ActivityStreams object model.

Release notes for 0.7.2: “Migrate ActivityPub-related crates from activitypub 0.1 to activitystreams 0.7 (#1022)”. `plume-common/src/activity_pub/mod.rs` imports `activitystreams` actor, object, and base types, plus `activitystreams-ext` for Plume extensions. `posts.rs` builds `Create` / `Update` / `Delete` around `Article`. Incoming inbox JSON is verified, then dispatched. Outbound posts are serialized with the ActivityStreams context Plume publishes.

There is no separate `activitypub` crate in the 0.7.2 manifests.

### reqwest and Tokio

Role: outbound HTTP for federation.

`plume-common` requires `reqwest` `0.11.10` with `blocking`, `json`, and `socks`. `plume-models` requires `reqwest` `0.11.10`. Signed GET/POST helpers live in `plume-common/src/activity_pub/request.rs` and use the blocking client. Broadcast in `activity_pub/mod.rs` builds an async reqwest client, then runs a current-thread Tokio runtime (`plume-common` depends on `tokio` `1.18.2` with `full`) and a bounded worker set of six. Proxy settings `PROXY_URL` / `PROXY_DOMAINS` feed `reqwest::Proxy`.

The web server itself is Rocket 0.4, not Tokio. Tokio is the runtime under reqwest 0.11 and ldap3.

### WebFinger

Role: account discovery.

`src/routes/well_known.rs` serves `/.well-known/webfinger` through the `webfinger` crate’s `Resolver`. `User::fetch_from_webfinger` and `Blog::fetch_from_webfinger` call `webfinger::resolve` and follow the `application/activity+json` link. The crate’s own lock dependency is reqwest `0.9.24`, separate from Plume’s reqwest 0.11.

### Tantivy

Role: full-text search.

`plume-models/src/search/searcher.rs` builds a Tantivy `Schema` (post id, dates, instance, author, tags, title, content), opens an `MmapDirectory`, and registers tag, content, and property tokenizers. Optional `search-lindera` adds Japanese indexing. `src/main.rs` opens or recreates the index at `SEARCH_INDEX`. `plm search init` / `refill` rebuild it. Changelog for 0.7.0: Tantivy upgraded to 0.13.3.

### Riker and scheduled-thread-pool

Role: in-process actors and a timer.

Changelog for 0.7.0: “Riker a actor system library (#870)” and “Run searcher on actor system”. `plume-models/src/lib.rs` builds `ActorSystem` named `plume` and channels `user_events` and `post_events`. `SearchActor` subscribes to post events and updates Tantivy. `RemoteFetchActor` subscribes to user events and fetches remote ActivityPub objects. `src/main.rs` also starts `ScheduledThreadPool::with_name("worker {}", num_cpus::get())` and commits the search index every 30 minutes after an initial 5 second delay. That pool is managed Rocket state and is also what r2d2 uses internally (r2d2 0.8.9 depends on `scheduled-thread-pool`).

### Lettre

Role: SMTP for password reset and email sign-up.

`plume-models` depends on `lettre` `0.9.6` and re-exports `lettre::smtp`. `src/mail.rs` builds `SmtpTransport` from `MAIL_*`. Message bodies use `lettre_email::Email`. `plume_models::SmtpNewWithAddr` constructs `SmtpClient` with `ClientSecurity::Wrapper` (implicit TLS). `debug-mailer` prints mail instead of sending.

### Clap

Role: CLI parsing.

`src/main.rs` uses `clap::App` for `plume` help, version, and the reminder to run beside `.env`. `plume-cli` uses `clap::App` subcommands `instance`, `migration`, `search`, `users`. Both stay on the Clap 2 builder API (`App::new`, `get_matches`, `subcommand`).

### dotenv

Role: load `.env` into the process environment.

`init_rocket` calls `dotenv::dotenv()` before reading `CONFIG`. `plm` does the same after parsing arguments. `CONFIG` itself is `lazy_static` in `plume-models/src/config.rs`.

### gettext and rocket_i18n

Role: translations.

Root and `plume-front` depend on `gettext` `0.4.0`, `gettext-macros` `0.6.1`, `gettext-utils` `0.1.0`. `init_i18n!` / `compile_i18n!` bake `po/` catalogs into the server and the WASM module. `src/main.rs` `.manage(include_i18n!())`. `rocket_i18n` 0.4.1 docs: it selects the locale per request and returns a `gettext::Catalog`. Routes take `I18n` or `PlumeRocket.intl`. Ructe templates call `i18n!`.

### serde

Role: JSON and form serialization.

`serde` 1 and `serde_json` are direct dependencies of the server, models, common, API, and frontend. ActivityPub bodies, the `/api/v1` JSON API, and WASM editor state all go through them. `rocket_contrib` JSON uses the same serde stack.

### tracing

Role: logging.

`src/main.rs` calls `tracing_subscriber::fmt::init()`. Models and federation code emit `tracing` events (`warn!`, `debug!`, `error!`). Changelog for 0.7.0: “Use tracing crate (#868)”.

### ldap3

Role: optional LDAP bind login. Not required to run an instance.

Enabled only when `LDAP_ADDR` and `LDAP_BASE_DN` are set. `users.rs` calls `LdapConn::new`, `simple_bind`, and a base search. `LdapConfig.tls` is parsed and is not read at the `LdapConn::new` call sites in this tag, matching the configuration note.

### Also present, not treated as framework cores

| Crate | Why it is secondary |
| --- | --- |
| `atom_syndication` `0.11.0` | Blog and user Atom feeds in `src/routes/mod.rs` |
| `multipart` `0.18` | Media upload parsing in `src/routes/medias.rs` |
| `validator` `0.15` | Form validation |
| `openssl` `0.10.40` | RSA HTTP signatures and digests for ActivityPub |
| `bcrypt` `0.12.1` | Password hashes |
| Plume fork of `pulldown-cmark` `0.8.0`, `syntect` `4.6.0`, `ammonia` `3.2.0` | Markdown to HTML, highlighting, and HTML sanitizing. `md_to_html` and `SafeString` are the content path every post goes through |
| `plume-macro` | In-tree proc-macro crate that embeds migrations. Uses `syn` `0.15` |

## Whether the 0.7.2 versions are significantly out of date

Judgement date: 21 December 2026. “Significant” means a later major, a later breaking 0.x line, a crate with no publish in years, an unmaintained advisory, or a compiler pin several years old. Same-major patch lag is recorded and marked as not significant unless advisories say otherwise.

Current versions are crates.io `max_stable_version` unless the crate has only prereleases; then `max_version` is named. Publish dates are the crates.io version `created_at` values.

| Core | 0.7.2 lock | crates.io on 21 Dec 2026 | Gap |
| --- | --- | --- | --- |
| rustc nightly | `1.60.0-nightly` (channel 2022-01-27) | stable `1.100.1` (2026-11-25); nightly `1.103.0-nightly` (2026-12-20) | Significant. About four years. Rocket 0.4 is why the pin is nightly |
| Rocket | `0.4.10` (2021-05-22). Manifest `0.4.6` | stable `0.5.4` (2026-11-19); newest `0.6.0-rc.1` (2026-11-21). `0.5.0` 2023-11-17, rust-version 1.56. Last 0.4 is `0.4.11` (2022-05-26) | Significant. 0.4 is the previous line. rocket.rs on this fetch names latest release `0.6.0-rc.1` (21 Nov 2026). `main` only moves to `0.4.11` |
| `rocket_contrib` | `0.4.10` | `0.4.11` (2022-05-26) | Significant as a frozen Rocket 0.4 companion. No 0.5 crate of this name |
| `rocket_i18n` | `0.4.1` (2019-06-15) | still `0.4.1` | Tied to Rocket 0.4. Unpublished since 2019 |
| Diesel | `1.4.8` (2021-09-20). Manifest `1.4.5` | `2.4.1` (2026-12-04, rust-version 1.88.0). `2.0.0` 2022-08-29 | Significant. Previous major. Last 1.4 publish is 1.4.8 in 2021 |
| r2d2 | `0.8.9` (2020-06-30) | `0.8.10` (2022-06-21) | Patch only. Same 0.8 line |
| Tantivy | `0.13.3` (2021-01-13) | `0.27.0` (2026-10-17, rust-version 1.88) | Significant. Many later 0.x minors |
| Lettre | `0.9.6` (2021-05-22) | `0.11.26` (2026-12-09, rust-version 1.85). `0.10.0` 2022-06-29 | Significant. Two later 0.x lines. `lettre_email` `0.9.4` is still crates.io latest and last published 2020-04-21 |
| reqwest | `0.11.10` (2022-03-14) | `0.13.5` (2026-09-08, rust-version 1.85.0). Last 0.11 is `0.11.27` (2024-03-19). `0.12.0` 2024-03-20 | Significant. Two later 0.x lines |
| Tokio | `1.18.2` (2022-05-08) | `1.55.0` (2026-12-20) | Same major, more than four years of 1.x. Material for federation I/O |
| Clap | `2.34.0` (2021-11-30). Manifest `2.33` | `4.6.10` (2026-11-24). `3.0.0` 2021-12-31; `4.0.0` 2022-09-28. Last 2.x is 2.34.0 | Significant. Two later majors |
| dotenv | `0.15.0` (2019-10-21) | still `0.15.0` | Significant as maintenance. RUSTSEC-2021-0141 (2021-12-24) marks dotenv unmaintained and names dotenvy. dotenvy current is `0.15.7` (2023-03-22) |
| Ructe | `0.14.0` (2022-02-06) | `0.18.2` (2025-02-06, rust-version 1.65.0) | Significant. Four later 0.x minors. `main` only moves to `0.15.0` (2022-09-18) |
| rsass | `0.24.0` (2022-03-23) | `0.29.2` (2025-04-18) | Significant. Five later 0.x minors. `main` moves to `0.26` |
| `activitystreams` | `0.7.0-alpha.20` (2022-03-31) | newest `0.7.0-alpha.25` (2023-07-06); newest stable still `0.6.2` (2020-05-14) | Significant as a stalled alpha. Five later alphas; no stable 0.7. `main` pins the same alpha.20 the 0.7.2 lock already resolved |
| `activitystreams-ext` | `0.1.0-alpha.2` | `0.1.0-alpha.3` (2022-12-07) | One later alpha. Same stalled family |
| Riker | `0.4.2` (2020-11-30) | still `0.4.2`; crates.io `updated_at` 2020-11-30 | Significant as maintenance. GitHub `riker-rs/riker` `pushed_at` 2024-01-20, not archived; no newer crate |
| ldap3 | `0.10.4` (2022-04-26) | `0.12.1` (2025-09-18) | Significant for the optional LDAP path. Two later 0.x lines. `main` moves to `0.11.1` |
| wasm-bindgen | `0.2.80` (2022-04-07) | `0.2.130` (2026-10-30, rust-version 1.81) | Same 0.2 line, fifty later patches. Old relative to current wasm-pack |
| web-sys | `0.3.57` (2022-04-07) | `0.3.107` (2026-10-30) | Same 0.3 line, many later patches |
| wasm-pack | unpinned `cargo install` in the Dockerfile | `0.15.2` (2026-12-16) | Tooling has moved several minors since 2022 |
| WebFinger | `0.4.1` (2019-05-11) | `0.5.1` (2022-06-12) | One later minor. Quiet since 2022 |
| gettext | `0.4.0` (2019-06-04) | still `0.4.0` | Version matches crates.io. Unpublished since 2019 |
| serde | `1.0.137` (2022-05-01) | `1.0.230` (2026-12-08) | Same major. Patch lag |
| serde_json | `1.0.81` | `1.0.157` (2026-12-07) | Same major. Patch lag |
| tracing | `0.1.34` (2022-04-14) | `0.1.45` (2026-12-14) | Same 0.1 line. Patch/minor lag inside 0.1 |
| tracing-subscriber | `0.3.11` (2022-04-09) | `0.3.24` (2026-12-14) | Same 0.3 line |
| scheduled-thread-pool | `0.2.5` (2020-06-30) | `0.2.8` (2026-10-27) | Same 0.2 line |
| `atom_syndication` | `0.11.0` (2021-10-20) | `0.12.10` (2026-07-30) | One later minor. Secondary |
| Ammonia | `3.2.0` | `4.2.6` (2026-12-05) | Significant. Next major, and 3.2.0 is covered by later XSS advisories |
| Syntect | `4.6.0` | `5.3.0` (2025-09-27) | Significant. Next major |
| pulldown-cmark | git fork of `0.8.0` | upstream `0.13.6` (2026-10-30) | Significant. Five later minors, plus Plume’s private fork |

### Advisories that attach to the locked cores

OSV queried on 21 December 2026 for the lockfile versions.

- **dotenv `0.15.0`:** RUSTSEC-2021-0141, informational unmaintained.
- **Diesel `1.4.8`:** OSV lists RUSTSEC-2024-0365 and several 2026 Diesel advisories. Advisory texts patch those issues on 2.x (`>= 2.2.3`, `>= 2.3.8`, `>= 2.3.10`). 1.4.8 is the last 1.4 release, so those 2.x patches do not land on this lock. Older Diesel issue RUSTSEC-2021-0037 is patched in `>= 1.4.6`, so 1.4.8 includes that fix.
- **Lettre `0.9.6`:** OSV reports RUSTSEC-2026-0560, 0561, 0562, 0565, and 0669 against `0.9.6`. Fixes are on `0.11.24` or `0.11.26`. RUSTSEC-2026-0562 names `lettre::smtp::extension::ServerInfo::from_response` for versions `< 0.10.0-alpha.1`, and says applications that connect only to a trusted server over implicit TLS are not exposed. Plume’s SMTP path uses implicit TLS (`ClientSecurity::Wrapper`). RUSTSEC-2026-0560 states implicit TLS is outside that STARTTLS issue. RUSTSEC-2021-0069 lists `>= 0.9.6` as patched on the 0.9 line; OSV did not return that advisory for `0.9.6`.
- **Ammonia `3.2.0`:** OSV reports RUSTSEC-2021-0157, 0158, RUSTSEC-2025-0071, and RUSTSEC-2026-0193, 0213, 0373, 0533. Several of those XSS fixes exist on the 3.3.x line (`3.3.1` through `3.3.5`) as well as on 4.x. RUSTSEC-2026-0193 says the MathML `annotation-xml` issue needs `math` and `annotation-xml` enabled, and also needs one of a listed set of raw-text tags, including `iframe`. Plume’s `SafeString` whitelist adds `iframe`, `video`, `audio`, `label`, and `input`. The fetched `safe_string.rs` does not add `math` or `annotation-xml`. Other Ammonia XSS advisories on 3.2.0 do not all share that tag condition.
- **Rocket `0.4.10`:** OSV reports no Rocket advisory on that version. RUSTSEC-2020-0028 is patched in `>= 0.4.5`. RUSTSEC-2021-0044 is patched in `>= 0.4.7`.
- **reqwest `0.11.10`, Tantivy `0.13.3`, Clap `2.34.0`, ldap3 `0.10.4`, Riker `0.4.2`, Ructe `0.14.0`, `activitystreams` `0.7.0-alpha.20`, rsass `0.24.0`, gettext `0.4.0`, WebFinger `0.4.1`, serde `1.0.137`, wasm-bindgen `0.2.80`:** OSV reports no advisory on those exact versions.

Rocket 0.4.10’s lock entry `rocket_http` depends on `hyper` `0.10.16` and `cookie` `0.11.4`. Those are Rocket internals. They matter because Plume uses Rocket private cookies (`add_private` / `get_private` on `user_id`) and because Hyper 0.10 is the HTTP parser under this server. OSV reports RUSTSEC-2021-0078, RUSTSEC-2021-0079, and RUSTSEC-2022-0022 on `hyper` `0.10.16`. Those Hyper advisories list fixes on 0.14. OSV also reports RUSTSEC-2026-0594 on `cookie` `0.11.4`. That advisory lists `cookie` `>= 0.11.3, < 0.12.0` and says the nonce-reuse condition is a process that `fork()`s and then adds private cookies on the forking thread. The same advisory states “Rocket is not affected,” based on a Rocket 0.5.4 test. Plume 0.7.2 is Rocket 0.4 and was not the version that advisory tested.

### Cores that are significantly out of date

Significant: nightly rustc, Rocket 0.4 / `rocket_contrib` / `rocket_i18n`, Diesel 1.4, Tantivy 0.13, Lettre 0.9, reqwest 0.11, Clap 2, dotenv (unmaintained), Riker (unpublished since 2020), `activitystreams` 0.7 alpha (stalled), Ructe 0.14, rsass 0.24, ldap3 0.10, Ammonia 3.2, Syntect 4.6, the pulldown-cmark 0.8 fork, wasm-bindgen / web-sys 2022 patches, Tokio 1.18.

Same line or frozen at crates.io latest: serde 1, tracing 0.1, r2d2 0.8, scheduled-thread-pool 0.2, gettext 0.4, `lettre_email` 0.9.

The cores that dominate any later upgrade of this release are Rocket, Diesel, the nightly pin, Tantivy, Lettre, and reqwest. `main` does not move those off the 0.7.2 series except for Rocket `0.4.10` → `0.4.11`.

## Sources

**Plume 0.7.2, tag commit `9a824f06c3bc7e38309138212baa9857cd44a8a1`**

- Repository. https://git.joinplu.me/Plume/Plume
- Tag API. https://git.joinplu.me/api/v1/repos/Plume/Plume/git/refs/tags/0.7.2
- Annotated tag. https://git.joinplu.me/api/v1/repos/Plume/Plume/git/tags/ff4243d8176fa4f1fc68179730cb137adbeb6836
- Tag commit. https://git.joinplu.me/api/v1/repos/Plume/Plume/git/commits/9a824f06c3bc7e38309138212baa9857cd44a8a1
- Release. https://git.joinplu.me/api/v1/repos/Plume/Plume/releases/tags/0.7.2 and https://git.joinplu.me/Plume/Plume/releases/tag/0.7.2
- Tags list. https://git.joinplu.me/api/v1/repos/Plume/Plume/tags
- Root manifest. https://git.joinplu.me/Plume/Plume/raw/tag/0.7.2/Cargo.toml
- Lockfile. https://git.joinplu.me/Plume/Plume/raw/tag/0.7.2/Cargo.lock
- Workspace manifests. https://git.joinplu.me/Plume/Plume/raw/tag/0.7.2/plume-models/Cargo.toml and the matching `plume-cli`, `plume-api`, `plume-common`, `plume-front`, `plume-macro` URLs
- `rust-toolchain`, `Dockerfile`, `README.md`, `CHANGELOG.md`, `build.rs`, `diesel.toml`, `.cargo/config.toml`, `script/plume-front.sh`, `script/wasm-deps.sh`. Same tag raw tree
- `src/main.rs`, `src/mail.rs`, `src/inbox.rs`, `src/routes/mod.rs`, `src/routes/well_known.rs`, `src/routes/session.rs`, `src/routes/medias.rs`, `src/api/mod.rs`, `src/template_utils.rs`
- `templates/base.rs.html`
- `plume-models/src/lib.rs`, `db_conn.rs`, `schema.rs`, `config.rs`, `users.rs`, `posts.rs`, `safe_string.rs`, `plume_rocket.rs`, `migrations.rs`, `search/searcher.rs`, `search/actor.rs`, `remote_fetch_actor.rs`
- `plume-common/src/lib.rs`, `activity_pub/mod.rs`, `activity_pub/request.rs`, `activity_pub/sign.rs`, `utils.rs`
- `plume-cli/src/main.rs`
- `plume-front/src/lib.rs`, `plume-front/src/editor.rs`
- `plume-macro/src/lib.rs`
- GitHub mirror metadata. https://api.github.com/repos/Plume-org/Plume and tag ref https://api.github.com/repos/Plume-org/Plume/git/refs/tags/0.7.2

**Unreleased `main`, comparison only**

- Root and `plume-models` / `plume-common` / `plume-front` manifests, `rust-toolchain`, `Cargo.lock`, `CHANGELOG.md`. https://git.joinplu.me/Plume/Plume/raw/branch/main/Cargo.toml and sibling raw URLs
- HEAD commit API. `befea20fdfb279c30cf2e61a98a2d52ed17752d8`

**crates.io and docs.rs, fetched 21 December 2026**

- Crate API `https://crates.io/api/v1/crates/<name>` for rocket, rocket_contrib, rocket_i18n, diesel, r2d2, ructe, tantivy, activitystreams, activitystreams-ext, lettre, lettre_email, reqwest, clap, dotenv, dotenvy, gettext, gettext-macros, serde, serde_json, wasm-bindgen, web-sys, wasm-pack, rsass, ldap3, scheduled-thread-pool, riker, tracing, tracing-subscriber, webfinger, atom_syndication, openssl, bcrypt, tokio, chrono, syntect, ammonia, pulldown-cmark, multipart, validator, cookie
- Version API pages for the locked releases named in the tables, including `rocket/0.4.10`, `rocket/0.4.11`, `rocket/0.5.0`, `rocket/0.5.4`, `diesel/1.4.8`, `diesel/2.0.0`, `diesel/2.2.3`, `diesel/2.3.8`, `diesel/2.3.10`, `diesel/2.4.1`, `lettre/0.9.6`, `lettre/0.10.0`, `lettre/0.11.26`, `reqwest/0.11.10`, `reqwest/0.11.27`, `clap/2.34.0`, `clap/3.0.0`, `clap/4.0.0`, `activitystreams/0.7.0-alpha.20`, `activitystreams/0.6.2`, `ructe/0.14.0`, `ructe/0.15.0`, `wasm-pack` version list
- Rocket 0.4.10 docs. https://docs.rs/rocket/0.4.10/rocket/
- Ructe 0.14.0 docs. https://docs.rs/ructe/0.14.0/ructe/
- rocket_i18n 0.4.1 docs. https://docs.rs/rocket_i18n/0.4.1/rocket_i18n/
- Clap 2.34.0 docs. https://docs.rs/clap/2.34.0/clap/
- Diesel 1.4.8 docs. https://docs.rs/diesel/1.4.8/diesel/
- Live Rocket site. https://rocket.rs/ (latest release named `0.6.0-rc.1`, 21 Nov 2026)
- Live Diesel site. https://diesel.rs/

**Rust toolchains**

- https://static.rust-lang.org/dist/channel-rust-stable.toml (`date = "2026-11-27"`, rustc `1.100.1 (20ddd0171 2026-11-25)`)
- https://static.rust-lang.org/dist/channel-rust-nightly.toml (`date = "2026-12-21"`, rustc `1.103.0-nightly (47a8f579a 2026-12-20)`)
- https://static.rust-lang.org/dist/2022-01-27/channel-rust-nightly.toml (`date = "2022-01-27"`, rustc `1.60.0-nightly (6abb6385b 2022-01-26)`)

**Advisories**

- RUSTSEC-2021-0141. https://rustsec.org/advisories/RUSTSEC-2021-0141.html and https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/dotenv/RUSTSEC-2021-0141.md
- Rocket advisories. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/rocket/RUSTSEC-2020-0028.md and `RUSTSEC-2021-0044.md`
- Diesel advisories. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/diesel/ including `RUSTSEC-2021-0037.md`, `RUSTSEC-2024-0365.md`, `RUSTSEC-2026-0111.md`, `RUSTSEC-2026-0134.md`, `RUSTSEC-2026-0135.md`, `RUSTSEC-2026-0136.md`, `RUSTSEC-2026-0137.md`, `RUSTSEC-2026-0172.md`
- Lettre advisories. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/lettre/ including `RUSTSEC-2021-0069.md`, `RUSTSEC-2026-0560.md`, `RUSTSEC-2026-0562.md`
- cookie RUSTSEC-2026-0594. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/cookie/RUSTSEC-2026-0594.md
- Ammonia advisories. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/ammonia/ including `RUSTSEC-2026-0193.md`
- Hyper advisories. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/hyper/ including `RUSTSEC-2021-0078.md`
- OSV queries. https://api.osv.dev/v1/query for the lockfile versions named above
- Riker repository metadata. https://api.github.com/repos/riker-rs/riker

## Not established in this pass

No 0.7.2 binary was rebuilt. Lockfile versions are the “last build” record for a Cargo build of the tag. The official Gitea tarballs and the Docker image were not unpacked, so the rustc and wasm-pack that produced those published artifacts were not read from the binaries.

`cargo install wasm-pack` in the 0.7.2 Dockerfile has no version pin. The crates.io newest wasm-pack on or before 12 May 2022 was 0.10.2; that is a registry bound, not a recorded install from the release job.

RUSTSEC texts for every 2026 Lettre advisory were not all matched line by line against Lettre 0.9 APIs. OSV’s hit list and the advisories that name 0.9 functions are what this note uses.

RUSTSEC-2026-0594 says Rocket is not affected, from a Rocket 0.5.4 test. Whether Rocket 0.4 in Plume matches that conclusion was not tested. Plume’s `SafeString` adds `iframe` and does not add `math` or `annotation-xml` in the fetched source. Other Ammonia 3.2.0 XSS advisories were not mapped tag by tag onto that whitelist.

Transitive copies of reqwest 0.9 / 0.10, Tantivy 0.14, Hyper 0.12 / 0.13 / 0.14, and Tokio 0.1 / 0.2 are lockfile facts. Their own current versions were not tabulated.

`main` dependency bumps other than the core framework comparison above were not fully listed.
