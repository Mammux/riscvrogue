#!/bin/sh
# Build and run riscvrogue in the rvemu emulator.
#
# rvemu has no graphical console, so the game runs in the terminal. The first
# run clones the pinned rvemu sources into target/rvemu, applies
# scripts/rvemu.patch and builds rvemu-cli. Set RVEMU_CLI to use another
# patched rvemu-cli binary.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

IMAGE=$("$ROOT/scripts/build-rvemu-image.sh")
RVEMU_CLI=$("$ROOT/scripts/ensure-rvemu.sh")

DISK=target/riscvrogue-disk.img
if [ ! -f "$DISK" ]; then
    mkdir -p target
    truncate -s 8M "$DISK"
fi

# rvemu reads stdin in canonical mode, so put the terminal into non-canonical
# no-echo mode while the game is running.
if [ -t 0 ]; then
    SAVED_TTY=$(stty -g)
    trap 'stty "$SAVED_TTY"' EXIT INT TERM
    stty -icanon -echo
fi

"$RVEMU_CLI" -k "$IMAGE" -f "$DISK"
