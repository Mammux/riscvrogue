#!/bin/sh
# Cargo runner for `cargo run -p kernel`.
#
# Creates a small raw disk image on first use so save/load works out of the
# box, asks the virtual GPU for a scanout matching the host's physical display
# resolution, and launches QEMU in a normal window. The guest kernel scales
# its text canvas to that scanout itself, so the host display backend does not
# have to stretch a small full-screen framebuffer.
#
# Works on macOS and Linux. Environment variables:
#   RISCVROGUE_SCREEN=WIDTHxHEIGHT  resolution to use instead of the detected one
#   RISCVROGUE_DISPLAY=NAME         QEMU display backend, such as gtk or sdl, or
#                                   "none" to play in the terminal
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

IMAGE=target/riscvrogue-disk.img
if [ ! -f "$IMAGE" ]; then
    mkdir -p target
    truncate -s 8M "$IMAGE"
fi

detect_screen_resolution() {
    if [ -n "${RISCVROGUE_SCREEN:-}" ]; then
        printf '%s\n' "$RISCVROGUE_SCREEN" | tr 'xX' ' '
    elif command -v system_profiler >/dev/null 2>&1; then
        system_profiler SPDisplaysDataType 2>/dev/null | awk '
            /Resolution:/ {
                for (i = 1; i <= NF; i++) {
                    if ($i == "x" && $(i - 1) ~ /^[0-9]+$/ && $(i + 1) ~ /^[0-9]+$/) {
                        print $(i - 1), $(i + 1)
                        exit
                    }
                }
            }
        '
    elif command -v xrandr >/dev/null 2>&1; then
        # The primary monitor, or else the first one that is switched on:
        # "eDP-1 connected primary 1920x1080+0+0 (normal left ..."
        xrandr --current 2>/dev/null | awk '
            / connected / && match($0, /[0-9]+x[0-9]+\+/) {
                size = substr($0, RSTART, RLENGTH - 1)
                sub(/x/, " ", size)
                if (first == "") first = size
                if (/ connected primary /) { first = size; exit }
            }
            END { if (first != "") print first }
        '
    fi
}

# Prints a `-display` argument, or nothing when there is nowhere to open a
# window.
choose_display() {
    if [ -n "${RISCVROGUE_DISPLAY:-}" ]; then
        if [ "$RISCVROGUE_DISPLAY" != none ]; then
            printf '%s\n' "$RISCVROGUE_DISPLAY"
        fi
        return
    fi
    if [ "$(uname -s)" = Linux ] && [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
        return
    fi
    BACKENDS=$(qemu-system-riscv64 -display help 2>/dev/null || true)
    for BACKEND in cocoa gtk sdl; do
        if printf '%s\n' "$BACKENDS" | grep -qx "$BACKEND"; then
            case $BACKEND in
                cocoa) echo cocoa,left-command-key=on ;;
                *) echo "$BACKEND" ;;
            esac
            return
        fi
    done
}

KERNEL=$1
shift

QEMU_DISPLAY=$(choose_display)
if [ -n "$QEMU_DISPLAY" ]; then
    SCREEN_DIMS=$(detect_screen_resolution || true)
    SCREEN_WIDTH=1280
    SCREEN_HEIGHT=800
    if [ -n "$SCREEN_DIMS" ]; then
        CAND_WIDTH=${SCREEN_DIMS% *}
        CAND_HEIGHT=${SCREEN_DIMS#* }
        if [ "$CAND_WIDTH" -ge 640 ] 2>/dev/null && [ "$CAND_HEIGHT" -ge 400 ] 2>/dev/null; then
            SCREEN_WIDTH=$CAND_WIDTH
            SCREEN_HEIGHT=$CAND_HEIGHT
        fi
    fi
    set -- \
        -display "$QEMU_DISPLAY" \
        -device virtio-gpu-device,xres="$SCREEN_WIDTH",yres="$SCREEN_HEIGHT" \
        -device virtio-keyboard-device \
        "$@"
else
    # Without a display device the kernel uses the serial port, which is this
    # terminal.
    echo "No window: playing in the terminal (Ctrl-A X stops QEMU)." >&2
    set -- -display none "$@"
fi

exec qemu-system-riscv64 \
    -machine virt \
    -cpu rv64 \
    -smp 1 \
    -m 128M \
    -bios default \
    -drive if=none,id=drv0,format=raw,file="$IMAGE" \
    -device virtio-blk-device,drive=drv0 \
    -chardev stdio,id=char0,mux=on,signal=off \
    -serial chardev:char0 \
    -mon chardev=char0,mode=readline \
    -kernel "$KERNEL" "$@"
