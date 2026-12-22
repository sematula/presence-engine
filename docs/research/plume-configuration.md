# Plume instance configuration

A Plume instance is configured by three stores that the process reads at start: a `.env` file (or the same keys already in the process environment), rows in the SQL database, and files under the working directory (`static/`, `search_index`, compiled translations). `plume` and `plm` both load `.env` through the `dotenv` crate, then read a process-wide `CONFIG` built in `plume-models/src/config.rs`. Environment values are fixed for the life of the process, so changing them needs a restart. Instance name, descriptions, registration, and default license live on the local `instances` row and an admin can change them in the web UI without a restart. There is no `Rocket.toml` in the tree. There is no `plm instance update`. Compile-time Cargo features choose Postgres or SQLite, optional Japanese search (`search-lindera`), and, on `main` after 0.7.2, optional S3 media storage.

The latest tagged release is **0.7.2** (11–12 May 2022). Canonical `main` is **0.7.3-dev** at `befea20fdfb279c30cf2e61a98a2d52ed17752d8` (8 April 2025). Official docs last moved on 23 February 2023 and still describe 0.7.x. This note treats `main` as the source of current behavior and records where 0.7.2, the docs, and the published Docker image differ.

This note records how Plume is configured. Presence inherits that configuration surface. The working tree is this repository. This note does not recommend adopting Plume.

## Revision read

Fetched on 21 December 2026. Docs pages do not carry a last-updated date. HTTP `Date` on the live docs was 21 December 2026. The documentation repository HEAD is older than that fetch.

| Source | What it is |
| --- | --- |
| Canonical git `https://git.joinplu.me/Plume/Plume`, branch `main`, `befea20fdfb279c30cf2e61a98a2d52ed17752d8`, 2025-04-08 19:12:31 +0000 | HEAD. Merge of search-init deadlock fix. Root `Cargo.toml` version `0.7.3-dev`. 212 commits after tag `0.7.2` |
| Tag `0.7.2`, commit `9a824f06c3bc7e38309138212baa9857cd44a8a1`, 2022-05-12 04:29:46 +0900 | Latest tag. Gitea release published 2022-05-11T19:29:48Z, marked prerelease, assets `plume-postgres.tar.gz` and `plume-sqlite.tar.gz` |
| GitHub mirror `Plume-org/Plume` | Same `main` SHA. API `pushed_at` 2025-04-08T19:40:59Z. Description: canonical host is git.joinplu.me; GitHub is a mirror. Not archived |
| Docs site `https://docs.joinplu.me/` and the pages listed in Sources | Live HTML. `/environment/` and `/en-us/environment/` are the same 27324-byte page. `/contributing/` and `/en-us/contributing/` returned 404; `/contribute/` returned 200 |
| Docs git `https://git.joinplu.me/Plume/documentation`, `main` `bc2b9acfc4705b3990d6cb278a33ad84173e185e`, 2023-02-23 12:47:01 +0000 | Source of the live docs. `source/environment.html.md`, `source/CLI.html.md`, `source/docker.sample.env`, compose samples |
| Docker Hub `plumeorg/plume:latest` | `last_updated` 2023-04-16T07:32:17Z, linux/amd64. Tag `0.7.2` last updated 2022-05-11. S3 support landed on git 2023-05-12, after that `latest` rebuild |

`https://docs.joinplu.me/en-us/installation/config/` is the same page as `/installation/config/`. The same identity holds for `/cli/`, Docker, and source-install URLs.

## How configuration is loaded

`plume` (`src/main.rs`) calls `dotenv::dotenv()`, then `tracing_subscriber::fmt::init()`, then parses CLI args. The first use of `CONFIG` is the database pool. `CONFIG` is a `lazy_static` in `plume-models/src/config.rs`. `plm` (`plume-cli/src/main.rs`) parses arguments first, then loads `.env`, then opens `CONFIG.database_url`. Both print `Configuration read from …` or `no .env was found`. The `plume` help text says the process should start in the directory that contains `.env` and `static`.

`dotenv` 0.15.0 loads `.env` from the current directory or its parents. Whether a key already present in the process environment wins over the file was not confirmed from the fetched dotenv page.

Every environment-backed option is read once into `CONFIG`. Changing `.env` requires restarting `plume` (and `plm` the next time it runs). Database-backed instance settings that the admin UI writes are re-cached immediately (`Instance::cache_local`).

Who can change what:

| Store | Who changes it | Restart |
| --- | --- | --- |
| `.env` / process environment | Operator with filesystem or container access | Yes for a running `plume` |
| `instances` and related admin tables | Instance admin (settings) or moderator (users, blocks, email blocklist) via web UI; operator via `plm` | No for UI writes that recache |
| User profile and blog rows | The logged-in user or blog author | No |
| `static/css`, logos, media files, search index | Operator on disk; users upload media through the UI | Themes and logos: next request for files already on disk; `DEFAULT_THEME` and `PLUME_LOGO*` need restart |
| Cargo features | Whoever builds the binary | Rebuild |

## Environment variables and `.env`

