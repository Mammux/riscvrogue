# riscvrogue

A minimal, bare-metal operating system for **RISC-V 64** written in **Rust**,
whose one and only job is to host a small **text-mode roguelike** — also
written in Rust. The project targets the QEMU `virt` machine. Real-board
bring-up remains future work, but the kernel now discovers its platform from
the device tree and isolates board-specific addresses behind drivers.

> Status: **playable prototype.** The kernel boots in S-mode on OpenSBI,
> parses the device tree, enables Sv39 paging in the higher half, handles
> timer and PLIC external interrupts, drives a VirtIO GPU + keyboard or an
> NS16550 UART, and can persist saves on a VirtIO block device.

## What is implemented

- **Runtime:** trap entry/exit, timer interrupts through the SBI timer
  extension, a monotonic millisecond clock, and a game loop that sleeps with
  `wfi` until a key or deadline interrupts it. Secondary harts are parked before touching shared state.
- **Device tree:** a bounded FDT parser discovers RAM, timebase frequency,
  PLIC/UART addresses, and UART interrupt routing.
- **Console and input:** NS16550 UART output plus interrupt-driven receive via
  the PLIC. VirtIO GPU framebuffer and VirtIO keyboard remain available; the
  UART is the fallback console. The kernel renders a fixed logical canvas
  (640x400 for 8x8 fonts, 720x560 for the 80x40 9x14 layout, and 1280x640 or
  1440x1120 for the pixel-doubled 16x16 and 18x28 large-font modes) and
  uniformly scales it inside the guest into a scanout sized to the host
  physical display, preserving aspect ratio with letterboxing. The game sends only the
  characters that changed, and only their rows are drawn again. Input bytes and key
  events feed the same console interface.
- **Memory:** physical frame allocation from discovered RAM, a higher-half
  kernel (`0xffffffff80200000`, loaded at `0x80200000`), Sv39 page tables with
  W^X kernel mappings, non-executable data/heap, and guard pages around the
  kernel stack. Device DMA uses frames in the low identity map.
- **Game:** seeded procedural dungeons, field-of-view and explored tiles,
  turn-based monster AI, multiple monster kinds, items, gold, healing
  potions, level-scaled randomized gear (specific materials and types),
  jewelry and magic items, loot for head/ear/ring/hand/armor/glove/trouser/
  boot slots, turn-based equipment swapping, goblin drops, stronger
  monsters and new monster types at depth, optional multi-floor threads,
  stairs, options, and a versioned checksummed save codec.
- **Storage:** a VirtIO block driver with two alternating raw save slots,
  sequence numbers, and checksums. No filesystem is required.
- **Tests:** host unit tests for game rules and save encoding, plus a headless
  QEMU test that saves a game, boots again and loads it.

## Non-goals (for now)

- Multi-user / multi-process support and U-mode isolation. The game remains
  linked into the kernel; it does not have a separate address space.
- Loading ELF binaries from disk.
- A general-purpose filesystem, networking, or POSIX layer.

## Porting to Stage

[Porting Rogue to Stage](docs/port-to-stage.md) scopes moving the `game`
crate to the Stage actor microkernel as a user-mode window application,
leaving Rogue's kernel behind. It covers the target design, the resource
and loader limits that must change in Stage, and a phased work plan.

## Player documentation

