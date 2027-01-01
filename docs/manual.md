---
title: riscvrogue
subtitle: A Delver's Guide
tagline: A player's manual for the bare-metal RISC-V roguelike
edition: Player's Manual · Covers the current build
---

## 1. The Dungeon Awaits

*riscvrogue* is a turn-based, grid-based roguelike that runs on a bare-metal RISC-V kernel. You are the `@` at the center of a freshly generated dungeon. Monsters wait for your move, stairs lead ever deeper, and death is permanent. The game assumes you have played a traditional roguelike before: bumping into monsters attacks them, `hjklyubn` moves you, and unidentified scrolls are a gamble.

What sets this dungeon apart is how it ties survival to *light*, *depth*, and *commitment*. Your lantern is equipment, not a character trait. Experience comes mainly from reaching new depths rather than farming kills. Prayers earn permanent boons, gear can be blessed or cursed by patron gods, and the dungeon remembers every floor you leave behind.

There is no single final boss or escape amulet. A run ends when you die; the goal is to go as deep as you can and leave a better score, a longer Hall of Legends entry, and more legacy renown than last time. Reaching depth 10 completes a featured challenge.

> **The short version.** Pick a class, keep your lantern in hand, explore with `o`, take things with `,`, fight by walking into monsters, search with `s`, and descend with `>`. Press `?` in-game whenever you forget a key, or keep the Quick Reference Sheet beside you.
>
> **Your first five minutes.** Choose a class (`W R P C Z A M D`). Explore with `o`, pick up what you find with `,`, and check your gear with `i`. Equip a weapon with `w` if you find one, search suspicious walls with `s`, and pray once with `#pray` before you need it. When the floor is quiet and explored, take the stairs with `>`. Drink a potion with `q` before your health gets low.

### How time passes

Every action that costs a turn lets the dungeon respond. Each monster has a speed; faster monsters occasionally act twice before you act again, while slow monsters sometimes skip a turn. Most of the time the order is simply *you act, then everyone else does*. Information screens — looking, describing a tile, examining gear, reading a bestiary entry — are free.

## 2. Starting a Run

Launch the QEMU build with `cargo run -p kernel`, the terminal build with `./scripts/run-rvemu.sh`, or the browser build with `./scripts/serve-rvemu-web.sh`. In a terminal or browser, `Ctrl-L` redraws the screen if it ever gets smeared.

If a saved game exists, the game first asks whether to reload it. Press `y` to resume it **and delete the save**, or `n` to start fresh. Saving is a suspend-and-quit operation, not a way to undo a bad turn.

### Choosing a class

Press the class key. Your primary ability score rolls 12–15 and the other five roll 8–11, so no two characters are identical.

| Class | Key | Primary | Mana | In the dungeon | Paths (F / G) |
| --- | :---: | :---: | --- | --- | --- |
| Warrior | `W` | STR | none | Melee bruiser; STR weapons hit harder | Berserker / Bulwark |
| Rogue | `R` | DEX | none | Finesse, Sneak Attack, stealth; starts with dagger | Assassin / Shadowdancer |
| Paladin | `P` | WIS | small | WIS adds damage and AC; holy; partial caster | Crusader / Warden |
| Cleric | `C` | WIS | full | Healing, cures, radiant damage, Turn Undead | Bishop / Exorcist |
| Wizard | `Z` | INT | full | Ranged damage, control, shields, Identify, drain | Arcanist / Necromancer |
| Ranger | `A` | DEX | none | Ranged and finesse fighter; starts with a bow | Hunter / Beastmaster |
| Bard | `M` | CHA | full | Sonic attacks, Inspire, Identify, healing path | Minstrel / Swordsinger |
| Druid | `D` | WIS | full | Nature bolts, roots, healing; storms, wild shape | Shapeshifter / Grove Warden |

Every character begins with a **lantern equipped in the left hand**. Rogues also start with a rusty dagger and Rangers with a short bow in the right hand; everyone else begins unarmed and should find or buy a weapon quickly. Your patron god is assigned randomly at character creation.

