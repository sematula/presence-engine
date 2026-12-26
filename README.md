# Presence Engine

Presence Engine is alpha. Expect breaking changes.

Presence Engine is a Collaboration Network: a social network focused on collaborative, productive efforts. This repository is the working codebase.

The starting tree is [Plume](https://github.com/Plume-org/Plume), the federated ActivityPub blogging engine written by the Plume contributors. Plume already runs, stores posts, serves an admin interface, and federates. Presence Engine uses that running application as a functional basis from which features can be iterated.

Credit for the inherited design, implementation, translations, documentation, and community work belongs to the original Plume authors and contributors. The upstream project, documentation, and history remain at [joinplu.me](https://joinplu.me/), [docs.joinplu.me](https://docs.joinplu.me/), and [Plume-org/Plume](https://github.com/Plume-org/Plume). This fork is licensed under the GNU Affero General Public License v3.0, the same license as Plume.

Presence Engine has no long-term intent to maintain Plume's original design philosophy. The inherited architecture, product assumptions, and project identity are historical context for the current code. Presence Engine will follow its own product direction as features are added and the application is reshaped.

The current tree stores articles and notes in one `content` table; that storage layout is subject to change. Notes federate as ActivityPub `Note` objects. Comments stay replies on articles. Blogs are a publication container and the ActivityPub `Group`. An Application is a separate publication container and the ActivityPub `Application` actor. Organizations are ActivityPub `Organization` actors; members may attach an organization to content. Canonical ActivityPub ids stay on the instance domain as path IDs.

GUI and public HTML are out of the current increment. Inherited Ructe templates, the WASM front end, and SCSS still build, but Loco does not serve login, admin, or organization HTML.

## Stack

The current tree is Presence Engine at `0.7.3-dev`:

- Rust, with Loco 1.4 (Axum) and Diesel for the database
- ActivityPub federation
- PostgreSQL-compatible storage, including the local YugabyteDB Compose stack in this repository
- Inherited Ructe templates, WebAssembly, and SCSS, still compiled and not served as the product HTTP surface

The binaries are `presence` and `prs`. Environment lives in `presence.env`.

## Development compile

Primary edit-compile cycles compile the Rust workspace on the host. A Rockcraft pack still starts LXD, refreshes the part tree, rebuilds the WASM frontend, runs two `cargo install`s, and writes the OCI image. That loop is for the container. Ordinary Rust changes compile with Cargo.

Ordinary host compile needs the pinned toolchain in [`rust-toolchain`](rust-toolchain) (`1.100.1`) and the native build packages the rock uses: `build-essential`, `clang`, `gettext`, `libpq-dev`, `libssl-dev`, `openssl`, and `pkg-config`.

```sh
cargo build --locked --no-default-features --features postgres
cargo build --locked -p presence-cli --no-default-features --features postgres
```

The inherited WASM front end still builds when needed:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
wasm-pack build --target web --release presence-front
```

`build.rs` still compiles Ructe templates and copies `presence-front/pkg` into `static/` when that WASM build is present. Ordinary host `cargo build` and `./script/dev.sh build` do not require the WASM step. These commands write `target/` in this tree. Leave `~/.cache/dev-seanmatula/presence-rockcraft` for Rockcraft packs so the two caches stay separate.

[`script/dev.sh`](script/dev.sh) wraps the same cargo commands with the environment below. `./script/dev.sh doctor` lists missing host packages, `check` and `build` compile, `test` runs the app tests, and `run` and `prs` start the app and the CLI.

Pack with `./script/rockcraft-pack.sh` when the image is needed: runtime packages, Pebble, Compose, or a check that the rock still builds.

## Run on the host

Day-to-day work runs the host-built binary against the Yugabyte container. The `presence` container is not needed, and a second listener on port 7878 conflicts with it.

```sh
cp presence.env.example presence.env      # once; set ROCKET_SECRET_KEY
docker compose up -d yugabyte yugabyte-init
docker compose stop presence        # if the image container is running
./script/dev.sh prs migration run
./script/dev.sh prs search init     # once
./script/dev.sh prs instance new -d '127.0.0.1:7878' -n 'Presence Engine' -l 'CC-BY-SA'
./script/dev.sh prs users new -n 'admin' -N 'Admin' -b 'Local admin' -e 'admin@localhost' -p 'change-me' --admin
./script/dev.sh run
```

`script/dev.sh` loads `presence.env` and then points `DATABASE_URL` at `postgres://yugabyte:yugabyte@127.0.0.1:5433/presence` and `ROCKET_ADDRESS` at `127.0.0.1`. `presence.env` itself keeps the compose-network host `yugabyte` for the container. Export `DATABASE_URL` or `ROCKET_ADDRESS` before the command to override either. The script compiles in a synced copy at `~/.cache/dev-seanmatula/presence-host` (override with `DEV_BUILD_DIR`) rather than in place, because the parent repo's `Cargo.toml` makes `gettext-macros` look for `po/` in the parent directory; it copies `po/` back afterwards. Incremental builds still work. The binaries run with this directory as the working directory, so `static/`, `migrations/`, and `search_index` stay here. The first migration run after a schema change applies to the same Yugabyte volume the container uses.

Create a local organization with `./script/dev.sh prs organizations new -n acme -t 'Acme' -u admin`, attach a hostname with `./script/dev.sh prs organizations domain -n acme -d orgdomain.com`, and add a member with `./script/dev.sh prs organizations member -n acme -u admin`. Organization actor documents are served at `/o/<name>/`. The inherited aliased-host HTML view is not served.

Create a local Application with `./script/dev.sh prs applications new -n demo -t 'Demo Application'`. Re-running `applications new` for the same name refreshes that local Application's actor, inbox, and outbox IDs from `BASE_URL`. Application actor documents are served at `/a/<name>/`. WebFinger resolves `acct:<name>@<host>` to that actor. When `USE_HTTPS=0`, those IDs use `http`.

Authorize a remote actor to Follow that Application with `./script/dev.sh prs applications authorize -n demo --follower 'https://remote.example/a/reader/'`. POST Follow to `/a/<name>/inbox`. An authorized Follow is auto-Accepted and listed at GET `/a/<name>/followers`. An unauthorized Follow is refused.

Publish Application articles and notes with `prs`, without a blog:

```sh
./script/dev.sh prs applications article -n demo -t 'Hello Application' -c 'Body of the article' --slug hello-application
./script/dev.sh prs applications note -n demo -c 'A short Application update'
./script/dev.sh prs applications update -n demo --slug hello-application -t 'Updated title' -c 'Updated body'
./script/dev.sh prs applications update -n demo --note 1 -c 'Updated note'
./script/dev.sh prs applications delete -n demo --slug hello-application
./script/dev.sh prs applications delete -n demo --note 1
```

GET `/a/<name>/<slug>/` returns the Article, GET `/a/<name>/log/<id>/` returns the Note, and GET `/a/<name>/outbox` lists those published objects.

Loco serves `/_ping`, `/_health`, and `/_readiness`. Remounted ActivityPub routes include Person, Blog, Organization, and Application actor documents, Person, Blog, and Application outboxes, article, note, and comment objects, Person, Application, and shared inboxes, Application followers, WebFinger, NodeInfo, and host-meta. Canonical actor and article IDs keep their trailing slash. Unsigned GET of those documents returns ActivityPub.

## Local stack

YugabyteDB and the application container run from this repository. Rockcraft builds the application image from this tree. Boot still requires `ROCKET_SECRET_KEY`; generate a value with `openssl rand -base64 32` until that leftover check is removed.

```sh
./script/rockcraft-pack.sh
rockcraft.skopeo --insecure-policy copy oci-archive:presence_0.7.3_amd64.rock docker-daemon:presence:latest
cp presence.env.example presence.env
# set ROCKET_SECRET_KEY in presence.env
docker compose up -d yugabyte
docker compose run --rm --entrypoint /bin/prs presence migration run
docker compose run --rm --entrypoint /bin/prs presence search init
docker compose run --rm --entrypoint /bin/prs presence instance new -d '127.0.0.1:7878' -n 'Presence Engine' -l 'CC-BY-SA'
docker compose run --rm --entrypoint /bin/prs presence users new -n 'admin' -N 'Admin' -b 'Local admin' -e 'admin@localhost' -p 'change-me' --admin
docker compose up -d
```

The app listens at `http://127.0.0.1:7878`. Yugabyte YSQL listens at `127.0.0.1:5433`.

`presence.env` holds local secrets and is not committed. `presence.env.example` is the template.

The Rockcraft build uses the pinned stable toolchain in [`rust-toolchain`](rust-toolchain) (`1.100.1`) and the lockfile. `script/rockcraft-pack.sh` keeps rustup, the Cargo registry, and `CARGO_TARGET_DIR` on the host under `~/.cache/dev-seanmatula/presence-rockcraft`, so a later pack reuses those compilers and artifacts.

Rockcraft does not compile crates. Each pack re-runs the `override-build` in [`rockcraft.yaml`](rockcraft.yaml), and Cargo decides what is stale. Unchanged crates.io dependencies are reused when `CARGO_HOME` and `CARGO_TARGET_DIR` still hold matching fingerprints. A change in a local crate rebuilds that crate and the crates that depend on it. `cargo install --path` always builds the local package, and `--force` always reinstalls `presence` and `prs` into the rock. `rockcraft clean` deletes the LXD packing instance; the host cache is what survives that.

`vendor/conv-0.3.3` restores the `std` feature that `chomp` still requests after crates.io corrected the `conv` 0.3.3 metadata.

Crate-cache behaviour, Rockcraft rebuilds, and the host-compile recommendation are recorded in [`docs/research/rockcraft-build-caches.md`](docs/research/rockcraft-build-caches.md).

On a first start, `presence` stops if migrations are pending. Run the `prs` commands above before leaving the application container up.
