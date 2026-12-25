#!/bin/sh
# Run the architecture-independent game tests on the host.
#
# The workspace config targets bare-metal RISC-V, so invoke Cargo from outside
# the workspace while still pointing at the game manifest. This keeps the
# host toolchain from inheriting `build-std` for the RISC-V target.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
HOST=$(rustc -vV | awk '/^host:/ { print $2 }')
cd /tmp
exec cargo test --manifest-path "$ROOT/game/Cargo.toml" --target "$HOST"