The class-select screen also offers:

- `K` — the **Legacy Perks** screen. Spend renown earned by fallen characters on permanent upgrades (see *Death and Legacy*).
- `E` — enter a seed in decimal or `0x` hexadecimal. Equal seeds generate identical dungeons. `Enter` starts, `Esc` cancels.
- `1`–`4` — the four static **featured challenges**, each a fixed seed with recorded best depth, level, and turns. Reaching depth 10 marks that challenge completed.

### Class paths

At level 10, the game pauses on a path-selection screen. Press `F` for the first path or `G` for the second; the choice is permanent for that character and replaces the class name in the HUD. A path adds active abilities and a passive specialty to the class. Spellcasters pay mana for path abilities as usual; Warriors, Rogues, and Rangers use a short shared cooldown instead. Base class spells remain available.

## 3. Reading the Screen

The 80×40 terminal-style screen has three main parts.

- **Messages** appear above the map. Lines from the current action are bright white; older lines fade to grey. If a turn produces more than three lines, `--more--` asks for any key. `Ctrl-P` and `Ctrl-N` browse earlier messages, and `Esc` returns to the live view.
- **The map** shows remembered terrain in muted colors. Monsters appear only while they are actually in view. `@` is you, `>` and `<` are stairs, and amber marks are sites belonging to optional threads.
- **The side panel** overlays inventory, options, help, choosers, and other lists. It does not reset the message log. `Esc` closes an overlay or cancels a prompt; the message area reports `Cancelled.`
- **The HUD** below the map lists HP (and MP for casters), AC, class/path and level, XP, depth and turn, gold, and potion count. The next line lists the six ability scores, alignment, and piety (`P`). A red line above `? Help` reports hunger, poison, disease, confusion, blindness, stun, low sanity, or being overweight.

### Light and vision

There is no innate light radius. An equipped lantern lights five squares; rings and earrings of light add three more, and a few magic items or burning creatures carry their own glow. Lit rooms are revealed as soon as you have line of sight to them, however far away. Dark rooms, corridors, and caves are visible only within your light radius. If you put the lantern away or replace it with a shield or second weapon, the dungeon goes dark around you. Remember that many monsters can see in the dark better than you can.

### The debug view

`D` toggles a full-screen diagnostic overlay with exact AC components, to-hit and damage calculations, equipped gear, active buff timers, patron and prayer cooldown, reputation, and a detailed action log. It is a legitimate learning tool: when a fight goes wrong, `D` usually tells you why.

## 4. Moving Through the Dungeon

Use `h j k l` for cardinal movement, `y u b n` for diagonals, or the arrow keys or numeric keypad. Walking into a monster attacks it. `Shift` plus an arrow or keypad direction runs until something important interrupts you.

| Goal | Keys | Notes |
| --- | --- | --- |
| Explore automatically | `o` or `#explore` | Heads for the nearest explored frontier; refuses to start with hostiles in sight and stops for danger, discoveries, prompts, and stairs |
| Travel to a known place | `t` | Choose a discovered stair, shop, chest, thread site, or note with a letter. In look mode, `t` travels to the cursor |
| Wait a turn | `.` | Lets monsters approach or lets turns pass |
| Search nearby | `s` | Searches within two squares and disarms any already-revealed trap in range; costs a turn |
| Pick up | `,` | Choose from the list if several things share your tile |
| Describe this tile | `:` | Free; lists items, gold, corpses, stairs, and notes here |
| Look around | `/` | Free; move the yellow cursor to inspect terrain, monsters, items, and notes |
| Descend / ascend | `>` / `<` | Also `#down` and `#up` on layouts where those symbols are awkward |
| Open a door | walk into it | Opening costs a turn and leaves you in your current square |

### Running, auto-explore, and travel

A run stops at walls, doors and tunnel junctions, stairs down, monsters (before one or when one enters view), and a newly reached hunger stage. In a room it keeps going through ordinary exits; through a tunnel it follows corners and stops at junctions.

