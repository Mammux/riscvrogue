# AGENTS.md — riscvrogue

Context for OpenCode / AI agents working on this repository.

## Project

Bare-metal RISC-V roguelike for QEMU. Kernel and game are a single-address-space
`no_std` Rust workspace (no hardware bring-up planned). The game is a
turn-based dungeon crawler with a large amount of gameplay implemented in
`game/src/dungeon.rs`.

- Branch for current work: `feat/roadmap-runtime-and-game`
- PR: https://github.com/Mammux/riscvrogue/pull/1 (base `main`)
- Keep commits on that branch and push to PR #1 unless told otherwise.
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
./scripts/smoke-qemu.sh  # headless QEMU boot/quit smoke test
cargo check              # fast compile check
```

Always run `./scripts/test-host.sh` and `./scripts/smoke-qemu.sh` before
committing gameplay changes. Existing suite has 145+ host tests; keep zero
compiler warnings.

## Repository layout

- `game/src/dungeon.rs` — nearly all gameplay: state, maps/rooms, items, gear,
  monsters, AI, combat, classes/paths, spells, UI rendering, save-facing fields,
  and most tests.
- `game/src/save.rs` — versioned/checksummed save codec (`VERSION` currently
  33) + options codec + save round-trip tests.
- `game/src/legendary.rs` — generated 714 legendary creatures; descriptions are
  intentionally source-neutral (`"A legendary spider."`, etc.).
- `game/src/mythic_items.rs` — 889 generated mythological objects.
- `game/src/engine.rs`, `input.rs`, `io.rs`, `rng.rs` — host/QEMU shared game
  engine and primitives.
- `kernel/src/` — SBI/FDT/UART/PLIC/Sv39 paging/VirtIO block/gfx console.
  Framebuffer console scales a logical 80×40 canvas to the physical display
  resolution passed via VirtIO GPU EDID.
- `scripts/run-qemu.sh` — windowed QEMU with display-size detection.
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
4. Remembering transient fields (e.g. `choosing_path`, `autorunning`,
   `pending_path_spell`) are initialized in `decode` but not encoded.

Adding fields to `Item` or `Monster` structs also means updating many struct
literals in `dungeon.rs` tests. Use compiler errors or careful scripted edits.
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

Spell/ability keys are dispatched through `c` (`ItemPrompt::CastSpell`) and
direction prompts (`PathDirectionTarget` stores `pending_path_spell`;
dedicated prompts exist for older spells). When adding a spell or path ability,
update ALL relevant places:

- `spell_name_for_key`
- `required_spell_level`
- `spell_cost`
- `cast_prompt_text` (`base_letters` and/or `path_spell_letters`)
- `handle_item_prompt` (`CastSpell` and `PathDirectionTarget` dispatch)
- cast method implementation (check mana/cooldown, target validity, turn cost,
  sleep wake, death handling via `handle_monster_death`)
- class-select UI / `select_class` / `roll_starting_stats` / `max_mana` /
  `mana_regeneration_period` / `gain_xp` / HUD MP eligibility for new classes
- README and tests.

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

- CI workflow `.github/workflows/ci.yml` installs `qemu-system-misc`; on the
  current GitHub runner `qemu-system-riscv64` was not found after that install,
  so CI's QEMU step may fail until the package/install is adjusted. Local
  `smoke-qemu.sh` passes.
- `README.md` is the source of truth for controls and mechanics; update it when
  adding user-visible behavior.