Official catalog: `https://docs.joinplu.me/environment/`, matching `source/environment.html.md` at docs commit `bc2b9acf`. Sample for a source install: `.env.sample` at `main` `befea20`. Sample for Docker: `https://docs.joinplu.me/docker.sample.env`.

Documented defaults and source defaults are listed separately when they differ. “Since” is what the docs page states.

### Process, database, and HTTP

| Key | Documented default | Source default at `main` `befea20` | Type / notes |
| --- | --- | --- | --- |
| `BASE_URL` | Domain, or IP and port. Used in federation | If unset: `127.0.0.1:` plus `ROCKET_PORT` or `7878` | String. `plm instance new` uses it when `--domain` is omitted. Federation URLs are `https://` plus this value (`plume_models::ap_url`) |
| `DATABASE_URL` | Postgres `postgres://plume:plume@localhost/plume`; SQLite `plume.db` | Postgres: `postgres://plume:plume@localhost/plume`. SQLite: `plume.sqlite` | Chosen by the compile-time `postgres` or `sqlite` feature |
| `MIGRATION_DIRECTORY` | `migrations/postgres` or `migrations/sqlite` | Not read by `plume` or `plm` at this revision | Docs, `.env.sample`, Docker sample, and diesel CLI examples still name it. Migrations are compiled in by `import_migrations!` from `migrations/postgres` or `migrations/sqlite` according to the database feature (`plume-macro/src/lib.rs`). `plm migration run --path` is a working-directory path, default `.` |
| `ROCKET_ADDRESS` | `0.0.0.0` | `localhost` if unset | Plume always calls `set_address`. `.env.sample` sets `127.0.0.1`. Docker sample sets `0.0.0.0` |
| `ROCKET_PORT` | `7878` | `7878` | `u16` |
| `ROCKET_SECRET_KEY` | Docs: if unset, regenerated on restart and sessions drop | Required. Missing or invalid key becomes `InvalidRocketConfig::SecretKey`; `plume` unwraps `CONFIG.rocket` | 256-bit base64, per Rocket 0.4.11 `set_secret_key` |
| `FORM_SIZE` | `32768` “(32MiB)” | `"128"`, then `128 * 1024` bytes on Rocket’s `forms` limit | Integer. Source unit is kibibytes. Rocket `Limits` stores bytes. Rocket’s own default `forms` limit is 32 KiB |
| `ACTIVITY_SIZE` | Named; no default on the docs page | `"1024"`, then `1024 * 1024` bytes on Rocket’s `json` limit | Integer kibibytes. ActivityPub bodies use the JSON limit |
| `DB_MAX_SIZE` | `10`. Since v0.5.0 | If unset, pool builder leaves r2d2 default | `u32`. r2d2 0.8.10 documents `max_size` default 10 |
| `DB_MIN_IDLE` | Same as `DB_MAX_SIZE`. Since v0.5.0 | Passed through as `Option<u32>`; unset is `None` | r2d2 documents `min_idle` default `None`, equivalent to `max_size` |
| `SIGNUP` | `password`. Since 0.7.1. `email` needs mail | `SignupStrategy::default()` is `Password`. Parse accepts `password` or `email` only | Restart required |
| `RUST_LOG` | `info` | Not set by Plume. `.env.sample` contains `RUST_LOG=info`. `fmt::init()` filters on `RUST_LOG` | tracing-subscriber 0.3.10 `EnvFilter::from_default_env` uses `LevelFilter::ERROR` when the variable is absent |
| `SEARCH_INDEX` | `search_index` | `search_index` | Directory |
| `MEDIA_UPLOAD_DIRECTORY` | `./static/media`. Docs: Plume will not create it | `static/media` | Used when S3 is not configured. `build.rs` creates `static/media` at compile time |
| `DEFAULT_THEME` | Directory name under `static/css` | `default-light` | Docs page does not print the source default |

### Search tokenizers (since v0.5.0)

| Key | Documented default | Source default |
| --- | --- | --- |
| `SEARCH_TAG_TOKENIZER` | `whitespace`. Values: `simple`, `ngram`, `whitespace`, `lindera` | `Whitespace`, unless `SEARCH_LANG=ja` |
| `SEARCH_CONTENT_TOKENIZER` | `simple`. Same values | `Simple`, unless `SEARCH_LANG=ja` |
| `SEARCH_LANG` | Only `ja`. Experimental. Requires `search-lindera` | If `ja` and the feature is off, process panics. If `ja` and the feature is on, tag and content default to Lindera; property tokenizer is Ngram. Any other value is ignored |

`lindera` without the feature panics. Unknown tokenizer strings fall back to the default for that field. Property tokenizer is always Ngram and has no environment key. Changing tokenizers requires a rebuild of the search index (`plm search init` / `refill`) as well as a restart; the docs do not spell out that refill step for tokenizer changes.

### Mail

Mail config is present only when `MAIL_SERVER`, `MAIL_USER`, and `MAIL_PASSWORD` are all set (`get_mail_config`). `MAIL_ADDRESS` is not part of `MailConfig`.

