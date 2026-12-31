#!/bin/sh
# Clone, patch and build the rvemu CLI, then print its path.
#
# Override RVEMU_DIR to keep the checkout elsewhere, or set RVEMU_CLI to use
# an already-built patched binary directly.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
RVEMU_REPO=https://github.com/d0iasm/rvemu
RVEMU_COMMIT=f55eb5b376f22a73c0cf2630848c03f8d5c93922
RVEMU_DIR=${RVEMU_DIR:-"$ROOT/target/rvemu"}
RVEMU_CLI=${RVEMU_CLI:-"$RVEMU_DIR/target/release/rvemu-cli"}

if [ -n "${RVEMU_CLI_BUILT:-}" ] && [ -x "$RVEMU_CLI" ]; then
    printf '%s\n' "$RVEMU_CLI"
    exit 0
fi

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
    echo "error: scripts/rvemu.patch does not apply to $RVEMU_DIR" >&2
    echo "       expected rvemu commit $RVEMU_COMMIT" >&2
    exit 1
fi

# Build from outside this repository so Cargo does not pick up riscvrogue's
# bare-metal target and build-std settings.
(cd / && cargo build --quiet --release --manifest-path "$RVEMU_DIR/Cargo.toml" -p rvemu-cli >&2)
printf '%s\n' "$RVEMU_CLI"
