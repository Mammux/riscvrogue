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
IMAGE="$ROOT/$IMAGE"
DISK="$ROOT/$DISK"

# rvemu writes rvemu.dtb and rvemu.dts into its working directory; keep those
# scratch files out of the repository root.
WORKDIR="$ROOT/target/rvemu-run"
mkdir -p "$WORKDIR"

# rvemu reads stdin in canonical mode, so put the terminal into non-canonical
# no-echo mode while the game is running.
if [ -t 0 ]; then
    SAVED_TTY=$(stty -g)
    trap 'stty "$SAVED_TTY"' EXIT INT TERM
    stty -icanon -echo
fi

(cd "$WORKDIR" && "$RVEMU_CLI" -k "$IMAGE" -f "$DISK")