Auto-explore and travel use the same movement and turn pipeline as ordinary walking. They avoid known traps when another route exists, and stop on new hostiles, damage, status or hunger changes, newly spotted items, chests, shops, sites, stairs, or prompts. Travel refuses unexplored tiles and known-trap destinations. Neither command is a substitute for looking at the map.

### Doors, traps, and hidden things

About half of all doors start open and half closed; closed and hidden doors block movement and sight. Roughly one in ten doors is hidden and looks like a wall until found with `s`. Every level also has one or two hidden items and a hidden chest, discovered by searching within two squares. Stand on or beside a chest and use `#loot` to spill its contents onto the floor.

Traps are hidden: spike, poison needle, teleport, alarm, pit, and fire vent. Stepping on one triggers it and destroys it. A search reveals nearby traps; searching again next to a revealed trap attempts to disarm it using Dexterity and level. Looking at a revealed trap identifies it. The Ring of Seeking grants a free search each turn with a 10% chance.

Climbing back upstairs restores the level as you left it: monsters, dropped items, chests, traps, notes, and explored map all persist. The same is true when you save and reload.

## 5. Character Growth

Experience comes primarily from **reaching a new deepest depth for the first time**. The first descent to depth *D* raises your cumulative depth XP to `25 × (D − 1)²`; returning to a depth you have already reached awards nothing. Named monsters and legendary creatures also grant a small 10 XP bounty. Fighting ordinary monsters is about survival and loot, not grinding levels.

Advancing from level *L* requires `20 × L²` total XP (20 for level 2, 80 for level 3, 180 for level 4, and so on). Each level-up grants:

- 4 maximum HP (and heals 4 on the spot);
- 4 mana for full casters, or 2 mana for Paladins;
- one skill point and one talent point.

Your maximum HP also grows with Constitution, level, and your current dungeon depth; the exact formula is on the Quick Reference Sheet. Level 10 triggers the path choice.

### Skills

Use `#skills` to inspect your four skills and unspent points. Use `#train`, then `m`, `r`, `a`, or `s`, to spend one point on a rank (maximum 5).

| Skill | Key | Effect per rank |
| --- | :---: | --- |
| Melee | `m` | +1 to melee attack rolls and melee damage |
| Ranged | `r` | +1 to ranged attack rolls and ranged damage |
| Armor | `a` | +1 AC |
| Arcana | `s` | +2 maximum mana (only useful to classes with a mana pool) |

### Talents

Press `v` or `#talents` to open your class's talent tree. Every class has three base branches containing passive talents and active abilities, plus two level-10 path talents. Each level after the first gives one talent point.

In the talent screen, `a`–`h` select a talent, `j`/`k` move, and `Enter` or `+` spends a point. Prerequisites, path requirements, and maximum ranks are enforced. To use an active talent, select it and press `p` to prepare it; preparation is only allowed when no hostile monster is in sight. Prepared actives appear as uppercase letters in the `c` cast prompt and cost either mana or a cooldown. You begin with two active talent slots, gain one more at level 10, and gain another every ten levels thereafter (to a maximum of eight). Passives add damage, AC, maximum HP, maximum mana, or cooldown reduction.

## 6. Combat and Equipment

### Fighting

To attack in melee, move into a monster. Your attack roll is `d20 + bonuses` against the target's AC; a natural 1 always misses and a natural 20 always hits. Beat AC by 10 or more for a critical hit: weapon damage doubles (triples for a scythe). A sleeping or unaware target takes +2 damage, and Rogues add Sneak Attack damage against unaware, sleeping, or full-health targets (and, with the Assassin path, any target).

You have two hands. With a weapon in each, you attack twice per round. If both weapons are light (rusty dagger, rapier, goblin sword), both attacks do full damage; otherwise both take a 25% damage penalty. A shield and a lantern also compete for hands, so decide whether you value defense, darkness-piercing light, or extra attacks.

