#!/bin/sh
# Clone, patch and (unless --source is given) build the rvemu CLI.
#
# Prints the rvemu-cli path, or with --source prints the patched source
# directory. Override RVEMU_DIR to keep the checkout elsewhere, or set
# RVEMU_CLI to use an already-built patched binary directly.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
RVEMU_REPO=https://github.com/d0iasm/rvemu
RVEMU_COMMIT=f55eb5b376f22a73c0cf2630848c03f8d5c93922
SOURCE_ONLY=0
if [ "${1:-}" = "--source" ]; then
    SOURCE_ONLY=1
fi

if [ "$SOURCE_ONLY" -eq 0 ] && [ -n "${RVEMU_CLI:-}" ]; then
    if [ ! -x "$RVEMU_CLI" ]; then
        echo "error: RVEMU_CLI=$RVEMU_CLI is not executable" >&2
        exit 1
    fi
    printf '%s\n' "$RVEMU_CLI"
    exit 0
fi

RVEMU_DIR=${RVEMU_DIR:-"$ROOT/target/rvemu"}
case $RVEMU_DIR in
    /*) ;;
    *) RVEMU_DIR="$ROOT/$RVEMU_DIR" ;;
esac
RVEMU_CLI="$RVEMU_DIR/target/release/rvemu-cli"

if [ ! -d "$RVEMU_DIR/.git" ]; then
    mkdir -p "$(dirname "$RVEMU_DIR")"
    git clone --quiet "$RVEMU_REPO" "$RVEMU_DIR" >&2
    git -C "$RVEMU_DIR" checkout --quiet "$RVEMU_COMMIT" >&2
fi

PATCH="$ROOT/scripts/rvemu.patch"
if git -C "$RVEMU_DIR" apply --reverse --check "$PATCH" >/dev/null 2>&1; then
    :
elif git -C "$RVEMU_DIR" apply --check "$PATCH" >/dev/null 2>&1; then
    git -C "$RVEMU_DIR" apply "$PATCH" >&2
else
    # A previous patch version (or local edit) is present. Reset the managed
    # checkout and try the current patch once more.
    git -C "$RVEMU_DIR" checkout -- . >&2
    if ! git -C "$RVEMU_DIR" apply --check "$PATCH" >/dev/null 2>&1; then
        echo "error: scripts/rvemu.patch does not apply to $RVEMU_DIR" >&2
        echo "       expected rvemu commit $RVEMU_COMMIT" >&2
        exit 1
    fi
    git -C "$RVEMU_DIR" apply "$PATCH" >&2
fi

if [ "$SOURCE_ONLY" -eq 1 ]; then
    printf '%s\n' "$RVEMU_DIR"
    exit 0
fi

# Build from outside this repository so Cargo does not pick up riscvrogue's
# bare-metal target and build-std settings.
(cd / && cargo build --quiet --release --manifest-path "$RVEMU_DIR/Cargo.toml" -p rvemu-cli >&2)
printf '%s\n' "$RVEMU_CLI"