- **[A Delver's Guide](docs/manual.pdf)** ([print source](docs/manual.md)) — a
  concise player manual covering the run, classes, exploration, combat, gear,
  magic, prayer, survival, threads, and legacy progression.
- **Quick Reference Sheet** — every command, prompt, class, and key formula on
  one printable page: [US Letter](docs/quick-reference-letter.pdf) ·
  [A4](docs/quick-reference-a4.pdf).

Rebuild the HTML and PDFs with `python scripts/build-docs.py` (it uses a locally
installed Chrome, Chromium, or Edge in headless mode; set `CHROME` to override).

## Repository layout

```
riscvrogue/
├── Cargo.toml
├── rust-toolchain.toml
├── .cargo/config.toml
├── .github/workflows/ci.yml
├── scripts/
│   ├── test-host.sh        # host-side game/save tests
│   ├── smoke-qemu.sh       # headless boot, save, and load check
│   ├── run-qemu.sh         # opens the game in a window
│   ├── run-rvemu.sh        # terminal run through the rvemu emulator
│   ├── smoke-rvemu.sh      # headless rvemu save/load check
│   ├── build-rvemu-web.sh  # builds the WASM wrapper and kernel for the web
│   ├── serve-rvemu-web.sh  # serves web/ locally
│   └── rvemu.patch         # fixes applied to the pinned rvemu checkout
├── web/
│   ├── index.html          # browser terminal page
│   ├── app.js              # rvemu WASM driver + xterm.js integration
│   ├── rvemu-web/lib.rs    # no-bindgen WASM wrapper around rvemu core
│   └── vendor/             # xterm.js + xterm-addon-fit (same as rvemu.app)
├── kernel/
│   ├── linker.ld           # high-half VMA, low physical load addresses
│   ├── linker-rvemu.ld     # adds the M-mode SBI shim at 0x80000000
│   └── src/
│       ├── main.rs         # boot paging stub + kmain + panic handler
│       ├── rvemu_boot.rs   # minimal M-mode SBI shim for rvemu
│       ├── fdt.rs          # device-tree discovery
│       ├── trap.rs         # trap entry/dispatch
│       ├── timer.rs        # SBI timer + `time` CSR clock
│       ├── plic.rs         # PLIC S-mode context
│       ├── uart.rs         # interrupt-driven NS16550 driver
│       ├── virtio.rs       # DMA memory and device lookup for VirtIO
│       ├── gfx_console.rs  # VirtIO GPU + keyboard framebuffer console
│       ├── storage.rs      # VirtIO block + two-slot save store
│       ├── paging.rs       # frame allocator + Sv39 W^X mappings
│       ├── console.rs      # early SBI console
│       └── sbi.rs          # SBI helpers
└── game/
    ├── src/
    │   ├── lib.rs
    │   ├── engine.rs       # BTerm screen, GameState, event/deadline loop
    │   ├── dungeon.rs      # game state, turns, commands
    │   ├── dungeon/        # items, spells, monsters, levels, screens, ...
    │   ├── plotlines.rs    # optional multi-floor threads
    │   ├── save.rs         # versioned checksummed save codec
    │   ├── rng.rs          # serializable deterministic RNG
    │   ├── input.rs
    │   └── io.rs           # Console trait and output macros
    └── Cargo.toml
```

## Building and running

Prerequisites: `rustup`, which installs the nightly compiler that
`rust-toolchain.toml` names, `qemu-system-riscv64`, and Python 3 (used by the
cross-platform QEMU runner and smoke test).

```sh
cargo build -p kernel
cargo run -p kernel
```

The default QEMU runner opens a normal graphical window with VirtIO GPU and
VirtIO keyboard on Windows, macOS, and Linux. It detects the host physical display
resolution (with `system_profiler`, `xrandr`, or DPI-aware Windows screen
metrics, overridable with `RISCVROGUE_SCREEN=WIDTHxHEIGHT`) and
passes it to the VirtIO GPU as its preferred EDID mode. The guest queries both
that mode and its current resolution, uses the larger valid one as the emulated
screen resolution, and scales its logical text canvas internally with
aspect-preserving letterboxing instead of relying on QEMU full-screen
stretching. Without those devices the kernel falls back to
the UART console on the serial port.

The runner uses the first of QEMU's `cocoa`, `gtk` and `sdl` windows that is
available; set `RISCVROGUE_DISPLAY` to choose another. With
`RISCVROGUE_DISPLAY=none`, or on Linux without a graphical session, the game
runs in the terminal. `Ctrl-L` paints the whole screen again there. On Windows
the runner temporarily switches the console to UTF-8 so box-drawing and other
terminal glyphs render correctly in `cmd.exe`.

### Persistent saves

`cargo run -p kernel` uses `scripts/run-qemu.py` (the shell equivalent
`scripts/run-qemu.sh` remains for Unix shells), which creates an 8 MiB raw
disk at `target/riscvrogue-disk.img` on first run and attaches it as a VirtIO
block device. Press `S` to save; the game confirms the save and asks you to
press Space to quit. On the next launch it asks whether to reload the saved
game; reloading deletes the save so it cannot be loaded twice. `L` can still
load a save manually, and also deletes it once loaded. Saves survive reboot;
delete the image to reset the save slots.

The kernel writes the smaller sequence-number slot and commits its header
after the payload. On boot it chooses the newest slot whose checksum matches.
When launching QEMU manually without a block device, `S` reports that storage
is unavailable.

### rvemu

[rvemu](https://github.com/d0iasm/rvemu) can also run the game on its UART
console, without graphics:

```sh
./scripts/run-rvemu.sh        # terminal session; first run clones/builds patched rvemu
./scripts/smoke-rvemu.sh      # headless boot, save, quit, reboot, load, quit check
./scripts/serve-rvemu-web.sh  # build and serve the browser version on :8000
```

The runner builds a flat rvemu image with the kernel's `rvemu` feature, which
adds a small M-mode SBI shim and generates `target/riscvrogue-rvemu.bin`; it
clones rvemu into `target/rvemu` and applies `scripts/rvemu.patch` for its
legacy VirtIO-block and interrupt quirks. Set `RVEMU_CLI` to use an already
patched binary. The game uses the terminal UI (no VirtIO GPU/keyboard under
rvemu) and shares `target/riscvrogue-disk.img` with the QEMU runner. Quit with
`#quit` then `y` so the patched CLI writes the disk image back.

The browser version uses the same kernel image via a small WASM wrapper and
xterm.js (the terminal library used by rvemu.app, vendored locally under
`web/vendor/`). Open the URL printed by `serve-rvemu-web.sh`; saves persist in
browser `localStorage`. Terminal glyphs are emitted as UTF-8; arrow keys and the
numpad diagonals (Home, PgUp, End, PgDn with NumLock off) work in both the
terminal and browser versions. Details and known limitations are in
[docs/rvemu.md](docs/rvemu.md).

## Controls

Commands follow Hack/NetHack conventions where they overlap with the
features implemented by the game:

- `h` `j` `k` `l`, `y` `u` `b` `n`, arrows, or numpad: move (including
  diagonals). Walk into a monster to attack it.
- Shift+arrow or Shift+numpad: run in that direction. In a room the character runs straight
  until a wall, door, or tunnel opening. In tunnels it follows corridors
  around corners and stops at a junction with multiple cardinal exits,
  when arriving at a door from the tunnel side, when arriving on stairs down,
  before a monster, or, in rooms and tunnels alike, when a monster is in view.
  Leaving a room through
  its door continues running along the tunnel beyond; other room exits do not
  stop a straight run across the room. Terrain passed during the run is
  revealed normally. Autorun aborts as soon as a new hunger stage is reached
  (such as becoming Hungry), while already being hungry or starving does not
  spam repeated hunger messages during the run.
- `,`: pick up the item or gold under the player. If several things share the
  square, a right-side chooser lists them with letters; press the letter of
  the item to take (Esc cancels).
- `:`: describe what is on the current square without taking a turn (items,
  gold, corpses, and stairs down when present).
- `/`: enter look mode, placing a yellow `X` cursor on the map. Move the
  cursor with movement keys, arrows, or numpad to read a description of the
  terrain, monster, or items under it; unexplored squares show as darkness.
  `Esc`, `Enter`, `Space`, or `/` closes look mode. Looking never takes a turn.
- `i`: toggle the inventory/equipment overlay on the right side. Gear and
  the potion stack keep the same inventory letter across pickups, drops of
  other items, equipping, and unequipping; a letter is only freed when that
  item (or the last potion in the stack) is dropped. Money is listed with the
  special inventory letter `$` (for example `$ - 120 gold`).
- `w` or `W`, then an item letter: equip carried gear. While choosing, the
  inventory overlay grays out items that cannot be equipped. The overlay closes
  after a successful equip when `w` opened it, and stays open if the inventory
  was already open. Wearing or removing armor takes two turns; other gear takes
  one.
- `T`, then an equipment letter: unequip gear. Removing armor takes two turns.
- `a`, then an item letter: apply a usable item. Currently this applies the
  single-use **Whetstone of Tudwal Tudglyd** to your wielded weapon, raising
  its enchantment by 2 (up to +5) with no risk of breaking the weapon.
- `e`, then a food letter: eat one food item from that stack. While choosing,
  the inventory overlay grays out items that cannot be eaten.
- `q`, then a potion letter: quaff a healing, cure poison, or cure disease
  potion. While choosing, the inventory overlay grays out items that cannot be
  quaffed.
- `r`, then a scroll letter: read a spell scroll. If it is an Identify
  scroll, choose a second item letter to identify another unidentified scroll
  or gear item. `Esc` cancels the target prompt.
- `f`, then a movement direction: fire your equipped ranged weapon in that
  direction. `Esc` cancels the firing prompt.
- `c` (Wizard, Paladin, Cleric, or a character with a path): choose a spell
  or path ability from the prompt. Wizards choose `m` then a movement
  direction for Magic Missile or `i` for Identify; Paladins and Clerics choose
  `h` for Heal; Clerics choose `d` for Cure Disease or `p` for Cure Poison;
  Clerics (level 3+) and Paladins (level 5+) choose `s` then a direction for
  Smite. Press `?` at the cast prompt to open a spell-description overlay
  listing your class and path spells, their costs and unlock levels; `?` or
  `Esc` closes it back to the cast prompt. `Esc` cancels spell and target
  prompts. Whenever an Identify target is requested, the inventory overlay
  opens and lists all carried and equipped items with their letters.
- `d`, then an item letter: drop carried gear, one potion, one scroll, or one
  food item from its stack. A number before the letter drops that many from a
  stack (for example `d` `9` `a`), clamped to what is carried. While choosing,
  the inventory overlay grays out equipped items. Choose `$` to drop money:
  enter the number of coins to drop and press Enter (backspace edits the
  amount, Esc cancels). Potions, scrolls, and food stack by type, each with its
  own sticky inventory letter.
- `s`: search the nearby area (radius 2) for hidden items, hidden doors, and
  hidden traps, and attempt to disarm revealed traps.
  Searching consumes one turn.
- `.`: wait one turn.
- `>` while standing on stairs down: descend to the next level. `<` while
  standing on stairs up: climb back to the previous level. `#down`/`#descend`
  and `#up`/`#ascend` are keyboard-layout-independent aliases (useful on
  Norwegian keyboards, where `>` needs Shift). Previously visited levels are
  preserved in memory and in saves: dropped items, monsters, explored map
  squares, chests, and traps remain as you left them when you backtrack.
- `#shop`: trade with an adjacent shopkeeper. Choosing to sell shows your
  carried and equipped inventory alongside the sell prompt.
- `#boons`: list the permanent patron boons you have taken.
- `#conduct`: list your intact and broken conducts plus alignment and piety.
- `#recruit`: attempt to befriend an adjacent monster.
- `#companions`: list your living companions and their hit points.
- `#skills`: list skill ranks and unspent skill points.
- `#train`: choose a skill (`m`, `r`, `a`, or `s`) to raise with one skill point.
- `#loot`: open and loot a chest on your tile or an adjacent tile. Contents
  are dropped onto the chest's tile.
- `S`: save through the platform save slot, then press Space to quit.
- `L`: load the saved game manually; reloading deletes the save. On startup,
  if a save exists you are asked whether to reload it (`y`) or start a new
  game (`n`).
- `O`: show the options overlay on the right side (`R` opens the Hall of
  Legends run history; `F` cycles fonts `8x8`, `8x8 bold`, `9x14`, `16x16`,
  and `18x28`; the two largest pixel-double the glyphs for large displays,
  `G` graphical tiles, `C` color, `K` keymap: `no` default or `en`, `A`
  auto-pickup, `O` close options). Auto-pickup accepts `All`, `off` (empty),
  or item symbols such as `!$`; press Enter to apply. Changed options are
  stored on disk separately from game saves and reloaded on the next boot.
- `o` or `#explore`: auto-explore toward the nearest explored frontier using
  the normal movement/turn pipeline. It refuses to start with hostile monsters
  in sight, avoids known traps when a path exists, and stops on new hostiles,
  damage, status/hunger changes, newly visible items/chests/shops/sites/stairs,
  prompts, or arrival at stairs. A trap-only path reports that a known trap
  blocks the way.
- `t`: open a chooser of known points of interest on the current level (stairs,
  shops, chests, plot sites, and notes), then press a letter to travel there.
  Pathfinding and interrupts match auto-explore, and travel stops on arrival.
  In look mode (`/` or `:`), `t` travels to the cursor tile, and `N` adds a
  note to the cursor tile. Travel refuses unexplored or known-trap targets.
- `B` or `#butcher`: butcher a fresh corpse on your tile or an adjacent tile
  (a chooser opens if several are nearby). Requires an equipped bladed melee
  weapon; blunt weapons or bare hands refuse without spending a turn.
  Butchering takes one turn and yields 2 portions of raw meat; the meat is
  always picked up automatically, even when auto-pickup is off or filters out
  food (other ground items still obey auto-pickup). Mortal monsters leave a corpse on death that stays
  fresh for 200 turns, is rotten for the next 20 turns, then disappears; undead
  leave no corpse. Rotten corpses cannot be butchered.
- `#stash`: open the two-pane home vault on depth 1 (no turn cost). Lowercase
  letters deposit a carried stack or gear into unlimited storage; uppercase
  letters withdraw from the current vault page (`<`/`>` page, Esc/q close).
  The vault persists in saves independent of the current level. (This is the
  design's reduced-scope home vault: the full depth-0 town was deferred, so
  new games still begin on depth 1.)
- Word of Recall scrolls (a sixth scroll spell with its own randomized
  alias) teleport from any deeper dungeon depth back to the depth-1 home
  vault, remembering `recall_depth`; reading one on depth 1 returns to that
  remembered (or deepest) depth with its level state intact. They consume a
  scroll, take a turn when read, and award no depth XP. A recall scroll read
  on depth 1 before any deeper depth is reached refuses without being
  consumed.
- `#cook`: cook one raw meat stack into cooked meat (higher satiety, no disease
  risk), selecting the raw meat from your food stacks. A number before the
  letter cooks that many portions (for example `#cook` then `9` then `a`),
  clamped to the stack. You need a carried starter tinderbox (all classes
  begin with one) or a nearby campfire. Cooking takes one turn and does nothing
  without heat or raw meat. Eating raw meat gives less satiety and can cause
  disease.
- `v` or `#talents`: open the full-screen talent tree. Every level-up after
  level 1 grants 1 talent point. Each class has three base branches of passive
  and active talents plus two level-10 path talents; entry letters `a`-`h`
  select, `j`/`k` move, `Enter` or `+` spends a point (prerequisites, path and
  max rank are enforced), and `p` prepares/unprepares a learned active when no
  hostiles are visible. Active loadout slots are 2, becoming 3 at level 10.
  Prepared actives appear as uppercase letters in the `c` cast prompt and use
  mana or their own cooldowns; talent cooldowns tick each player turn and
  persist in saves. Passives add damage, AC, maximum HP, maximum mana, or
  cooldown reduction.
- `#brew`: open the alchemy prompt and pick a recipe with a letter. Brewing
  consumes exactly the listed input stacks and takes one turn; Esc cancels
  without a turn. Recipes include 2 healing potions -> greater healing potion,
  2 potions of cure poison -> antidote draught (cures poison and disease), and
  2 food rations -> hearty stew (restores full satiety).
- `p` / `g`: put one carried stack unit into a jar (`p`, choose jar then item)
  or take one back out (`g`, choose jar then contents letter; taking shows the
  jar's contents and selectable letters in the side panel). Examining a jar
  describes what it holds and how many of each. Jars count as a
  single carried item and have their own sticky inventory letters:
  Healing jars hold up to 3 healing potions and quaff with `q` to consume all
  charges at once; Holding jars hold up to 5 potion/scroll/food units with no
  encumbrance; Synthesis jars hold 2 units and combine them after 20 player
  turns using the brewing recipes, or leave them unchanged with a message if
  no recipe matches. A non-empty jar cannot be dropped (`d`); empty it first.
- Monster houses appear on some depth 5-7 normal floors: a room packed with
  12-24 sleeping monsters, a notable item, and a chest. Waking one house
  monster wakes nearby sleepers within 6 tiles and prints "The door slams
  shut!" once.
- `#note`: open a one-line note editor (max 40 printable ASCII characters) for
  the player's current tile. Enter saves, Esc cancels, and an empty buffer adds
  nothing. Multiple notes on one tile are allowed; notes persist per level in
  saves and appear in look descriptions and the travel chooser.
- `?`: show the help overlay listing all commands. Command hints are kept
  out of the status area so the map and status line stay compact.
- `D`: toggle a full-screen debug view with detailed stats (AC components,
  to-hit, damage breakdown per hand), equipped gear, and a wrapped action log
  of recent rolls, hit/miss calculations, damage, monster attacks, pickups,
  equipment changes, potions, and descents. `D` or Esc closes it.
- `Esc`: close inventory, options, and help overlays and cancel prompts. The
  help overlay also closes when you perform a gameplay command.
- `Ctrl-P` / `Ctrl-N`: page back through earlier messages or forward toward the
  current action; `Esc` returns to the live message view. The message panel
  shows `--history--` while browsing.
- Extended commands start with `#` and run on Enter. Unambiguous prefixes
  work, so `#qu` + Enter quits (then `y` confirms), `#do` descends, `#de`
  also descends, `#u` ascends, `#a` ascends, `#ex` examines an item, `#pr`
  calls on your god, and `#lo` loots a chest. `#d` alone reports ambiguity.
  `#examine` opens the inventory prompt; enter an item letter to see concise
  prose describing its damage or AC, conditional AC modifiers, soak values,
  ability bonuses, sight/speed/search/hunger effects, known blessing or curse
  and its god's effect, and lore for unique and legendary items. `#monster` lists monsters
  you have encountered (tracked in the save); choose a letter to read a prose
  description of the creature and its special abilities, such as poison,
  regeneration, ranged attacks, life drain, immunities, or weaknesses. Basic
  stat blocks (HP, AC, attack, damage, and XP) are omitted. Examining or
  looking up lore takes no turn. Ctrl-C also asks for confirmation.
- The bottom status area uses separate lines for vitals (HP/MP, AC, class and
  level, XP, depth/turn, gold, potions) and for the six ability scores in full
  labels (`STR`, `DEX`, `CON`, `INT`, `WIS`, `CHA`), keeping the scores readable
  instead of compressing them into one long line. Below that, an extra red line
  appears whenever the player is affected: `Status: Overweight`,
  `Status: Poisoned (N turns)`, and/or `Status: Diseased`. The final line always
  ends with a `? Help` hint for opening the controls overlay.
- Toggling the inventory, options, or help overlays does not clear or reset
  the current message display. Starting an extended command with `#` closes
  any open inventory, options, or help overlay first.

Status messages appear at the top of the screen. Consecutive messages flow
together word-by-word and wrap at 78 columns without forcing a new line at each
message boundary. If a turn produces more than three display lines, the rest
wait behind `--more--` and any key pages through them without breaking words.
Once a long message has been paged through, later silent moves do not restart
it from the top. Every line from the current action is bright white; after the
next move it fades to gray. Earlier messages can be reviewed with `Ctrl-P` and
`Ctrl-N`. Monster hit
messages use creature verbs such as `The rat bites you.`

## Doors

Each door is generated roughly 50% open and 50% closed, and about one in ten
doors is instead a hidden door that looks like an ordinary wall until found
with `s`. Closed and hidden doors block movement and line of sight; closed
doors become visible when bordering a visible floor tile. Walls beside a
still-hidden door stay hidden until the door is searched out. Walking into a
closed door opens it without moving the player into the doorway,
consuming the turn. Open doors are transparent and can be entered on a later
turn. In text mode doors are
`+` (closed) and `-` (open); in graphical tile mode closed doors use `+` and
open doors use the square tile. Both are drawn in light brown when color is
enabled.

## Hidden items and chests

Each level contains one or two hidden items and a chest (`(`) hidden among the
rooms. Hidden items are invisible and cannot be picked up until discovered
with `s`, which reveals hidden items and hidden doors within two tiles. The
ring of seeking grants a 10% chance each turn to perform that search for free.
The chest contains one to three random items; stand on or next to it and press
`#loot` to open it, dropping its contents onto the now-empty floor tile.
Walking into the chest, a statue, a gravestone, or a campfire explains what
blocks the way and, for a chest, reminds you to use `#loot`.

## Traps

Dungeon levels contain hidden traps: spike, poison needle, teleport, alarm,
pit, and fire vent traps. Stepping on a trap triggers it and removes it.
Searching with `s` reveals hidden traps within two tiles; searching again near
a revealed trap attempts to disarm it based on your Dexterity and level.
Revealed traps are drawn with distinct symbols and described in look mode.

## Lighting and vision

There is no innate light radius. The player starts with a lantern in the
left hand; a lantern only illuminates while it is equipped in a hand. If it is
put in the pack or swapped out, the surrounding area goes dark. A lantern
provides 5 squares of light, while a Ring or Earring of Light adds 3 squares
and other light-bearing items add their listed bonus.

Rooms are generated either lit or dark. Lit room floor squares are revealed as
soon as the player has line of sight to them, regardless of distance. Dark
room squares, corridors, and caves require line of sight and must also be
within the player's light radius. Walls bordering a visible floor square are
revealed normally. Explored terrain and items stay on the map, but monsters are
only drawn while they are in view. Remembered terrain, items, and features
outside sight are shaded in darker colors (a memory-shading effect inspired by
Brogue and Dungeon Crawl). All lines produced by the current action are bright
white; after the next move every line of the outdated message fades to gray.
With color enabled, visible campfires flicker
gently between ember red and yellow, and the HP readout pulses between bright
and dark red at low health.

Some magical weapons also shed their own light: a radiant mace adds 1 square to
the bearer's light radius, and burning weapons held by the player or lying on
the ground illuminate the squares around them. Fire creatures such as fire imps
and ifrits and campfires also light their surroundings. Campfires have a 3-square radius; burning
items and creatures have a 2-square radius. These lights still respect walls.

## Encumbrance

Most items have weight; jewelry is weightless. Carried inventory,
equipped/worn gear, potions (each potion in a stack counts), and gold (100
coins per unit, rounding partial hundreds up) all contribute to the player's
total carried weight. Maximum weight without penalty is
`floor(STR × 2 × 1.1) + (level - 1)`.

Carrying more than that maximum imposes a speed penalty: 0.1 speed for being
overweight, with an additional 0.1 for each full additional multiple of the
maximum weight (capped at 0.5). The bottom status line shows `Overweight`
alongside poison and disease, and the inventory overlay lists current weight
and capacity.

## Attributes and their effects

The HUD tracks all six classic D&D ability scores, and the HP portion turns
yellow at 50% or below and red at 25% or below:

| Attribute | Game effect |
| --- | --- |
| Strength (STR) | Scales damage for melee weapons and determines maximum carry weight (`floor(STR × 2 × 1.1) + (level - 1)`); magic items and gloves can add to STR. |
| Dexterity (DEX) | Adds the D&D ability modifier (`floor((DEX-10)/2)`): 8–9 gives −1, 10–11 gives 0, 12–13 gives +1, and so on. The positive bonus is capped by armor weight. |
| Constitution (CON) | Determines maximum HP: `4 + 2*CON + 4*(level-1) + 4*(depth-1)`. |
| Intelligence (INT) | Increases XP from slain monsters by 0.5% per point. |
| Wisdom (WIS) | Healing potions restore `8 + WIS/2` HP; Paladins also gain damage and AC from WIS. |
| Charisma (CHA) | Increases the chance that monsters drop loot. |

## Weapons, armor, and hit chance

Damage depends on the wielded weapon (right hand first, then left hand, or
unarmed) and the ability that weapon uses:

| Weapon | Damage die | Ability |
| --- | --- | --- |
| Unarmed | d2 | STR |
| Rusty dagger | d4 | DEX |
| Rapier | d6 | DEX |
| Short sword | d6 | STR |
| Iron longsword | d8 | STR |
| Goblin sword | d8 | STR |
| Flaming longsword | d8 | STR, fire damage |
| Frost longsword | d8 | STR, cold damage |
| Warhammer | d8 | STR, bludgeoning |
| Battleaxe | d10 | STR, slashing |
| Flail | d8 | STR, bludgeoning |
| Radiant mace | d8 | STR, radiant, +1 light radius |
| Holy blade | d10 | STR, holy |
| Unholy blade | d10 | STR, unholy |
| Necrotic scythe | d10 | STR, necrotic, x3 critical |
| Spear | d8 | STR, piercing |
| Trident | d10 | STR, piercing |
| Claymore | d12 | STR, slashing |
| Steel longsword | d10 | STR |
| Silvered sword | d10 | STR |
| Scythe | d10 | STR |
| Runed longsword | d12 | STR |
| Short bow | d6 | DEX, piercing, ideal 2–4 |
| Bow | d8 | DEX, piercing, ideal 3–5 |
| Longbow | d10 | DEX, piercing, ideal 4–6 |
| Crossbow | d10 | DEX, piercing, ideal 2–6 |
| Siege ballista | 2d8 | DEX, piercing, ideal 4–8, minimum range 3 |

Each hit rolls the weapon's damage die and adds the weapon's magical bonus and
the weapon's ability contribution (`ability / 3`). Warriors use `STR / 2`,
Rogues use `DEX / 2` with finesse weapons, and Paladins add `WIS / 10` to any
weapon. Character level adds `(level - 1) / 2` damage.

A natural 1 on a d20 attack roll is always a miss, and a natural 20 is always
a hit (for both the player and monsters). If the player's total attack roll
exceeds the target's AC by 10 or more, the hit is critical: weapon damage is
doubled, or tripled for a scythe. Critical hits are announced in the combat
messages and detailed in the debug log.

Ranged weapons use their ideal range band for full accuracy and damage.
Outside the ideal band but inside the weapon's usable range, shots take a −2
to-hit penalty and deal half damage (minimum 1). Outside the usable range, or
inside a siege weapon's minimum range (the siege ballista cannot fire at 1 or
2 spaces), the shot is ineffective. Ranged weapons cannot be used as melee
weapons; equip a melee weapon in the other hand if needed. Goblin and orc
archers have ideal range 3–5 (maximum 6 and 7 respectively); they use melee
when adjacent, shoot with poor-range penalties closer or farther than ideal,
and advance when beyond maximum range.

Damage has one of ten types: slashing, piercing, bludgeoning, fire, cold,
poison, holy, unholy, necrotic, or radiant. Daggers, rapiers, and short swords
deal piercing damage; most swords and claws deal slashing; the warhammer deals
bludgeoning; unarmed attacks deal bludgeoning. Elemental and aligned weapons
use their own type (fire, cold, holy, unholy, radiant, necrotic).

Monsters can be immune (0 damage) or vulnerable (double damage): frost trolls
are immune to cold and vulnerable to fire; fire imps are immune to fire and
unholy and vulnerable to cold and holy; skeletons are immune to poison and
necrotic and vulnerable to bludgeoning, holy, and radiant (and still absorb
2 from slashing/piercing); wraiths are immune to poison, necrotic, and unholy
and vulnerable to holy and radiant. Immunities and vulnerabilities are
reported in combat messages and the debug log.

Wielding weapons in both hands gives two attacks per round. If both weapons
are light (rusty dagger, rapier, goblin sword) both attacks are at full
damage; otherwise both attacks take a 25% damage penalty. Attack messages are
kept short but name the weapon and whether it was an offhand attack, for
example `Your iron longsword slashes the goblin.` or `Your offhand rusty
dagger stabs the rat.` Unarmed attacks use `You punch ...`.

Body armor, shields, and sturdier head, hand, leg, and foot gear give AC;
sturdier gear gives more (`padded 1`, `leather 2`, `goblin 3`, `chain 4`,
`plate 6`, `runic 7`). Hats, gloves, boots, and trousers had their base AC
reduced by 1 (minimum 0): leather cap, cloth/leather gloves, cloth/leather
trousers, and soft/leather/elven/swiftness boots give 0 base AC; iron helmet
and helm of insight give 1, great helm 2, gauntlets of strength 1, studded
trousers 1, and iron boots 1. Magic armor adds its `+1` to `+5` enhancement on
top of its base AC. Armor Class starts at 10, adds equipped AC, and adds the
D&D Dexterity modifier (8–9 = −1, 10–11 = 0, 12–13 = +1, and so on). The
positive Dexterity bonus is capped by the heaviest armor worn: light armor
caps it at +5, medium armor at +2, and heavy armor at +0. Paladins add another
`WIS / 10` to AC. Monsters hit when `d20 + attack >= AC`, so higher AC makes
attacks miss more often. There is no separate flat damage reduction.

Gear also changes defense by damage type. Examples: chain mail gives +2 AC
against slashing and −2 against bludgeoning and soaks 1 slashing; plate gives
+2 slashing/+1 piercing and −2 bludgeoning with 1 soak against slashing and
piercing; runic armor gives +2 AC against fire/cold, −1 against unholy, and
soaks 1 fire/cold/necrotic. Padded armor is warm against cold (+1 AC, soak 1)
but weak to fire (−1 AC); leather armor is +1 against bludgeoning and −1
against fire; wooden shields resist piercing but are weak to fire; steel
shields resist slashing/piercing but are weak to bludgeoning. Scale mail
(AC 4) adds +1 slashing / −1 piercing and soaks 1 slashing; tower shields
(AC 3) add +2 piercing / +1 slashing / −2 bludgeoning and soak 1 piercing;
great helms (AC 2) add +1 slashing / −1 piercing; robes give AC 1 and are
warm against cold (+1 AC, soak 1) but weak to fire (−1 AC); robes give AC 1
with the same cold warmth and fire weakness. Each item's net AC contribution
for a damage type is floored at 0, so a type penalty on a zero-AC item never
turns into a negative armor contribution. The debug overlay lists every active
typed AC modifier and soak value.

Any weapon or non-jewelry armor can spawn magical, with an enhancement from
`+1` to `+5`. Jewelry never receives a random enhancement; its one listed
effect is its identity. Weapons and armor dropped by monsters are already
identified. Gear found on the floor or in chests starts unidentified: its
generic enhancement is hidden and it shows only its base name (for example
`rapier`). Obvious magical abilities are never hidden, so a
`flaming longsword` still shows that name. Using an Identify scroll on one
item reveals its enhancement, showing `rapier +2` for magical gear or
`longsword +0` for a mundane item, so unidentified items are never confused
with known mundane `+0` gear. Identification applies only to that individual
item; another `rapier +2` found later is unidentified again.

Found magic gear can also be blessed or cursed by a specific god. A blessed
item gains `+1` to its weapon attack/damage or armor AC, plus its god's
weapon-specific advantage when applicable; a cursed item suffers `-1` and
clings to you once equipped, preventing removal until its curse is lifted.
The god and polarity are hidden like enhancement bonuses and are revealed
together when the item is identified, for example
`rapier +2 (blessed by Zeus)` or `longsword +1 (cursed by Duskfather)`.
In the inventory panel, known blessed items are shown in bright yellow
without the wrapping `(blessed by ...)` suffix, while the `Carried:` and
`Equipped:` section headers are cyan; examining an identified item
still names the god and effect. Trying to remove a cursed equipped item reveals
that it cannot be removed.

Every 10 turns, equipped gear blessed by your own patron god raises your
standing with that god by 1. Gear blessed by a friend or family member of your
patron also raises standing by 1, while gear blessed by an enemy of your patron
lowers it by 1, just like gear cursed by your patron. Curses from other gods
and blessings from neutral gods do not affect standing. Standing is shown in
the debug overlay and by `#conduct`.

Most gods are neutral toward one another, but some have notable ties:

- **Enemies:** Dawnmother and Duskfather; Zeus and Shango.
- **Friends:** Odin and Brigid; Hanuman and Maui; Ishtar and Quetzalcoatl.
- **Family:** Ra and Amaterasu.

All other god pairs are neutral.

An unidentified weapon's enhancement does not apply to attack rolls or damage,
and unidentified armor still grants its ordinary base AC but not its hidden
magical enhancement. Jewelry effects continue to work while the jewelry is
unidentified. Identifying the item
activates its bonus. Enchanting worn armor or a wielded weapon with a scroll
also reveals its resulting bonus. Weapons add their active bonus to attack
rolls and damage; armor adds it to AC. Deeper dungeon levels make magical gear
more likely and allow larger bonuses. Player attacks also roll
`d20 + weapon bonus` against the monster's AC, and a miss is reported with the
weapon name.

## Speed and turn order

Every actor has a speed from 0.1 to 9.9; the player starts at 1.0. Each time
the player acts, every monster adds its speed to an action accumulator and
acts each time the accumulator reaches the player's current speed. For
example, a 1.2-speed rat facing a 1.0-speed player acts once per round and
keeps a 0.2 remainder; after five player actions its remainder reaches 1.0
and it gets a second action that round. Faster players therefore reduce how
often monsters act.

Monster base speeds include bat 1.6, rat 1.2, wraith 1.1, goblins/orcs/archers
1.0, skeletons 0.9, and ogres/trolls 0.8. Two rare items can increase the
player's speed by 0.2 each: **Boots of Swiftness** (depth 6+) and the jewelry
**Ring of Haste** (depth 7+).

## Potions

Potions are found on dungeon floors from depth 1 onward. Healing potions are
common; potions of cure poison begin appearing at depth 2 and potions of cure
disease at depth 3. Each potion type stacks separately and keeps its own
inventory letter. Quaffing a cure removes the matching condition (or is simply
consumed if you are not affected).

## Scrolls and spells

Spell scrolls are consumable items (`?`) found as rare floor loot and monster
drops. Identify scrolls are the most common (and drop slightly more often than
before); Enchant Armor and Enchant Weapon scrolls are uncommon, while Destroy
Armor and Destroy Weapon scrolls are rarer still. Scrolls of the same spell stack like potions in a single inventory slot
with a sticky letter.

At the start of each new game, the six scroll spells (including Word of Recall)
are assigned distinct
gibberish aliases at random from a fixed pool (for example `scroll labeled AB
RACA DABRA` and `scroll labeled KAZAM ZOT BAM`). The random alias mapping is
stored in the save file. Until the player reads a scroll of a spell for the
first time, that spell's scrolls show only its gibberish alias, including in
pickup, ground, inventory, and examination text. Reading the first scroll
identifies that spell for the rest of the run.

- **Identify** — after its own identity is revealed (if it was still unknown),
  prompts for the inventory letter of another unidentified item and reveals
  its identity. It can target unidentified scrolls (revealing that spell for
  the rest of the run) or an individual unidentified weapon, armor, or jewelry
  item (revealing its `+N` bonus, including `+0`, for that item only).
- **Enchant Armor** — raises the magical bonus of one random worn armor piece
  (body armor, shield, helmet, gloves, trousers, or boots) by 1. Once its
  bonus exceeds +3, each further enchantment has an increasing chance to
  destroy the armor as it cannot contain the magic: 30% at +4, 60% at +5,
  90% at +6, and 100% at +7. Destroyed armor loses any attribute bonuses it
  granted.
- **Destroy Armor** — destroys one random worn armor piece, also removing any
  attribute bonuses it granted.
- **Enchant Weapon** — raises the magical bonus of one random wielded weapon
  by 1, with the same escalating destruction chance above +3. Destroyed
  weapons lose any attribute bonuses they granted.
- **Destroy Weapon** — destroys one random wielded weapon, also removing any
  attribute bonuses it granted.

Reading a scroll consumes it and takes a turn. Unidentified labels stay
gibberish until that specific spell has been read at least once.

## Food and hunger

Several foods are found on dungeon floors: food rations, loaves of bread,
wheels of cheese, red apples, and strips of jerky. Goblinoids sometimes drop
prepared meals when killed. Fleshy monsters do not drop raw meat directly;
they leave a corpse that can be butchered for raw meat. Food stacks by type
with sticky inventory letters and weighs 1 per item.

The player starts **well-fed** with 600 satiety. Every turn consumes 1 satiety
by default. Worn jewelry increases this hunger rate by a small percentage that
stacks additively across equipped pieces, with stronger jewelry costing more:
+5% for minor pieces (protection, dexterity, charisma, fortitude, wisdom,
light), +8% for insight/wisdom/strength earrings and the ring of focus, +10%
for warding earrings/rings and the ring of seeking, +15% for trade-off rings
(strength, insight, presence, sage, vigor), and +25% for the ring of haste.
See the jewelry table for the full list.

| Satiety | Stage |
| --- | --- |
| 401–600 | Well Fed |
| 251–400 | Normal |
| 101–250 | Hungry |
| 1–100 | Very Hungry |
| 0 or less | Starving |

Hungry, Very Hungry, and Starving appear in the bottom status line alongside
poison, disease, and overweight. Once starving, the player takes 1 damage every
2 turns until eating enough food; starvation can kill the character.

Eating (`e` then the food letter) consumes one portion and restores satiety:
food ration 400, wheel of cheese 300, loaf of bread 250, strip of jerky 200,
raw meat 200, red apple 120 (capped at the 600 maximum). Mythological foods
(fruits, plants, herbs, and similar edible mythological objects such as the
Golden apple, Peaches of Immortality, Manna, Mandrake, and Teonanacatl) are
stored as food with the `%` symbol, are eaten with `e`, restore 250 satiety,
and retain any healing or curing effect. Mythological drinks and potions
remain potions quaffed with `q`; trying the wrong command explains which key
to use.

## Unique items

Each playthrough can spawn at most one copy of each named artifact. The game
tracks which uniques have appeared in the save, whether they are on the
ground, carried, equipped, or dropped. Unique items are very rare floor loot
and rare drops from ordinary monsters; named and legendary foes have better
odds, scaling with depth:

- **Restbringer** — a steel longsword +2 that deals holy damage.
- **Frostfang** — a rapier +2 that deals cold damage.
- **Emberbrand** — an iron longsword +2 that deals fire damage.
- **Grimhold** — a warhammer +2 that deals unholy damage.
- **Nightreaver** — a scythe +2 that deals necrotic damage (×3 critical).
- **Dawnbreaker** — a warhammer +3 that deals radiant damage.
- **Aegis of Dawn** — a tower shield +2 with the tower shield's piercing
  resistance and bludgeoning weakness.
- **Wyrmscale** — scale mail +3 with the scale mail's typed defenses.
- **Excalibur** — a steel longsword +3 dealing holy damage.
- **Gungnir** — a spear +3 with piercing damage.
- **Mjolnir** — a warhammer +3 dealing radiant storm damage.
- **Kusanagi** — a steel longsword +3 dealing slashing damage.
- **Gae Bolg** — a spear +3 with piercing damage.
- **Nandaka** — a holy blade +3 dealing holy damage.
- **Sekhem** — a battleaxe +3 dealing radiant damage.
- **Macuahuitl** — a battleaxe +3 dealing slashing damage.
- **Voidcaller** — a runed longsword +4 dealing necrotic damage (depth 9+).
- **Thunderchild** — a warhammer +4 dealing lightning damage (depth 9+).
- **Sylvan Fang** — a longbow +4 with piercing damage (depth 9+).
- **Mooncleaver** — a claymore +4 dealing cold damage (depth 9+).
- **Sunfire** — a radiant mace +4 dealing radiant damage (depth 9+).
- **Doomspike** — a spear +4 dealing unholy damage (depth 9+).
- **Titanhide** — runic armor +4 (depth 10+).
- **Mirrorwall** — a tower shield +4 (depth 10+).
- **Stormweave** — robes +4 (depth 10+).
- **Dragonsoul** — plate armor +4 (depth 10+).

Unique items have gold-colored map symbols and display under their artifact
name in inventory and combat messages.

## Mythological objects

In addition to the handcrafted artifacts above, the game includes **889
mythological objects** compiled from names listed on Wikipedia's [List of
mythological objects](https://en.wikipedia.org/wiki/List_of_mythological_objects).
Each entry has an original description and is mapped to the closest existing
item archetype with category-appropriate mechanics:

- Swords, axes, spears, bows, clubs, polearms, shields, and other weapons map
  to suitable weapon kinds, with bonus, depth, and optional elemental or
  alignment damage derived from the object's motifs.
- Armor, helmets, shields, gauntlets, boots, cloaks, crowns, rings, amulets,
  and gemstones map to matching equipment slots and may add attribute bonuses,
  light radius, or speed.
- Herbs, foods, spring waters, alchemical substances, and wondrous vessels map
  to healing, poison-curing, or disease-curing potions. The Whetstone of
  Tudwal Tudglyd is a single-use tool applied with `a` to raise a wielded
  weapon's enchantment by 2 (to a maximum of +5) without any risk of breaking
  it. Mythical item names and lore are preserved when picked up, dropped, and
  examined.
- Objects such as ships, bridges, books, instruments, and world trees are
  represented by appropriate relic gear that grants related stats or effects.

Mythological objects begin appearing as rare floor loot at depth 2 and as
monster drops. Each object is tracked in the save and spawns at most once per
playthrough. Names that duplicate a handcrafted unique artifact (such as
Excalibur, Gungnir, Mjolnir, and Nandaka) remain in the catalogue, while the
handcrafted artifact takes precedence for spawning.

## Custom monster rooms and levels

A level may include a themed room guarded by specific creatures. Themed rooms
replace the room's ordinary monster spawn with their guardians (Medusa is a
legendary creature and still counts as encountered for `#monster`):

- **Goblin burrow** (depth 2+) — a campfire and bone-strewn room defended by a
  goblinoid warband.
- **Spider nest** (depth 3+) — a web-covered room (`~` webs, `%` remains)
  guarded by several giant spiders.
- **Medusa's statue gallery** (depth 4+) — a room laid out with rows of gray
  `&` statues. The statues block movement and line of sight, and Medusa guards
  the room.
- **Minotaur's maze** (depth 4+) — a room containing a randomized depth-first
  maze. Every door is carved through to the maze corridors, and a minotaur
  guards the interior.
- **High-level themed rooms** (depth 8+) — one guaranteed themed boss room is
  assigned per level at depth 8+: Dragon Roost (Vaelthorn, the Ashen Wyrm),
  Wraith Crypt (Morvath the Soul Drinker), Spider Queen Lair (Queen Arachnia),
  Ogre Pit (Thromgar the Bonebreaker), Fallen Chapel (Seraphine the Fallen),
  Infernal Forge (Bael the Infernal), Frost Cavern (Korrath the Frostbound),
  Manticore Aerie (Nyx the Nightmare), Sphinx Sanctum (Aurelius the Sunward),
  and Deathless Tomb (Malakar the Deathless). Each room has matching terrain
  decoration and contains its powerful named boss, or a pair of elite guards
  of that kind if the boss has already been defeated.
- **Lich crypt** (depth 6+) — a bone-strewn chamber (`%`) with a grid of
  gravestones (`|`) that block movement and line of sight, guarded by a lich.

Some levels are also themed for a specific monster type:

- **Goblin camp** (depth 2–8) — a full cave level with a small entrance
  chamber leading into a large irregular cavern with stone pillars, campfires
  (`^`), and bones (`%`). It is populated by a large goblinoid warband
  (goblins, archers, hobgoblins, orcs, and bugbears, scaling with depth), led
  by Gorgor the Cleaver at depth 3+ if he has not already appeared.
- **Spider hollow** (depth 3–7) — a large webbed cavern filled with giant
  spiders and scattered prey remains.

Themed rooms and levels are generated deterministically from the level seed.

## Threads

Threads are optional stories that run downward across several floors. Each
run selects **two of the three** threads from its seed. Sites are scheduled on
normal dungeon floors whenever enough exist; a goblin camp or spider hollow is
used only as a last-resort fallback when there are too few normal floors for a
thread. Missing a site simply ends that thread; nothing about the stairs or
the rest of the run depends on it. Discovered threads appear under `?` Help
and in the end-of-run summary, and their sites are marked in amber.

### The Last Survey

- **The survey camp** (`^`, depth 1–3) — step onto it to take the unfinished
  chart and start the thread.
- **The missing cairn** (`&`, later floor) — step onto it and choose `k` to
  take the surveyor's kit (a healing potion), or `b` to copy the bearings
  (marks this floor's stairs on the automap immediately). Esc cancels the
  prompt and leaves the cairn in place. Whichever you choose, the next site is
  the blank spot.
- **The blank spot** (`?`, further down) — **The Unmapped**, a named rakshasa,
  guards it. Defeat it to complete the thread.
- **Boon: The Completed Chart** — after completion, the stairs on every newly
  entered floor start marked on the automap. Room contents are not revealed.

### The Unpaid Toll

- **The wrecked wagon** (`x`, depth 2–4) — step onto it and read the waybill
  to start the thread. It names Nib's counting house.
- **The toll house** (`$`, later floor) — step onto it and choose `p` to pay
  60 gold for a stamped receipt, or `r` to tear up the demand. Refusing sends
  two hobgoblin bailiffs at you. Esc steps away and leaves the choice open;
  if you cannot afford the toll, you can still refuse. Paying removes the
  bailiffs from the final fight, but not Nib himself.
- **The counting house** (`$`, further down) — **Nib the Tallyman**, a named
  bugbear, always fights. He is alone if you paid; if you refused, two
  hobgoblin clerks fight beside him. Defeating Nib completes the thread.
- **Boon: Paid in Full** — gold picked up from floor piles and chests is
  increased by 20%, rounded up.

### The Empty Seat

- **The laid table** (`=`, depth 4–5) — step onto it and take the place card
  bearing your name. This is the first proof of invitation and starts the
  thread. One more proof is needed to be admitted at the head of the table.
- **The larder** (`!`, depth 5–6) — **The Cook**, a named ogre, guards the key.
  Defeating him gives the second proof. The larder marker is not a prompt.
- **The cellar** (`"`, depth 6–7) — step onto it and choose `d` to drink the
  Steward's toast (a short blessing and the second proof) or `t` to take the
  bottle (also the second proof, but it wakes **The Steward**, a named wraith).
  Esc leaves the choice open. You still get the second proof even if you pass
  up the fight with the Steward.
- **The head of the table** (`=`, further down) — appears only if you have the
  place card and at least one additional proof. **The Host**, a named
  jiangshi, fights there. With exactly two proofs, two skeleton diners rise
  with him; with all three proofs (both larder and cellar), they stay seated
  and the Host fights alone. Defeating the Host completes the thread.
- **Boon: The Empty Seat** — the first lethal damage of the run leaves you at
  1 HP instead, once. The boon is consumed on use.

Thread progress, choices, larder/cellar proofs, schedules, and any active site
on the current floor are stored in the save. The save format version is 52
(options format version 4 fits in one 500-byte option record).

## Monsters

Dungeon depth controls which creatures appear. Rats, bats, snakes, skeletons,
goblins, hobgoblins, orcs, bugbears, ogres, trolls, wraiths, goblin archers,
and orc archers can be found. Monsters use the canonical NetHack monster-class
glyph and color for their kind (for example rats `r` brown, bats `B` brown,
skeletons `Z` white, wraiths `W` black, orcs `o` red, and ogres `O` brown);
custom creatures follow the closest canonical class. A monster blocked by an
ally can sidestep or
move diagonally to get around it and reach the player. Special abilities
include:

- **Trolls and frost trolls** regenerate 2 HP at the end of every turn while
  below maximum HP. Frost trolls deal cold damage, are immune to cold, and
  are vulnerable to fire. Fire imps deal fire damage, are immune to fire,
  and are vulnerable to cold.
- **Goblinoids** (goblins, hobgoblins, orcs, bugbears, and their archers)
  spawn in warbands; the chance of a group and its size increase with depth.
- **Goblin and orc archers** make ranged attacks with d6/d8 damage while the
  player is in range and line of sight. Their ideal range is 3–5 spaces
  (maximum 6 for goblins and 7 for orcs); outside ideal range they shoot with
  a −2 hit penalty and half damage. Adjacent archers switch to melee, and
  beyond maximum range or without line of sight they advance toward the
  player.
- **Wraiths** drain life, healing themselves by the damage they inflict.
- **Snakes** add 2 poison damage to a successful bite and poison the player
  for 6 turns (1 damage per turn).
- **Skeletons** absorb 2 points from each physical hit.
- Ordinary monster spawns are depth-banded: depths 5-6 favor ogres, trolls,
  wraiths, zealots, and minotaurs; depths 7-8 begin adding dragon whelps and
  liches; depths 9+ mostly phase out basic goblinoids in favor of elite
  monsters. A broad roster of mythic creatures is also gated by depth: sphinx,
  griffin, kitsune, banshee, bunyip, and rusalka from depth 4; jiangshi,
  rakshasa, oni, dullahan, wendigo, draugr, and manticore from depth 6; and
  feathered serpent, taniwha, and ifrit from depth 8. Each has its own damage
  type, resistances or weaknesses, and a one-sentence description visible via
  `#monster`.
- **714 additional legendary creatures** are generated from the linked names
  on Wikipedia's [List of legendary creatures by
  type](https://en.wikipedia.org/wiki/List_of_legendary_creatures_by_type) and
  mapped to a suitable existing monster archetype, depth, and original
  one-sentence description; they are drawn with their base archetype's
  canonical glyph and color. They begin appearing at depth 3. The
  `#monster` chooser pages through encountered entries in groups of 18 using
  `<` and `>` (letters `a`–`r` choose the current page's entries).
- Bats sometimes appear in small groups and have a 40% chance to inflict

### Named monsters

Each playthrough can contain at most one of each named enemy (tracked in the
save), and at most one named enemy spawns on any single level. They use their
base monster kind's canonical glyph and color and their own names in combat
messages:

- **Mirefang** — a dire bat with extra health and attack.
- **Gorgor the Cleaver** — a bugbear warband leader.
- **Frostmaw** — an elite frost troll with cold immunity, fire vulnerability,
  and regeneration.
- **Saint Pell the Unyielding** — a powerful holy-smiting zealot.
- **Vaelthorn, the Ashen Wyrm** — a depth 8+ dragon whelp with fire breath
  and massive health.
- **Morvath the Soul Drinker** — a depth 8+ life-draining wraith.
- **Queen Arachnia** — a depth 8+ venomous giant spider brood-mother.
- **Thromgar the Bonebreaker** — a depth 8+ ogre brute.
- **Seraphine the Fallen** — a depth 9+ holy-smiting zealot.
- **Bael the Infernal** — a depth 9+ ifrit of smokeless flame.
- **Korrath the Frostbound** — a depth 9+ regenerating frost troll.
- **Nyx the Nightmare** — a depth 10+ venomous manticore.
- **Aurelius the Sunward** — a depth 10+ sphinx riddle-guardian.
- **Malakar the Deathless** — a depth 10+ necrotic lich.

## Death recap, bones, and scoreboards

When you die, the death screen shows a recap with the killing source and depth,
final class/path and level, turns, gold, XP, alignment, piety, intact conducts,
seed, deepest depth reached, and a final score. A "Final moments" list shows the
last 8 entries from a rolling 12-entry recap log (damage taken/healed, kills,
spell casts, prayers, descents). Score is computed from depth, level, gold, XP,
piety, and intact conducts (`depth*100 + level*75 + gold + XP/10 + piety +
intact*25`).

Each death also appends a compact run record (class, path, level, depth, turns,
gold, cause, seed) to a persistent 20-entry **Hall of Legends** run history
stored with the options. Open the options overlay (`O`) and press `R` to view
it newest-first. The death screen waits for `q`; pressing `q` returns to the
class selection screen for a fresh run, keeping permanent options and records.
Finding a bones level reports the fallen class and level rather than pasting
the previous death sentence into the message.

The death also writes a persistent **bones record** (depth, class, level, gold,
score, and killer summary) and updates a persistent top-10 **scoreboard** in
kernel block storage. On a later run, when you reach the depth stored in the
bones record, you find a pile of old bones, some gold, and a hostile skeleton
that has risen from the fallen adventurer. The death screen displays the top
five scores from the scoreboard once a run has ended. Bones and score records
are checksummed; storage failures do not block gameplay.

## Sanity and shock

Player sanity runs from 0 to 100 and starts at 100 (a Wizard choosing the
Necromancer path starts at 80). It is shown in the status line when below 100
as Uneasy (75-99), Shaken (50-74, -1 to-hit and -1 AC), Disturbed (25-49, -2
to-hit and -10% maximum mana), Broken (1-24, -3 to-hit and -2 AC), or Madness.
At 0 sanity the player enters a 3-5 turn madness episode: commands are ignored
and a deterministic random move or wait is performed through the normal turn
pipeline; when it ends sanity resets to 15. Madness state and RNG persist in
saves.

Drains include Necromancer spellcasting (-2, or more for Drain Life and
Animate Dead), reading an unidentified scroll (-1), meeting a legendary
creature (-2 once), first seeing an undead kind (-1), finding a mythic item
(-1 to -3 once per item), and eating aberration meat (-2). Dawnmother prayer
restores 10 + piety/10 sanity, and Cleric healing/curing spells restore 2.
Each sanity loss prints a message naming its cause, such as a legendary horror,
necromancy, a forbidden scroll, or aberration meat. Sanity does not kill
directly.

## World history, factions, and reputation

Each seed generates a deterministic 10-event world chronicle tying legendary
creatures, mythic items, and four world factions (Order, Shadow, Wild, Deep)
together. `#history` opens a paged full-screen overlay showing the chronicle,
your recent deeds (kills, depth milestones, mythic finds), and faction
standing; it costs no turn. Close it with Esc/q; `<`/`>` change pages.

Killing a faction member lowers that faction's reputation (normal kills -2,
named/legendary kills -8, clamped -100..100) and crossing 25-point thresholds
prints a notice. Praying shifts reputation +1 toward a related faction.
Reputation scales shop prices for aligned goods by up to -15% at +100 / +15%
at -100, varies shopkeeper greetings, and lightly adjusts hostile spawn counts
on newly generated levels (a no-op when all standing is neutral). Legendary
monster lore and mythic item examination include generated chronicle lines.

## Depth XP, stealth, and awareness

XP is awarded primarily for reaching a new deepest dungeon depth for the first
time (`25 * (depth-1)^2`, cumulative); returning to an already-reached depth
awards nothing. Normal monster kills grant no XP, while named monsters and
legendary creatures grant a small fixed 10 XP bounty.

Monsters track awareness (unaware, suspicious, aware), persisted in saves.
Unaware targets take +2 damage from attacks and let Rogues use sneak attack;
attacking wakes the target and alerts nearby monsters. Walking, opening doors,
fighting, and butchering make noise; nearby unaware monsters roll perception
against your stealth (DEX/2 plus class/path and boon bonuses, minus armor and
encumbrance penalties) to become suspicious or aware. Suspicious monsters move
toward the last noise position, and heavy armor makes you louder while Rogues
are quieter. Spawned hostile monsters start aware.

## Skills and progression

Each level-up grants one skill point (in addition to HP, mana, and level
benefits). Use `#skills` to inspect your four skills and unspent points, and
`#train` then `m`, `r`, `a`, or `s` to spend one point raising that skill by one
rank (maximum rank 5):

- **Melee (`m`)** - each rank adds `+1` to melee attack rolls and melee damage.
- **Ranged (`r`)** - each rank adds `+1` to ranged attack rolls and ranged
  damage.
- **Armor (`a`)** - each rank grants `+1 AC`.
- **Arcana (`s`)** - each rank adds `+2` maximum mana for spellcasting classes.

Ranks and unspent points are saved with the game and start at rank 0, so
early-game combat stays identical until you choose to train.

## Companions and factions

Monsters belong to a faction - beast, goblinoid, undead, outsider, or mortal -
shown in look mode. Hostile monsters of different factions fight each other
when they are adjacent and the player is nearby, and they also attack your
companions. Beasts are easiest to befriend, mortals and goblinoids are neutral,
undead are difficult (but easier for Necromancers), and outsiders are hardest.

Use `#recruit` next to a hostile monster to try to turn it into a companion. The
chance is based on your Charisma and level, modified by the monster's faction,
and the attempt uses your normal RNG. Companions fight other monsters, follow
you whenever you ascend or descend stairs (they are removed from the old level's
saved state so they never duplicate), and their health and allegiance are saved
with the current level. `#companions` lists your living companions and their
hit points. Existing Necromancer Animate Dead and Beastmaster Call Companion
abilities also create friendly companions.

## Alignment, piety, and conducts

Every character starts **Neutral** with **25 piety** (0-100), shown on the HUD's
ability line. The Dawnmother favors Lawful characters and the Duskfather favors
Chaotic characters. Successful prayers shift your alignment toward your patron
and raise piety (`+5`, plus `+2` when your alignment matches your patron);
praying before the cooldown expires lowers piety by 3. Slaying undead shifts
you toward Lawful and grants Dawnmother piety, while Duskfather grants piety for
slaying the living. High piety (50+) strengthens prayers: Dawnmother heals an
extra `piety / 10` and Duskfather extends Shield and Bless by one turn per 25
piety above 25.

Five optional conducts are tracked for the run. Use `#conduct` to check them:

- **vegetarian** - broken by eating meat or jerky.
- **illiterate** - broken by reading a scroll.
- **pacifist** - broken by killing a monster.
- **atheist** - broken by praying.
- **poverty** - broken by picking up gold.

## Shops and NPCs

Some dungeon levels contain a shopkeeper (`@`). Stand next to the shopkeeper
and use `#shop` to open the shop panel. Each shop has a small randomized stock
and its own kind (traveling merchant, hooded alchemist, or dwarven armorer).
Press a stock letter to buy an item if you have enough gold and pack space;
press `s` to switch to selling and choose a carried item's letter. Sold items
are added to the shop's stock. Buying pays the listed price and selling pays
half the item's value (rounded down, at least 1 gold). Magic, blessings,
unique items, and mythological objects are worth more. `Esc` leaves the shop.

Shopkeepers block movement, stay on their level, and their remaining stock is
preserved when you backtrack or save/load.

## Monster special abilities

Several monsters cast ranged special abilities when they have line of sight
and are 2-6 tiles away. Casting is telegraphed: an awake monster first spends a
turn beginning a **2-turn windup**, warning the player when visible, and only
casts after two turns in range with line of sight. Leaving range or breaking
line of sight pauses the countdown; moving adjacent makes it melee instead;
putting it to sleep cancels the windup. After casting it waits a few turns
before starting another windup:

- Fire imps and kitsune hurl fire bolts (range 5, 2-turn cooldown).
- Ifrit and dragon whelps breathe fire (range 6, 3-turn cooldown).
- Liches hurl necrotic bolts that deal heavy damage (range 6, 3-turn cooldown).
- Zealots call down holy bolts (range 5, 3-turn cooldown).
- Sphinxes pose a confounding riddle that blinds for 4 turns unless resisted by
  magic resistance (range 6, 4-turn cooldown).
- Banshees let out a wailing cry that damages and confuses for 3 turns; magic
  resistance prevents the confusion (range 5, 4-turn cooldown).

Damage from these abilities is reduced by the usual resistances and gear soak.
Look at a monster with `/` or inspect its bestiary entry to see its ability and
any pending windup countdown.

## Status effects and resistances

Beyond poison and disease, the player can be **confused**, **blinded**, and
**stunned**. Confusion randomizes movement, blindness reduces vision to the
immediate adjacent tiles, and stun makes the player lose their next action.
All three appear in the status line and wear off over turns.

Some gear grants resistances that halve matching incoming damage: flaming
longswords grant fire resistance, frost longswords grant cold resistance,
robes grant magic resistance, warding earrings/rings grant magic resistance,
and runic plate armor grants fire, cold, and magic resistance. Magic
resistance also protects against confusion, blindness, stun, and disease from
magical monster attacks.

## Natural regeneration

Natural regeneration is based on Constitution: a creature regains 1 HP every
`clamp(50 / CON, 1, 20)` turns while below maximum HP. CON 10 therefore heals
1 HP every 5 turns, CON 20 every 2 turns, and CON 5 every 10 turns. Disease
lowers the player's effective CON by 2 and, like poison, completely prevents
the player from regenerating until cured. Most monsters use CON 10; trolls and
frost trolls have CON 18 and heal every 2 turns; skeletons, wraiths, liches,
and other undead do not regenerate.

## Legacy renown, perks, and seeded challenges

Each recorded death grants legacy renown (`depth*10 + level*5 + gold/100`)
exactly once and stores it in the persistent options blob alongside the run
history. In the class-select legacy perk screen (`K`), lowercase `a`-`e`
buys/upgrades perks and uppercase `A`-`E` toggles them active (at most two
active at once): Heirloom (up to 3 ranks, +20 starting gold per rank), Field
Kit (+1 starting healing potion), Well Read (+1 starting identify scroll),
Second Wind (once per run, survive a lethal blow at 1 HP), and Prodigy (+1
starting talent point at rank 1). Changes save to the options store
immediately; purchases are permanent, active selection is free.

Entering a seed (`E`) accepts decimal or `0x` hexadecimal; an invalid entry
keeps the prompt open with a message, and equal seeds build identical
dungeons. Featured challenges `1`-`4` use immutable seeds from
`game/src/dungeon/options.rs` (`FEATURED_CHALLENGES`), show their best
depth/level/turns on class select and the death screen, and update only when
a run improves a record (reaching depth 10 marks it completed).

## Classes and character levels

A new game starts with a class choice: `W` Warrior, `R` Rogue, `P` Paladin,
`C` Cleric, `Z` Wizard, `A` Ranger, `M` Bard, or `D` Druid. The class-select
screen also shows your legacy renown, `K` opens the legacy perk screen, `E`
opens a one-line seed entry (decimal or `0x` hex, Enter starts that seed),
and `1`-`4` select the four static featured Weekly Challenge seeds. Starting
ability
scores are rolled slightly randomly: the class's primary stat (STR for
Warriors, DEX for Rogues and Rangers, WIS for Paladins/Clerics/Druids, INT for
Wizards, CHA for Bards) is 12–15, and the other five stats are 8–11. Every new character starts holding a lantern in the left hand; Rogues also start with a rusty dagger and Rangers with a short bow. Some
equipment grants bonuses while worn: Helm of Insight +1 INT/WIS, Gauntlets of
Strength +2 STR, and Elven Boots +1 DEX.

Jewelry is never generated as plain or `+N` magical gear. Every ring and
earring has exactly one fixed effect:

| Jewelry | Effect |
| --- | --- |
| Earring/Ring of Protection | +1 AC |
| Earring/Ring of Warding | +2 AC |
| Earring/Ring of Dexterity | +1 DEX |
| Earring of Charisma | +1 CHA |
| Earring/Ring of Fortitude | +1 CON |
| Earring/Ring of Focus | +1 INT |
| Earring of Insight | +1 INT |
| Earring of Wisdom | +1 WIS |
| Earring of Strength | +1 STR |
| Ring of Fortitude | +1 CON |
| Ring of Strength | +2 STR, −1 DEX |
| Ring of Insight | +2 INT, −1 CON |
| Ring of Wisdom | +1 WIS |
| Ring of Presence | +2 CHA, −1 INT |
| Ring of the Sage | +1 INT, +1 WIS, −1 STR |
| Ring of Vigor | +1 STR, +1 CON, −1 DEX |
| Ring of Seeking | 10% chance each turn to search nearby for free |
| Earring/Ring of Light | +3 light radius |
| Ring of Haste | +0.2 speed |

Newer jewelry unlocks gradually from depth 3 through depth 6: earrings of
fortitude, insight, wisdom, strength, and warding; rings of focus, warding, and
seeking; and the trade-off rings of the Sage and Vigor.

Every character starts at level 1 and gains XP from kills. Reaching
`20 * level²` total XP advances the next level (20, 80, 180, …). Each level
adds 4 maximum HP (healing 4 on the spot) and a small bonus to melee damage.

- **Warrior:** Strength weapons gain `STR / 2` damage instead of `STR / 3`.
- **Rogue:** Finesse weapons gain `DEX / 2` damage; all classes use the
  standard D&D Dexterity modifier for AC. Rogues have Sneak Attack from level
  1, adding `1 + level / 3` damage against full-health or sleeping targets.
- **Paladin:** Wisdom adds `WIS / 10` to both melee damage and AC, all
  incoming holy damage is halved (after gear soak), and Wisdom fuels a small
  mana pool for Heal, Divine Ward, Bless, and (at level 5) Smite.
- **Cleric:** Wisdom fuels a full mana pool for Heal, Cure Disease, Cure
  Poison, Sacred Flame, Light, Turn Undead, Bless, and (at level 3) Smite.
- **Wizard:** Intelligence determines the size of their mana pool and mana
  regeneration. Wizards can cast Magic Missile, Identify, Firebolt, Shield,
  Sleep, Blink, and Drain Life; other classes cannot cast class spells (they
  can still use scrolls).
- **Ranger:** Dexterity sharpens ranged weapons and finesse weapons
  (`DEX / 2`), and Rangers gain `+2` to ranged attack rolls and damage. They
  start with a short bow and have no mana pool, but their paths grant
  cooldown-based abilities.
- **Bard:** Charisma controls a full mana pool (`CHA * 2`, +4 per level/depth)
  and mana regeneration (`60 / CHA`). Base spells: Dissonant Whisper, Identify,
  and Inspire.
- **Druid:** Wisdom controls a full mana pool (`WIS * 2`, +4 per level/depth)
  and mana regeneration (`60 / WIS`). Base spells: Thorn Bolt and Entangle.

### Mana and class spells

Wizards, Clerics, Druids, and Bards have full mana pools, while Paladins have
a small one: Wizards use `INT * 2`, Clerics and Druids use `WIS * 2`, Bards
use `CHA * 2`, and Paladins use `WIS`; full casters add 4 per level/depth above
1, while Paladins add 2. Current mana
is shown as `MP cur/max` next to HP in the HUD for all three classes, and is
saved with the game. Gaining a level adds 4 maximum/current mana for Wizards
and Clerics or 2 for Paladins (clamped to the maximum). Descending does not
refill mana.

Spellcasters slowly regenerate 1 mana while below maximum: Wizards regain 1
mana every `clamp(60 / INT, 2, 15)` turns, Clerics and Druids regain 1 mana
every `clamp(60 / WIS, 2, 15)` turns, Bards regain 1 mana every
`clamp(60 / CHA, 2, 15)` turns, and Paladins regain 1 mana every
`clamp(90 / WIS, 3, 20)` turns. Higher casting ability makes regeneration
faster. Non-casting classes have no mana pool.

Press `c` to cast a class spell. Spells with a listed level requirement are
hidden from the cast prompt until that class level is reached. Pressing `?`
at the cast prompt opens an overlay describing all of your class and path
spells, including their costs, effects, and unlock levels.

### Wizard spells

- **Magic Missile** (`c`, `m`, then a direction; level 1+) costs 3 mana. It
  automatically hits the first visible monster along that direction (walls
  block it) for `1d4 + wizard level + INT / 4` damage. It bypasses armor soak and
  damage-type resistances, and passes your allies. A killing Magic Missile uses the normal XP, loot,
  and monster-drop path.
- **Identify** (`c`, then `i`; level 1+) costs 4 mana and uses the same target
  prompt as an Identify scroll, revealing an unidentified scroll or one
  unidentified gear item. Cancelling the target prompt still spends the mana.
- **Firebolt** (`c`, `f`, then a direction; level 1+) costs 2 mana and hits the
  first visible monster along the direction for `1d6 + INT / 3` fire
  damage. Fire immunity negates it and fire vulnerability doubles it.
- **Shield** (`c`, then `s`; level 2+) costs 4 mana and grants `+4 AC` for 4
  turns.
- **Sleep** (`c`, `z`, then a direction; level 3+) costs 5 mana and puts the
  first visible monster in that direction to sleep for `3 + wizard level / 2`
  turns. A sleeping monster skips its actions and wakes immediately when
  damaged.
- **Blink** (`c`, `b`, then a direction; level 4+) costs 5 mana and teleports
  up to 6 squares in that direction, stopping before walls or monsters. If
  there is nowhere to move, the spell fizzles without spending mana or a turn.
- **Drain Life** (`c`, `d`, then a direction; level 5+) costs 6 mana and hits
  an adjacent enemy for `2d6 + wizard level` necrotic damage, healing the
  Wizard for half the actual damage dealt (minimum 1 if any damage was dealt).
  Necrotic immunity negates it and necrotic vulnerability doubles it.

### Cleric spells

- **Heal** (`c`, then `h`; level 1+) costs 4 mana and restores `8 + WIS / 2`
  hit points (capped at maximum HP). Casting at full health is refused without
  spending mana or a turn.
- **Cure Disease** (`c`, then `d`; level 1+) costs 3 mana and cures disease.
  Casting while healthy is refused without spending mana or a turn.
- **Cure Poison** (`c`, then `p`; level 1+) costs 3 mana and removes poison.
  Casting while not poisoned is refused without spending mana or a turn.
- **Sacred Flame** (`c`, `f`, then a direction; level 1+) costs 3 mana and hits
  the first visible monster along the direction for `1d6 + WIS / 2` radiant
  damage. Radiant immunity negates it and radiant vulnerability doubles it.
- **Light** (`c`, then `l`; level 2+) costs 2 mana and grants `+5` light radius
  for 30 turns, revealing dark squares temporarily.
- **Smite** (`c`, `s`, then a direction; level 3+) costs 5 mana and hits an
  adjacent enemy in that direction for `2d6 + cleric level` holy damage.
- **Turn Undead** (`c`, then `t`; level 3+) costs 5 mana. All living undead
  within 3 squares in line of sight take `2d6` holy damage (doubled by
  undead vulnerability to holy) and lose their next action. It is refused
  without spending mana or a turn if no undead are nearby.
- **Bless** (`c`, then `b`; level 4+) costs 5 mana and grants `+2` to attack
  rolls and damage for 5 turns.

### Paladin spells

- **Heal** (`c`, then `h`; level 1+) uses the same rules and cost as the
  Cleric's Heal.
- **Divine Ward** (`c`, then `w`; level 2+) costs 4 mana and grants `+3 AC` for
  5 turns.
- **Bless** (`c`, then `b`; level 3+) costs 5 mana and grants `+2` to attack
  rolls and damage for 5 turns (shared with the Cleric's level 4 version).
- **Smite** (`c`, then `s`, then a direction; level 5+) costs 5 mana and hits
  an adjacent enemy in that direction for `1d6 + paladin level / 2` holy
  damage, weaker than the Cleric's Smite.

### Bard spells

- **Dissonant Whisper** (`c`, `d`, then a direction; level 1+) costs 3 mana and
  strikes the first visible target for `1d6 + CHA / 2` direct damage.
- **Identify** (`c`, then `i`; level 1+) costs 4 mana and works like the
  Wizard's Identify spell.
- **Inspire** (`c`, then `v`; level 1+) costs 4 mana and grants `+2` to attack
  and damage for 5 turns (7 turns for Minstrels).

### Druid spells

- **Thorn Bolt** (`c`, `f`, then a direction; level 1+) costs 3 mana and deals
  `1d8 + WIS / 2` piercing damage to the first visible target.
- **Entangle** (`c`, `e`, then a direction; level 1+) costs 4 mana and roots
  the first visible target for `2 + level / 5` turns; rooted monsters skip
  their actions and wake when damaged.

Timed buff durations count down at the end of each turn after monsters act,
so a buff protects the caster during the turn it is cast. The debug overlay
`D` lists current mana and active buff durations.

## Gods and prayer

Every character follows one of twelve patron gods, assigned at character
creation from the run seed. Ten are drawn from human mythology, each with a
different prayer boon:

- **Dawnmother** — `#pray` restores half your maximum health (at least 12 HP),
  cures poison and disease, and grants Bless for 5 turns.
- **Duskfather** — `#pray` grants Shield and Bless for 6 turns.
- **Zeus** (Greek) — calls lightning down on visible foes within 5 squares
  for `2d8 + level` lightning damage.
- **Odin** (Norse) — restores all mana, grants Light for 20 turns, and grants
  Bless for 6 turns.
- **Ra** (Egyptian) — heals 30% of maximum HP (at least 8), cures poison and
  disease, and grants Light for 20 turns.
- **Ishtar** (Mesopotamian) — dazes hostile foes within 4 squares for 2 turns
  and grants Bless for 5 turns.
- **Hanuman** (Hindu) — grants Bless for 10 turns and Shield for 6 turns.
- **Amaterasu** (Japanese) — heals 25% of maximum HP (at least 8), grants
  Light for 30 turns, and grants Bless for 6 turns.
- **Quetzalcoatl** (Aztec) — heals 25% of maximum HP (at least 8), cures
  poison and disease, and restores all mana.
- **Shango** (Yoruba) — strikes visible foes within 3 squares for
  `2d6 + level / 2` lightning damage, stuns survivors for 1 turn, and grants
  Bless for 5 turns.
- **Brigid** (Celtic) — heals 30% of maximum HP (at least 10), cures poison
  and disease, and fully sates hunger.
- **Maui** (Polynesian) — heals 20% of maximum HP (at least 8), fully sates
  hunger, and grants Bless for 6 turns.

`#pray` is an extended command and consumes a turn. After a successful prayer,
there is a 30% chance your god also addresses your most pressing problem:
granting a sustaining boon for hunger, purging poison, cleansing disease, or
fully healing low health. Your god then falls silent for a long random cooldown
of 350–650 turns (500 ± 150), reduced slightly by half your Wisdom. Calling on
your god too early adds 100 turns of penance to the remaining cooldown. The
remaining cooldown is tracked in the save file and shown in the debug overlay
(`D`) along with your patron and prayer effect. Every character also tracks
their standing with their patron god, beginning at 0. Calling on your god too
early reduces standing by 5 (and can drive it negative); standing is persisted
in saves and shown in the debug overlay. Eating humanoid meat, raw or cooked,
angers the ten human-mythology gods, lowering your standing with them by 10
and piety by 5; the Dawnmother and Duskfather do not object.

### Boon drafts

Every successful `#pray` answers normally, then opens a full-screen draft of up
to three permanent boons from your patron god's pool. Each god has six boons:
common boons up to rank 2, a rare boon, and an epic synergy boon that becomes
available only after its two prerequisite boons have been taken. Higher piety
slightly increases the chance of rare and epic entries. Press `a`, `b`, or `c`
to take one; `Esc` declines. The prayer and its cooldown are spent either way.
The draft is deterministic for a fixed game RNG and does not consume a second
turn. If every boon is already maxed, your god simply has no more gifts to
give.

Boons are per-god and permanent for the run. Their effects include bonus
maximum HP, healing received, AC, faster natural regeneration, longer prayer
blessings and shields, shorter prayer cooldowns, ranged damage, stealth,
blessed to-hit, and epic defensive or ranged synergies. `#boons` lists the
boons you currently own.

### Weapon blessings

Every blessing or curse is tied to one specific god. Random magic gear can be
blessed or cursed (about 12% each), and a separate rare roll also blesses about
1% of generated melee weapons. Identified items display the god and polarity in
their name (for example, `iron longsword +2 (blessed by Zeus)`), and examining
one describes the god and effect. Each god grants a small weapon-specific
advantage when blessing a weapon:

| God | Weapon blessing |
| --- | --- |
| Dawnmother | `+2` damage against undead |
| Duskfather | `+2` damage against sleeping foes |
| Zeus | `+1` to hit |
| Odin | `+3` damage on critical hits |
| Ra | sheds light radius `+2` while wielded |
| Ishtar | `+2` damage against uninjured foes |
| Hanuman | `+2` damage against ogres and trolls |
| Amaterasu | `+1` AC while wielded |
| Quetzalcoatl | kills restore `1` mana |
| Shango | critical hits stun for `1` turn |
| Brigid | kills restore `2` HP |
| Maui | `+2` damage while below half HP |

There is also a 2% chance that a successful `#pray` blesses an eligible
unblessed melee weapon you are wielding with your patron god's blessing; this
immediately identifies the weapon. Cursed gear cannot be blessed by prayer.
Blessings and curses persist through pickup, dropping, and saving, and using
gear marked by your patron, their friends or family, or their enemies changes
your standing with your patron as described above.

## Class paths (level 10)

When a character reaches level 10, a path-selection screen appears. Press `F`
for the first path or `G` for the second. The chosen path replaces the class
name in the HUD/death/debug screens (with a short HUD label such as `BER` or
`NEC`) and is stored in the save file. Base class spells remain available and
path spells/abilities are added to the `c` cast menu (path abilities for
non-spellcasters use a short shared cooldown instead of mana).

| Class | First path (`F`) | Second path (`G`) |
| --- | --- | --- |
| Warrior | **Berserker** | **Bulwark** |
| Rogue | **Assassin** | **Shadowdancer** |
| Paladin | **Crusader** | **Warden** |
| Wizard | **Arcanist** | **Necromancer** |
| Cleric | **Bishop** | **Exorcist** |
| Ranger | **Hunter** | **Beastmaster** |
| Bard | **Minstrel** | **Swordsinger** |
| Druid | **Shapeshifter** | **Grove Warden** |

- **Berserker**: Bloodlust heals on kills; ignores dual-wield penalties and
  gains `+2` damage while below half HP. `c r` Rage grants `+2` attack/damage
  and `+0.2` speed for 5 turns.
- **Bulwark**: shield mastery gives `+2 AC` and reduces physical damage by 1
  while wielding a shield. `c b` + direction Shield Bash deals light damage
  and stuns; `c v` Bulwark Stance grants `+3 AC` for 5 turns.
- **Assassin**: Upgrades Sneak Attack to `3 + level / 2` damage and applies
  it to any target, and Toxic Blades add poison damage. `c s` + direction
  Shadow Strike dashes up to 4 squares and strikes; `c v` + direction Venom
  Cloud deals poison damage around a target.
- **Shadowdancer**: Fleet Footed gives `+0.1` speed and Evasion reduces
  incoming damage while wearing light/medium armor. `c x` Smoke Bomb makes
  nearby enemies lose their next action; `c m` Mirror Image grants `+4 AC`
  for 5 turns.
- **Crusader**: Smite costs 3 mana, deals `+2` damage, and splashes half
  damage onto one adjacent enemy. `c e` Consecrate burns adjacent enemies for
  2 holy damage each turn for 5 turns.
- **Warden**: Heal restores `+4` HP, Divine Ward grants `+5 AC` for 7 turns,
  `c a` Aegis grants `+4 AC` for 5 turns, and `c e` Sanctuary grants `+2 AC`
  plus an enemy accuracy penalty for 5 turns.
- **Arcanist**: Arcane Focus adds `+2` damage to Firebolt and Magic Missile.
  `c q` + direction Fireball hits a radius-1 area for `3d6 + level/2` fire
  damage; `c l` Chain Lightning hits a target and up to two nearby enemies
  with lightning; `c g` Greater Shield grants `+7 AC` for 6 turns; `c h`
  Haste grants `+0.2` speed for 5 turns.
- **Necromancer**: Soul Harvest restores 1 mana on kills; Grave Resilience
  halves incoming necrotic and poison damage. `c c` + direction Curse weakens
  and marks a target; `c a` Bone Armor grants `+3 AC` for 6 turns; `c r`
  Animate Dead raises a nearby corpse as a temporary undead ally, unless
  something is standing on it.
- **Bishop**: Heal costs 3 mana, restores `+4` HP, and cures poison/disease;
  Radiant Aura adds `+2` light radius and reduces undead accuracy. `c m` Mass
  Heal restores `20 + WIS/2` HP and cures ailments for 7 mana; `c y`
  Sanctuary grants `+2 AC` and an enemy accuracy penalty for 5 turns.
- **Exorcist**: Sacred Flame, Smite, and Turn Undead are stronger against
  undead. `c q` + direction Holy Fire scorches a line for `2d6 + WIS/2` holy
  damage; `c x` + direction Banish deals heavy holy damage, especially to
  undead.
- **Hunter**: Keen Eye adds `+2` to ranged attack/damage. `c m` + direction
  Hunter's Mark marks a target; `c s` + direction Aimed Shot deals
  `1d10 + DEX/2 + level/2` piercing damage.
- **Beastmaster**: Pack Tactics strengthens your companion. `c c` Call
  Companion summons a wolf ally (10-turn cooldown); `c h` Mend Beast heals it.
- **Minstrel**: Inspiring Tune extends Inspire to 7 turns. `c h` Soothing Song
  heals `8 + CHA/2`; `c y` + direction Lullaby puts a target to sleep.
- **Swordsinger**: Finesse Flourish adds `+2` damage with finesse weapons.
  `c f` + direction Blade Flourish strikes an adjacent enemy for weapon damage
  plus `CHA/2`; `c s` + direction Sonic Slash deals `2d6 + CHA/2` damage.
- **Shapeshifter**: `c w` Wild Shape grants `+2 AC` and `+2` attack/damage for
  8 turns; `c r` + direction Rend deals `2d6 + WIS/2` slashing damage to an
  adjacent enemy.
- **Grove Warden**: Nature's Ward grants `+1 AC`; `c b` Barkskin grants `+4 AC`
  for 6 turns; `c q` + direction Call Lightning deals lightning damage to a
  target and an adjacent enemy.

Casting does not consume a turn if no valid target is found, no unidentified
item exists, the caster is already at full health, the condition is already
cured, the spell is not yet learned, the spell is unknown to that class, a
buff spell has no valid target (such as Turn Undead with no undead nearby or
Blink with nowhere to go), or mana is insufficient.

## High-level spells (levels 7–9)

- **Disintegrate** (Wizard: `c`, `x`, direction; level 8) — 8 mana,
  `4d6 + INT/2` direct damage.
- **Meteor Swarm** (Wizard: `c`, `o`, direction; level 9) — 10 mana,
  `3d6 + INT/2` fire damage to all enemies within 2 squares of the target.
- **Celestial Shield** (Cleric: `c`, `g`; level 7) — 6 mana, +7 AC for 8
  turns.
- **Divine Word** (Cleric: `c`, `w`; level 8) — 9 mana, `2d8 + WIS/2` holy
  damage and a one-action stun to enemies within 3 squares.
- **Regrowth** (Druid: `c`, `g`; level 7) — 5 mana, restores `15 + WIS/2` HP
  and cures poison.
- **Sunbeam** (Druid: `c`, `s`, direction; level 8) — 7 mana, `2d8 + WIS/2`
  radiant damage along a line.
- **Heroic Ballad** (Bard: `c`, `t`; level 7) — 6 mana, grants Bless for 8
  turns and Shield for 6 turns.
- **Cacophony** (Bard: `c`, `o`; level 8) — 7 mana, `2d6 + CHA/2` direct
  damage and a stun to enemies within 2 squares.
- **Hammer of Justice** (Paladin: `c`, `j`, direction; level 8) — 7 mana,
  `3d6 + WIS/2` holy damage to a visible target.
- **Divine Retribution** (Paladin: `c`, `r`; level 9) — 8 mana, `2d6 + WIS/2`
  holy damage to enemies within 2 squares and heals half the actual damage
  dealt.

## Testing

```sh
./scripts/test-host.sh   # game rules + save codec on the host toolchain
./scripts/smoke-qemu.sh  # boots headless QEMU and verifies a clean quit
```

The QEMU script checks that paging, device-tree parsing, UART, and shutdown
all completed.

## Boot overview

1. OpenSBI loads the ELF at physical `0x80200000` and enters `_start` in
   S-mode with `a0 = hartid`, `a1 = dtb`.
2. Secondary harts park immediately. The boot hart builds a coarse Sv39 table
   (low MMIO identity, low RAM identity, high kernel alias), enables paging,
   and jumps to `kmain` at its high virtual address.
3. `kmain` discovers RAM and devices from the FDT, builds detailed W^X page
   tables from the frame allocator, and enables timer and external interrupts.
4. The UART driver takes over serial I/O. VirtIO GPU/keyboard and block
   storage are probed; the game runs until `q`, then SBI powers the machine
   off.

## Roadmap

Completed on QEMU `virt`:

- [x] Traps, timer interrupts, and a monotonic clock.
- [x] Non-blocking game loop and input events.
- [x] Device-tree discovery of memory, timer, UART, and PLIC.
- [x] Real NS16550 UART output and interrupt-driven input.
- [x] Sv39 paging, higher-half kernel, W^X mappings, guard pages, and frame
      allocation.
- [x] Save-game codec and crash-safe raw storage on VirtIO block.
- [x] Expanded game: turns, monsters, items, levels, and persistence.

Still planned:

- [ ] **Real hardware bring-up.** Pick one well-documented board (for example
      VisionFive 2 or HiFive Unmatched), add a board memory map and UART,
      and confirm OpenSBI as the firmware target. Graphical output via a
      board framebuffer and removable storage are separate follow-ups.
- [ ] Optional U-mode isolation for the game. This would require a syscall
      ABI and copy-in/copy-out and is intentionally outside the current
      single-address-space design.

## License

Dual-licensed under **MIT** or **Apache-2.0** at your option.
