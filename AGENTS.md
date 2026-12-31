# AGENTS.md — riscvrogue

Context for OpenCode / AI agents working on this repository.

## Project

Bare-metal RISC-V roguelike for QEMU. Kernel and game are a single-address-space
`no_std` Rust workspace (no hardware bring-up planned). The game is a
turn-based dungeon crawler; its gameplay is in `game/src/dungeon.rs` and the
modules under `game/src/dungeon/`.

- Work on a branch and open a pull request against `main`.
- User prefers concise progress summaries and commits after changes.

## Non-goals / constraints

- No real-hardware bring-up required; QEMU is the target.
- Keep the game in the kernel single address space by design.
- Use `alloc` (no `std`) inside `game`/`kernel`; host tests can use normal test
  infrastructure.
- Do not introduce external dependencies unless necessary; workspace has
  offline/vendored-friendly Cargo setup.

## Build / test commands

```sh
./scripts/test-host.sh   # host game rules + save codec tests
./scripts/smoke-qemu.sh  # headless QEMU test: boot, save, reboot, load, quit
cargo check              # fast compile check
```

Always run `./scripts/test-host.sh` and `./scripts/smoke-qemu.sh` before
committing. Keep zero compiler warnings. CI runs the same two scripts.

The compiler is a fixed nightly, set in `rust-toolchain.toml`.

## Repository layout

- `game/src/dungeon.rs` — `DungeonState`, the turn loop, and commands. Its
  modules, in `game/src/dungeon/`, extend `DungeonState` with more methods:
  - `items.rs` — the `ITEMS` table and gear.
  - `spells.rs` — the `SPELLS` table, targeting, spells and path abilities.
  - `monsters.rs`, `monster_turn.rs` — monster kinds; what monsters do.
  - `combat.rs`, `classes.rs`, `prayer.rs`, `inventory.rs`, `vision.rs`,
    `options.rs` — what their names say.
  - `levels.rs`, `spawn.rs` — level generation; filling levels.
  - `threads.rs` — sites, choices and opponents of the optional threads.
  - `render.rs`, `text.rs`, `lore.rs` — screens, messages, descriptions.
  - `tests.rs` — most tests.
- `game/src/save.rs` — versioned/checksummed save codec (`VERSION` currently
  50) + options codec (`OPTIONS_VERSION` 3) + save round-trip tests.
- `game/src/legendary.rs` — generated 714 legendary creatures; descriptions are
  intentionally source-neutral (`"A legendary spider."`, etc.).
- `game/src/mythic_items.rs` — 889 generated mythological objects.
- `game/src/plotlines.rs` — the threads' stages, schedule and texts.
- `game/src/engine.rs` — main loop and `BTerm`, the screen. Drawing changes a
  copy in memory; `present` sends the cells that changed to the console.
- `game/src/input.rs`, `io.rs`, `rng.rs` — keys, the `Console` trait, and
  random numbers.
- `kernel/src/` — SBI/FDT/UART/PLIC/Sv39 paging/VirtIO block/gfx console.
  `virtio.rs` has the DMA memory and device lookup that VirtIO drivers share.
  The kernel sleeps until an interrupt; `timer::wait_for_interrupt` explains
  how to do that without missing one. Framebuffer console scales a logical 80×40 canvas to the physical display
  resolution passed via VirtIO GPU EDID.
- `scripts/run-qemu.sh` — windowed QEMU with display-size detection, for macOS
  and Linux.
- `scripts/smoke-qemu.sh` / `smoke-qemu.py` — headless smoke test.
- `README.md` — detailed current mechanics, controls, classes, spells, content.

## Important implementation conventions

### Save format

`game/src/save.rs` stores everything manually and validates checksums and
bounds. Any new persistent field on `DungeonState`, `Gear`, `Item`, `Monster`,
etc. requires:

1. Encoding/decoding in `save.rs`.
2. Incrementing `VERSION`.
3. Updating/adding round-trip tests in `save.rs`.
4. Remembering transient fields (e.g. `choosing_path`, `autorunning`) are initialized in `decode` but not encoded.

Adding fields to `Item` or `Monster` structs also means updating many struct
literals in `dungeon/tests.rs`. Use compiler errors or careful scripted edits.
Current state: `unique_mask` is `u32` (26 unique artifacts), `named_mask` is
`u16` (14 named monsters; 2 bits left), scroll labels are 5 distinct spells.

### Classes, paths, spells

Current playable classes (class-select keys):

