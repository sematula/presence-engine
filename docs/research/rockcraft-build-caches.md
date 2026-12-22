# Rockcraft build caches during frequent rebuilds

Official Rockcraft documentation describes a parts lifecycle, a managed LXD or Multipass packing environment, and a later `rockcraft pack` as another run of that lifecycle. It does not publish a page about compiler caches, Cargo homes, or keeping `target/` across packs. Craft Parts documentation, which Rockcraft bundles, describes per-part `src`, `build`, and `install` directories and a package cache used during pull. Skip, update, and rerun behaviour, LXD instance reuse, and what a rebuild recopies are visible in the Rockcraft 1.22.2 snap sources. Bind-mounting host rustup, Cargo, or compiler directories into the packing instance is undocumented.

This note answers the cache questions from official Canonical sources, then records Cargo’s crate cache, Presence’s current pack path, and the recommendation that primary Presence compile cycles run on the host. It does not recommend changing the pack script.

## Revision read

Read on 21 December 2026.

| Source | What it is |
| --- | --- |
| [Rockcraft 1.22 documentation](https://documentation.ubuntu.com/rockcraft/en/stable/) | Stable docs. Title “Rockcraft 1.22 documentation”. Last updated 3 November 2026. `https://documentation.ubuntu.com/rockcraft/en/stable/` redirects to `https://ubuntu.com/containers/rockcraft/docs/1/` |
| [Rockcraft latest / dev documentation](https://documentation.ubuntu.com/rockcraft/en/latest/) | Title “Rockcraft dev documentation”. Last updated 4 December 2026. Same 113 document names as stable. Redirects to `https://ubuntu.com/containers/rockcraft/docs/latest/` |
| [canonical-rockcraft.readthedocs.io](https://canonical-rockcraft.readthedocs.io/en/stable/) | `/en/stable/` and `/en/latest/` returned HTTP 404 on this date |
| [Craft Parts stable documentation](https://documentation.ubuntu.com/craft-parts/stable/) | Shared parts machinery. Last updated 10 November 2026 |
| [Snapcraft 9.3 parts lifecycle](https://documentation.ubuntu.com/snapcraft/stable/explanation/parts-lifecycle/) | Used only because Rockcraft’s lifecycle page defers further lifecycle detail to Snapcraft. Last updated 25 November 2026 |
| [Cargo FAQ](https://doc.rust-lang.org/cargo/faq.html) | Incremental crate rebuilds. “if you type `cargo build` twice the second one shouldn’t rebuild your crates.io dependencies” |
| [cargo-install](https://doc.rust-lang.org/cargo/commands/cargo-install.html) | `--path` always builds and installs; `--force` always reinstalls; `--path` uses the workspace `target` unless `--target-dir` or `CARGO_TARGET_DIR` is set |
| [Cargo build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html) | Target directory layout, `CARGO_TARGET_DIR`, profile subdirectories |
| Installed snap `rockcraft` 1.22.2 | Bundled `craft_parts` 2.38.3, `craft_application` 7.5.1, `craft_providers` 3.8.2. Inspected only where the docs are silent |

Charmcraft docs were not used. Rockcraft does not defer cache or rebuild questions to Charmcraft.

Citation labels used below:

- **(a)** Official Rockcraft docs
- **(b)** Craft Parts or Craft Application docs, including Craft Parts pages bundled inside the Rockcraft docs
- **(c)** Source code of Rockcraft, Craft Parts, Craft Application, or Craft Providers
- **(d)** Undocumented or not found

## Summary of official guidance

A later `rockcraft pack` is the documented way to rebuild after an application change. Tutorials update the app and run `rockcraft pack` again. If the new rock does not pick up the change, they say to run `rockcraft clean` and pack again. `rockcraft clean` with no part names removes the packing environment. `--destructive-mode` builds on the current host. `--use-lxd` builds in an LXD container. LXD is the default provider.

The docs do not describe incremental compiler caches, host bind-mounts of language caches, or a `rockcraft try` command. Speed advice in the official pages is limited to packing again, using lifecycle `--shell` / `--debug` while investigating a failure, and cleaning when a rebuild does not take effect.

## 1. Kinds of caches

### (a) Official Rockcraft docs

Rockcraft’s own search index has no hits for `cache`, `caches`, or `cached`. The bundled Craft Parts lifecycle page says pull places source and external dependencies “into a package cache area.” [Lifecycle details](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/explanation/lifecycle/)

The overlay step installs `overlay-packages` into an overlay of the base filesystem. [Overlay step](https://documentation.ubuntu.com/rockcraft/en/stable/explanation/overlay-step/)

The npm plugin documents a `self-contained` build attribute that installs dependencies “from pre-cached tarballs” produced by npm-use parts. That cache is an offline package set inside the project, not a host compiler cache. [npm plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/npm_plugin/)

The Cargo-use plugin “sets up a local cargo registry for Rust crates” for use with the Rust plugin. [Cargo-use plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/cargo_use_plugin/)

### (b) Craft Parts docs

Craft Parts `LifecycleManager` takes `cache_dir`: “The path to store cached packages and files. If not specified, a directory under the application name entry in the XDG base directory will be used.” [Lifecycle manager](https://documentation.ubuntu.com/craft-parts/stable/reference/lifecycle_manager/)

Craft Parts also publishes generated API pages for `craft_parts.packages.apt_cache` and `craft_parts.sources.cache`. Those pages are library reference, not a Rockcraft user guide. [Craft Parts package reference](https://documentation.ubuntu.com/craft-parts/stable/reference/gen/craft_parts/)

The Craft Parts explanation of parts says that after pull the working directory contains a `state` file and per-part `src`, `build`, and `install` directories, plus `stage` and `prime`. [Parts](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/explanation/parts/)

### (c) Source only

Craft Application stores an application cache at the user cache path for the app name (`rockcraft`). That directory is passed to Craft Parts as `cache_dir`. (`craft_application/application.py`, snap 1.22.2)

Craft Parts uses that cache for downloaded source files keyed by checksum (`craft_parts/sources/cache.py`, `sources/base.py`) and for apt package handling (`packages/apt_cache.py`).

Overlay processing keeps downloaded overlay packages in `overlay/packages` and mounts that directory as a package-cache layer (`craft_parts/overlays/overlay_manager.py`, `dirs.py`).

The npm plugin can consume tarballs from `backstage/npm-cache`. The Rust plugin sets `CARGO_HOME` to `<work_dir>/cargo` only when `backstage/cargo-registry` already exists, which is the Cargo-use path (`plugins/npm_plugin.py`, `plugins/rust_plugin.py`).

Craft Providers can mount a host pip cache into a managed instance when the base is constructed with `cache_path`. Rockcraft 1.22.2 does not pass `cache_path` when it creates the Ubuntu base (`craft_providers/base.py`, `craft_application/services/provider.py`).

Managed LXD instances themselves persist after a pack: the project instance is stopped, not deleted. Files written under `/root` in that instance remain until the instance is cleaned or replaced. That persistence is instance reuse, not a documented cache API. See section 2.

### (d) Not found

Official Rockcraft docs do not name a Cargo registry cache, rustup home, `CARGO_TARGET_DIR`, Go module cache, or pip cache as a rebuild mechanism. They do not document a Rockcraft equivalent of a persistent host language-cache mount.

## 2. What happens on a subsequent `rockcraft pack`

### (a) Official Rockcraft docs

`pack` “Process[es] parts and create[s] the final artefact.” [Commands](https://documentation.ubuntu.com/rockcraft/en/stable/reference/commands/)

The Flask and Spring Boot tutorials change application source and run `rockcraft pack` again. They do not tell the reader to clean between those packs. If the updated endpoint still returns 404, troubleshooting says: “try running `rockcraft clean` and pack the rock again with `rockcraft pack`.” [Flask tutorial](https://documentation.ubuntu.com/rockcraft/en/stable/tutorial/flask/), [Spring Boot tutorial](https://documentation.ubuntu.com/rockcraft/en/stable/tutorial/springboot/)

Craft Parts, bundled in the Rockcraft docs, says the plugin builds in the part `build` subdirectory “using a copy of the files in its `src` subdirectory” and installs into `install`. [Parts](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/explanation/parts/)

The monorepo how-to says: “By default, Rockcraft isolates the build environment to the directory containing the project file. When building in managed environments, such as LXD containers or virtual machines, files outside the rock’s directory are not copied into the build instance.” [Pack a rock in a monorepo](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/pack-a-rock-in-a-monorepo/)

### (b) Craft Parts and Snapcraft docs

Snapcraft’s parts lifecycle page, which Rockcraft’s lifecycle page cites for further information, shows a later run printing “Skipping pull for Cam (already ran)” and “Skipping build for Cam (already ran)”. [Snapcraft parts lifecycle](https://documentation.ubuntu.com/snapcraft/stable/explanation/parts-lifecycle/)

Craft Parts action types are `RUN`, `RERUN` (“clear the existing data and state before proceeding”), `UPDATE` (“try to continue processing the step”), `SKIP` (“don’t execute this action”), and `REAPPLY`. [Actions](https://documentation.ubuntu.com/craft-parts/stable/reference/actions/)

### (c) Source only

On a later lifecycle run, Craft Parts plans each already-run step as follows (`craft_parts/sequencer.py`):

1. If the step is dirty, rerun it. A rerun cleans that step and later steps.
2. If the step is outdated, update pull, overlay, or build without cleaning when possible. Stage and prime are rerun.
3. Otherwise skip the step.

Dirty means relevant part properties or project options changed, or a dependency was restaged. Outdated means an earlier step ran again, or local source files changed (`state_manager/reports.py`, `state_manager/state_manager.py`).

For `source-type: local`, a full pull removes `parts/<part>/src` and copies the source tree in. An outdated pull copies only changed files and directories (`sources/local_source.py`, `executor/part_handler.py`).

A full build removes `parts/<part>/build` and copies `src` into `build`, unless the plugin uses an out-of-source build. Dump, Rust, Python, npm, and Go use the default in-tree build. A build update copies changed files into the existing build directory, removes `install`, and runs the build again (`part_handler.py`). Compiler output that lives in the part build directory can survive a source-only update. A dirty rebuild removes that directory.

In managed mode the Craft Parts work directory is `/root` inside the instance. The host project directory is mounted at `/root/project`. After the command, Craft Providers unmounts host directories and stops the instance. The next pack starts the existing instance when it is still compatible (`craft_application/application.py`, `services/provider.py`, `craft_providers/lxd/lxd_provider.py`, `lxd/launcher.py`).

Instance names follow `rockcraft-<project>-<platform>-<work-dir-inode>`. The LXD project name is `rockcraft` (`provider.py`: `LXDProvider(lxd_project=self._app.name)`).

If the fetch service is active, `run_managed` sets `clean_existing=True` and recreates the instance. Default packs leave `clean_existing` false.

Rockcraft sets `always_repack=False`. If lifecycle work was skipped and the previous artefact is still current, pack can skip rewriting the `.rock` and print that packing already ran (`craft_application/commands/lifecycle.py`, `rockcraft/services/package.py`).

### (d) Not found

Official Rockcraft docs do not say which directories persist across packs, whether the LXD instance is reused, or whether a source-only change updates rather than recopies the part tree. The monorepo page’s “not copied” wording describes isolation of files outside the project directory. It does not describe the per-part `src` copy that Craft Parts performs after the project is available in the instance.

## 3. Iterative development: destructive mode, pack, try, clean, env vars, LXD

### (a) Official Rockcraft docs

Documented lifecycle flags on `pack`, `build`, `pull`, `stage`, and `prime` include:

- `--destructive-mode`: “Build in the current host.”
- `--use-lxd`: “Build in a LXD container.”
- `--debug`: “Shell into the environment if the build fails.”
- `--shell`: “Shell into the environment in lieu of the step to run.”
- `--shell-after`: “Shell into the environment after the step has run.”

[Commands](https://documentation.ubuntu.com/rockcraft/en/stable/reference/commands/)

`clean`: “Clean up artefacts belonging to parts. If no parts are specified, remove the packing environment.” `clean` also accepts `--destructive-mode`, `--platform`, and `--use-lxd`. The same commands page lists no `try` command.

The quickstart says Rockcraft uses providers to execute the build, “the supported providers are LXD and Multipass,” and “LXD is the default one for Rockcraft.” [Quickstart](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/get-started/)

The override-build how-to notes that a mistaken install path can leave artefacts in the build system, “which is typically an LXD instance or a Multipass VM.” [Override a plugin’s build](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/override-a-plugins-build/)

`ROCKCRAFT_EXPERIMENTAL_MONOREPO=1` is documented for mounting the Git repository root into the build instance. Rockcraft 1.21 or higher is required. [Pack a rock in a monorepo](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/pack-a-rock-in-a-monorepo/)

Parts-and-steps documents lifecycle environment variables used inside a build: `CRAFT_PART_SRC`, `CRAFT_PART_BUILD`, `CRAFT_PART_INSTALL`, `CRAFT_STAGE`, `CRAFT_PRIME`, `CRAFT_OVERLAY`, architecture variables, and `CRAFT_PARALLEL_BUILD_COUNT`. For Rust, `CRAFT_PART_INSTALL` is the documented `CARGO_INSTALL_ROOT`. [Parts and Steps](https://documentation.ubuntu.com/rockcraft/en/stable/reference/parts-and-steps/)

The changelog for 1.6.0 says managed (non-destructive) runs fail if the build plan is empty, and that `clean` gained `--platform` to filter which build environments to clean. [Changelog](https://documentation.ubuntu.com/rockcraft/en/stable/reference/changelog/)

### (b) Craft Parts docs

Craft Parts documents `build-environment` as assignments to shell variables in the build environment. [Parts](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/explanation/parts/), [Parts and Steps](https://documentation.ubuntu.com/rockcraft/en/stable/reference/parts-and-steps/)

### (c) Source only

Managed mode is the default. `--destructive-mode` or `CRAFT_BUILD_ENVIRONMENT=host` runs the lifecycle on the current host. Running destructive mode as a non-root user emits a warning (`craft_application/commands/lifecycle.py`).

`--use-lxd` selects the LXD provider. Without that flag, Rockcraft still uses a managed provider; LXD is the default (`get-started` docs plus `provider.py`).

`CRAFT_*` configuration variables map onto Craft Application config fields, for example `CRAFT_BUILD_ENVIRONMENT` and `CRAFT_IDLE_MINS`. App-specific variables use the `ROCKCRAFT_` prefix (`craft_application/services/config.py`, `_config.py`). `CRAFT_IDLE_MINS` / `idle_mins` is “How long the container used by lifecycle steps remains active after the app exits.” If unset, shutdown is synchronous when the app exits.

`rockcraft clean` with no part names deletes managed instances. `rockcraft clean <part>` keeps the instance and cleans that part inside it (`commands/lifecycle.py`, `craft_providers/provider.py`).

There is no `try` command in Rockcraft 1.22.2 (`rockcraft/cli.py` and the commands reference).

Inside a managed instance, `CRAFT_MANAGED_MODE=1` is set. Work directories live under `/root`, not in the host project tree.

### (d) Not found

Official Rockcraft docs do not define “managed” versus “unmanaged” instances as user vocabulary. They document providers, `--destructive-mode`, and `--use-lxd`. They do not document `CRAFT_BUILD_ENVIRONMENT`, `CRAFT_IDLE_MINS`, or leftover instance names. They do not document `rockcraft try`. Snapcraft’s `try` command is outside this note because Rockcraft does not defer to it.

## 4. Bind-mounting host caches, `build-environment`, overlays, extra devices

### (a) Official Rockcraft docs

`build-environment` is “The environment variables to define for the build step, as key-value pairs.” [rockcraft.yaml](https://documentation.ubuntu.com/rockcraft/en/stable/reference/rockcraft-yaml/)

Overlays modify the base filesystem during the overlay step. They are not documented as host cache mounts. [Overlay step](https://documentation.ubuntu.com/rockcraft/en/stable/explanation/overlay-step/)

The only documented mount of extra host content into a managed instance is experimental monorepo support: Rockcraft “detects the root of the enclosing Git repository and mounts the entire repository into the build environment.” [Pack a rock in a monorepo](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/pack-a-rock-in-a-monorepo/)

The commands and `rockcraft.yaml` references do not document extra LXD devices, disk mounts, or host cache bind-mounts.

### (b) Craft Parts docs

Craft Parts documents overlay chroots and overlay mounts as part of the overlay step. That is the rock base overlay, not a user-specified host cache. [Overlay step](https://documentation.ubuntu.com/rockcraft/en/stable/explanation/overlay-step/)

### (c) Source only

Craft Application always mounts the project directory, or the Git root when experimental monorepo is enabled, at `/root/project` (`provider.py`).

Craft Providers can mount shared pip cache directories from a host `cache_path`. Rockcraft 1.22.2 does not set that path, so the pip mount is not enabled (`craft_providers/base.py`, launcher warmup comments).

No Rockcraft or Craft Application code in the 1.22.2 snap adds user-specified LXD disk devices for language caches.

### (d) Not found

Official Rockcraft docs do not support or document bind-mounting host caches into the build instance. Extra LXD devices are undocumented.

## 5. `source`, `source-type`, `override-build`, and plugins

### (a) Official Rockcraft docs

`source` is “The location of the source files for the part. During the pull step, these files are placed in the part’s build environment.” `source-type` is the format; if unset, the part auto-detects. Supported values include `local`, `git`, `tar`, `zip`, `deb`, and others. [rockcraft.yaml](https://documentation.ubuntu.com/rockcraft/en/stable/reference/rockcraft-yaml/)

`override-build` is “The commands to run instead of the default behavior of the build step.” `craftctl default` runs the plugin’s standard build. Except for `craftctl default`, override commands run at the source root and ignore `source-subdir`. [rockcraft.yaml](https://documentation.ubuntu.com/rockcraft/en/stable/reference/rockcraft-yaml/)

The dump plugin copies local or remote source into the install directory. `source` is required. The include-files how-to says that if the files must be built from source, use the language plugin, including the Rust plugin. [Dump plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/dump_plugin/), [Include local files](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/include-local-files-and-remote-resources/)

The dump explanation says dump is equivalent to `cp --archive --link --no-dereference . "${CRAFT_PART_INSTALL}"`. If the source is not used directly in the payload, “you should use the `nil` plugin instead to avoid copying any unnecessary files.” Dump can be combined with `override-build`. [Dump Plugin explanation](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/explanation/dump_plugin/)

The Rust plugin builds with Cargo. If Cargo and rustc are already present, it uses them. Otherwise it uses rustup. Performance notes discuss LTO and `incremental=true` in `Cargo.toml` as runtime-optimisation advice, not as a pack-to-pack cache. [Rust plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/rust_plugin/)

The Go plugin runs `go mod download all` when not in a workspace, then `go install ./...`, and sets `GOBIN` to `${CRAFT_PART_INSTALL}/bin`. [Go plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/go_plugin/)

The npm plugin installs Node dependencies and can include a Node runtime. Offline `self-contained` builds use pre-cached tarballs. [npm plugin](https://documentation.ubuntu.com/rockcraft/en/stable/common/craft-parts/reference/plugins/npm_plugin/)

The Python plugin for `ubuntu@24.04` and lower creates a virtualenv in `${CRAFT_PART_INSTALL}` and installs with pip. [Python plugin (ubuntu@20.04)](https://documentation.ubuntu.com/rockcraft/en/stable/reference/plugins/python_plugin/) The `ubuntu@25.10` Python plugin sets `PIP_USER=1` and `PYTHONUSERBASE` to the part install directory. [Python plugin (ubuntu@25.10)](https://documentation.ubuntu.com/rockcraft/en/stable/reference/plugins/python_v2_plugin/)

None of these plugin pages describe keeping language caches across packs.

### (b) Craft Parts docs

Override-build artefacts must be placed in `${CRAFT_PART_INSTALL}`. The dump plugin’s default is to copy the source tree there. [Override a plugin’s build](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/override-a-plugins-build/)

### (c) Source only

Dump’s default build command is `cp --archive --link --no-dereference . "<install_dir>"` (`plugins/dump_plugin.py`). If `override-build` is set and does not call `craftctl default`, that copy does not run. Pull still copies `source` into `parts/<part>/src`, and a full build still copies `src` into `parts/<part>/build`.

The Rust plugin puts `${HOME}/.cargo/bin` on `PATH`. Pull may run `rustup update` and `rustup default`. Build runs `cargo install --locked --path … --root <part_install_dir>`, so Cargo’s default target directory is inside the part build tree unless the environment overrides it (`plugins/rust_plugin.py`).

Go sets `GOBIN` and runs `go mod download all` (`plugins/go_plugin.py`). The plugin source does not set `GOMODCACHE` or `GOCACHE`.

A change to `source`, `source-type`, or other pull keys dirties pull. A change to `override-build`, `build-packages`, `build-environment`, plugin build keys, or `organize` dirties build. A dirty build is cleaned and rerun, which removes the part build directory. A source-file change with unchanged keys updates pull and then updates build, keeping the build directory.

### (d) Not found

Official docs do not say how dump plus `override-build` interacts with incremental rebuilds, or whether Cargo’s `target/` inside the part build directory survives a later pack.

## 6. What invalidates a part cache

### (a) Official Rockcraft docs

The tutorials treat a source edit plus `rockcraft pack` as the normal update path, and `rockcraft clean` as the recovery path when updates do not take effect. [Flask tutorial](https://documentation.ubuntu.com/rockcraft/en/stable/tutorial/flask/)

The docs do not list dirty versus outdated keys.

### (b) Craft Parts docs

Craft Parts `clean` “removes its state and all artifacts generated in that step and subsequent steps.” If `part_names` is omitted, “all parts will be cleaned and work directories will be removed.” [Lifecycle manager](https://documentation.ubuntu.com/craft-parts/stable/reference/lifecycle_manager/)

A `RERUN` action clears existing data and state before proceeding. [Actions](https://documentation.ubuntu.com/craft-parts/stable/reference/actions/)

### (c) Source only

Pull is dirty if these keys change: `plugin`, `source`, `source-commit`, `source-depth`, `source-tag`, `source-type`, `source-channel`, `source-branch`, `source-subdir`, `source-submodules`, `override-pull`, `stage-packages`, `stage-slices`, `overlay-packages`, `overlay-recommended-packages`, plus plugin pull properties (`state_manager/pull_state.py`).

Build is dirty if these keys change: `after`, `build-attributes`, `build-environment`, `build-packages`, `build-snaps`, `build-slices`, `disable-parallel`, `organize`, `override-build`, plus plugin build properties. Plugin build properties are every plugin key except `plugin` (`build_state.py`, `plugins/properties.py`). For the Rust plugin that includes `rust-channel`, `rust-features`, and the other `rust-*` keys.

Local source files whose mtime is newer than the pull state file mark pull outdated. Changed files are then copied into `src` and later into `build` (`local_source.py`, `part_handler.py`).

Project options of interest for pull and build are `project_vars`, marshalled by part name rather than by the rock `version` string (`build_state.py`, `infos.py`). Official docs do not say whether a `version` bump invalidates part state.

Rockcraft ignores `.craft`, `*.rock`, and some test files when deciding whether local sources are outdated (`craft_application/services/lifecycle.py`, `rockcraft/application.py`).

An incompatible LXD instance, including a changed compatibility tag or id map, is deleted and recreated when `auto_clean=True`, which Rockcraft’s LXD launch path sets (`craft_providers/lxd/launcher.py`).

### (d) Not found

Official Rockcraft docs do not publish the dirty-key list, mtime checks, or instance compatibility rules.

## 7. `rockcraft clean`, `pack --debug`, leftover LXD instances, project `rockcraft`

### (a) Official Rockcraft docs

`clean` removes part artefacts, or the packing environment if no parts are named. `--platform` selects which build environment to clean. [Commands](https://documentation.ubuntu.com/rockcraft/en/stable/reference/commands/), [Changelog 1.6.0](https://documentation.ubuntu.com/rockcraft/en/stable/reference/changelog/)

`--debug` shells into the environment if the build fails. [Commands](https://documentation.ubuntu.com/rockcraft/en/stable/reference/commands/)

The Flask tutorial’s final reset deletes the tutorial files and the Multipass VM used in that tutorial. It does not mention leftover LXD instances or `lxc --project rockcraft`. [Flask tutorial](https://documentation.ubuntu.com/rockcraft/en/stable/tutorial/flask/)

### (b) Craft Parts docs

No Rockcraft-facing Craft Parts page describes LXD project names.

### (c) Source only

`rockcraft clean` with no parts calls `provider.clean_instances()`, which deletes the managed instance for the project. Cleaning named parts runs the lifecycle `clean` inside the instance (`commands/lifecycle.py`).

Craft Parts `clean` with no part names removes `parts`, `stage`, `prime`, overlay, and related work directories (`executor/executor.py`).

After pack, debug, or shell, Craft Providers unmounts and stops the instance. Stopping is not deletion. The instance remains in LXD project `rockcraft` until `rockcraft clean` with no parts, an incompatible-instance auto-clean, or manual LXD deletion (`lxd_provider.py`, `provider.py`).

`--debug` launches a shell in the build environment after a failure, then the provider context still unmounts and stops the instance (`commands/lifecycle.py`).

### (d) Not found

Official Rockcraft docs do not mention leftover LXD instances, instance names of the form `rockcraft-<project>-…`, or the LXD project `rockcraft`. They do not say whether `--debug` leaves an instance behind.

## 8. Official recommendations for speeding rebuilds

### (a) Official Rockcraft docs

The documented development loop is: change the app, optionally change `version` so the `.rock` filename changes, run `rockcraft pack` again. [Flask tutorial](https://documentation.ubuntu.com/rockcraft/en/stable/tutorial/flask/)

If updates do not take effect, run `rockcraft clean` and pack again. The same tutorials use that as troubleshooting, not as the normal loop.

`--shell` and `--shell-after` are documented for inspecting the environment during a lifecycle command. `--debug` is documented for a failed build. [Commands](https://documentation.ubuntu.com/rockcraft/en/stable/reference/commands/)

Experimental monorepo mounting is documented so parts can reach files outside the rock directory. That is about source layout, not compiler caches. [Pack a rock in a monorepo](https://documentation.ubuntu.com/rockcraft/en/stable/how-to/crafting/pack-a-rock-in-a-monorepo/)

### (b) Craft Parts and Snapcraft docs

Snapcraft’s lifecycle page shows skipped steps on a later run. That is the shared Craft lifecycle Rockcraft uses. [Snapcraft parts lifecycle](https://documentation.ubuntu.com/snapcraft/stable/explanation/parts-lifecycle/)

### (c) Source only

Skipping unchanged steps, updating local sources in place, and reusing a stopped LXD instance are implementation behaviours that make a later pack cheaper than a first pack. They are not written up as Rockcraft speed advice.

### (d) Not found

Official Rockcraft docs do not recommend `--destructive-mode`, host cache mounts, `CRAFT_IDLE_MINS`, or language-specific cache directories as rebuild accelerators. They do not recommend keeping or deleting leftover instances between packs.

## 9. Versions consulted

| Item | Version |
| --- | --- |
| Rockcraft stable docs | “Rockcraft 1.22 documentation”, last updated 3 November 2026. Edit link on the index points at `1.22.1` |
| Rockcraft latest docs | “Rockcraft dev documentation”, last updated 4 December 2026. Release notes include 1.22 |
| Rockcraft snap on this machine | 1.22.2, revision 5516, classic confinement, core24 |
| Craft Parts in that snap | 2.38.3 |
| Craft Application in that snap | 7.5.1 |
| Craft Providers in that snap | 3.8.2 |
| Craft Parts docs | “Craft Parts documentation”, last updated 10 November 2026 |
| Snapcraft docs used for the deferred lifecycle page | Snapcraft 9.3, parts lifecycle last updated 25 November 2026 |
| `canonical-rockcraft.readthedocs.io` | 404 for `/en/stable/` and `/en/latest/` |
| Cargo Book pages | FAQ, `cargo install`, and build cache, fetched 21 December 2026 |

Rockcraft’s `AppMetadata.docs_url` in 1.22.2 is still `https://documentation.ubuntu.com/rockcraft/{version}`. That host currently redirects to `https://ubuntu.com/containers/rockcraft/docs/`.

## Presence’s current pack path

Presence packs with `plugin: dump`, `source: .`, and an `override-build` that installs rustup, builds the WASM frontend, and `cargo install`s the binaries. [`rockcraft.yaml`](../../rockcraft.yaml)

[`script/rockcraft-pack.sh`](../../script/rockcraft-pack.sh) uses `lxc --project rockcraft` and bind-mounts host directories onto `/root/.rustup`, `/root/.cargo`, and `/root/.cache/presence/target`. The script comment says Rockcraft rebuilds inside LXD and recopies the source tree on every pack, which would otherwise drop rustup, the Cargo registry, and `target/`. The `rockcraft.yaml` comment says compiled artefacts are kept outside the recopied part build tree so a source refresh does not discard the compiler cache.

Against the sources above:

- Official Rockcraft docs do not document those bind-mounts.
- Official docs also do not say that every pack recopies the source tree or drops rustup and Cargo homes.
- Craft Parts copies local source into `parts/<part>/src` on a full pull, and copies `src` into `parts/<part>/build` on a full build. A source-only later pack is planned as an update in the 1.22.2 sources, which keeps the part build directory.
- A dirty `override-build` or `build-packages` change reruns the build and removes the part build directory.
- `rockcraft clean` with no part names removes the packing environment. In the 1.22.2 sources that deletes the managed instance, including files stored only under `/root` in that instance.
- The LXD project name `rockcraft` matches Craft Application’s use of the app name as the LXD project.

The tutorials’ documented loop is: edit, pack again, and use `rockcraft clean` when a rebuild does not pick up the change.

## Crate caching during a Presence pack

Rockcraft does not compile crates. Each pack re-runs the `override-build` in [`rockcraft.yaml`](../../rockcraft.yaml). That script sets `CARGO_HOME` and `CARGO_TARGET_DIR`, builds `plume-front` with `wasm-pack`, then runs:

- `cargo install --locked --path ./ --force --no-default-features --features postgres`
- `cargo install --locked --path plume-cli --force --no-default-features --features postgres`

Cargo keeps downloaded crate sources in `CARGO_HOME` and compiled artefacts in the target directory. [Cargo build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html) documents `CARGO_TARGET_DIR` and the `debug` / `release` profile directories. The [Cargo FAQ](https://doc.rust-lang.org/cargo/faq.html) says a second `cargo build` should not rebuild crates.io dependencies. A crate is rebuilt when its fingerprint no longer matches: sources, features, rustc, or dependency outputs.

[`script/rockcraft-pack.sh`](../../script/rockcraft-pack.sh) bind-mounts `~/.cache/dev-seanmatula/presence-rockcraft/{rustup,cargo,target}` onto those pack paths. That host cache is what lets a later pack reuse rustup, the registry, and `target/` after `rockcraft clean` deletes the LXD instance.

What still runs on every pack:

- `wasm-pack build --target web --release plume-front`
- both `cargo install --path … --force` commands

[cargo-install](https://doc.rust-lang.org/cargo/commands/cargo-install.html) says installing with `--path` always builds and installs, and `--force` forces Cargo to reinstall. Unchanged registry crates can still come from `CARGO_TARGET_DIR`. A change in `plume`, `plume-models`, or another local crate rebuilds that crate and anything that depends on it.

Even with a warm Cargo cache, a pack still starts LXD, refreshes the part tree, rebuilds the WASM frontend, runs both installs, and writes the OCI image.

## Primary Presence compile cycle

Primary edit-compile cycles compile the Presence workspace on the host with the toolchain in [`rust-toolchain`](../../rust-toolchain). Pack the rock when the image is needed: runtime packages, Pebble, Compose, or a check that the rock still builds.

Host compiles write `presence/target/`. Rockcraft packs write `~/.cache/dev-seanmatula/presence-rockcraft/target`. Keeping those directories separate avoids mixing host and pack fingerprints.

The operational commands are in [`README.md`](../../README.md).

## Gaps where the docs were silent

- No Rockcraft page describes compiler or language-package caches across packs.
- No Rockcraft page describes skip / update / rerun planning, even though Snapcraft’s lifecycle page shows skipped steps.
- No Rockcraft page says whether the LXD instance is reused, stopped, or deleted after `pack`.
- No Rockcraft page documents extra instance devices or host cache bind-mounts.
- No Rockcraft page documents `rockcraft try`.
- No Rockcraft page documents `CRAFT_BUILD_ENVIRONMENT` or `CRAFT_IDLE_MINS`.
- `canonical-rockcraft.readthedocs.io` did not serve the docs on the read date.
- Whether a `version` bump rebuilds parts is not stated in the docs.