| Key | Documented | Source |
| --- | --- | --- |
| `MAIL_SERVER` | SMTP host | Required for `MailConfig` |
| `MAIL_PORT` | “the SMTP port number”. Changelog: introduced in 0.7.1 | If unset: lettre `SUBMISSIONS_PORT` (465). Also accepts `smtp` (25), `submission` (587), `submissions` (465), or an integer |
| `MAIL_USER` | Username | Required for `MailConfig` |
| `MAIL_PASSWORD` | Password | Required for `MailConfig` |
| `MAIL_HELO_NAME` | EHLO/HELO name | Default `localhost` |
| `MAIL_ADDRESS` | From address | Read later in `src/mail.rs` `build_mail`. If unset, `MAIL_USER@MAIL_SERVER`. If that also fails, `build_mail` panics |

`SmtpClient::new_with_addr` always uses `ClientSecurity::Wrapper` (implicit TLS), not STARTTLS (`plume-models/src/lib.rs`).

Docs environment page: mail is used for password reset from the web UI; `plm users reset-password` sends nothing. That paragraph does not mention email sign-up. Source `SIGNUP=email` sends a registration mail (`src/routes/email_signups.rs`) and needs a working mailer. Password-reset and sign-up links are built as `https://{BASE_URL}/…`.

In Rocket production mode, a missing mailer logs a warning (`src/main.rs`). `debug-mailer` prints mail to stdout instead of SMTP.

### Logo

Paths are relative to `static/`. Operator-only. Restart required.

| Key | Source default when unset |
| --- | --- |
| `PLUME_LOGO` | `icons/trwnh/feather/plumeFeather256.png` for the header. Custom value also fills the web manifest |
| `PLUME_LOGO_FAVICON` | Custom `PLUME_LOGO` if set, otherwise `icons/trwnh/feather-filled/plumeFeatherFilled64.png` |
| `PLUME_LOGO_{size}` | Built-in feather PNGs at 48, 72, 96, 144, 160, 192, 256, 512, plus the SVG. Source accepts any `PLUME_LOGO_` suffix that parses as `u64`, not only the documented size list |

Docs list sizes 48, 72, 96, 144, 160, 192, 256, 512.

The instance row has no icon column. The public “instance icon” is this logo configuration plus the instance name.

### LDAP (docs: since v0.6.0)

Enabled only when both `LDAP_ADDR` and `LDAP_BASE_DN` are set. One without the other panics.

| Key | Default |
| --- | --- |
| `LDAP_ADDR` | none |
| `LDAP_BASE_DN` | none |
| `LDAP_USER_NAME_ATTR` | `cn` |
| `LDAP_USER_MAIL_ATTR` | `mail` |
| `LDAP_TLS` | `false`. True values: `1`, `true`, `TRUE`. False: `0`, `false`, `FALSE`. Anything else panics |

Bind DN is `{LDAP_USER_NAME_ATTR}={username},{LDAP_BASE_DN}`. Login auto-registers a local user with no password hash when LDAP bind succeeds (`plume-models/src/users.rs`). Config still creates an administrator with `plm users new --admin`.

`LDAP_TLS` is stored on `LdapConfig`. `ldap_login` and `ldap_register` call `LdapConn::new(&ldap.addr)` and never read `ldap.tls`. Search requests attribute `ldap.mail_attr`, then reads `entry.attrs.get("mail")`, so a non-default `LDAP_USER_MAIL_ATTR` does not match the attribute lookup.

### Present in source, absent from the environment docs page

| Key | Role | Default / rule |
| --- | --- | --- |
| `PROXY_URL` | Outbound HTTP proxy for federation fetches. Changelog: proxy support in 0.7.0 | Unset means no proxy. Parsed as a URL |
| `PROXY_DOMAINS` | Comma-separated domains; proxy applies to those hosts and their subdomains | Unset means `reqwest::Proxy::all` |
| `S3_BUCKET`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | Enable S3 media. All three required if any is set | Feature `s3`. Incomplete set panics. Without the feature, any of the three panics |
| `S3_REGION` | Region | `us-east-1` |
| `S3_HOSTNAME` | Endpoint host | `{region}.amazonaws.com` |
| `S3_PROTOCOL` | `http` or `https` | `https` |
| `S3_PATH_STYLE` | Path-style URLs | `false` |
| `S3_DIRECT_DOWNLOAD` | Browser fetches the bucket | `false`. Direct download with `http` and no alias panics |
| `S3_ALIAS_HOST` | HTTPS host used for direct download URLs | unset |

S3 support is commit `54af93d8fff19d55a55df8ad2ea26e9c31b27419` (2023-05-12), after tag 0.7.2. Release 0.7.2 `Cargo.toml` default features are only `postgres`. `main` default features are `postgres` and `s3`.

### Present in samples or other tools, not read as Plume config

| Key | Where it appears | What actually reads it |
| --- | --- | --- |
| `USE_HTTPS=1` | `docker.sample.env` | No match in the Plume `main` tree |
| `POSTGRES_PASSWORD`, `POSTGRES_USER`, `POSTGRES_DB` | Docker `.env`, loaded into the Postgres container via `env_file` | The official Postgres image, not Plume |
| `MIGRATION_DIR` | Snap `set-environment` for SQLite | Typo relative to `MIGRATION_DIRECTORY`; neither name is read by current `plm migration` |
| Snap keys `base-url`, `db.type`, `db.url`, `listen.address`, `listen.port`, `enabled` | `snap set plume …` | Snap hooks export `BASE_URL`, `DATABASE_URL`, and related process env. Docs: `sudo snap install --edge plume` |

