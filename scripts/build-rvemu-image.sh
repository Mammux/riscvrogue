#!/bin/sh
# Build the flat binary image that rvemu loads at 0x80000000.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

cargo build -p kernel --features rvemu

find_objcopy() {
    if command -v rust-objcopy >/dev/null 2>&1; then
        command -v rust-objcopy
        return
    fi
    if command -v llvm-objcopy >/dev/null 2>&1; then
        command -v llvm-objcopy
        return
    fi
    HOST=$(rustc -vV | awk '/^host:/ { print $2 }')
    CANDIDATE="$(rustc --print sysroot)/lib/rustlib/$HOST/bin/rust-objcopy"
    if [ -x "$CANDIDATE" ]; then
        printf '%s\n' "$CANDIDATE"
        return
    fi
    echo "error: could not find rust-objcopy or llvm-objcopy" >&2
    exit 1
}

OBJCOPY=$(find_objcopy)
KERNEL=target/riscv64gc-unknown-none-elf/debug/kernel
IMAGE=target/riscvrogue-rvemu.bin
"$OBJCOPY" -O binary "$KERNEL" "$IMAGE"
printf '%s\n' "$IMAGE"