Ranged weapons are fired with `f`, then a direction. Each has an ideal range band; inside its usable range but outside the ideal band, shots take −2 to hit and deal half damage. Beyond maximum range they do nothing, and ranged weapons cannot be used to attack in melee. Equip a melee weapon in your other hand.

Armor Class starts at 10, adds equipped armor and bonuses, and adds your Dexterity modifier. Light armor allows up to +5 from Dexterity, medium up to +2, and heavy none. Many armors also have typed adjustments and soak against particular damage types; the debug view lists them. Damage types matter: skeletons shrug off poison and piercing, frost trolls hate fire, and so on.

### Gear, identification, and blessings

There are eleven equipment slots: left and right hand, head, armor, ears, two rings, gloves, trousers, and boots. Most gear found on the floor or in chests starts **unidentified**: its generic `+N` magic bonus and any divine blessing or curse are hidden, and the hidden bonus does not apply until identified. Base armor still protects you, obvious magical properties still show in the name, and jewelry always works. A monster's dropped gear is already identified. Identify reveals one item only.

Use `w` or `W` then a letter to equip and `T` then a letter to unequip. Wearing or removing armor takes two turns; other gear takes one. Cursed gear cannot be removed once equipped. Blessed gear gives +1 attack and damage (or +1 AC) plus a small extra effect tied to its god, and some blessings and curses shift your standing with your own patron.

Magic weapons and armor usually spawn between +1 and +5; enchantment can push them higher at increasing risk. Scrolls of Enchant Armor or Enchant Weapon raise a random equipped piece of the right kind; past +3 each further enchantment risks destroying the item. Destroy scrolls do exactly what their names promise. The single-use Whetstone of Tudwal Tudglyd, applied with `a`, safely raises a wielded weapon by +2 up to +5.

Unique artifacts (26 of them) and mythological objects (889, each with an archetype-appropriate effect) are rare, spawn at most once per run, and appear in gold on the map. Examine any item with `#examine` for its full properties and lore.

### Pack, weight, and pockets

Your pack holds eight carried entries; each stack of potions, scrolls, or food and each jar counts as one entry. Equipped items are not part of that limit but still weigh you down. Without penalty you can carry `floor(STR × 2 × 1.1) + (level − 1)` weight, counting gear, every individual potion, jars, and gold (100 coins per unit, with partial hundreds rounding up). Above that you become **Overweight** and lose 0.1 speed per multiple of capacity, to a maximum of 0.5. The inventory (`i`) shows your current load. `d` drops an item; type a count first to drop several from a stack, or choose `$` to drop gold.

## 7. Magic and Prayer

### Casting spells

Spellcasting classes press `c` and choose the letter shown in the prompt. Some spells then ask for a direction. At the cast prompt, `?` opens a description of every class and path spell with its cost, unlock level, and effect; `Esc` cancels. A spell that has no valid target, would heal at full health, or costs more mana than you have is refused without spending a turn.

| Class | Base spells (unlocked as you gain class levels) |
| --- | --- |
| Wizard | Magic Missile, Identify, Firebolt, Shield, Sleep, Blink, Drain Life; later Disintegrate and Meteor Swarm |
| Cleric | Heal, Cure Disease, Cure Poison, Sacred Flame, Light, Smite, Turn Undead, Bless; later Celestial Shield and Divine Word |
| Paladin | Heal, Divine Ward, Bless, Smite; later Hammer of Justice and Divine Retribution |
| Bard | Dissonant Whisper, Identify, Inspire; later Heroic Ballad and Cacophony |
| Druid | Thorn Bolt, Entangle; later Regrowth and Sunbeam |

Casters regenerate mana slowly over time; raising the casting ability (INT, WIS, or CHA) speeds it up and enlarges the pool. Paladins have a small pool and the slowest regeneration. Rangers, Warriors, and Rogues have no mana; the Ranger's path abilities use cooldowns instead.

### Prayer

