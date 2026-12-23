# Rocket 0.5.4 bump

Historical note. This Rocket 0.5.4 slice later landed, and Presence [#4](https://github.com/sematula/presence-engine/issues/4) then removed Rocket. Current `main` is Loco-only at `1c916912`. The investigation below is the 21 December 2026 snapshot, when the note still said the bump was in progress.

Bump the Presence tree from Rocket 0.4.11 to stable Rocket 0.5.4. This slice is for short-term stability, a predictable compiler and HTTP stack, and security patches on the maintained Rocket line. Presence starts from Plume and then iterates toward a larger content-publication platform. Rocket 0.5.4 keeps the running application on a maintained server while that work proceeds.

Work in this repository. That tree is Presence `0.7.3-dev`, inherited from Plume, with Rocket lock `0.4.11` and [`rust-toolchain`](../../rust-toolchain) `nightly-2022-07-19`. The fedblog API (a separate repository) already uses Axum 0.8 and is out of scope. Local storage is Yugabyte YSQL through Diesel 1.4; that connection path stays.

Target Rocket **0.5.4**, crates.io `max_stable_version` on 21 December 2026, published 2026-11-19, `rust_version` 1.89. `0.6.0-rc.1` is the newest publish and is not stable.

The earlier plan in this file also replaced ActivityPub in the same slice. That replacement is a later slice. This document now stops at a working Rocket 0.5.4 server. Mid-term, after that bump, Presence can move onto Loco; that plan is in [presence-loco-mid-term.md](presence-loco-mid-term.md).

## Why 0.5.4

Rocket 0.4.11 last published on 2022-05-26 and is the end of the 0.4 line. Presence still needs nightly features for that server: `decl_macro` and `proc_macro_hygiene` in [`src/main.rs`](../../src/main.rs) and [`plume-front/src/lib.rs`](../../plume-front/src/lib.rs), plus `proc_macro_hygiene` in [`plume-models/src/lib.rs`](../../plume-models/src/lib.rs).

The current lock still binds `rocket_http` 0.4.11 to `hyper` `0.10.16` and `cookie` `0.11.5`. Those Hyper 0.10 advisories list fixes on Hyper 0.14. RUSTSEC-2026-0594 on the `cookie` 0.11 line states that Rocket is not affected, from a Rocket 0.5.4 test. Rocket 0.5.4 is the current stable release on the line that receives patches. The [Rocket 0.5 upgrade guide](https://rocket.rs/v0.5/guide/upgrading/) describes 0.5 as a migration onto a stable, async core with stability and security improvements. The version string alone does not compile.

## Current HTTP surface

Presence does not use a Rocket 0.5 companion set. It combines:

- `rocket` `0.4.11` and `rocket_contrib` `0.4.11` with `json`
- `rocket_i18n` `0.4.1` for the `I18n` guard
- `rocket_csrf` git rev `0.1.2` for the CSRF fairing in [`src/main.rs`](../../src/main.rs)
- private `user_id` cookies through `add_private` / `get_private`
- Ructe templates, Diesel 1.4, blocking reqwest, and local search and media

`FromRequest` impls live on `Authorization`, `ContentLen`, `Password`, `Email`, `User`, `PlumeRocket`, `DbConn`, `Headers`, `ApRequest`, `Admin`, `InclusiveAdmin`, `Moderator`, and `ApiToken`. `SignedJson` is the `FromData` type. Responders include `Ructe`, `ApiError`, `ErrorPage`, `ThemeFile`, and `ActivityStream`.

## Rocket 0.5.4 upgrade

Follow the [Rocket 0.5 upgrade guide](https://rocket.rs/v0.5/guide/upgrading/). This is a source migration.

1. **Toolchain and manifests.** Point [`rust-toolchain`](../../rust-toolchain) at a stable compiler that satisfies 1.89. Remove Rocket-era `#![feature(decl_macro, proc_macro_hygiene)]` from [`src/main.rs`](../../src/main.rs), [`plume-models/src/lib.rs`](../../plume-models/src/lib.rs), and [`plume-front/src/lib.rs`](../../plume-front/src/lib.rs). Also remove the remaining nightly features that would keep the tree off stable: `never_type` and `box_patterns` in `plume-models`, and `associated_type_defaults` in [`plume-common/src/lib.rs`](../../plume-common/src/lib.rs). Set `rocket = { version = "0.5.4", features = ["json", "secrets"] }` in the root, `plume-models`, and `plume-common` manifests. Drop `rocket_contrib`. Update [`rockcraft.yaml`](../../rockcraft.yaml) and the CircleCI pin so the image and CI build on that stable toolchain. `plume-front` WASM still needs a `wasm32-unknown-unknown` target.

2. **Launch and config.** Replace `rocket::custom(...).launch()` with `rocket::custom(figment)` and `#[launch]` or `#[rocket::main]`. Rewrite [`get_rocket_config`](../../plume-models/src/config.rs) for Rocket 0.5’s Figment `Config`: keep `ROCKET_ADDRESS`, `ROCKET_PORT`, required `ROCKET_SECRET_KEY`, and the `FORM_SIZE` / `ACTIVITY_SIZE` limits. Default listen port stays 7878. `DATABASE_URL` stays on Yugabyte YSQL at port 5433.

3. **Request traits.** Convert the `FromRequest` impls, `SignedJson` `FromData`, responders, and the CSRF fairing to Rocket 0.5 signatures with `#[rocket::async_trait]`. `NamedFile` reads become async. Keep private `user_id` cookies; that is why `secrets` is required. Scan mounts for 0.5 routing changes: default ranks, Kleene `..` segments, and query strings parsed as forms.

4. **Blocking I/O.** Handlers are all synchronous today, and many run Diesel, blocking reqwest, WebFinger, SMTP, LDAP, Tantivy, or S3 on the request thread. Rocket 0.5 requires that work to leave the async worker: wrap Diesel and other blocking calls in `rocket::tokio::task::spawn_blocking`. Keep the current r2d2 pool in [`plume-models/src/db_conn.rs`](../../plume-models/src/db_conn.rs). `rocket_sync_db_pools` 0.2.0 depends on Diesel `^2.4.0`, so it stays out of this slice with the Diesel 1.4 models.

5. **Companions that cannot stay on 0.4.**
   - `rocket_i18n` 0.4.1 is tied to Rocket 0.4. Replace the `I18n` guard with a small Rocket 0.5 guard over the existing gettext catalogs. `PlumeRocket` currently extracts `rocket_i18n::I18n`.
   - `rocket_csrf` is a Rocket 0.4 git dependency. `rocket_csrf_token` 0.3.5 pins `rocket = "=0.5.0"` and last published in January 2024, and it expects forms to carry the token explicitly. Port the current fairing behavior in-tree: verify POST, skip `/inbox`, `/@/<name>/inbox`, and `/api`, and keep injecting tokens into HTML forms.
   - Keep Ructe. Do not switch templates to `rocket_dyn_templates`.

6. **Verify Rocket.** `cargo test` for the Presence workspace, then exercise login cookies, a CSRF-protected form POST, an inbox POST without CSRF, JSON API, and ActivityPub `Accept` negotiation against a local `plume` process on the Yugabyte Compose stack.

## Later: ActivityPub replacement

After Rocket 0.5.4 builds and verifies, a later slice can replace the stalled federation stack with maintained `activitypub_federation`. That library is async and already depends on reqwest 0.12 and Tokio 1, which fit Rocket 0.5.

Presence currently combines:

- `activitystreams` `=0.7.0-alpha.20` and `activitystreams-ext` for types
- `webfinger` `0.4.1` for discovery
- hand-rolled HTTP signatures and digests in [`plume-common/src/activity_pub/sign.rs`](../../plume-common/src/activity_pub/sign.rs) and [`request.rs`](../../plume-common/src/activity_pub/request.rs)
- inbox dispatch in [`src/inbox.rs`](../../src/inbox.rs) and [`plume-models/src/inbox.rs`](../../plume-models/src/inbox.rs)

The 21 December 2026 research pick was `activitypub_federation` 0.6.6. Framework adapters exist only for Axum and Actix Web, so a Rocket server needs a thin inbox adapter. The optional `diesel` feature requires Diesel `^2.2.1`; Presence is still Diesel 1.4. Depend with `default-features = false`. Keep [`SafeString`](../../plume-models/src/safe_string.rs) on inbound content. Keep public URL shapes (`/@/user/`, `/~/blog/`). That work is outside the 0.5.4 bump.

## Out of scope

Diesel 2, Tantivy, Lettre, Ructe, and the rest of the inherited stack stay as they are unless a Rocket 0.5 compile forces a direct dependency bump. Do not retarget the HTTP server to Axum or Loco in this slice. Loco is the mid-term application-framework addition in [presence-loco-mid-term.md](presence-loco-mid-term.md). Do not take Rocket 0.6-rc. Do not change federation URL layout. Do not replace ActivityPub in this slice. Yugabyte remains the HA and distribution starting point for SQL; this bump does not make the app process, search index, or media store highly available.

## Implementation checklist

- [ ] Move `presence/` to stable Rust and Rocket 0.5.4 with `json` and `secrets`; drop `rocket_contrib` and Rocket 0.4 nightly features
- [ ] Update `rust-toolchain`, Rockcraft, and CI to the stable compiler used for that build
- [ ] Migrate launch, Figment config, `FromRequest` / `FromData` / `Responder` / `Fairing`, cookies, and blocking I/O to Rocket 0.5
- [ ] Replace `rocket_i18n` and `rocket_csrf` with Rocket 0.5 equivalents that preserve locale selection and CSRF form injection
- [ ] Build and test the Rocket 0.5.4 server: login cookie, CSRF form, inbox exception, JSON API, AP content negotiation
