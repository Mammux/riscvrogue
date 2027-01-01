# Running riscvrogue under rvemu

[rvemu](https://github.com/d0iasm/rvemu) is a small RISC-V emulator written in
Rust. It can run riscvrogue's serial terminal UI, including save/load on its
legacy VirtIO block device, but it differs from QEMU's `virt` machine in a few
important ways.

## Quick start

```sh
./scripts/run-rvemu.sh        # interactive session in the terminal
./scripts/smoke-rvemu.sh      # headless boot, save, quit, reboot, load, quit
./scripts/serve-rvemu-web.sh  # build and serve the browser version on :8000
```

`run-rvemu.sh` builds the kernel with the `rvemu` feature into a flat binary
(`target/riscvrogue-rvemu.bin`), clones rvemu at the pinned commit into
`target/rvemu` on first use, applies `scripts/rvemu.patch`, and builds
`rvemu-cli`. Set `RVEMU_CLI=/path/to/patched/rvemu-cli` to skip the clone/build.
`serve-rvemu-web.sh` builds the same kernel image plus a WASM wrapper and serves
`web/` with Python's HTTP server; open the printed URL in a browser.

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

### Glyphs and arrow keys

The game stores its roguelike screen as CP437 bytes. The kernel's framebuffer
console already drew those glyphs, but the serial/browser path needs UTF-8:
`kernel/src/console.rs` now owns the shared CP437 mapping, and `UartConsole`
expands high bytes to UTF-8 before writing them to the UART. rvemu's CLI UART
writes raw bytes instead of printing each byte as a Latin-1 character, and the
browser writes bytes straight to xterm.js.

Terminal arrow keys arrive as ANSI escape sequences (`ESC [ A`..`D`, and
`ESC [ 1 ; 2 A`..`D` for Shift+Arrow) rather than the single control bytes
from QEMU's graphical keyboard. `game/src/input.rs` decodes those sequences and
`BTerm::poll_key` waits briefly for the rest of a sequence so a lone Escape
still cancels prompts. The browser's xterm.js `onData` passes these sequences
through directly; its custom key handler translates Shift+Numpad into the same
autorun bytes the QEMU graphical driver sends.

### rvemu fixes in `scripts/rvemu.patch`

rvemu's VirtIO block device and interrupt handling needed small fixes for the
`virtio-drivers` version used by riscvrogue, plus the WASM path:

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
  returns (rvemu otherwise only mutates its in-memory copy);
- make the CLI UART emit raw bytes and replace the browser DOM-span UART with
  plain `rvemu_uart_write`/`rvemu_uart_read` imports; only fetch a new byte
  once the guest has read the previous one from RHR (otherwise multi-byte
  sequences such as arrow keys are overwritten before the trap handler sees
  them);
- embed `rvemu.dtb` in WASM builds (there is no `dtc` or filesystem there) and
  use a 128 MiB DRAM allocation in the browser instead of 1 GiB.

The runner also puts the terminal in non-canonical no-echo mode because
`rvemu-cli` reads stdin one byte at a time without changing terminal settings.

## Browser version

rvemu.app is built from `lib/rvemu-wasm` plus `public/index.js` and xterm.js.
The browser version here reuses the same terminal stack: xterm.js 4.3.0 and
xterm-addon-fit 0.3.0 are vendored under `web/vendor/` (MIT licensed), and the
page auto-loads the kernel image like the upstream xv6 page. The upstream
`rvemu-wasm` crate itself is not used: it relies on unstable generators and a
DOM span `#inputBuffer`/`window.postMessage` bridge that sends one byte at a
time, corrupting UTF-8 glyphs and dropping arrow-key sequences.

Instead, `web/rvemu-web/lib.rs` is a tiny no-bindgen WASM wrapper (built by
`scripts/build-rvemu-web.sh` with the pinned toolchain and
`wasm32-unknown-unknown`) that imports a UART byte callback/reader and exports
`rvemu_alloc`, `rvemu_init`, `rvemu_step`, and the disk pointer. `web/app.js`
drives it in slices so the page stays responsive, uses xterm.js `onData` for
input, and persists the 256 KiB save disk image in `localStorage` (with buttons
to restart or reset saves). `RVEMU_CLI` is not needed for the web build; the script uses the patched source
in `target/rvemu` and installs the wasm32 target for the pinned toolchain if
necessary.

## Remaining limits

- No VirtIO GPU or keyboard: graphics mode and EDID scaling are QEMU-only;
  rvemu uses the UART text console and key decoding.
- Only serial key bytes are available, so there is no window resizing or
  graphical font switching.
- rvemu has no shutdown device. Quitting prints the rvemu register dump after
  the fatal exit trap.
- Saves are only written back to the disk image when the rvemu CLI exits
  normally via the game's quit path; killing the process discards changes.
