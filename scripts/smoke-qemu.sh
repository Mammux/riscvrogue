#!/bin/sh
# Headless QEMU smoke test: boot, wait for the game, send 'q', verify clean
# shutdown. Both framebuffer and storage are optional in this configuration.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

cargo build -p kernel
LOG=$(mktemp)
trap 'rm -f "$LOG"' EXIT

(
    sleep 2
    printf 'W'
    sleep 0.4
    for char in '#' q u i t; do
        printf '%s' "$char"
        sleep 0.2
    done
    printf '\n'
    sleep 0.4
    printf 'y'
) | qemu-system-riscv64 \
    -machine virt -cpu rv64 -smp 1 -m 128M -bios default \
    -display none -monitor none -serial stdio \
    -kernel target/riscv64gc-unknown-none-elf/debug/kernel \
    >"$LOG" 2>&1 &
PID=$!

i=0
while kill -0 "$PID" 2>/dev/null && [ "$i" -lt 30 ]; do
    sleep 0.5
    i=$((i + 1))
done
if kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null || true
    echo "QEMU did not shut down after quit" >&2
    cat "$LOG" >&2
    exit 1
fi

for needle in "Sv39 online" "device tree parsed" "UART console online" "game exited"; do
    if ! grep -aq "$needle" "$LOG"; then
        echo "missing expected boot log: $needle" >&2
        cat "$LOG" >&2
        exit 1
    fi
done
echo "QEMU smoke test passed"
