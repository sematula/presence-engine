# Presence

Presence is a new publishing application. This repository is the working codebase for that application.

The starting tree is [Plume](https://github.com/Plume-org/Plume), the federated ActivityPub blogging engine written by the Plume contributors. Plume already runs, stores posts, serves an admin interface, and federates. Presence uses that running application as a functional basis from which features can be iterated.

Credit for the inherited design, implementation, translations, documentation, and community work belongs to the original Plume authors and contributors. The upstream project, documentation, and history remain at [joinplu.me](https://joinplu.me/), [docs.joinplu.me](https://docs.joinplu.me/), and [Plume-org/Plume](https://github.com/Plume-org/Plume). This fork is licensed under the GNU Affero General Public License v3.0, the same license as Plume.

Presence has no long-term intent to maintain Plume's original design philosophy. The inherited architecture, product assumptions, and project identity are historical context for the current code. Presence will follow its own product direction as features are added and the application is reshaped.

## Inherited stack

The current tree is still the Plume application at `0.7.3-dev`:

- Rust, with the Rocket framework and Diesel for the database
- Ructe templates, WebAssembly, and SCSS on the front end
- ActivityPub federation
- PostgreSQL-compatible storage, including the local YugabyteDB Compose stack in this repository

The binaries, environment variables, and on-disk layout still use Plume's names. That is the working system this application starts from.

## Local stack

YugabyteDB and the application container run from this repository. Rockcraft builds the application image from this tree. Generate a Rocket secret with `openssl rand -base64 32`.

```sh
rockcraft pack
rockcraft.skopeo --insecure-policy copy oci-archive:plume_0.7.3_amd64.rock docker-daemon:plume:latest
cp plume.env.example plume.env
# set ROCKET_SECRET_KEY in plume.env
docker compose up -d yugabyte
docker compose run --rm --entrypoint /bin/plm plume migration run
docker compose run --rm --entrypoint /bin/plm plume search init
docker compose run --rm --entrypoint /bin/plm plume instance new -d '127.0.0.1:7878' -n 'Presence' -l 'CC-BY-SA'
docker compose run --rm --entrypoint /bin/plm plume users new -n 'admin' -N 'Admin' -b 'Local admin' -e 'admin@localhost' -p 'change-me' --admin
docker compose up -d
```

The app listens at `http://127.0.0.1:7878`. Yugabyte YSQL listens at `127.0.0.1:5433`.

`plume.env` holds local secrets and is not committed. `plume.env.example` is the template.

The Rockcraft build uses the inherited nightly toolchain and lockfile. It installs `wasm-pack` with the stable compiler first, then builds with `nightly-2022-07-19`. `vendor/conv-0.3.3` restores the `std` feature that `chomp` still requests after crates.io corrected the `conv` 0.3.3 metadata.

On a first start, `plume` stops if migrations are pending. Run the `plm` commands above before leaving the application container up.
