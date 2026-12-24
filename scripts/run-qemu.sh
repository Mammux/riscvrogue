#!/bin/sh
# Cargo runner for `cargo run -p kernel`.
#
# Creates a small raw disk image on first use so save/load works out of the
# box, opens the framebuffer full-screen, and launches QEMU with the kernel
# path Cargo passes as the first argument.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

IMAGE=target/riscvrogue-disk.img
if [ ! -f "$IMAGE" ]; then
    mkdir -p target
    truncate -s 8M "$IMAGE"
fi

KERNEL=$1
shift

exec qemu-system-riscv64 \
    -machine virt \
    -cpu rv64 \
    -smp 1 \
    -m 128M \
    -bios default \
    -display cocoa,zoom-to-fit=on,full-screen=on,left-command-key=on \
    -device virtio-gpu-device \
    -device virtio-keyboard-device \
    -drive if=none,id=drv0,format=raw,file="$IMAGE" \
    -device virtio-blk-device,drive=drv0 \
    -chardev stdio,id=char0,mux=on,signal=off \
    -serial chardev:char0 \
    -mon chardev=char0,mode=readline \
    -kernel "$KERNEL" "$@"
