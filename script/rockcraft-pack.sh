#!/bin/sh
# Pack the Presence rock with host-backed compiler caches.
# Rockcraft rebuilds inside an LXD instance and recopies the source tree on
# every pack, which otherwise drops rustup, the Cargo registry, and target/.
set -eu

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cache=${PRESENCE_ROCKCRAFT_CACHE:-"$HOME/.cache/dev-seanmatula/presence-rockcraft"}
project=rockcraft

mkdir -p "$cache/rustup" "$cache/cargo" "$cache/target"

lxc_cmd() {
    lxc --project "$project" "$@"
}

instances() {
    lxc_cmd list --format csv -c n | grep '^rockcraft-presence-' || true
}

device_present() {
    lxc_cmd config device list "$1" | grep -qx "$2"
}

seed_dir() {
    inst=$1
    src=$2
    dest=$3
    if [ -z "$(ls -A "$dest" 2>/dev/null || true)" ]; then
        if lxc_cmd exec "$inst" -- test -d "$src"; then
            lxc_cmd exec "$inst" -- tar -C "$src" -cf - . | tar -C "$dest" -xf -
        fi
    fi
}

ensure_device() {
    inst=$1
    name=$2
    source=$3
    path=$4
    if device_present "$inst" "$name"; then
        return 0
    fi
    lxc_cmd config device add "$inst" "$name" disk source="$source" path="$path"
}

attach_cache() {
    inst=$1
    seed_dir "$inst" /root/.rustup "$cache/rustup"
    seed_dir "$inst" /root/.cargo "$cache/cargo"
    seed_dir "$inst" /root/.cache/presence/target "$cache/target"
    seed_dir "$inst" /root/parts/presence/build/target "$cache/target"
    ensure_device "$inst" presence-rustup "$cache/rustup" /root/.rustup
    ensure_device "$inst" presence-cargo "$cache/cargo" /root/.cargo
    ensure_device "$inst" presence-target "$cache/target" /root/.cache/presence/target
}

attach_all() {
    for inst in $(instances); do
        attach_cache "$inst"
    done
}

attach_all

# A first pack can create the instance after this script starts. Keep attaching
# the host caches until pack finishes so compilers land in the mounted dirs.
(
    while :; do
        for inst in $(instances); do
            if ! device_present "$inst" presence-target; then
                attach_cache "$inst" || true
            fi
        done
        sleep 0.4
    done
) &
watcher=$!
trap 'kill "$watcher" 2>/dev/null || true' EXIT INT TERM

cd "$root"
rockcraft pack "$@"