| Class | Key | Primary | Mana |
| --- | --- | --- | --- |
| Warrior | W | STR | none |
| Rogue | R | DEX | none |
| Paladin | P | WIS | small: `WIS`, +2/level/depth |
| Cleric | C | WIS | full: `WIS*2`, +4/level/depth |
| Wizard | Z | INT | full: `INT*2`, +4/level/depth |
| Ranger | A | DEX | none (cooldown path abilities) |
| Bard | M | CHA | full: `CHA*2`, +4/level/depth |
| Druid | D | WIS | full: `WIS*2`, +4/level/depth |

At level 10, `choosing_path` opens a path screen (`F` = first path, `G` =
second) and updates the displayed class title/HUD short label:

- Warrior: Berserker / Bulwark
- Rogue: Assassin / Shadowdancer
- Paladin: Crusader / Warden
- Wizard: Arcanist / Necromancer
- Cleric: Bishop / Exorcist
- Ranger: Hunter / Beastmaster
- Bard: Minstrel / Swordsinger
- Druid: Shapeshifter / Grove Warden

Spell and ability keys are read after `c` (`ItemPrompt::CastSpell`), and spells
that need a direction then ask for it (`ItemPrompt::SpellTarget`). To add one:

- Add an entry to `SPELLS` in `dungeon/spells.rs` with its class or path, key,
  name, level, cost and effect. The prompt, the level and cost checks, and the
  dispatch use it.
- Write the effect. It calls `pay` once nothing can go wrong any more, and
  returns whether a turn has passed. Use the shared helpers: `target_in_direction`,
  `adjacent_enemy`, `enemies_near`, `strike_with`, `strike_all` and
  `finish_strikes` handle companions, sleep, curses, resistance and death.
- Update README and tests.

A new class also needs the class-select UI, `select_class`,
`roll_starting_stats`, `max_mana`, `mana_regeneration_period`, `gain_xp` and the
HUD's MP field.

To add an item, append it to `ItemKind` and to `ITEMS` in `dungeon/items.rs`, in
the same order, because saves store the number of the kind.

Key keys avoid movement letters (`h j k l y u b n` and digits) because input
decoding maps them to `GameKey::Move`; note `b`/`n` already existed for
Wizard Blink and prompt handling converts moves back to letters inside prompts.

### Gear identification

Weapons/armor/jewelry found in loot start with `bonus_known = false`:
- display hides generic `+N` (obvious magical kinds like `flaming longsword`
  keep their name);
- inactive weapon/armor magical bonus does not apply (`Gear::active_bonus`);
  base armor AC still applies;
- jewelry effects always work while unidentified;
- per-item Identify reveals `+N` (or `+0` for mundane), stored in `Item`/
  `Gear`/save; identifying one item does not identify other copies.

### Rooms / content

- `RoomTheme` includes old special rooms and 10 high-level boss rooms
  (dragon roost, wraith crypt, spider queen lair, ogre pit, fallen chapel,
  infernal forge, frost cavern, manticore aerie, sphinx sanctum, deathless
  tomb). At depth 8+, one high-level theme room is guaranteed per level and
  spawns its matching named boss via `named_mask`.
- `NAMED_MONSTERS` ids 1–14 (`named_mask` u16).
- `UNIQUE_ITEMS` ids 1–26 (`unique_mask` u32); unique items max one per run.
- `LEGENDS` and `MYTH_ITEMS` are large generated arrays; preserve generation
  patterns/comments and avoid touching unless needed.
- Timed player buffs: `shield_turns`, `divine_ward_turns`, `bless_turns`,
  `light_spell_turns`, `path_buff_turns`; monster status: `sleep_turns`,
  `curse_turns`, `friendly` (used for Animate Dead/Call Companion).

### Rendering / UX

- Logical screen is 80×40 characters; map is `W=60`, `H=30`.
- Bottom HUD lines: vitals, ability scores with full labels, status/help line
  with `? Help` hint. Keep lines <=79 columns; side panel starts at col 42.
- Inventory prompts use `ItemPrompt`; Eat/Quaff prompts gray out inapplicable
  items with SGR 90. Identify target always opens full inventory overlay.
- Escape cancels prompts and replaces prompt text with `Cancelled.` (or
  `Firing cancelled.` for firing mode).
- Autorun aborts on hunger stage transitions; already-hungry runs don't spam
  messages, starvation gnawing messages suppressed while autorunning.

## Known notes

- `README.md` is the source of truth for controls and mechanics; update it when
  adding user-visible behavior.
