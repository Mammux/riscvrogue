#!/bin/sh
# Build the kernel and run the headless QEMU smoke test driver.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
cargo build -p kernel
exec python3 "$ROOT/scripts/smoke-qemu.py"