## Rocket variables that look like Plume config

Plume depends on Rocket 0.4.11. `get_rocket_config` starts from `RocketConfig::active()`, then overwrites address, port, secret key, and the `forms` / `json` limits.

Rocket 0.4.11 `Config::active()`:

- Reads `Rocket.toml` from the working directory if present. The Plume tree has no `Rocket.toml`.
- Selects the environment from `ROCKET_ENV`. If unset, debug builds use development and release builds use production.
- Development default address is `localhost`. Staging and production default address is `0.0.0.0`. Default port in all three is **8000**. Plume’s overlay replaces port with 7878.
- Default secret key is generated. Plume then requires `ROCKET_SECRET_KEY` and calls `set_secret_key`.

Other Rocket keys (`ROCKET_WORKERS`, `ROCKET_LOG`, `ROCKET_KEEP_ALIVE`, timeouts, TLS in Rocket itself) remain whatever `Config::active()` loaded. Plume’s environment page documents only `ROCKET_ADDRESS`, `ROCKET_PORT`, and `ROCKET_SECRET_KEY`. Plume does not terminate TLS; reverse-proxy docs put certificates on nginx, Apache, Caddy, or IIS.

`ROCKET_ENV` also matters inside Plume: the missing-mail warning runs only when `environment.is_prod()`.

## Database: instances and related tables

Schema at `main`: `plume-models/src/schema.rs`. Latest Postgres migration directory name: `2022-01-29-154457_add_not_null_constraint_to_email_blocklist`. No later schema migrations exist on `main`.

### `instances`

| Column | Set by | Notes |
| --- | --- | --- |
| `id` | insert | |
| `public_domain` | `plm instance new --domain` or `BASE_URL` | Not editable in the admin form or in `Instance::update` |
| `name` | `plm instance new --name`; later admin UI | Required, min length 1 |
| `local` | `true` for the local row | Remote instances are learned through federation |
| `blocked` | Moderator UI `POST /admin/instances/<id>/block` | Federation block |
| `creation_date` | database | |
| `open_registrations` | `--private` on `plm instance new` (flag clears it); admin checkbox “Allow anyone to register here” | SQL default `t` since `2018-07-27-125558_instance_customization` |
| `short_description`, `long_description` | Admin UI, Markdown | `plm instance new` writes empty strings |
| `short_description_html`, `long_description_html` | Rendered on update | |
| `default_license` | `plm instance new --default-license` (CLI default `CC-BY-SA`); admin UI | SQL default became `CC-BY-SA` in `2018-10-06-161151_change_default_license` (previously `CC-0`) |

`plm instance new` writes `NewInstance` and creates the local actor user `__instance__`. There is no CLI subcommand that updates an existing instance. Admin `POST /admin` updates name, `open_registrations`, both descriptions, and `default_license`, then recaches the local instance.

Registration is the conjunction of `open_registrations` and `SIGNUP`. Closed registration is the instance row. Sign-up mechanism (`password` vs confirmed email) is the environment.

### Other tables that hold operator or user settings

| Table | What is stored | Who writes it |
| --- | --- | --- |
| `users` | Profile, `role` (0 admin, 1 moderator, 2 normal, 3 instance), `preferred_theme`, `hide_custom_css` | `plm users new`; user edit UI; admin user actions |
| `blogs` | Title, summary, `icon_id`, `banner_id`, `theme` | Blog author UI |
| `email_blocklist` | Blocked addresses | Moderator UI |
| `medias` | Paths / remote URLs | Upload UI |
| `timeline_definition`, `lists`, `list_elems` | Custom timelines and filter lists | Web UI and, on `main`, `plm timeline` / `plm lists` |
| `email_signups` | Pending email registrations | Sign-up flow when `SIGNUP=email` |
| `apps`, `api_tokens` | API clients | API, not instance config |
| `__diesel_schema_migrations` | Applied migration versions | `plm migration run` |

On startup, `plume` panics if migrations are pending and tells the operator to run `plm migration run`.

## CLI `plm`

Documented commands: `https://docs.joinplu.me/cli/` and `source/CLI.html.md`. Source commands at `main`: `instance`, `users`, `search`, `migration`, plus `timeline` and `lists` added after 0.7.2 (`plm lists` / `plm timeline` commits December 2022–January 2023). Docs do not list `timeline` or `lists`. `plume-cli` 0.7.2 has no default Cargo features; the database feature must be passed at build time.

Operator runs `plm` in the instance directory (or passes `--path`). `plm` needs a reachable database. Search commands also read `CONFIG.search_tokenizers` and `CONFIG.search_index`.

### Documented commands

