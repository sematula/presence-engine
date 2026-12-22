#!/bin/sh
# Host development loop: compile and run Presence on the host, against the
# Yugabyte container from compose.yaml. No OCI image rebuild.
#
#   script/dev.sh check          cargo check (app + tests)
#   script/dev.sh build          cargo build (app + prs)
#   script/dev.sh run            run the app on 127.0.0.1:7878
#   script/dev.sh prs <args>     run the prs CLI against the same database
#   script/dev.sh test [args]    cargo test for the app
#   script/dev.sh wasm           build the WASM front end (editor), then the app
#   script/dev.sh doctor         report missing host prerequisites
#
# Settings come from presence.env, with the database and listen address pointed at
# the host side of the compose stack. Export DATABASE_URL or ROCKET_ADDRESS
# first to override either.
#
# Cargo runs in a synced copy of this tree outside the parent repo. The parent
# has its own Cargo.toml, which makes gettext-macros look for po/ in the wrong
# directory when building in place. The copy keeps file mtimes, so rebuilds stay
# incremental; po/ is copied back afterwards. The binaries run with this
# directory as cwd, so static/, search_index and media stay here.
# DEV_BUILD_DIR overrides the copy's location.
set -eu

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$root"

features="--no-default-features --features postgres"

doctor() {
    missing=""
    for tool in cc pkg-config msgfmt xgettext; do
        command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
    done
    pkg-config --exists openssl 2>/dev/null || missing="$missing libssl-dev"
    pkg-config --exists libpq 2>/dev/null || missing="$missing libpq-dev"
    if [ -n "$missing" ]; then
        echo "Missing host prerequisites:$missing" >&2
        echo "Install: sudo apt install build-essential clang gettext libpq-dev libssl-dev openssl pkg-config" >&2
        return 1
    fi
    echo "Host build prerequisites present."
}

load_env() {
    if [ ! -f presence.env ]; then
        echo "presence.env is missing. Copy presence.env.example and set ROCKET_SECRET_KEY." >&2
        exit 1
    fi
    saved_database_url=${DATABASE_URL:-}
    saved_rocket_address=${ROCKET_ADDRESS:-}
    set -a
    # shellcheck disable=SC1091
    . ./presence.env
    set +a
    # presence.env addresses the compose network; the host reaches the published ports.
    DATABASE_URL=${saved_database_url:-postgres://yugabyte:yugabyte@127.0.0.1:5433/presence}
    ROCKET_ADDRESS=${saved_rocket_address:-127.0.0.1}
    export DATABASE_URL ROCKET_ADDRESS
}

work=${DEV_BUILD_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/dev-seanmatula/presence-host}
target=${CARGO_TARGET_DIR:-$work/target}

sync_to_work() {
    mkdir -p "$work"
    rsync -a --delete \
        --exclude /target --exclude /.git --exclude /static --exclude /search_index \
        --exclude '*.po~' --exclude /presence.env --exclude /rocket-secret.txt \
        "$root"/ "$work"/
}

# po/ gets updated translations and static/ gets the compiled themes and WASM
# front end; both are copied back so the binaries running here find them.
sync_po_back() {
    rsync -a "$work"/po/ "$root"/po/
    if [ -d "$work"/static ]; then
        mkdir -p "$root"/static
        rsync -a --exclude /media "$work"/static/ "$root"/static/
    fi
}

cargo_in_work() {
    (
        cd "$work"
        export CARGO_TARGET_DIR="$target"
        status=0
        cargo "$@" || status=$?
        exit "$status"
    )
}

build_bins() {
    # shellcheck disable=SC2086
    cargo_in_work build --locked $features "$@" &&
        # shellcheck disable=SC2086
        cargo_in_work build --locked -p presence-cli $features "$@"
}

cmd=${1:-}
[ $# -gt 0 ] && shift

case "$cmd" in
    doctor)
        doctor
        ;;
    check)
        load_env
        sync_to_work
        # shellcheck disable=SC2086
        cargo_in_work check --locked $features --tests "$@"
        status=$?
        sync_po_back
        exit $status
        ;;
    build)
        load_env
        sync_to_work
        build_bins "$@"
        status=$?
        sync_po_back
        exit $status
        ;;
    wasm)
        load_env
        sync_to_work
        (cd "$work" && wasm-pack build --target web --release presence-front) || exit $?
        build_bins "$@"
        status=$?
        sync_po_back
        exit $status
        ;;
    run)
        load_env
        sync_to_work
        build_bins "$@"
        status=$?
        sync_po_back
        [ $status -eq 0 ] || exit $status
        exec "$target/debug/presence"
        ;;
    prs)
        load_env
        sync_to_work
        # shellcheck disable=SC2086
        cargo_in_work build --locked -p presence-cli $features || exit $?
        sync_po_back
        exec "$target/debug/prs" "$@"
        ;;
    test)
        load_env
        sync_to_work
        # shellcheck disable=SC2086
        cargo_in_work test --locked $features "$@"
        status=$?
        sync_po_back
        exit $status
        ;;
    *)
        sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
        exit 2
        ;;
esac