Every character follows one of twelve patron gods, chosen at random. `#pray` calls on your god, takes a turn, and has a long cooldown of roughly 350–650 turns. Praying again too early adds 100 turns of penance, lowers piety by 3, and costs you standing with your patron. The debug view (`D`) shows your patron, current prayer effect, remaining cooldown, and standing; `#conduct` also shows standing.

| God | What a successful prayer does |
| --- | --- |
| Dawnmother | Heals half maximum HP (at least 12), cures poison and disease, grants Bless |
| Duskfather | Grants Shield and Bless |
| Zeus | Calls lightning on visible foes within 5 squares |
| Odin | Restores all mana, grants Light and Bless |
| Ra | Heals 30% of maximum HP, cures poison and disease, grants Light |
| Ishtar | Dazes nearby foes and grants Bless |
| Hanuman | Grants a long Bless and Shield |
| Amaterasu | Heals 25% of maximum HP, grants Light and Bless |
| Quetzalcoatl | Heals 25% of maximum HP, cures poison and disease, restores mana |
| Shango | Strikes and stuns nearby foes with lightning and grants Bless |
| Brigid | Heals 30% of maximum HP, cures poison and disease, fully sates hunger |
| Maui | Heals 20% of maximum HP, fully sates hunger, grants Bless |

A successful prayer has a 30% chance to also address your most pressing problem (hunger, poison, disease, or low health), and then opens a **boon draft**. Choose one of up to three permanent boons with `a`, `b`, or `c`, or decline with `Esc`. Boons are tied to your god and last for the run; `#boons` lists the ones you own. Higher piety improves the chance of rare entries, and some boons unlock epic synergies.

Every character starts Neutral with 25 piety. Successful prayers raise piety and nudge alignment toward your patron; slaying undead or the living pleases certain gods. High piety strengthens some prayers, and blessings and curses on your gear can raise or lower your standing. Five optional conducts are tracked for the run: **vegetarian** (no meat or jerky), **illiterate** (no scrolls), **pacifist** (no kills), **atheist** (no praying), and **poverty** (no gold picked up). Check them with `#conduct`; intact conducts are worth score.

### Sanity

Sanity starts at 100 (80 for Necromancers) and erodes through necromancy, reading unidentified scrolls, encountering legendary horrors and undead, finding mythic items, and eating aberration meat. Low sanity imposes penalties to attack and AC (and to maximum mana when Disturbed). At zero, madness takes over for 3–5 turns of random movement, after which sanity resets to 15. Dawnmother's prayers and Cleric healing or curing spells restore some sanity.

## 8. Survival: Hunger, Items, and Ailments

### Food and hunger

You begin Well Fed with 600 satiety, and most turns consume 1 satiety. Worn jewelry can raise that rate. The HUD warns you when you are Hungry, Very Hungry, or Starving; at zero satiety you lose 1 HP every two turns. Eat with `e` and a food letter. Rations, bread, cheese, apples, and jerky are common; a food ration restores 400 satiety.

Mortal monsters leave corpses that stay fresh for 200 turns, then rot for 20 turns before vanishing; undead leave none. With a **bladed melee weapon** equipped, press `B` or `#butcher` while on or beside a corpse to get two portions of raw meat. Raw meat is filling but can cause disease; humanoid meat also angers most gods. Cook raw meat with `#cook`, optionally typing a count first, using your carried tinderbox or a nearby campfire. Cooked meat is safer and more filling.

### Potions, scrolls, and alchemy

Potions stack by type and are quaffed with `q`: healing (`8 + WIS/2` HP), greater healing (`16 + WIS`), cure poison, cure disease, and antidote draught (cures both poison and disease). Cures are simply wasted if you do not need them.

Scrolls stack by type and are read with `r`. There are six scroll spells: Identify, Enchant Armor, Enchant Weapon, Destroy Armor, Destroy Weapon, and Word of Recall. At the start of each run their labels are randomized gibberish; the first time you read a spell's scroll, that spell is identified for the rest of the run. An Identify scroll then asks for another item: a scroll (identifying its whole spell type) or one piece of gear.