| Command | Writes | Notes |
| --- | --- | --- |
| `plm instance new` | Local `instances` row | `--domain`/`-d`, `--name`/`-n`, `--default-license`/`-l` (default `CC-BY-SA`), `--private`/`-p`. Domain falls back to `BASE_URL`, then a prompt |
| `plm users new` | Local user | `--name`, `--display-name`, `--bio`, `--email`, `--password`, `--admin`. Source also has `--moderator`/`-m`, omitted from docs |
| `plm users reset-password` | Password hash | Docs list `--user, -p` and `--password, -p`. Source uses `--user`/`-u` and `--password`/`-p`. Example on the docs page uses `-u` |
| `plm search init` | Search directory | Docs: `--path`. Source also has `--force`/`-f`. With `--path`, source uses `{path}/search_index`, not `SEARCH_INDEX`. Without `--path`, uses `CONFIG.search_index` |
| `plm search refill` | Rebuilds documents in an existing index | Same path rule as `init` |
| `plm search unlock` | Deletes Tantivy lock files | Without `--path`, `CONFIG.search_index`. With `--path`, source uses the path as the index directory itself, not `{path}/search_index` |
| `plm migration run` | Applies compiled migrations | `--path` default `.` |
| `plm migration redo` | Reverts and reapplies the latest compiled migration | Same `--path` |

### Commands on `main` that the CLI docs omit

`plm timeline new|edit|delete|repopulate` and `plm lists new|delete|add|rm`. These change timeline and list rows. They are administration, not process environment.

There is still no `plm instance update` on `main`.

## Web UI

Admin routes are in `src/routes/instance.rs`. Templates: `templates/instance/admin.rs.html`, `admin_header.rs.html`.

**Admin** (`Role::Admin`) at `/admin` can change, without touching `.env`:

- Instance name
- Open registrations
- Short description (Markdown)
- Long description (Markdown)
- Default article license

Moderators who open `/admin` get the moderation view, not that form (`InclusiveAdmin` vs `Moderator` guards).

**Admin or moderator**:

- `/admin/instances`: list federated instances, block or unblock
- `/admin/users`: search local users; grant or revoke admin (admin only) or moderator; ban (deletes the user and, for a local user, adds the email to the blocklist)
- `/admin/emails`: email blocklist add and delete

The docs “Instance administration” guide, at this fetch, only covers themes and `DEFAULT_THEME`. It does not describe the settings form.

**Logged-in user** (`/@/<name>/edit`): display name, email, summary, preferred instance theme, “Never load blogs custom themes”. Password change is the reset flow, not this form. Username is not on the form.

**Blog author** (`/~/blog/edit`): title, description, icon, banner, custom theme, delete. Docs “Manage a blog”: blog themes apply on this instance only and are not federated.

What the web UI cannot change: `BASE_URL` / `public_domain`, listen address, database URL, mail, LDAP, S3, search tokenizers, `SIGNUP`, secret key, logo environment keys, `DEFAULT_THEME`. Those stay with the operator.

## Docker and compose

Docs: `https://docs.joinplu.me/installation/with/docker/`. Operator downloads compose YAML and `docker.sample.env` from docs.joinplu.me, copies the env file to `.env`, then runs migrations, search init, `instance new`, and `users new` through `docker-compose run`.

Compose sample (`docker-compose.sample.yml`):

- `postgres:10.5`, `env_file: .env`, volume `./data/postgres`
- `plumeorg/plume:latest`, `env_file: .env`, volumes `./data/plume/static/media`, `./.env` → `/app/.env`, `./search_index`
- Publish `127.0.0.1:7878:7878`

ARM samples swap the image to `registry.lollipopcloud.solutions/arm32v7/plume` or `…/arm64v8/plume`. Same volumes and ports.

The image `Dockerfile` at `main` builds with `--no-default-features --features postgres` for both `plume` and `plm`. That image is Postgres-only, without `search-lindera`, and without `s3` even though `main` default features include `s3`. Runtime image is `debian:stable-slim` with `libssl1.1`. `EXPOSE 7878`. Working directory `/app`. `CMD ["plume"]`.

Docker `.env` therefore holds both Plume keys and Postgres container keys. Compose does not use Docker secrets. Persistence is the three bind mounts above. Restart policy `unless-stopped`.

Published `latest` (2023-04-16) is older than `main` HEAD (2025-04-08) and older than the S3 commit (2023-05-12). The update-with-Docker page still says to replace the version tag with `0.7.1`. The source-update page still says the latest tag is `0.7.1` and `git pull origin master`. The default branch on both forges is `main`.

## Compile-time Cargo features

Root `Cargo.toml` at `main`:

| Feature | Default on `main` | Default on tag 0.7.2 | Effect |
| --- | --- | --- | --- |
| `postgres` | yes | yes | Diesel Postgres. Mutually exclusive with `sqlite` (`plume-models` compile_error) |
| `sqlite` | no | no | Diesel SQLite. Snap builds this feature |
| `s3` | yes | absent | `rust-s3`. Source install docs still show `--features DATABASE` only |
| `search-lindera` | no | no | `lindera-tantivy`. Required for `lindera` tokenizer and `SEARCH_LANG=ja` |
| `debug-mailer` | no | no | Log mail instead of SMTP. Development guide |
| `test` | no | no | Extra `/test` routes |

