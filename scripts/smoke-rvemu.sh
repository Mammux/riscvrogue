#!/bin/sh
# Build the rvemu image and run the headless rvemu smoke test.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

IMAGE=$("$ROOT/scripts/build-rvemu-image.sh")
RVEMU_CLI=$("$ROOT/scripts/ensure-rvemu.sh")
export RISCVROGUE_RVEMU_CLI="$RVEMU_CLI"
export RISCVROGUE_RVEMU_IMAGE="$ROOT/$IMAGE"
exec python3 "$ROOT/scripts/smoke-rvemu.py"
