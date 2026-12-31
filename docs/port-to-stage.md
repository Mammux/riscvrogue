# Porting Rogue to Stage

Status: proposed; no port work has started. This document scopes moving the
game from the Rogue kernel to [Stage](https://github.com/Mammux/stage), a
RISC-V actor microkernel.

## Goal

Run the roguelike as an ordinary Stage user-mode program, started from a
terminal window's shell:

```text
run rogue &
```

It should open its own window, receive keyboard input directly, draw the
80x40 text interface, and keep saves and options in its own Stage data
directory. The game remains single-player and turn-based; its logic stays in
one actor.

The Rogue kernel is not part of the port. Its FDT parsing, paging, trap
handling, timer, PLIC, UART, VirtIO GPU, VirtIO keyboard, VirtIO block
storage and scheduler are all replaced by Stage and its services.

## Why this shape

The `game` crate is already close to a portable library:

- It is `no_std` and uses `alloc`.
- It does not use floating point.
- It reaches the platform through `game::io::Console`: input bytes, output
  bytes, a millisecond clock, and opaque save and options blobs.
- Its rules, content and save codec do not depend on RISC-V hardware.

Stage already supplies an isolated Sv39 domain, a window system, keyboard
input through the compositor, a writable file system, and supervised
services. None of those need to be added to the game.

### A native window, not the Stage terminal

The game should not initially run inside `stage-term`.

- Stage programs receive an output-only console capability. The terminal and
  shell own line editing and send complete input to the shell; a child
  program has no raw keyboard channel.
- The terminal grid is currently 80x24 cells. Rogue renders 80x40.
- Recent terminal work adds SGR colours, cursor movement and an alternate
  screen, but those solve output only. Running an interactive full-screen
  program in the terminal would additionally require a raw-mode child
  protocol, key forwarding and a child-selectable 80x40 grid.

A dedicated window avoids those changes. At Stage's 6x13 character cell the
logical screen is 480x520 pixels, plus the compositor's title bar and
borders. This fits the usual 1280x1024 target, though not a 640x480 screen.
Stage's `ui` widget toolkit is not needed: Rogue draws its own character
grid, so a surface and keyboard events are a better fit.

## Target design

### Program and actor layout

- Import `game` into Stage's user workspace as the rules crate, keeping its
  host tests and its `rand_core` dependency (vendored if Stage's user
  workspace should stay dependency-free).
- Add a `rogue` user program that owns the actor, window, input translation,
  renderer and storage integration.
- Use the manifest needs `window` and `data`. The program gets a display,
  keyboard events, a screen surface, and a writable directory
  `data/rogue`; it needs no network, block device or other service.
- Rendering and file I/O run as async tasks. The game itself stays in the
  actor's handler.

### Game loop and host events

Stage has no blocking `main` loop. The host drives the same `DungeonState`
one command at a time instead of calling `main_loop`:

1. The actor receives a key, applies the game step, captures the resulting
   screen, and returns.
2. An async task draws changed cells and presents the frame.
3. Saving encodes the state; an async task writes it.
4. Loading reads the bytes asynchronously and delivers a "save loaded" event
   back to the actor, which then decodes and installs it.

No reference to `DungeonState` may be held across an `await`. Frame bytes and
encoded saves are copied into fixed buffers before the async work starts.

The host boundary should distinguish inputs from completions. In particular,
the current code reports "Game saved" immediately after a synchronous
`save_slot() -> bool`. With asynchronous storage, that message must wait for
the writer to commit or fail. Loading and options saving need equivalent
completion handling.

### Input

The compositor delivers key events with key codes, modifiers and the active
layout. The host translates them into Rogue's input:

- Letters and symbols come from Stage's layout translation, so the game's
  own keymap setting and its Norwegian-keyboard command workarounds are no
  longer needed.
- Normal and shifted arrows map to the move and run directions.
- Escape, Enter, Backspace and Ctrl-C/Ctrl-D map to the existing commands.
- The close box needs an explicit policy: either start Rogue's quit
  confirmation and keep the window open, or autosave and exit.

The font, graphical-tile and keymap choices in Rogue's options overlay are
host-owned on Stage. They should be removed or shown as fixed settings;
changing the font or keyboard layout is no longer the game's job.

### Rendering

The quickest route keeps Rogue's ANSI output:

1. Implement `Console` over an in-memory output buffer.
2. Interpret cursor positioning, clears and SGR colours into an 80x40 cell
   grid. Stage's terminal parser covers most of what the game emits; Rogue's
   private font and keymap escape sequences are ignored.
3. Diff the grid against the previous frame and draw only changed cells or
   rows into the inactive surface frame with Stage's 6x13 font.
4. Present with the changed rectangle as damage.

A later cleanup can give `BTerm` a cell-based backend directly instead of
generating and reparsing ANSI. That is preferable if parsing or full-frame
handling becomes significant, but it is not required for the first working
port.

### Persistence

Using the program's `data` directory removes the need for Rogue's own raw
disk store:

- Encode saves with the existing versioned, checksummed codec. Saves are
  already limited to 128 KiB.
- Write through Stage's file-system writer in 2 KiB chunks and commit.
  Stage's copy-on-write commit replaces the named file atomically, so the
  kernel's two-slot save store can be dropped.
- Store options in a separate small file.
- Load asynchronously and decode only after all bytes have arrived.

Stage's build script formats `target/disk.img` from scratch whenever it
reruns. Saves will survive a guest restart but not necessarily a rebuild
that recreates the disk; preserving user data across rebuilds would be a
separate Stage build or image change.

## Stage gaps to close

These are the concrete pieces Stage does not currently provide for this
port.

| Area | Current Stage | Needed for Rogue |
| --- | --- | --- |
| Program loading | Root reads a disk program into a 128 KiB buffer (`user/root/src/run.rs`, `BUF_PAGES = 32`) | A larger loader buffer (for example 1-2 MiB), sized after measuring the release ELF. Rogue's debug kernel already has roughly 700 KiB of text and rodata. This is a root-program change, not a kernel change. |
| Heap | User programs have no allocator | A user-space free-list allocator over a static arena or pages from the memory actor. The game uses `Vec` and `String` throughout. |
| Handler stack | 16 KiB by default, growable to 48 KiB | Grow the domain's stacks and measure the game's worst path. The standalone kernel has 64 KiB; if 48 KiB is insufficient, raise the cap or reduce large stack frames. |
| CPU slice | 20 ms by default; an overrun kills the actor | Measure level generation, busy turns, save encoding and load decoding under QEMU. Likely request a larger per-program slice (for example 50-100 ms), or split long game steps. |
| Display and input | Window toolkit and raw key events, but no 80x40 terminal emulator | The in-memory ANSI parser, cell renderer, input mapping and close/reopen handling described above. |
| Storage | Async typed file-system client with atomic commit | A deferred save/load protocol in the game host, and completion events in the game loop. |
| Build integration | Disk programs are listed in `user/Cargo.toml`, `kernel/build.rs` and the disk image | Add the Rogue crate and binary; check the 16 MiB disk has room for the program and saves. |

## Work plan

### Phase 1: Playable spike (3-5 focused days)

1. Import the game crate and add a Stage user program with a static heap.
2. Raise the root loader limit and add the binary to the Stage build.
3. Start a single actor with a 480x520 two-frame surface.
4. Capture ANSI from the existing `Console` implementation, parse it into
   cells, and draw it with Stage's font.
5. Translate basic input and drive `DungeonState::tick` one key at a time.
6. Play a few turns and record release ELF size, heap high-water mark, stack
   use, and worst-case handler times.

This phase settles the uncertain resource limits before depending on them.

### Phase 2: Persistence and lifecycle (3-5 days)

1. Add deferred save, load and options effects and completion events.
2. Read and write `data/rogue` asynchronously in 2 KiB chunks, committing
   saves atomically.
3. Handle save failures and corrupt saves with visible game messages.
4. Remove host-owned font, tile and keymap options from the overlay.
5. Implement close-box behaviour and reopening after a compositor restart.
6. Add a writable cursor-friendly presentation path: no idle redraws, dirty
   damage only, input credit returned to the compositor.

### Phase 3: Hardening and integration (3-5 days)

1. Resolve slice and stack limits, using a larger game slice, a split step,
   or both as measurements require.
2. Exercise rapid key input, large inventories, deep-level generation and
   maximum-size saves.
3. Unit-test the ANSI parser, key translation and save state machine on the
   host.
4. Add a Stage GUI demo that launches the game with QMP input, checks the
   rendered grid, saves, relaunches the program and checks that the save was
   restored. Also cover the close box and compositor restart.
5. Document the Stage build and run path here.

## Validation

- Existing Rogue host tests for rules and the save codec continue to pass.
- Adapter tests cover colours, cursor positioning, clearing, 80-column line
  wrapping and dirty-row calculation; input tests cover layout letters,
  arrows, shifted arrows and prompt cancellation.
- The QEMU GUI test checks real pixels through a screendump, as Stage's
  existing terminal and toolkit demos do.
- Persistence is tested across a program restart and, separately, a guest
  restart without rebuilding the disk image.
- Trace data or timing counters confirm that no handler run exceeds its
  slice during worst-case play.

## Open decisions

- **Compute budget.** Asking root for a larger game slice is much cheaper
  than splitting the monolithic game step. Prefer that first if 50-100 ms is
  acceptable for input latency.
- **Heap backing.** A static arena is simplest; mapping pages through the
  memory actor is more flexible but adds allocator bookkeeping. Start with a
  static arena and size it from measurements.
- **Screen backend.** Capture and parse ANSI first to get a playable port
  quickly; move `BTerm` to cells if the indirection becomes a measurable
  cost.
- **Terminal embedding.** A raw full-screen mode in Stage's terminal is a
  later Stage feature, not a prerequisite for this port.
- **Remote windows.** Stage's list windows could later carry Rogue across a
  link, but full-screen cell redraws would produce large draw lists. Surface
  windows are the initial target.

## Estimate

A playable window with movement, combat and new-game generation is roughly
3-5 focused days. Full parity, including persistence, lifecycle handling,
measured resource limits and integration tests, is roughly 1.5-3 weeks for
one developer familiar with both codebases.