Docs source install: `cargo install --no-default-features --features DATABASE`, and the same for `plume-cli`. Windows notes still pin `diesel_cli` 1.3.0 and nightly `2020-01-15`. `rust-toolchain` at `main` is `nightly-2022-07-19`. Changelog unreleased section: “Bump Rust to nightly 2022-07-19”.

`plume-cli` features: `postgres`, `sqlite`, `search-lindera`, and on `main` `s3`. CLI must be built with the same database (and tokenizer / S3) features as the server if those env keys will be used: `CONFIG` initialization panics on Lindera or S3 keys when the feature is off.

Nix flake at `main` builds version `0.7.3-dev` with nightly Rust, wasm-pack, Postgres, and SQLite in the dev shell. The flake was not fully audited for which database feature the package uses.

## Filesystem layout

The process expects to run with:

| Path | Role |
| --- | --- |
| `.env` | Instance environment |
| `static/` | Built assets. `static_files` serves `static/…`. Not stored in git; `build.rs` fills it |
| `static/css/<theme>/theme.css` | Instance theme. `theme_files` serves `/static/cached/<build>/css/…` |
| `static/css/blog-<name>/theme.css` | Blog theme by naming convention in `list_blog_themes` |
| `static/media` or `MEDIA_UPLOAD_DIRECTORY` | Local uploads. Docker mounts `./data/plume/static/media` here |
| `search_index` or `SEARCH_INDEX` | Tantivy index. Docker mounts `./search_index` |
| `migrations/postgres` or `migrations/sqlite` | Present for operators and diesel CLI; `plm` uses compiled-in SQL |
| `po/plume/*.po`, `po/plume-front/*.po` | Translations compiled into the binaries (`compile_i18n!`). Languages listed in `src/main.rs` |
| `assets/themes/` | SCSS sources compiled into `static/css` at build |
| `assets/icons/` | Copied into `static` at build |

`build.rs` compiles each non-underscore `.scss` / `.sass` under `assets/themes` to `static/css/<dir>-<file-stem>/theme.css`. Shipped themes: `default/light.scss` → `default-light`, `default/dark.scss` → `default-dark`, and `blog-monospace`.

Theme docs: instance themes live in `static/css/NAME`; blog themes in `static/css/blog-NAME`; the only required file is `theme.css`. Admin places theme directories on disk. Users pick an instance theme. Blog authors pick a blog theme.

At `main`, both the user theme selector and the blog theme selector call `Instance::list_themes()`, which **drops** directories whose names start with `blog-`. `list_blog_themes()` exists and is unused by those templates. A blog theme installed as `static/css/blog-NAME` therefore does not appear in the blog edit dropdown in this revision. User `hide_custom_css` still controls whether a stored `blogs.theme` stylesheet is linked.

Translations: gettext catalogs in `po/`, Crowdin project 352097. Changing a translation means rebuilding, not editing `.env`.

## Reverse proxy and TLS

Plume listens HTTP on `ROCKET_ADDRESS`:`ROCKET_PORT`. Docs reverse-proxy index: Caddy, nginx, Apache, IIS. Sample nginx terminates TLS on 443, proxies to `http://localhost:7878/`, sets `Host`, `X-Real-IP`, `X-Forwarded-For`, `X-Forwarded-Proto`, and `client_max_body_size 10m`. Apache sample proxies to `127.0.0.1:7878`. Caddy v2 sample: `reverse_proxy localhost:7878`. systemd unit sample runs `plume` as user `plume` with `WorkingDirectory=/home/plume/Plume`.

`plume_models::ap_url` always prefixes `https://`. Password-reset and email-signup links do the same. The operator’s public site is expected to be HTTPS even though the app itself speaks HTTP to the proxy.

IIS docs include an experimental subdirectory install and say Plume does not officially support a subdirectory.

Outbound `PROXY_URL` is a client proxy for Plume’s federation HTTP, separate from the inbound reverse proxy.

Snap install generates `ROCKET_SECRET_KEY` into `${SNAP_COMMON}/rocket-secret-key` and stores SQLite, media, and the search index under `${SNAP_DATA}`. Snap listen address and port are snap settings exported as `ROCKET_ADDRESS` and `ROCKET_PORT`. Those two exports in `snap/local/set-environment` are assigned in the shell and are not marked `export` in the script as fetched.

YunoHost install is the package `https://github.com/YunoHost-Apps/plume_ynh`. That package’s own config surface was not read in this pass.

## Project maintenance status

| Fact | Evidence |
| --- | --- |
| Latest tag | `0.7.2`, 12 May 2022 on the tag commit; Gitea release 11 May 2022 |
| `main` version string | Root crate `0.7.3-dev`. `plume-models` and `plume-cli` crates still say `0.7.2` |
| Last commit on canonical `main` | 8 April 2025 |
| Docs repo last commit | 23 February 2023 |
| Docker `latest` | 16 April 2023 |
| Releases marked prerelease | Every Gitea release from 0.2.0-alpha-1 through 0.7.2 |
| Docs vs source | See conflicts below. Docs CLI, environment, Docker, and update pages match the docs git from February 2023, not `main` in April 2025 |