`#brew` opens the alchemy prompt and lists recipes you can currently make. Brewing consumes the inputs and takes one turn: two healing potions become a greater healing potion, two cures for poison become an antidote draught, and two food rations become a hearty stew that restores full satiety. Jars hold charges or ingredients: use `p` to put an item into a jar and `g` to take one out. Healing jars hold up to three healing potions and quaff all charges at once; Holding jars hold three units whose contents add no weight; Synthesis jars hold two units and brew them automatically after 20 turns if they match a recipe. Empty a jar before dropping it.

### Ailments and recovery

Poison and disease both stop natural regeneration. Constitution sets your natural healing rate (faster with high CON); disease also lowers effective CON. Poison deals damage over its duration; disease persists until cured. Confusion randomizes your movement, blindness limits vision to adjacent tiles, and stun makes you lose your next action. Magic resistance and some gear reduce the chance of these magical afflictions. `#examine` and the debug view help you work out what is wrong.

## 9. The Dungeon's Secrets

### Themed levels and monsters

Dungeon depth controls monsters, loot, and special rooms. Expect goblin burrows from depth 2, spider nests from depth 3, Medusa's statue gallery and the Minotaur's maze from depth 4, and lich crypts from depth 6. Some whole levels are goblin camps or spider hollows. At depths 5–7 a **monster house** may appear: a room of 12–24 sleeping monsters with a notable item and a chest. Waking one sleeper wakes its neighbors and slams the door.

From depth 8, every floor contains a high-level themed boss room with a named enemy or elite guards if that boss is already dead. Named enemies — one of each per run, at most one per floor — and legendary creatures have proper names and special abilities. Use `/` to inspect a monster's HP, AC, faction, and any spell it is preparing, and `#monster` to browse prose descriptions of every kind you have met.

Many monsters are dangerous in specific ways. Trolls regenerate; wraiths heal by draining you; snakes poison; skeletons absorb physical hits; archers shoot from range; bats can inflict disease. Spellcasting monsters telegraph a **two-turn windup** before casting. Break line of sight, leave their range, close to melee, or put them to sleep to interrupt it. Monsters of different factions — beast, goblinoid, undead, outsider, mortal — may fight each other when adjacent, and all of them can attack your companions.

### Threads

Each run selects two of three optional multi-floor stories. Their sites appear on normal floors at increasing depths and are marked in amber. Stepping onto a site starts it; if you pass the depth where its next site should appear, that thread ends. Threads never block the stairs, but completing one grants a permanent run boon.

| Thread | What happens | Boon on completion |
| --- | --- | --- |
| The Last Survey | Take the chart at the survey camp, deal with the cairn, and defeat The Unmapped at the blank spot | **The Completed Chart** — stairs on every newly entered floor start marked |
| The Unpaid Toll | Read the waybill at the wrecked wagon, decide whether to pay at the toll house, then defeat Nib the Tallyman at the counting house | **Paid in Full** — gold from floor piles and chests is increased by 20% |
| The Empty Seat | Take the place card, obtain a second proof from the larder's Cook or the cellar's Steward, then face The Host at the head of the table | **The Empty Seat** — once per run, survive lethal damage at 1 HP |

### Shops, the home vault, and recall

Shopkeepers (`@`) stock randomized goods. Stand next to one and use `#shop`: press a stock letter to buy, `s` then a letter to sell for half value, and `Esc` to leave. Stock, gold, and purchases persist when you leave the floor. Reputation with the world's four factions shifts prices by up to ±15% and slightly changes how many hostile creatures appear on new floors.

The depth-1 **home vault** is opened with `#stash` and costs no turn. Lowercase letters deposit a carried stack or item; uppercase letters withdraw the listed vault slot; `<`/`>` page through storage; `Esc` or `q` closes. Storage is unlimited and survives independently of the floor. A Word of Recall scroll read below depth 1 returns you to the home vault and remembers where you came from. Read one on depth 1 to return to that remembered depth (or your deepest depth if none is remembered); it is not consumed if there is nowhere to go.

