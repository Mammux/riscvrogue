# Running riscvrogue under rvemu

[rvemu](https://github.com/d0iasm/rvemu) is a small RISC-V emulator written in
Rust. It can run riscvrogue's serial terminal UI, including save/load on its
legacy VirtIO block device, but it differs from QEMU's `virt` machine in a few
important ways.

## Quick start

```sh
./scripts/run-rvemu.sh     # interactive session in the terminal
./scripts/smoke-rvemu.sh   # headless boot, save, quit, reboot, load, quit
```

`run-rvemu.sh` builds the kernel with the `rvemu` feature into a flat binary
(`target/riscvrogue-rvemu.bin`), clones rvemu at the pinned commit into
`target/rvemu` on first use, applies `scripts/rvemu.patch`, and builds
`rvemu-cli`. Set `RVEMU_CLI=/path/to/patched/rvemu-cli` to skip the clone/build.

The disk image is `target/riscvrogue-disk.img`, shared with the QEMU runner.
Since rvemu has no VirtIO GPU or keyboard, the game runs on the NS16550 UART in
the terminal; `Ctrl-L` redraws the screen. Quit from the game with `#quit`
followed by `y` so rvemu writes the disk image back out.

## What rvemu needed

### M-mode boot shim

QEMU boots OpenSBI in M-mode, which then starts the kernel in S-mode. rvemu
starts the loaded binary directly in M-mode at `0x80000000` and ships no SBI
firmware. The `rvemu` feature therefore links `kernel/src/rvemu_boot.rs` at
`0x80000000` (via `kernel/linker-rvemu.ld`) and produces a flat binary loaded by
rvemu at DRAM base:

- it drops to S-mode at the kernel's physical `0x80200000` entry with
  `a0`/`a1` (hart id and DTB pointer) preserved;
- it delegates exceptions and supervisor interrupts (`medeleg`/`mideleg`);
- it implements the SBI calls used by the kernel: timer extension over the
  CLINT `mtimecmp` register (forwarding machine timer interrupts as `STIP`),
  legacy UART putchar/getchar, and `system_reset`;
- `system_reset` exits the rvemu CLI by returning to M-mode at address zero,
  which produces the fatal trap rvemu uses to stop its execution loop.

Only one VirtIO MMIO slot is mapped in rvemu, so `kernel/src/virtio.rs` probes
one slot instead of QEMU's eight when the feature is enabled. rvemu also treats
load/store access faults as fatal emulator exits rather than traps, so probing
unmapped MMIO slots terminates the emulator.

### rvemu fixes in `scripts/rvemu.patch`

rvemu's VirtIO block device and interrupt handling needed small fixes for the
`virtio-drivers` version used by riscvrogue:

- map the VirtIO config-generation register at `0xfc` (a load there otherwise
  kills the emulator);
- allow multi-byte reads from the VirtIO config space (capacity is read as two
  32-bit words) and return the proper load error;
- raise the VirtIO queue size from 8 to 16 descriptors for `virtio-drivers`
  0.13 and fix the `DRIVER_OK`/`FAILED` status bit checks;
- fix the available-ring slot calculation (`(idx - 1) % size`, byte offset
  `slot * 2`);
- check device interrupts even while global interrupts are disabled, so `wfi`
  wakes and synchronous disk polling completes; check pending enabled
  interrupts to wake `wfi` without taking a trap while IE is disabled;
- write the in-memory disk image back to the `-f` file when the emulator
  returns (rvemu otherwise only mutates its in-memory copy).

The runner also puts the terminal in non-canonical no-echo mode because
`rvemu-cli` reads stdin one byte at a time without changing terminal settings.

## Remaining limits

- No VirtIO GPU or keyboard: graphics mode and EDID scaling are QEMU-only;
  rvemu uses the UART text console and key decoding.
- Only serial key bytes are available, so there is no window resizing or
  graphical font switching.
- rvemu has no shutdown device. Quitting prints the rvemu register dump after
  the fatal exit trap.
- Saves are only written back to the disk image when the rvemu CLI exits
  normally via the game's quit path; killing the process discards changes.