Unreleased changelog on `main` lists i18n, RTL header, blog slug changes, and several federation and moderation fixes. It does not list S3, `plm lists`, or `plm timeline`, even though those landed on `main` after 0.7.2.

## Documented defaults versus source defaults

| Item | Docs / samples | Source at `main` |
| --- | --- | --- |
| `ROCKET_ADDRESS` default | `0.0.0.0` | `localhost` |
| `FORM_SIZE` default | `32768` (32MiB) | 128, applied as 128 KiB |
| SQLite `DATABASE_URL` default | `plume.db` | `plume.sqlite` |
| `ROCKET_SECRET_KEY` unset | Regenerated each restart | `plume` fails to start |
| `MIGRATION_DIRECTORY` | Required in samples | Unused by `plume` / `plm` |
| `MEDIA_UPLOAD_DIRECTORY` default | `./static/media` | `static/media` |
| `RUST_LOG` default | `info` | tracing-subscriber ERROR unless the operator or `.env.sample` sets `info` |
| `MAIL_PORT` default | Docs omit the default | 465 (`submissions`) |
| Mail uses | Password reset only | Password reset and `SIGNUP=email` |
| S3, `PROXY_URL`, `PROXY_DOMAINS` | Not on the environment page | Implemented |
| `USE_HTTPS` | In Docker sample | Unused |
| `plm users reset-password --user` short flag | `-p` in the argument list | `-u` |
| `plm users new --moderator` | Absent | Present |
| `plm search init --force` | Absent | Present |
| `plm timeline`, `plm lists` | Absent | Present on `main` |
| Default Cargo features | Docs: pass `DATABASE` | `main` also enables `s3` unless `--no-default-features` |
| Update docs version | `0.7.1` | Latest tag `0.7.2`; `main` is `0.7.3-dev` |
| Source update branch | `git pull origin master` | Default branch `main` |

## What is stored where

| Concern | Environment / `.env` | Database | Disk |
| --- | --- | --- | --- |
| Public hostname | `BASE_URL` | `instances.public_domain` (must match for a coherent instance) | |
| Listen socket | `ROCKET_*` | | |
| Cookie / CSRF key | `ROCKET_SECRET_KEY` | | Snap: `rocket-secret-key` file |
| Database DSN and pool | `DATABASE_URL`, `DB_*` | The database itself | SQLite file if used |
| Instance identity and registration | `SIGNUP` for mechanism | name, descriptions, license, `open_registrations` | |
| Mail, LDAP, outbound proxy, S3 | yes | | |
| Search | index path and tokenizers | | Tantivy directory |
| Media | directory or S3 keys | `medias` rows | files or bucket objects |
| Themes and logo | `DEFAULT_THEME`, `PLUME_LOGO*` | user/blog theme columns | `static/css`, `static/icons` |
| Translations | | | compiled from `po/` |
| TLS certificates | | | reverse proxy |

## Sources

**Canonical Plume tree, `main` `befea20fdfb279c30cf2e61a98a2d52ed17752d8`, 2025-04-08.** Tag `0.7.2` is `9a824f06c3bc7e38309138212baa9857cd44a8a1`.

- Repository. https://git.joinplu.me/Plume/Plume
- GitHub mirror metadata. https://github.com/Plume-org/Plume and https://api.github.com/repos/Plume-org/Plume
- Root manifest and features. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/Cargo.toml
- Tag `0.7.2` manifest. https://git.joinplu.me/Plume/Plume/src/tag/0.7.2/Cargo.toml
- `.env.sample`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/.env.sample
- `plume-models/src/config.rs`, `schema.rs`, `instance.rs`, `signups.rs`, `users.rs`, `db_conn.rs`, `migrations.rs`, `lib.rs`, `medias.rs`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/plume-models/src
- `plume-models/Cargo.toml`, `plume-cli/Cargo.toml`, `plume-cli/src/*.rs`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/plume-cli
- `src/main.rs`, `src/mail.rs`, `src/routes/instance.rs`, `src/routes/user.rs`, `src/routes/blogs.rs`, `src/routes/medias.rs`, `src/routes/mod.rs`, `src/routes/email_signups.rs`, `src/routes/session.rs`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/src
- Templates `templates/instance/admin.rs.html`, `admin_header.rs.html`, `users/edit.rs.html`, `blogs/edit.rs.html`, `base.rs.html`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/templates
- `build.rs`, `Dockerfile`, `Dockerfile.dev`, `CHANGELOG.md`, `rust-toolchain`, `diesel.toml`, `flake.nix`, `crowdin.yml`. Same commit tree.
- Snap hooks and `snapcraft.yaml`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/snap
- Migrations `migrations/postgres/2018-04-22-093322_create_instances`, `2018-07-27-125558_instance_customization`, `2018-10-06-161151_change_default_license`, `2019-06-19-141114_themes`. https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/migrations/postgres
- `plume-macro/src/lib.rs` (`import_migrations!`). https://git.joinplu.me/Plume/Plume/src/commit/befea20fdfb279c30cf2e61a98a2d52ed17752d8/plume-macro/src/lib.rs
- S3 commit `54af93d8fff19d55a55df8ad2ea26e9c31b27419`, 2023-05-12. Lists/timeline CLI commits 2022-12-17 and 2023-01-01.
- Gitea releases API. https://git.joinplu.me/api/v1/repos/Plume/Plume/releases
- Gitea repo API. https://git.joinplu.me/api/v1/repos/Plume/Plume