`#history` opens a paged chronicle of the seed's world events, your deeds, and your standing with the four factions. Killing faction members lowers reputation; praying nudges it upward. The effects are modest, but they make each world feel lived in.

### Companions

Use `#recruit` while adjacent to a hostile monster to try befriending it. The chance depends on Charisma and level: beasts are easiest, mortals and goblinoids moderate, undead difficult (easier for Necromancers), and outsiders hardest. Companions fight beside you, follow you down and up stairs, and can be listed with `#companions`. The Beastmaster's Call Companion and the Necromancer's Animate Dead create additional allies.

## 10. Death and Legacy

When your character dies, the game shows the killer, depth, final statistics, score, seed, intact conducts, a list of final moments, any discovered threads, and the top scores. The score rewards depth, level, gold, XP, piety, and intact conducts. Press `q` to return to class selection.

Each recorded death is remembered in several ways:

- **Hall of Legends** — open the options overlay with `O` and press `R` to see the last 20 runs, newest first. Your legacy renown total is shown on the class-select screen and the perks screen.
- **Legacy renown and perks** — each death grants `depth × 10 + level × 5 + gold/100` renown once. Spend it on the class-select perk screen (`K`). Press `a`–`e` to buy or upgrade a perk (Heirloom, Field Kit, Well Read, Second Wind, or Prodigy), and uppercase `A`–`E` to toggle purchased perks. At most two perks can be active at once.
- **Bones and scoreboards** — a fallen character may leave bones on the depth where they died. In a later run, that floor holds old bones, some gold, and a hostile skeleton risen from the fallen adventurer. Persistent top-ten scores are shown on the death screen where storage is available.

### Options and saves

`O` opens the options overlay. `F` cycles font sizes, `G` toggles graphical tiles, `C` toggles color, `K` switches the keyboard layout (`no` or `en`), `A` edits auto-pickup (type `All`, `off`, or item symbols such as `!$`, then `Enter`), `R` opens the Hall of Legends, and `O` or `Esc` closes. Changed options are stored separately from saves and persist across boots.

`S` saves the game and asks you to press `Space` to quit. `L` loads a save manually. Both manual loading and confirming the startup reload prompt delete the save afterwards. On platforms where the disk or browser has a save record, there is no undo beyond that single save.

## 11. Field Notes

- **Keep a hand free for light.** A lantern in the left hand is worth more than a shield until you have another light source or can fight comfortably in the dark.
- **Treat unidentified gear as mundane until proven otherwise.** Its hidden bonus is not helping you. Identify weapons and armor before relying on them, and never put on a strange ring you cannot afford to remove if it turns out to be cursed.
- **Depth is experience.** If a floor is cleared and safe, take the stairs. Farming ordinary monsters gives no XP.
- **Search before you leave a floor.** Hidden items and the chest are easy to miss, and a chest is free loot for one turn next to it.
- **Let auto-explore and travel do the walking.** They stop early for a reason; when they refuse to start, there is usually a hostile in view.
- **Read the enemy.** Look at monsters before committing, `#monster` for their lore, and watch for a windup message. A caster that has started winding up is about to hurt you unless you move, break line of sight, or close in.
- **Spend your points.** `#train` skills and `v` talents are easy to forget. A character with unspent skill and talent points is fighting below its depth.
- **Pray early and often — but not too often.** The cooldown is long, boons are permanent, and a prayer on cooldown costs piety and standing.
- **Gold is heavy, but shops are worth it.** Sell what you cannot use and buy a light source, healing, or a weapon that matches your class.
- **Death is the point.** Renown, perks, Hall entries, and bones carry something forward. Learn from `D`, then try again.

> **Quick Reference:** the one-page command sheets (`docs/quick-reference-letter.pdf` and `docs/quick-reference-a4.pdf`) collect the commands, classes, and key numbers on one printed page. In-game, `?` lists commands and `c` then `?` explains your spells.