**Official documentation, fetched 21 December 2026. Docs git `bc2b9acfc4705b3990d6cb278a33ad84173e185e`, 2023-02-23.**

- Docs home. https://docs.joinplu.me/
- Environment. https://docs.joinplu.me/environment/
- Configuring Plume. https://docs.joinplu.me/installation/config/ and https://docs.joinplu.me/en-us/installation/config/
- CLI. https://docs.joinplu.me/cli/ and https://docs.joinplu.me/en-us/cli/
- Docker install. https://docs.joinplu.me/installation/with/docker/
- Source install. https://docs.joinplu.me/installation/with/source-code/
- Installation index. https://docs.joinplu.me/installation/
- Prebuilt. https://docs.joinplu.me/installation/with/prebuilt/
- Snap. https://docs.joinplu.me/installation/with/snap/
- YunoHost. https://docs.joinplu.me/installation/with/yunohost/
- systemd. https://docs.joinplu.me/installation/init/systemd/
- Reverse proxy index, nginx, Caddy, Apache, IIS. https://docs.joinplu.me/installation/proxy/ https://docs.joinplu.me/installation/proxy/nginx/ https://docs.joinplu.me/installation/proxy/caddy/ https://docs.joinplu.me/installation/proxy/apache/ https://docs.joinplu.me/installation/proxy/iis/
- Instance administration. https://docs.joinplu.me/guide/instance-administration/
- Creating themes. https://docs.joinplu.me/guide/creating-themes/
- Manage a blog. https://docs.joinplu.me/guide/manage-a-blog/
- Development. https://docs.joinplu.me/contribute/development/
- Contribute index. https://docs.joinplu.me/contribute/
- Update index, Docker update, source update. https://docs.joinplu.me/update/ and pages under that path
- Release process. https://docs.joinplu.me/organization/release-process/
- API. https://docs.joinplu.me/API/
- Docker samples. https://docs.joinplu.me/docker-compose.sample.yml https://docs.joinplu.me/docker.sample.env https://docs.joinplu.me/docker-compose.sample.arm32v7.yml https://docs.joinplu.me/docker-compose.sample.arm64v8.yml
- Docs repository. https://git.joinplu.me/Plume/documentation

**Dependency documentation used for defaults Plume inherits**

- Rocket 0.4.11 `Config`, `Config::active`, `Limits`. https://docs.rs/rocket/0.4.11/rocket/config/struct.Config.html https://docs.rs/rocket/0.4.11/rocket/config/struct.Limits.html and source https://docs.rs/crate/rocket/0.4.11/source/src/config/config.rs
- tracing-subscriber 0.3.10 `fmt::init` and `EnvFilter`. https://docs.rs/tracing-subscriber/0.3.10/tracing_subscriber/fmt/fn.init.html https://docs.rs/tracing-subscriber/0.3.10/tracing_subscriber/filter/struct.EnvFilter.html
- r2d2 0.8.10 `Builder` defaults (`max_size` 10, `min_idle` None). https://docs.rs/r2d2/0.8.10/r2d2/struct.Builder.html
- lettre 0.9.6 SMTP ports 25, 587, 465. https://docs.rs/lettre/0.9.6/lettre/smtp/index.html
- dotenv 0.15.0 `dotenv()`. https://docs.rs/dotenv/0.15.0/dotenv/fn.dotenv.html
- Docker Hub tags. https://hub.docker.com/r/plumeorg/plume and https://hub.docker.com/v2/repositories/plumeorg/plume/tags/latest

## Not established by a primary source in this pass

`https://docs.joinplu.me/contributing/` and `/en-us/contributing/` returned 404. Contribution docs live under `/contribute/`.

dotenv 0.15 overwrite-versus-keep for variables already in the environment was not confirmed from the fetched function page.

Whether Rocket reads `ROCKET_ADDRESS` from the environment before Plume’s `set_address` overlay does not change the listen address: Plume always sets address from `ROCKET_ADDRESS` or `localhost`. Other `ROCKET_*` keys were not exhaustively listed from Rocket’s parser in this pass; Rocket 0.4 documents `Rocket.toml` and `ROCKET_ENV`.

YunoHost package configuration, Snap Store channel metadata beyond the in-tree snap files and the install docs page, and the Lollipop Cloud ARM image build were not opened.

`LDAP_TLS` is parsed. No call site in `users.rs` reads the stored flag. Whether `ldap3` 0.11 would honor TLS from the URL scheme of `LDAP_ADDR` alone was not tested.

Blog theme selection against a live instance was not run. The template and `list_themes` filter are the source evidence.

No `plm --help` binary from a local build was executed. CLI flags are from `plume-cli` source and the docs CLI page.

Prebuilt tarball contents for 0.7.2 were not unpacked. Gitea lists `plume-postgres.tar.gz` and `plume-sqlite.tar.gz`.

The Nix flake package feature set was not fully read.

Translated docs locales were not compared with the English pages.
