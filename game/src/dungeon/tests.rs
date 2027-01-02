//! Tests for the game rules.

use super::legacy::parse_seed;
use super::lore::*;
use super::spells::*;
use super::*;

/// Find a deterministic RNG state whose next d20 rolls meet the given
/// minimums, so combat-damage tests are not at the mercy of hit rolls.
fn rng_with_hit_rolls(minimums: &[u32]) -> GameRng {
    for seed in 0..10_000u64 {
        let mut rng = GameRng::new(seed);
        if minimums.iter().all(|minimum| {
            let roll = rng.next_u32() % 20 + 1;
            roll >= *minimum && roll <= 18
        }) {
            return GameRng::new(seed);
        }
    }
    panic!("could not find deterministic hit rolls");
}

/// Find an RNG state whose values at selected call indices meet minimums.
fn rng_with_requirements(requirements: &[(usize, u32, u32)]) -> GameRng {
    let max_index = requirements.iter().map(|(index, _, _)| *index).max().unwrap_or(0);
    for seed in 0..100_000u64 {
        let mut rng = GameRng::new(seed);
        let mut ok = true;
        for index in 0..=max_index {
            let value = rng.next_u32();
            for (wanted, modulus, minimum) in requirements {
                if *wanted == index {
                    let roll = (value % modulus) + 1;
                    if roll < *minimum || (*modulus == 20 && roll > 18) {
                        ok = false;
                    }
                }
            }
        }
        if ok {
            return GameRng::new(seed);
        }
    }
    panic!("could not find deterministic rolls");
}

fn rng_with_first_d20(target: u32) -> GameRng {
    for seed in 0..10_000u64 {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 20 + 1 == target {
            return GameRng::new(seed);
        }
    }
    panic!("could not find natural {target}");
}

#[test]
fn generation_is_deterministic_and_has_stairs() {
    let a = DungeonState::new_with_seed(42);
    let b = DungeonState::new_with_seed(42);
    assert_eq!(a.tiles, b.tiles);
    assert_eq!(a.monsters.len(), b.monsters.len());
    assert!(a.tiles.contains(&TILE_STAIRS));
    assert!(a.is_walkable(a.px as i32, a.py as i32));
    assert!(a.monsters.iter().all(|m| m.x < W && m.y < H));
}

#[test]
fn stairs_are_reachable_on_every_level() {
    for n in 0..4000u64 {
        let seed = GameRng::new(n).next_u64();
        let depth = 1 + (n % 12) as u32;
        let (tiles, rooms, _, _, _) = generate_level(seed, depth);
        assert!(
            stairs_reachable(&tiles, &rooms),
            "seed {seed} depth {depth} cannot be finished"
        );
    }
}

/// An open, lit 60x30 room with the player at (5, 15) and nothing else.
fn open_room(class: CharacterClass) -> DungeonState {
    let mut state = DungeonState::new_with_seed(1);
    state.select_class(class);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.px = 5;
    state.py = 15;
    state
}

#[test]
fn arrows_and_magic_missile_pass_allies() {
    let mut state = open_room(CharacterClass::Ranger);
    push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 5);
    state.monsters[0].friendly = true;
    for _ in 0..50 {
        state.player_fire(1, 0);
    }
    assert_eq!(state.monsters[0].hp, 5);
    push_test_monster(&mut state, 9, 15, MonsterKind::Rat, 5);
    for _ in 0..50 {
        state.player_fire(1, 0);
    }
    assert_eq!(state.monsters[0].hp, 5);
    assert!(!state.monsters[1].is_alive());

    let mut state = open_room(CharacterClass::Wizard);
    state.mana = 50;
    push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 1);
    state.monsters[0].friendly = true;
    assert!(!state.cast(b'm', 1, 0));
    push_test_monster(&mut state, 9, 15, MonsterKind::Rat, 1);
    assert!(state.cast(b'm', 1, 0));
    assert!(state.monsters[0].is_alive());
    assert!(!state.monsters[1].is_alive());
}

#[test]
fn monsters_out_of_sight_are_not_drawn() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.color = false;
    state.explored = vec![true; W * H];
    push_test_monster(&mut state, 50, 25, MonsterKind::Orc, 5);
    let glyph = MonsterKind::Orc.def().glyph;
    let drawn = |state: &mut DungeonState| {
        let text = screen(|ctx| state.render_current(ctx));
        // Five rows of messages come before the map.
        text.lines().nth(5 + 25).unwrap().chars().nth(50) == Some(glyph as char)
    };
    assert!(drawn(&mut state));
    state.lit = vec![false; W * H];
    assert!(!drawn(&mut state));
}

#[test]
fn autorun_in_a_room_stops_when_a_monster_is_in_view() {
    let mut state = open_room(CharacterClass::Warrior);
    state.lit = vec![false; W * H];
    for y in 0..H {
        state.lit[y * W + 40] = true;
        // A wall hides the lit column until the player passes x = 20.
        if y != 15 {
            state.tiles[y * W + 20] = TILE_WALL;
        }
    }
    push_test_monster(&mut state, 40, 3, MonsterKind::Rat, 5);
    state.autorun(1, 0);
    assert!((20..40).contains(&state.px), "stopped at {}", state.px);
    assert!(state.monster_in_sight());
}

#[test]
fn animate_dead_skips_occupied_squares() {
    let mut state = open_room(CharacterClass::Wizard);
    state.level = 10;
    state.class_path = Some(ClassPath::Necromancer);
    state.mana = 50;
    push_test_monster(&mut state, 7, 15, MonsterKind::Orc, 10);
    push_test_monster(&mut state, 5, 15, MonsterKind::Orc, 10);
    state.monsters[0].hp = 0;
    state.monsters[1].hp = 0;
    push_test_monster(&mut state, 7, 15, MonsterKind::Rat, 5);
    assert!(!state.cast(b'r', 0, 0));
    assert_eq!(state.mana, 50);
    state.monsters[2].x = 8;
    assert!(state.cast(b'r', 0, 0));
    assert!(state.monsters[0].is_alive());
}

#[test]
fn a_wolf_companion_is_not_called_undead() {
    let mut state = open_room(CharacterClass::Ranger);
    state.class_path = Some(ClassPath::Beastmaster);
    push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 10);
    state.monsters[0].friendly = true;
    push_test_monster(&mut state, 9, 15, MonsterKind::Ogre, 100);
    state.monster_turn(0);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.starts_with("Your wolf strikes the ogre"), "{msg}");
}

#[test]
fn unfinishable_layouts_are_replaced() {
    // The first layout has a single room and no stairs; the corridor to
    // the stairs is blocked in the second.
    for (seed, depth) in [(1002036849063315980, 1), (5570724929741484614, 5)] {
        let (tiles, rooms, _, _, _) = generate_level_layout(seed, depth);
        assert!(!stairs_reachable(&tiles, &rooms));
        let (tiles, rooms, _, _, _) = generate_level(seed, depth);
        assert!(stairs_reachable(&tiles, &rooms));
    }
}

#[test]
fn adjacent_monster_attacks_and_turn_advances() {
    let mut state = DungeonState::new_with_seed(7);
    state.px = 10;
    state.py = 10;
    state.monsters.clear();
    state.items.clear();
    state.monsters.push(Monster { x: 11, y: 10, hp: 4, max_hp: 4, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0, attack: 20, kind: MonsterKind::Goblin });
    let hp = state.hit_points;
    state.dexterity = 0;
    state.end_turn();
    assert_eq!(state.turn, 1);
    assert_eq!(state.hit_points, hp - 20);
}

#[test]
fn descending_preserves_player_stats() {
    let mut state = DungeonState::new_with_seed(3);
    state.level = 2;
    state.hit_points = 11;
    state.strength = 14;
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 2,
        letter: b'a', myth_id: 0 ,
    });
    state.descend();
    assert_eq!(state.depth, 2);
    assert_eq!(state.hit_points, 11);
    assert_eq!(state.strength, 14);
    assert_eq!(state.total_potions(), 2);
}
#[test]
fn long_message_batches_page_with_more() {
    let mut state = DungeonState::new_with_seed(1);
    state.messages.clear();
    state.message_shown = 0;
    for i in 0..5 {
        let mut msg = alloc::string::String::from("a message long enough to occupy its own display line ");
        msg.push_str(&alloc::format!("{}", i));
        state.set_message(&msg);
    }
    assert!(state.has_more_messages());
    let (first_page, more) = state.wrapped_message_page();
    assert!(more);
    assert_eq!(first_page.len(), 4);
    state.acknowledge_messages();
    assert!(!state.has_more_messages());
    let (last_page, more) = state.wrapped_message_page();
    assert!(!more);
    assert!(!last_page.is_empty());
    state.begin_action();
    assert_eq!(state.message_shown, state.messages.len());
    assert_eq!(state.message_line_offset, 0);
}

#[test]
fn sword_is_carried_then_equipped_and_unequipped() {
    let mut state = DungeonState::new_with_seed(11);
    state.items.clear();
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
    let strength = state.strength;
    assert!(state.pick_item_at_player());
    assert_eq!(state.strength, strength);
    assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
    assert!(state.items.is_empty());
    let index = state.inventory.iter().position(|k| k.kind == ItemKind::IronLongsword).unwrap();
    let unarmed = state.weapon_damage_parts(None, false);
    assert!(state.equip_carried(index));
    assert_eq!(state.strength, strength);
    let armed = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
    assert_eq!(armed.dice, Dice::new(1, 8));
    assert!(armed.max_total() > unarmed.max_total());
    assert_eq!(state.equipment[GearSlot::RightHand.index()].unwrap().kind, ItemKind::IronLongsword);
    assert!(state.inventory.is_empty());
    assert!(state.unequip_slot(GearSlot::RightHand.index()));
    assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
    assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
}

#[test]
fn gold_is_picked_up_into_money_not_inventory() {
    let mut state = DungeonState::new_with_seed(12);
    state.items.clear();
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 17, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
    state.inventory.clear();
    state.money = 3;
    assert!(state.pick_item_at_player());
    assert_eq!(state.money, 20);
    assert!(state.inventory.is_empty());
}

#[test]
fn levels_contain_gold_and_gear_for_every_slot() {
    let mut seen = alloc::collections::BTreeSet::new();
    for seed in 0..80u64 {
        let state = DungeonState::new_with_seed(seed);
        for item in &state.items {
            seen.insert(item.kind as u8);
        }
    }
    assert!(seen.contains(&(ItemKind::Gold as u8)));
    for kind in ITEMS.iter().map(|def| def.kind) {
        if kind.is_gear() {
            assert!(!kind.slots().is_empty());
            assert!(!kind.name().is_empty());
        }
    }
    for slot in ALL_SLOTS {
        assert!(
            GEAR_LOOT.iter().any(|kind| kind.slots().contains(&slot)),
            "no loot exists for {}",
            slot.label()
        );
    }
    assert!(ItemKind::RingOfPower.min_depth() > ItemKind::CopperRing.min_depth());
    assert_eq!(GEAR_LOOT.len(), 71);
}

#[test]
fn corner_walls_border_visible_floor_are_revealed() {
    let mut state = DungeonState::new_with_seed(5);
    state.tiles = vec![TILE_ROCK; W * H];
    // A short corridor with a wall diagonally above its far end.
    state.px = 5;
    state.py = 5;
    state.tiles[5 * W + 5] = TILE_ROOM;
    state.tiles[5 * W + 6] = TILE_ROOM;
    state.tiles[5 * W + 7] = TILE_ROOM;
    state.tiles[4 * W + 7] = TILE_WALL;
    state.monsters.clear();
    let visible = state.compute_visibility();
    assert!(visible[5 * W + 7]);
    assert!(visible[4 * W + 7], "corner wall should be visible with the floor beside it");
}

#[test]
fn hidden_doors_reveal_like_walls_beside_visible_floor() {
    let mut state = DungeonState::new_with_seed(6);
    state.tiles = vec![TILE_ROCK; W * H];
    state.px = 5;
    state.py = 5;
    state.tiles[5 * W + 5] = TILE_ROOM;
    state.tiles[5 * W + 6] = TILE_ROOM;
    state.tiles[5 * W + 7] = TILE_HIDDEN_DOOR;
    state.monsters.clear();
    let visible = state.compute_visibility();
    assert!(
        visible[5 * W + 7],
        "hidden door beside visible floor is visible as a wall"
    );
    state.update_explored(&visible);
    assert!(state.explored[5 * W + 7]);
    assert_eq!(
        DungeonState::terrain_look_text(TILE_HIDDEN_DOOR),
        "A rough stone wall."
    );
}

#[test]
fn walls_do_not_reveal_further_walls_without_visible_open_square() {
    let mut state = DungeonState::new_with_seed(6);
    state.tiles = vec![TILE_ROCK; W * H];
    state.px = 5;
    state.py = 5;
    state.tiles[5 * W + 5] = TILE_ROOM;
    state.tiles[5 * W + 6] = TILE_ROOM;
    state.tiles[5 * W + 7] = TILE_WALL;
    state.tiles[5 * W + 8] = TILE_WALL;
    state.monsters.clear();
    let visible = state.compute_visibility();
    assert!(visible[5 * W + 7], "wall beside visible floor is visible");
    assert!(!visible[5 * W + 8], "wall behind that wall must stay hidden");
}

#[test]
fn extended_commands_run_on_enter_and_accept_unique_prefixes() {
    let mut state = DungeonState::new_with_seed(2);
    for ch in b"#qu" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    assert!(!state.confirm_quit, "must not execute before Enter");
    state.handle_command_key(GameKey::Char(b'\n'));
    assert!(state.confirm_quit, "#qu<return> uniquely selects #quit");

    let mut state = DungeonState::new_with_seed(2);
    for ch in b"#d" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    let last = state.messages.last().unwrap();
    assert_eq!(last.as_slice(), b"Ambiguous command.");
    assert!(!state.confirm_quit);
}

#[test]
fn gods_prayer_help_and_long_cooldown_work() {
    let mut seen = [false; God::ALL.len()];
    for seed in 0..256u64 {
        let state = DungeonState::new_with_seed(seed);
        assert_eq!(state.pray_cooldown, 0);
        assert_eq!(state.god_standing, GOD_STANDING_START);
        seen[state.god as usize] = true;
    }
    assert!(seen.iter().all(|&found| found), "{seen:?}");
    for god in God::ALL {
        assert_eq!(God::from_u8(god as u8), Some(god));
        assert!(!god.label().is_empty());
        assert!(!god.prayer_help().is_empty());
    }

    let mut fail_seed = 0u64;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 100 >= PRAY_PROBLEM_HELP_CHANCE {
            fail_seed = seed;
            break;
        }
    }
    let mut state = DungeonState::new_with_seed(1);
    state.god = God::Dawnmother;
    state.rng = GameRng::new(fail_seed);
    state.hit_points = 1;
    state.poisoned_turns = 4;
    state.diseased = true;
    state.bless_turns = 0;
    assert!(state.pray());
    let expected_hp = (1 + (state.max_hp() / 2).max(12)).min(state.max_hp());
    assert_eq!(state.hit_points, expected_hp);
    assert_eq!(state.poisoned_turns, 0);
    assert!(!state.diseased);
    assert_eq!(state.bless_turns, 5);
    let wis_reduction = state.wisdom.max(0) / 2;
    let min_cooldown = (PRAY_COOLDOWN_BASE - PRAY_COOLDOWN_JITTER - wis_reduction).max(200) as u16;
    let max_cooldown = (PRAY_COOLDOWN_BASE + PRAY_COOLDOWN_JITTER - wis_reduction) as u16;
    assert!(
        (min_cooldown..=max_cooldown).contains(&state.pray_cooldown),
        "cooldown {} outside {}..={}",
        state.pray_cooldown,
        min_cooldown,
        max_cooldown
    );
    assert!(state.pray_cooldown >= 300);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Dawnmother"), "{msg}");
    assert!(msg.contains("blessed"), "{msg}");

    state.hit_points = 1;
    assert_eq!(state.god_standing, GOD_STANDING_START);
    let cooldown_before = state.pray_cooldown;
    assert!(!state.pray());
    assert_eq!(state.hit_points, 1);
    assert_eq!(
        state.pray_cooldown,
        cooldown_before + PRAY_EARLY_PENALTY_TURNS
    );
    assert_eq!(
        state.god_standing,
        GOD_STANDING_START - PRAY_EARLY_STANDING_PENALTY
    );
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("silent") && msg.contains("turns remaining"), "{msg}");
    assert!(msg.contains("penance"), "{msg}");
    assert!(msg.contains("standing"), "{msg}");

    // Cooldown rolls vary randomly and Wisdom shaves a small amount off.
    let mut roller = DungeonState::new_with_seed(3);
    let mut min_roll = u16::MAX;
    let mut max_roll = 0u16;
    roller.wisdom = 10;
    for seed in 0..64u64 {
        roller.rng = GameRng::new(seed);
        let roll = roller.roll_pray_cooldown();
        min_roll = min_roll.min(roll);
        max_roll = max_roll.max(roll);
    }
    assert!(max_roll > min_roll, "cooldown should vary randomly");
    assert!(min_roll >= 345 && max_roll <= 645);
    roller.wisdom = 10;
    roller.rng = GameRng::new(42);
    let low_wisdom = roller.roll_pray_cooldown();
    roller.wisdom = 20;
    roller.rng = GameRng::new(42);
    let high_wisdom = roller.roll_pray_cooldown();
    assert_eq!(low_wisdom - high_wisdom, 5);

    state.monsters.clear();
    state.pray_cooldown = 3;
    state.end_turn();
    assert_eq!(state.pray_cooldown, 2);
    state.end_turn();
    state.end_turn();
    assert_eq!(state.pray_cooldown, 0);

    let mut dusk = DungeonState::new_with_seed(2);
    dusk.god = God::Duskfather;
    dusk.monsters.clear();
    dusk.shield_turns = 0;
    dusk.bless_turns = 0;
    dusk.turn = 0;
    for ch in b"#pray" {
        dusk.handle_command_key(GameKey::Char(*ch));
    }
    dusk.handle_command_key(GameKey::Char(b'\n'));
    assert_eq!(dusk.turn, 1);
    assert_eq!(dusk.shield_turns, 5);
    assert_eq!(dusk.bless_turns, 5);
    assert!((300..=700).contains(&dusk.pray_cooldown));
    let msg = core::str::from_utf8(dusk.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Duskfather"), "{msg}");
}

#[test]
fn prayer_may_help_with_the_biggest_problem() {
    let mut success_seed = None;
    let mut fail_seed = None;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        let roll = rng.next_u32() % 100;
        if roll < PRAY_PROBLEM_HELP_CHANCE {
            if success_seed.is_none() {
                success_seed = Some(seed);
            }
        } else if fail_seed.is_none() {
            fail_seed = Some(seed);
        }
        if success_seed.is_some() && fail_seed.is_some() {
            break;
        }
    }
    let success_seed = success_seed.unwrap();
    let fail_seed = fail_seed.unwrap();

    // A failed chance roll leaves the problem in place.
    let mut failed = DungeonState::new_with_seed(10);
    failed.god = God::Duskfather;
    failed.monsters.clear();
    failed.hit_points = failed.max_hp();
    failed.poisoned_turns = 0;
    failed.diseased = false;
    failed.satiety = 50;
    failed.rng = GameRng::new(fail_seed);
    assert_eq!(failed.biggest_prayer_problem(), Some(PrayerProblem::Hunger));
    assert!(failed.pray());
    assert_eq!(failed.satiety, 50);

    // Hunger: a successful roll grants a sustaining boon.
    let mut hungry = failed;
    hungry.pray_cooldown = 0;
    hungry.rng = GameRng::new(success_seed);
    assert!(hungry.pray());
    assert_eq!(hungry.satiety, MAX_SATIETY);
    let msg = core::str::from_utf8(hungry.messages.last().unwrap()).unwrap();
    assert!(msg.contains("sustaining boon"), "{msg}");

    // Low health: heals fully after the normal prayer effect.
    let mut hurt = DungeonState::new_with_seed(11);
    hurt.god = God::Duskfather;
    hurt.monsters.clear();
    hurt.hit_points = 1;
    hurt.poisoned_turns = 0;
    hurt.diseased = false;
    hurt.satiety = MAX_SATIETY;
    hurt.rng = GameRng::new(success_seed);
    assert_eq!(hurt.biggest_prayer_problem(), Some(PrayerProblem::LowHealth));
    assert!(hurt.pray());
    assert_eq!(hurt.hit_points, hurt.max_hp());
    let msg = core::str::from_utf8(hurt.messages.last().unwrap()).unwrap();
    assert!(msg.contains("wounds"), "{msg}");

    // Poison: purged.
    let mut poisoned = DungeonState::new_with_seed(12);
    poisoned.god = God::Duskfather;
    poisoned.monsters.clear();
    poisoned.hit_points = poisoned.max_hp();
    poisoned.poisoned_turns = 5;
    poisoned.diseased = false;
    poisoned.satiety = MAX_SATIETY;
    poisoned.rng = GameRng::new(success_seed);
    assert_eq!(
        poisoned.biggest_prayer_problem(),
        Some(PrayerProblem::Poison)
    );
    assert!(poisoned.pray());
    assert_eq!(poisoned.poisoned_turns, 0);
    let msg = core::str::from_utf8(poisoned.messages.last().unwrap()).unwrap();
    assert!(msg.contains("poison"), "{msg}");

    // Disease: cleansed.
    let mut diseased = DungeonState::new_with_seed(13);
    diseased.god = God::Duskfather;
    diseased.monsters.clear();
    diseased.hit_points = diseased.max_hp();
    diseased.poisoned_turns = 0;
    diseased.diseased = true;
    diseased.satiety = MAX_SATIETY;
    diseased.rng = GameRng::new(success_seed);
    assert_eq!(
        diseased.biggest_prayer_problem(),
        Some(PrayerProblem::Disease)
    );
    assert!(diseased.pray());
    assert!(!diseased.diseased);
    let msg = core::str::from_utf8(diseased.messages.last().unwrap()).unwrap();
    assert!(msg.contains("disease"), "{msg}");
}

#[test]
fn mythology_gods_grant_their_prayer_boons() {
    fn last_msg(state: &DungeonState) -> &str {
        core::str::from_utf8(state.messages.last().unwrap()).unwrap()
    }
    let mut fail_seed = 0u64;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 100 >= PRAY_PROBLEM_HELP_CHANCE {
            fail_seed = seed;
            break;
        }
    }
    let make = |god: God| {
        let mut state = DungeonState::new_with_seed(20);
        state.god = god;
        state.monsters.clear();
        state.rng = GameRng::new(fail_seed);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.pray_cooldown = 0;
        state
    };

    let mut zeus = make(God::Zeus);
    zeus.level = 5;
    let mut foe = Monster::new(MonsterKind::Goblin, 12, 10, 1);
    foe.hp = 200;
    foe.max_hp = 200;
    zeus.monsters.push(foe);
    assert!(zeus.pray());
    assert!(zeus.monsters[0].hp < 200);
    assert!(last_msg(&zeus).contains("Zeus"));

    let mut odin = make(God::Odin);
    odin.select_class(CharacterClass::Wizard);
    odin.rng = GameRng::new(fail_seed);
    odin.mana = 0;
    odin.light_spell_turns = 0;
    odin.bless_turns = 0;
    let max_mana = odin.max_mana();
    assert!(max_mana > 0);
    assert!(odin.pray());
    assert_eq!(odin.mana, max_mana);
    assert_eq!(odin.light_spell_turns, 20);
    assert_eq!(odin.bless_turns, 6);

    let mut ra = make(God::Ra);
    ra.hit_points = 1;
    ra.poisoned_turns = 4;
    ra.diseased = true;
    ra.light_spell_turns = 0;
    let max_hp = ra.max_hp();
    assert!(ra.pray());
    assert_eq!(ra.hit_points, (1 + ((max_hp * 30) / 100).max(8)).min(max_hp));
    assert_eq!(ra.poisoned_turns, 0);
    assert!(!ra.diseased);
    assert_eq!(ra.light_spell_turns, 20);

    let mut ishtar = make(God::Ishtar);
    let mut foe = Monster::new(MonsterKind::Goblin, 11, 10, 1);
    foe.sleep_turns = 0;
    ishtar.monsters.push(foe);
    ishtar.bless_turns = 0;
    assert!(ishtar.pray());
    assert_eq!(ishtar.monsters[0].sleep_turns, 2);
    assert_eq!(ishtar.bless_turns, 5);

    let mut hanuman = make(God::Hanuman);
    hanuman.bless_turns = 0;
    hanuman.shield_turns = 0;
    assert!(hanuman.pray());
    assert_eq!(hanuman.bless_turns, 10);
    assert_eq!(hanuman.shield_turns, 6);

    let mut amaterasu = make(God::Amaterasu);
    amaterasu.hit_points = 1;
    amaterasu.light_spell_turns = 0;
    amaterasu.bless_turns = 0;
    let max_hp = amaterasu.max_hp();
    assert!(amaterasu.pray());
    assert_eq!(
        amaterasu.hit_points,
        (1 + ((max_hp * 25) / 100).max(8)).min(max_hp)
    );
    assert_eq!(amaterasu.light_spell_turns, 30);
    assert_eq!(amaterasu.bless_turns, 6);

    let mut quetzalcoatl = make(God::Quetzalcoatl);
    quetzalcoatl.select_class(CharacterClass::Wizard);
    quetzalcoatl.rng = GameRng::new(fail_seed);
    quetzalcoatl.hit_points = 1;
    quetzalcoatl.poisoned_turns = 3;
    quetzalcoatl.diseased = true;
    quetzalcoatl.mana = 0;
    let max_hp = quetzalcoatl.max_hp();
    let max_mana = quetzalcoatl.max_mana();
    assert!(max_mana > 0);
    assert!(quetzalcoatl.pray());
    assert_eq!(
        quetzalcoatl.hit_points,
        (1 + ((max_hp * 25) / 100).max(8)).min(max_hp)
    );
    assert_eq!(quetzalcoatl.poisoned_turns, 0);
    assert!(!quetzalcoatl.diseased);
    assert_eq!(quetzalcoatl.mana, max_mana);

    let mut shango = make(God::Shango);
    let mut foe = Monster::new(MonsterKind::Goblin, 11, 10, 1);
    foe.hp = 200;
    foe.max_hp = 200;
    foe.sleep_turns = 0;
    shango.monsters.push(foe);
    shango.bless_turns = 0;
    assert!(shango.pray());
    assert!(shango.monsters[0].hp < 200);
    assert!(shango.monsters[0].sleep_turns >= 1);
    assert_eq!(shango.bless_turns, 5);

    let mut brigid = make(God::Brigid);
    brigid.hit_points = 1;
    brigid.poisoned_turns = 3;
    brigid.diseased = true;
    brigid.satiety = 10;
    let max_hp = brigid.max_hp();
    assert!(brigid.pray());
    assert_eq!(
        brigid.hit_points,
        (1 + ((max_hp * 30) / 100).max(10)).min(max_hp)
    );
    assert_eq!(brigid.poisoned_turns, 0);
    assert!(!brigid.diseased);
    assert_eq!(brigid.satiety, MAX_SATIETY);

    let mut maui = make(God::Maui);
    maui.hit_points = 1;
    maui.satiety = 10;
    maui.bless_turns = 0;
    let max_hp = maui.max_hp();
    assert!(maui.pray());
    assert_eq!(maui.hit_points, (1 + ((max_hp * 20) / 100).max(8)).min(max_hp));
    assert_eq!(maui.satiety, MAX_SATIETY);
    assert_eq!(maui.bless_turns, 6);
}

#[test]
fn weapon_blessings_have_deity_specific_advantages() {
    let blessed = |god: God| {
        let mut gear = Gear::new(ItemKind::IronLongsword);
        gear.blessing = Blessing::Blessed(god);
        gear.bonus_known = true;
        gear
    };
    assert_eq!(blessed(God::Zeus).blessing_to_hit(), 1);
    assert_eq!(blessed(God::Odin).blessing_to_hit(), 0);
    assert_eq!(blessed(God::Odin).blessing_crit_bonus(), 3);
    assert!(blessed(God::Shango).blessing_stuns_on_crit());
    assert!(!blessed(God::Odin).blessing_stuns_on_crit());
    assert_eq!(
        blessed(God::Dawnmother).blessing_extra_damage(
            MonsterKind::Skeleton,
            false,
            true,
            false
        ),
        2
    );
    assert_eq!(
        blessed(God::Dawnmother).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            true,
            false
        ),
        0
    );
    assert_eq!(
        blessed(God::Duskfather).blessing_extra_damage(
            MonsterKind::Rat,
            true,
            false,
            false
        ),
        2
    );
    assert_eq!(
        blessed(God::Duskfather).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            true,
            false
        ),
        0
    );
    assert_eq!(
        blessed(God::Ishtar).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            true,
            false
        ),
        2
    );
    assert_eq!(
        blessed(God::Ishtar).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            false,
            false
        ),
        0
    );
    assert_eq!(
        blessed(God::Hanuman).blessing_extra_damage(
            MonsterKind::Ogre,
            false,
            false,
            false
        ),
        2
    );
    assert_eq!(
        blessed(God::Hanuman).blessing_extra_damage(
            MonsterKind::Troll,
            false,
            false,
            false
        ),
        2
    );
    assert_eq!(
        blessed(God::Hanuman).blessing_extra_damage(
            MonsterKind::Goblin,
            false,
            false,
            false
        ),
        0
    );
    assert_eq!(
        blessed(God::Maui).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            false,
            true
        ),
        2
    );
    assert_eq!(
        blessed(God::Maui).blessing_extra_damage(
            MonsterKind::Rat,
            false,
            false,
            false
        ),
        0
    );
    assert_eq!(blessed(God::Ra).light_radius(), 2);
    assert_eq!(Gear::new(ItemKind::IronLongsword).light_radius(), 0);
    assert_eq!(blessed(God::Brigid).blessing_kill_heal(), 2);
    assert_eq!(blessed(God::Quetzalcoatl).blessing_kill_mana(), 1);

    let mut state = DungeonState::new_with_seed(1);
    state.monsters.clear();
    let slot = GearSlot::RightHand.index();
    state.equipment[slot] = Some(Gear::new(ItemKind::IronLongsword));
    let base_ac = state.armor_class();
    state.equipment[slot] = Some(blessed(God::Amaterasu));
    assert_eq!(state.armor_class(), base_ac + 1);

    state.select_class(CharacterClass::Wizard);
    state.hit_points = 1;
    state.mana = 0;
    assert!(state.max_mana() > 0);
    state.apply_weapon_kill_blessing(Some(blessed(God::Brigid)));
    assert_eq!(state.hit_points, 3);
    state.apply_weapon_kill_blessing(Some(blessed(God::Quetzalcoatl)));
    assert_eq!(state.mana, 1);
}

#[test]
fn weapon_blessings_generate_rarely_and_prayer_can_grant_one() {
    let mut blessed_count = 0usize;
    for seed in 0..2000u64 {
        let mut rng = GameRng::new(seed);
        let gear = roll_magic_bonus(ItemKind::IronLongsword, 3, &mut rng);
        if gear.blessing != Blessing::Uncursed {
            blessed_count += 1;
        }
    }
    assert!(blessed_count > 0);
    assert!(
        blessed_count < 500,
        "blessings should be rare, got {}",
        blessed_count
    );
    for seed in 0..500u64 {
        let mut rng = GameRng::new(seed);
        assert_eq!(
            roll_magic_bonus(ItemKind::Bow, 5, &mut rng).blessing,
            Blessing::Uncursed
        );
        let mut rng = GameRng::new(seed);
        assert_eq!(
            roll_magic_bonus(ItemKind::LeatherArmor, 5, &mut rng).blessing,
            Blessing::Uncursed
        );
    }

    let mut success_seed = None;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        let _ = rng.next_u32();
        if rng.next_u32() % 100 < PRAYER_WEAPON_BLESSING_CHANCE {
            success_seed = Some(seed);
            break;
        }
    }
    let success_seed = success_seed.unwrap();
    let mut state = DungeonState::new_with_seed(7);
    state.monsters.clear();
    state.god = God::Odin;
    state.select_class(CharacterClass::Wizard);
    state.rng = GameRng::new(success_seed);
    state.hit_points = state.max_hp();
    state.satiety = MAX_SATIETY;
    state.pray_cooldown = 0;
    let slot = GearSlot::RightHand.index();
    state.equipment[slot] = Some(Gear::new(ItemKind::IronLongsword));
    assert!(state.pray());
    assert_eq!(
        state.equipment[slot].unwrap().blessing,
        Blessing::Blessed(God::Odin)
    );
    assert!(state.equipment[slot].unwrap().name().contains("Odin"));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("blessed by Odin"), "{msg}");
}

#[test]
fn looking_at_current_square_does_not_take_a_turn() {
    let mut state = DungeonState::new_with_seed(21);
    state.items.clear();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::Gold,
        amount: 9,
        bonus: 0, bonus_known: false,
            unique: 0,
        myth_id: 0,
    });
    state.turn = 4;
    state.describe_current_space();
    assert_eq!(state.turn, 4);
    let last = state.messages.last().unwrap();
    assert!(core::str::from_utf8(last).unwrap().contains("9 gold"));
}

#[test]
fn hud_numbers_use_compact_units_and_never_wrap() {
    assert_eq!(compact_count(0), "0");
    assert_eq!(compact_count(999), "999");
    assert_eq!(compact_count(1000), "1k");
    assert_eq!(compact_count(1999), "1k");
    assert_eq!(compact_count(2000), "2k");
    assert_eq!(compact_count(999_999), "999k");
    assert_eq!(compact_count(1_000_000), "1M");
    assert_eq!(compact_count(1_999_999), "1M");
    assert_eq!(compact_count(2_000_000), "2M");
    assert_eq!(compact_count(1_234_567_890), "1B");

    let mut state = DungeonState::new_with_seed(31);
    state.turn = 123_456;
    state.money = 1_500_000;
    state.xp = 2500;
    let hud = state.format_hud();
    assert!(hud.contains("1M"), "{hud}");
    assert!(hud.contains("123k"), "{hud}");
    assert!(hud.contains("2k"), "{hud}");
    assert!(
        hud.lines().all(|line| line.len() <= 79),
        "HUD overflowed: {hud}"
    );
    assert!(hud.lines().any(|line| line.contains("STR 10  DEX 10  CON 10  INT 10  WIS 10  CHA 10")), "{hud}");

    state.turn = u64::MAX;
    state.money = u32::MAX;
    state.xp = i32::MAX;
    state.hit_points = i32::MAX;
    state.strength = i32::MAX;
    state.depth = u32::MAX;
    let hud = state.format_hud();
    assert!(
        hud.lines().all(|line| line.len() <= 79),
        "extreme HUD overflowed: {hud}"
    );
}

#[test]
fn autorun_follows_corridors_and_stops_at_intersections_and_doors() {
    let mut state = DungeonState::new_with_seed(41);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 5;
    for x in 5..=10 {
        state.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (10, 5));
    assert_eq!(state.turn, 5);

    // An open side branch stops the run at the junction.
    let mut state = DungeonState::new_with_seed(41);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 5;
    for x in 5..=10 {
        state.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    state.tiles[4 * W + 8] = TILE_CORRIDOR;
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (8, 5));

    // A corner redirects a run instead of ending it.
    let mut state = DungeonState::new_with_seed(41);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 5;
    for x in 5..=8 {
        state.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    for y in 6..=8 {
        state.tiles[y * W + 8] = TILE_CORRIDOR;
    }
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (8, 8));

    // Entering a door ends the run on the door square.
    let mut state = DungeonState::new_with_seed(41);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 5;
    for x in 5..=9 {
        state.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (6, 5));
    assert_eq!(state.turn, 1);
}

#[test]
fn autorun_aborts_when_hunger_stage_changes_but_not_when_already_hungry() {
    // Becoming Hungry during a run aborts it immediately with one notice.
    let mut state = DungeonState::new_with_seed(42);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 5;
    for x in 5..=15 {
        state.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    state.satiety = HUNGER_HUNGRY_AT + 2; // Normal; crosses into Hungry in 2 turns
    state.messages.clear();
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (7, 5));
    assert_eq!(state.turn, 2);
    assert_eq!(state.hunger_stage(), HungerStage::Hungry);
    let notices = state
        .messages
        .iter()
        .filter(|message| {
            core::str::from_utf8(message)
                .map(|text| text.contains("getting hungry"))
                .unwrap_or(false)
        })
        .count();
    assert_eq!(notices, 1, "should announce hunger exactly once");
    assert!(!state.autorunning);

    // Already Hungry when the run starts: the run continues normally and
    // does not emit repeated hunger messages.
    let mut hungry = DungeonState::new_with_seed(42);
    hungry.tiles = vec![TILE_ROCK; W * H];
    hungry.monsters.clear();
    hungry.items.clear();
    hungry.px = 5;
    hungry.py = 5;
    for x in 5..=15 {
        hungry.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    hungry.satiety = HUNGER_HUNGRY_AT - 10; // already Hungry
    hungry.messages.clear();
    hungry.autorun(1, 0);
    assert_eq!((hungry.px, hungry.py), (15, 5));
    assert_eq!(hungry.turn, 10);
    assert_eq!(hungry.hunger_stage(), HungerStage::Hungry);
    assert!(
        hungry.messages.iter().all(|message| {
            core::str::from_utf8(message)
                .map(|text| !text.contains("hungry") && !text.contains("Hunger"))
                .unwrap_or(true)
        }),
        "already-hungry autorun should not add hunger messages"
    );

    // Starving already: starvation still ticks, but its recurring message
    // is suppressed while autorunning.
    let mut starving = DungeonState::new_with_seed(42);
    starving.tiles = vec![TILE_ROCK; W * H];
    starving.monsters.clear();
    starving.items.clear();
    starving.px = 5;
    starving.py = 5;
    for x in 5..=15 {
        starving.tiles[5 * W + x] = TILE_CORRIDOR;
    }
    starving.satiety = 0;
    starving.messages.clear();
    starving.autorun(1, 0);
    assert_eq!((starving.px, starving.py), (15, 5));
    let gnaws = starving
        .messages
        .iter()
        .filter(|message| {
            core::str::from_utf8(message)
                .map(|text| text.contains("Hunger gnaws"))
                .unwrap_or(false)
        })
        .count();
    assert_eq!(gnaws, 0, "repeated starvation messages should not spam during autorun");
}

#[test]
fn autorun_crosses_rooms_straight_and_reveals_fog_along_the_way() {
    let mut state = DungeonState::new_with_seed(43);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 6;
    for y in 5..=9 {
        for x in 5..=12 {
            state.tiles[y * W + x] = TILE_ROOM;
        }
    }
    state.explored = vec![false; W * H];
    state.autorun(1, 0);
    // Straight across the room until the wall, despite many side exits.
    assert_eq!((state.px, state.py), (12, 6));
    assert_eq!(state.turn, 7);
    // Every square on the path was revealed during the run.
    for x in 5..=12 {
        assert!(state.explored[6 * W + x], "square {x} was not revealed");
    }

    // Leaving a room through its door continues along the tunnel.
    let mut state = DungeonState::new_with_seed(44);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 6;
    for x in 5..=8 {
        state.tiles[6 * W + x] = TILE_ROOM;
    }
    state.tiles[6 * W + 9] = TILE_DOOR_OPEN;
    for x in 10..=13 {
        state.tiles[6 * W + x] = TILE_CORRIDOR;
    }
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (13, 6));
    assert!(state.explored[6 * W + 9]);

    // Arriving at a door from the tunnel side still stops there.
    let mut state = DungeonState::new_with_seed(44);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 6;
    for x in 5..=7 {
        state.tiles[6 * W + x] = TILE_CORRIDOR;
    }
    state.tiles[6 * W + 8] = TILE_DOOR_OPEN;
    for x in 9..=11 {
        state.tiles[6 * W + x] = TILE_ROOM;
    }
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (8, 6));
}

#[test]
fn potions_stack_in_one_slot_and_carried_gear_can_be_dropped() {
    let mut state = DungeonState::new_with_seed(51);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    for _ in 0..3 {
        state.items.push(Item {
            blessing: Blessing::Uncursed,
            x: state.px,
            y: state.py,
            kind: ItemKind::Potion,
            amount: 0,
        bonus: 0, bonus_known: false,
            unique: 0,
        myth_id: 0,
    });
        assert!(state.pick_item_at_player());
    }
    assert_eq!(state.total_potions(), 3);
    assert!(state.inventory.is_empty());
    assert_eq!(state.carried_len(), 1);

    state.inventory.push(Gear::new(ItemKind::SteelLongsword));
    assert!(state.drop_inventory_index(0));
    assert!(state.inventory.is_empty());
    assert!(state
        .items
        .iter()
        .any(|i| i.kind == ItemKind::SteelLongsword && i.x == state.px && i.y == state.py));

    let letter = state.potion_stacks[0].letter;
    assert!(state.drop_n_potion(letter, 1));
    assert_eq!(state.total_potions(), 2);
}

#[test]
fn autopickup_honours_all_and_symbol_sets() {
    let mut state = DungeonState::new_with_seed(61);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.money = 0;
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 7, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::Potion, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });

    state.options.autopickup = AutoPickup::from_text(b"$");
    assert!(state.auto_pickup_at_player());
    assert_eq!(state.money, 7);
    assert_eq!(state.total_potions(), 0);
    assert!(state.inventory.is_empty());
    assert_eq!(state.items.len(), 2);

    state.options.autopickup = AutoPickup::from_text(b"all");
    assert!(state.auto_pickup_at_player());
    assert_eq!(state.total_potions(), 1);
    assert_eq!(state.inventory.len(), 1);
    assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
    assert!(state.items.is_empty());
    assert_eq!(AutoPickup::from_text(b""), AutoPickup::Off);
    assert_eq!(AutoPickup::from_text(b"All"), AutoPickup::All);
}

#[test]
fn weapons_use_their_ability_and_armor_caps_dex_ac() {
    let mut state = DungeonState::new_with_seed(71);
    state.strength = 10;
    state.dexterity = 18;
    state.wisdom = 20;
    state.level = 1;
    state.equipment = [None; SLOT_COUNT];

    // Strength weapon and finesse weapon scale from different abilities.
    state.class = CharacterClass::Warrior;
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    let longsword = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
    assert_eq!(longsword.dice, Dice::new(1, 8));
    assert_eq!(longsword.ability, 5); // STR/2
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
    let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    assert_eq!(rapier.dice, Dice::new(1, 6));
    assert_eq!(rapier.ability, 6); // DEX/3

    state.class = CharacterClass::Rogue;
    let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    assert_eq!(rapier.ability, 9); // DEX/2

    state.class = CharacterClass::Paladin;
    let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    assert_eq!(rapier.ability, 6); // DEX/3
    assert_eq!(rapier.paladin, 2); // WIS/10

    // Base AC: 10 + D&D DEX modifier (18 => +4), capped by armor weight.
    state.equipment = [None; SLOT_COUNT];
    state.class = CharacterClass::Warrior;
    assert_eq!(state.armor_class(), 14); // 10 + 4
    state.class = CharacterClass::Rogue;
    assert_eq!(state.armor_class(), 14); // standard DEX modifier for all classes
    state.class = CharacterClass::Paladin;
    assert_eq!(state.armor_class(), 16); // 10 + 4 + 20/10

    // Heavy armor removes the positive dexterity contribution entirely.
    state.class = CharacterClass::Rogue;
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
    assert_eq!(state.armor_class(), 16); // 10 + 6 plate + 0 dex
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
    assert_eq!(state.armor_class(), 16); // 10 + 4 chain + 2 capped dex
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::LeatherArmor));
    assert_eq!(state.armor_class(), 16); // 10 + 2 leather + 4 dex

    state.class = CharacterClass::Warrior;
    state.equipment = [None; SLOT_COUNT];
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.level = 1;
    state.xp = 0;
    state.hit_points = state.max_hp();
    let hp_before = state.max_hp();
    state.gain_xp(20);
    assert_eq!(state.level, 2);
    assert!(state.max_hp() >= hp_before + 4);
    state.select_class(CharacterClass::Rogue);
    assert!(!state.choosing_class);
    assert_eq!(state.class, CharacterClass::Rogue);
}

#[test]
fn starting_stats_are_randomized_and_favour_the_class_stat() {
    let mut seen_different = false;
    let mut first = None;
    for seed in 0..30u64 {
        for class in [
            CharacterClass::Warrior,
            CharacterClass::Rogue,
            CharacterClass::Paladin,
            CharacterClass::Wizard,
            CharacterClass::Cleric,
            CharacterClass::Ranger,
            CharacterClass::Bard,
            CharacterClass::Druid,
        ] {
            let mut state = DungeonState::new_with_seed(seed);
            state.select_class(class);
            let stats = [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ];
            let primary = match class {
                CharacterClass::Warrior => stats[0],
                CharacterClass::Rogue | CharacterClass::Ranger => stats[1],
                CharacterClass::Paladin | CharacterClass::Cleric | CharacterClass::Druid => stats[4],
                CharacterClass::Wizard => stats[3],
                CharacterClass::Bard => stats[5],
            };
            assert!((12..=15).contains(&primary));
            for (index, value) in stats.iter().enumerate() {
                if index != match class {
                    CharacterClass::Warrior => 0,
                    CharacterClass::Rogue | CharacterClass::Ranger => 1,
                    CharacterClass::Paladin | CharacterClass::Cleric | CharacterClass::Druid => 4,
                    CharacterClass::Wizard => 3,
                    CharacterClass::Bard => 5,
                } {
                    assert!((8..=11).contains(value));
                    assert!(primary > *value);
                }
            }
            assert_eq!(state.hit_points, state.max_hp());
            if first.is_none() {
                first = Some(stats);
            } else if first != Some(stats) {
                seen_different = true;
            }
        }
    }
    assert!(seen_different, "stats should vary between games");
}

#[test]
fn rogue_and_ranger_start_with_class_weapons() {
    let mut rogue = DungeonState::new_with_seed(160);
    rogue.select_class(CharacterClass::Rogue);
    assert_eq!(
        rogue.equipment[GearSlot::RightHand.index()].unwrap().kind,
        ItemKind::RustyDagger
    );
    assert_eq!(
        rogue.equipment[GearSlot::LeftHand.index()].unwrap().kind,
        ItemKind::Lantern
    );
    assert_ne!(
        rogue.equipment[GearSlot::RightHand.index()].unwrap().letter,
        rogue.equipment[GearSlot::LeftHand.index()].unwrap().letter
    );

    let mut ranger = DungeonState::new_with_seed(161);
    ranger.select_class(CharacterClass::Ranger);
    assert_eq!(
        ranger.equipment[GearSlot::RightHand.index()].unwrap().kind,
        ItemKind::ShortBow
    );
    assert_eq!(
        ranger.equipment[GearSlot::LeftHand.index()].unwrap().kind,
        ItemKind::Lantern
    );

    let mut warrior = DungeonState::new_with_seed(162);
    warrior.select_class(CharacterClass::Warrior);
    assert!(warrior.equipment[GearSlot::RightHand.index()].is_none());
}

#[test]
fn wizard_intelligence_controls_mana_pool_and_scales_with_level() {
    let mut state = DungeonState::new_with_seed(270);
    state.select_class(CharacterClass::Wizard);
    assert_eq!(state.class.label(), "Wizard");
    assert_eq!(state.class.short_label(), "WIZ");
    assert_eq!(CharacterClass::from_u8(3), Some(CharacterClass::Wizard));
    assert!((12..=15).contains(&state.intelligence));
    assert_eq!(state.max_mana(), state.intelligence * 2);
    assert_eq!(state.mana, state.max_mana());
    let hud = state.format_hud();
    assert!(hud.contains(&alloc::format!(
        "MP {}/{}",
        state.mana, state.max_mana()
    )), "{hud}");
    assert!(hud.contains("Wizard"), "{hud}");
    assert!(hud.contains(&alloc::format!(
        "STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {}",
        state.strength,
        state.dexterity,
        state.constitution,
        state.intelligence,
        state.wisdom,
        state.charisma
    )), "{hud}");

    let base_mana = state.max_mana();
    state.intelligence += 2;
    assert_eq!(state.max_mana(), base_mana + 4);

    let mut level_state = DungeonState::new_with_seed(271);
    level_state.select_class(CharacterClass::Wizard);
    let base = level_state.max_mana();
    level_state.gain_xp(20);
    assert_eq!(level_state.level, 2);
    assert_eq!(level_state.max_mana(), base + 4);
    assert_eq!(level_state.mana, base + 4);
    level_state.mana = level_state.max_mana() - 10;
    let before = level_state.mana;
    level_state.gain_xp(60);
    assert_eq!(level_state.level, 3);
    assert_eq!(level_state.mana, before + 4);

    let mut warrior = DungeonState::new_with_seed(272);
    warrior.select_class(CharacterClass::Warrior);
    assert_eq!(warrior.max_mana(), 0);
    assert_eq!(warrior.mana, 0);
    assert!(!warrior.format_hud().contains("MP "));

    let mut picking = DungeonState::new_with_seed(273);
    assert!(picking.choosing_class);
    tick_keys(&mut picking, b"z");
    assert!(!picking.choosing_class);
    assert_eq!(picking.class, CharacterClass::Wizard);
    assert_eq!(picking.mana, picking.max_mana());
}

#[test]
fn paladin_has_a_small_mana_pool_and_healing_spell() {
    let mut state = DungeonState::new_with_seed(280);
    state.select_class(CharacterClass::Paladin);
    assert!((12..=15).contains(&state.wisdom));
    assert_eq!(state.max_mana(), state.wisdom);
    assert_eq!(state.mana, state.max_mana());
    let hud = state.format_hud();
    assert!(hud.contains("MP "), "{hud}");
    assert!(hud.contains("Paladin"), "{hud}");
    assert!(hud.contains(&alloc::format!(
        "MP {}/{}",
        state.mana, state.max_mana()
    )), "{hud}");

    let base_mana = state.max_mana();
    state.gain_xp(20);
    assert_eq!(state.level, 2);
    assert_eq!(state.max_mana(), base_mana + 2);
    assert_eq!(state.mana, base_mana + 2);

    let mut heal_state = DungeonState::new_with_seed(281);
    heal_state.select_class(CharacterClass::Paladin);
    heal_state.monsters.clear();
    heal_state.items.clear();
    heal_state.equipment = [None; SLOT_COUNT];
    heal_state.hit_points = 1;
    heal_state.mana = heal_state.max_mana();
    let wisdom = heal_state.wisdom;
    let mana_before = heal_state.mana;
    let turn_before = heal_state.turn;
    tick_keys(&mut heal_state, b"c");
    assert!(matches!(heal_state.item_prompt, Some(ItemPrompt::CastSpell)));
    let (lines, _) = heal_state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("h Heal")));
    tick_keys(&mut heal_state, b"h");
    assert!(heal_state.item_prompt.is_none());
    assert_eq!(heal_state.mana, mana_before - 4);
    assert_eq!(heal_state.hit_points, 1 + 8 + wisdom / 2);
    assert_eq!(heal_state.turn, turn_before + 1);
    let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("healing spell restores"), "{msg}");

    // Full health refuses the spell without spending mana or a turn.
    heal_state.hit_points = heal_state.max_hp();
    let mana_before = heal_state.mana;
    let turn_before = heal_state.turn;
    assert!(!heal_state.cast(b'h', 0, 0));
    assert_eq!(heal_state.mana, mana_before);
    assert_eq!(heal_state.turn, turn_before);
    let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("full health"), "{msg}");

    // Low mana refuses the spell.
    heal_state.hit_points = 1;
    heal_state.mana = 4 - 1;
    assert!(!heal_state.cast(b'h', 0, 0));
    assert_eq!(heal_state.hit_points, 1);
    assert_eq!(heal_state.mana, 4 - 1);
    let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Not enough mana"), "{msg}");

    let mut wizard = DungeonState::new_with_seed(282);
    wizard.select_class(CharacterClass::Wizard);
    wizard.hit_points = 1;
    wizard.mana = wizard.max_mana();
    let mana_before = wizard.mana;
    let turn_before = wizard.turn;
    tick_keys(&mut wizard, b"c");
    tick_keys(&mut wizard, b"h");
    assert_eq!(wizard.hit_points, 1);
    assert_eq!(wizard.mana, mana_before);
    assert_eq!(wizard.turn, turn_before);
    let msg = core::str::from_utf8(wizard.messages.last().unwrap()).unwrap();
    assert!(msg.contains("do not know"), "{msg}");

    let mut paladin = DungeonState::new_with_seed(283);
    paladin.select_class(CharacterClass::Paladin);
    paladin.tiles = vec![TILE_ROOM; W * H];
    paladin.lit = vec![true; W * H];
    paladin.monsters.clear();
    paladin.px = 10;
    paladin.py = 10;
    paladin.monsters.push(Monster {
        x: 13,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 0,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Skeleton,
    });
    let mana_before = paladin.mana;
    tick_keys(&mut paladin, b"c");
    tick_keys(&mut paladin, b"m");
    assert_eq!(paladin.mana, mana_before);
    let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
    assert!(msg.contains("do not know"), "{msg}");
}

#[test]
fn wizard_and_paladin_regenerate_mana_from_their_casting_stat() {
    let mut wizard = DungeonState::new_with_seed(284);
    wizard.select_class(CharacterClass::Wizard);
    wizard.monsters.clear();
    wizard.intelligence = 12;
    let period_int_12 = wizard.mana_regeneration_period();
    wizard.intelligence = 24;
    let period_int_24 = wizard.mana_regeneration_period();
    assert!(period_int_24 < period_int_12);
    assert!(period_int_12 >= 2);
    let period = wizard.mana_regeneration_period() as u64;
    wizard.mana = wizard.max_mana() - 5;
    let before = wizard.mana;
    wizard.turn = period - 1;
    wizard.end_turn();
    assert_eq!(wizard.mana, before + 1);
    wizard.mana = wizard.max_mana();
    wizard.turn = period - 1;
    wizard.end_turn();
    assert_eq!(wizard.mana, wizard.max_mana());

    let mut paladin = DungeonState::new_with_seed(285);
    paladin.select_class(CharacterClass::Paladin);
    paladin.monsters.clear();
    paladin.wisdom = 10;
    let period_wis_10 = paladin.mana_regeneration_period();
    paladin.wisdom = 20;
    let period_wis_20 = paladin.mana_regeneration_period();
    assert!(period_wis_20 < period_wis_10);
    assert!(period_wis_20 >= 3);
    let period = paladin.mana_regeneration_period() as u64;
    paladin.mana = paladin.max_mana() - 5;
    let before = paladin.mana;
    paladin.turn = period - 1;
    paladin.end_turn();
    assert_eq!(paladin.mana, before + 1);

    let mut cleric = DungeonState::new_with_seed(287);
    cleric.select_class(CharacterClass::Cleric);
    cleric.monsters.clear();
    cleric.wisdom = 12;
    let period_wis_12 = cleric.mana_regeneration_period();
    cleric.wisdom = 24;
    let period_wis_24 = cleric.mana_regeneration_period();
    assert!(period_wis_24 < period_wis_12);
    let period = cleric.mana_regeneration_period() as u64;
    cleric.mana = cleric.max_mana() - 5;
    let before = cleric.mana;
    cleric.turn = period - 1;
    cleric.end_turn();
    assert_eq!(cleric.mana, before + 1);

    let mut warrior = DungeonState::new_with_seed(286);
    warrior.select_class(CharacterClass::Warrior);
    warrior.monsters.clear();
    assert_eq!(warrior.mana_regeneration_period(), 0);
    warrior.turn = 9;
    warrior.end_turn();
    assert_eq!(warrior.mana, 0);
}

#[test]
fn wizard_magic_missile_spends_mana_and_grows_with_level() {
    let mut state = DungeonState::new_with_seed(274);
    state.select_class(CharacterClass::Wizard);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 10;
    state.py = 10;
    state.level = 1;
    state.mana = state.max_mana();
    state.monsters.push(Monster {
        x: 13,
        y: 10,
        hp: 100,
        max_hp: 100,
        attack: 0,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Skeleton,
    });

    tick_keys(&mut state, b"c");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("Cast which spell")));
    tick_keys(&mut state, b"m");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::SpellTarget(b'm'))));
    let mana_before = state.mana;
    let hp_before = state.monsters[0].hp;
    let turn_before = state.turn;
    tick_keys(&mut state, b"l");
    assert!(state.item_prompt.is_none());
    assert_eq!(state.mana, mana_before - 3);
    let damage = hp_before - state.monsters[0].hp;
    let int_bonus = state.intelligence.max(0) / 4;
    assert!(
        (2 + int_bonus..=5 + int_bonus).contains(&damage),
        "level 1 magic missile dealt {damage}"
    );
    assert_eq!(state.turn, turn_before + 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("magic missile hits the skeleton"), "{msg}");

    // Missing in a direction costs no mana and takes no turn.
    let mana_before = state.mana;
    let hp_before = state.monsters[0].hp;
    let turn_before = state.turn;
    tick_keys(&mut state, b"c");
    tick_keys(&mut state, b"m");
    tick_keys(&mut state, b"h");
    assert_eq!(state.mana, mana_before);
    assert_eq!(state.monsters[0].hp, hp_before);
    assert_eq!(state.turn, turn_before);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no visible target"), "{msg}");

    // A wall between wizard and monster blocks the spell.
    state.tiles[10 * W + 12] = TILE_WALL;
    let mana_before = state.mana;
    assert!(!state.cast(b'm', 1, 0));
    assert_eq!(state.mana, mana_before);
    state.tiles[10 * W + 12] = TILE_ROOM;

    // Damage grows with wizard level.
    state.level = 5;
    state.mana = state.max_mana();
    let hp_before = state.monsters[0].hp;
    assert!(state.cast(b'm', 1, 0));
    let damage = hp_before - state.monsters[0].hp;
    let int_bonus = state.intelligence.max(0) / 4;
    assert!(
        (6 + int_bonus..=9 + int_bonus).contains(&damage),
        "level 5 magic missile dealt {damage}"
    );

    // Low mana refuses the spell.
    state.mana = 3 - 1;
    let hp_before = state.monsters[0].hp;
    assert!(!state.cast(b'm', 1, 0));
    assert_eq!(state.monsters[0].hp, hp_before);
    assert_eq!(state.mana, 3 - 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Not enough mana"), "{msg}");

    // A killing magic missile follows the normal death/loot path.
    state.monsters[0].hp = 1;
    state.mana = state.max_mana();
    let xp_before = state.xp;
    assert!(state.cast(b'm', 1, 0));
    assert!(!state.monsters[0].is_alive());
    assert_eq!(state.xp, xp_before);

    let mut warrior = DungeonState::new_with_seed(275);
    warrior.select_class(CharacterClass::Warrior);
    warrior.tiles = vec![TILE_ROOM; W * H];
    warrior.lit = vec![true; W * H];
    warrior.monsters.clear();
    warrior.px = 10;
    warrior.py = 10;
    warrior.mana = 10;
    warrior.monsters.push(Monster {
        x: 13,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 0,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Skeleton,
    });
    assert!(!warrior.cast(b'm', 1, 0));
    assert_eq!(warrior.mana, 10);
    let msg = core::str::from_utf8(warrior.messages.last().unwrap()).unwrap();
    assert!(msg.contains("do not know that spell"), "{msg}");
}

#[test]
fn cleric_has_wisdom_mana_and_heal_cure_spells() {
    let mut picked = DungeonState::new_with_seed(290);
    tick_keys(&mut picked, b"c");
    assert!(!picked.choosing_class);
    assert_eq!(picked.class, CharacterClass::Cleric);

    let mut state = DungeonState::new_with_seed(291);
    state.select_class(CharacterClass::Cleric);
    assert_eq!(state.class.label(), "Cleric");
    assert_eq!(state.class.short_label(), "CLR");
    assert_eq!(CharacterClass::from_u8(4), Some(CharacterClass::Cleric));
    assert!((12..=15).contains(&state.wisdom));
    assert_eq!(state.max_mana(), state.wisdom * 2);
    assert_eq!(state.mana, state.max_mana());
    let base_mana = state.max_mana();
    state.wisdom += 1;
    assert_eq!(state.max_mana(), base_mana + 2);
    state.wisdom -= 1;
    let hud = state.format_hud();
    assert!(hud.contains("Cleric"), "{hud}");
    assert!(hud.contains("MP "), "{hud}");

    let base_mana = state.max_mana();
    state.gain_xp(20);
    assert_eq!(state.level, 2);
    assert_eq!(state.max_mana(), base_mana + 4);
    assert_eq!(state.mana, base_mana + 4);

    let mut heal = DungeonState::new_with_seed(292);
    heal.select_class(CharacterClass::Cleric);
    heal.monsters.clear();
    heal.items.clear();
    heal.equipment = [None; SLOT_COUNT];
    heal.hit_points = 1;
    heal.mana = heal.max_mana();
    let wisdom = heal.wisdom;
    let mana_before = heal.mana;
    tick_keys(&mut heal, b"c");
    tick_keys(&mut heal, b"h");
    assert_eq!(heal.mana, mana_before - 4);
    assert_eq!(heal.hit_points, 1 + 8 + wisdom / 2);
    let msg = core::str::from_utf8(heal.messages.last().unwrap()).unwrap();
    assert!(msg.contains("healing spell restores"), "{msg}");

    let mut cures = DungeonState::new_with_seed(293);
    cures.select_class(CharacterClass::Cleric);
    cures.monsters.clear();
    cures.items.clear();
    cures.diseased = true;
    let mana_before = cures.mana;
    let turn_before = cures.turn;
    tick_keys(&mut cures, b"c");
    tick_keys(&mut cures, b"d");
    assert!(!cures.diseased);
    assert_eq!(cures.mana, mana_before - 3);
    assert_eq!(cures.turn, turn_before + 1);
    let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
    assert!(msg.contains("disease is cured"), "{msg}");

    // Cure Disease does nothing when healthy.
    let mana_before = cures.mana;
    let turn_before = cures.turn;
    tick_keys(&mut cures, b"c");
    tick_keys(&mut cures, b"d");
    assert_eq!(cures.mana, mana_before);
    assert_eq!(cures.turn, turn_before);
    let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
    assert!(msg.contains("not diseased"), "{msg}");

    cures.poisoned_turns = 4;
    let mana_before = cures.mana;
    let turn_before = cures.turn;
    tick_keys(&mut cures, b"c");
    tick_keys(&mut cures, b"p");
    assert_eq!(cures.poisoned_turns, 0);
    assert_eq!(cures.mana, mana_before - 3);
    assert_eq!(cures.turn, turn_before + 1);
    let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
    assert!(msg.contains("poison leaves your body"), "{msg}");

    // Cure Poison does nothing when not poisoned.
    let mana_before = cures.mana;
    let turn_before = cures.turn;
    tick_keys(&mut cures, b"c");
    tick_keys(&mut cures, b"p");
    assert_eq!(cures.mana, mana_before);
    assert_eq!(cures.turn, turn_before);

    // Low mana refuses Cure Disease.
    cures.diseased = true;
    cures.mana = 3 - 1;
    tick_keys(&mut cures, b"c");
    tick_keys(&mut cures, b"d");
    assert!(cures.diseased);
    assert_eq!(cures.mana, 3 - 1);
    let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Not enough mana"), "{msg}");

    // A Paladin knows neither cure spell.
    let mut paladin = DungeonState::new_with_seed(294);
    paladin.select_class(CharacterClass::Paladin);
    paladin.monsters.clear();
    paladin.diseased = true;
    paladin.poisoned_turns = 3;
    let mana_before = paladin.mana;
    tick_keys(&mut paladin, b"c");
    tick_keys(&mut paladin, b"d");
    assert!(paladin.diseased);
    assert_eq!(paladin.mana, mana_before);
    let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
    assert!(msg.contains("do not know"), "{msg}");
}

#[test]
fn smite_unlocks_for_clerics_at_3_and_paladins_at_5_with_less_paladin_damage() {
    let setup = |class: CharacterClass, level: u32, seed: u64| {
        let mut state = DungeonState::new_with_seed(seed);
        state.select_class(class);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 10;
        state.py = 10;
        state.level = level;
        state.mana = state.max_mana();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 100,
            max_hp: 100,
            attack: 0,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Ogre,
        });
        state
    };

    let mut cleric2 = setup(CharacterClass::Cleric, 2, 295);
    tick_keys(&mut cleric2, b"c");
    let raw = core::str::from_utf8(cleric2.messages.last().unwrap()).unwrap();
    assert!(!raw.contains("Smite"), "{raw}");
    let mana_before = cleric2.mana;
    tick_keys(&mut cleric2, b"s");
    assert_eq!(cleric2.mana, mana_before);
    let msg = core::str::from_utf8(cleric2.messages.last().unwrap()).unwrap();
    assert!(msg.contains("not learned Smite"), "{msg}");

    let mut cleric3 = setup(CharacterClass::Cleric, 3, 296);
    tick_keys(&mut cleric3, b"c");
    let raw = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
    assert!(raw.contains("Smite"), "{raw}");
    tick_keys(&mut cleric3, b"s");
    assert!(matches!(cleric3.item_prompt, Some(ItemPrompt::SpellTarget(b's'))));
    let mana_before = cleric3.mana;
    let turn_before = cleric3.turn;
    tick_keys(&mut cleric3, b"l");
    assert_eq!(cleric3.turn, turn_before + 1);
    assert_eq!(cleric3.mana, mana_before - 5);
    let cleric_damage = 100 - cleric3.monsters[0].hp;
    assert!(
        (5..=15).contains(&cleric_damage),
        "cleric level 3 smite damage {cleric_damage}"
    );
    let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
    assert!(msg.contains("holy damage"), "{msg}");

    // Smite needs an adjacent target and does not spend mana or a turn
    // when aimed at empty space.
    let mana_before = cleric3.mana;
    let turn_before = cleric3.turn;
    tick_keys(&mut cleric3, b"c");
    tick_keys(&mut cleric3, b"s");
    tick_keys(&mut cleric3, b"h");
    assert_eq!(cleric3.mana, mana_before);
    assert_eq!(cleric3.turn, turn_before);
    let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no adjacent enemy"), "{msg}");

    // Skeleton vulnerability to holy doubles Smite damage.
    cleric3.monsters[0].kind = MonsterKind::Skeleton;
    cleric3.monsters[0].hp = 100;
    cleric3.mana = cleric3.max_mana();
    assert!(cleric3.cast(b's', 1, 0));
    let skeleton_damage = 100 - cleric3.monsters[0].hp;
    assert!(
        (10..=30).contains(&skeleton_damage) && skeleton_damage % 2 == 0,
        "skeleton smite damage {skeleton_damage}"
    );
    let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
    assert!(msg.contains("vulnerable to holy damage"), "{msg}");

    let mut paladin4 = setup(CharacterClass::Paladin, 4, 297);
    tick_keys(&mut paladin4, b"c");
    let raw = core::str::from_utf8(paladin4.messages.last().unwrap()).unwrap();
    assert!(!raw.contains("Smite"), "{raw}");
    tick_keys(&mut paladin4, b"s");
    let msg = core::str::from_utf8(paladin4.messages.last().unwrap()).unwrap();
    assert!(msg.contains("level 5"), "{msg}");

    let mut paladin5 = setup(CharacterClass::Paladin, 5, 298);
    tick_keys(&mut paladin5, b"c");
    let raw = core::str::from_utf8(paladin5.messages.last().unwrap()).unwrap();
    assert!(raw.contains("Smite"), "{raw}");
    tick_keys(&mut paladin5, b"s");
    let mana_before = paladin5.mana;
    tick_keys(&mut paladin5, b"l");
    assert_eq!(paladin5.mana, mana_before - 5);
    let paladin_damage = 100 - paladin5.monsters[0].hp;
    assert!(
        (3..=8).contains(&paladin_damage),
        "paladin level 5 smite damage {paladin_damage}"
    );
    assert!(
        paladin_damage <= 8 && cleric_damage >= 5 && paladin_damage < 15,
        "paladin smite should be weaker than cleric smite ({paladin_damage} vs {cleric_damage})"
    );
}

fn spell_combat_state(seed: u64, class: CharacterClass, level: u32) -> DungeonState {
    let mut state = DungeonState::new_with_seed(seed);
    state.select_class(class);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 10;
    state.py = 10;
    state.level = level;
    state.mana = state.max_mana();
    state
}

fn push_test_monster(state: &mut DungeonState, x: usize, y: usize, kind: MonsterKind, hp: i32) {
    state.monsters.push(Monster {
        x,
        y,
        hp,
        max_hp: hp,
        attack: 4,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind,
    });
}

#[test]
fn wizard_firebolt_respects_fire_immunity_and_targeting() {
    let mut state = spell_combat_state(300, CharacterClass::Wizard, 1);
    push_test_monster(&mut state, 14, 10, MonsterKind::Ogre, 100);
    let mana_before = state.mana;
    assert!(state.cast(b'f', 1, 0));
    assert_eq!(state.mana, mana_before - 2);
    let damage = 100 - state.monsters[0].hp;
    let int_bonus = state.intelligence.max(0) / 3;
    assert!(
        (1 + int_bonus..=6 + int_bonus).contains(&damage),
        "level 1 firebolt dealt {damage}"
    );
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("firebolt hits the ogre"), "{msg}");
    assert!(msg.contains("fire damage"), "{msg}");

    let mana_before = state.mana;
    let hp_before = state.monsters[0].hp;
    assert!(!state.cast(b'f', -1, 0));
    assert_eq!(state.mana, mana_before);
    assert_eq!(state.monsters[0].hp, hp_before);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no visible target"), "{msg}");

    state.monsters[0].kind = MonsterKind::FireImp;
    state.monsters[0].hp = 100;
    state.mana = state.max_mana();
    let mana_before = state.mana;
    assert!(state.cast(b'f', 1, 0));
    assert_eq!(state.monsters[0].hp, 100);
    assert_eq!(state.mana, mana_before - 2);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("immune to fire damage"), "{msg}");

    state.monsters[0].kind = MonsterKind::FrostTroll;
    state.mana = state.max_mana();
    assert!(state.cast(b'f', 1, 0));
    let damage = 100 - state.monsters[0].hp;
    let int_bonus = state.intelligence.max(0) / 3;
    assert!(
        ((1 + int_bonus) * 2..=(6 + int_bonus) * 2).contains(&damage) && damage % 2 == 0,
        "fire-vulnerable firebolt dealt {damage}"
    );
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("vulnerable to fire damage"), "{msg}");
}

#[test]
fn wizard_shield_sleep_blink_and_drain_life_work() {
    // Shield: +4 AC for 4 turns.
    let mut state = spell_combat_state(301, CharacterClass::Wizard, 2);
    let base_ac = state.armor_class();
    let mana_before = state.mana;
    assert!(state.cast(b's', 0, 0));
    assert_eq!(state.mana, mana_before - 4);
    assert_eq!(state.shield_turns, SHIELD_DURATION);
    assert_eq!(state.armor_class(), base_ac + 4);
    for _ in 0..SHIELD_DURATION {
        state.end_turn();
    }
    assert_eq!(state.shield_turns, 0);
    assert_eq!(state.armor_class(), base_ac);

    // Sleep: target falls asleep, skips turns, and wakes when damaged.
    let mut sleep = spell_combat_state(302, CharacterClass::Wizard, 3);
    push_test_monster(&mut sleep, 14, 10, MonsterKind::Ogre, 100);
    let mana_before = sleep.mana;
    assert!(sleep.cast(b'z', 1, 0));
    assert_eq!(sleep.mana, mana_before - 5);
    assert_eq!(sleep.monsters[0].sleep_turns, 3 + 3 / 2);
    let msg = core::str::from_utf8(sleep.messages.last().unwrap()).unwrap();
    assert!(msg.contains("falls asleep"), "{msg}");
    sleep.hit_points = 100;
    sleep.monsters[0].x = 11;
    sleep.monster_turn(0);
    assert_eq!(sleep.hit_points, 100, "sleeping monster must skip its action");
    assert_eq!(sleep.monsters[0].sleep_turns, 3 + 3 / 2 - 1);
    sleep.monsters[0].x = 14;
    sleep.mana = sleep.max_mana();
    sleep.rng = rng_with_first_d20(20);
    assert!(sleep.cast(b'f', 1, 0));
    assert_eq!(sleep.monsters[0].sleep_turns, 0, "damage should wake the monster");

    // Blink: moves up to 6 spaces, stops before walls/monsters, and
    // fizzles for free when blocked.
    let mut blink = spell_combat_state(303, CharacterClass::Wizard, 4);
    let mana_before = blink.mana;
    assert!(blink.cast(b'b', 1, 0));
    assert_eq!((blink.px, blink.py), (16, 10));
    assert_eq!(blink.mana, mana_before - 5);
    blink.px = 10;
    blink.py = 10;
    blink.mana = blink.max_mana();
    push_test_monster(&mut blink, 13, 10, MonsterKind::Ogre, 100);
    assert!(blink.cast(b'b', 1, 0));
    assert_eq!((blink.px, blink.py), (12, 10));
    blink.monsters.clear();
    blink.px = 10;
    blink.py = 10;
    blink.tiles[10 * W + 11] = TILE_WALL;
    let mana_before = blink.mana;
    assert!(!blink.cast(b'b', 1, 0));
    assert_eq!((blink.px, blink.py), (10, 10));
    assert_eq!(blink.mana, mana_before);
    let msg = core::str::from_utf8(blink.messages.last().unwrap()).unwrap();
    assert!(msg.contains("fizzles"), "{msg}");

    // Drain Life: necrotic damage heals half the actual damage dealt.
    let mut drain = spell_combat_state(304, CharacterClass::Wizard, 5);
    push_test_monster(&mut drain, 11, 10, MonsterKind::Ogre, 100);
    drain.hit_points = 1;
    let max_hp = drain.max_hp();
    let mana_before = drain.mana;
    assert!(drain.cast(b'd', 1, 0));
    assert_eq!(drain.mana, mana_before - 6);
    let damage = 100 - drain.monsters[0].hp;
    assert!((7..=17).contains(&damage), "level 5 drain life dealt {damage}");
    let expected_heal = (damage / 2).max(1).min(max_hp - 1);
    assert_eq!(drain.hit_points, 1 + expected_heal);
    let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
    assert!(msg.contains("drain life hits the ogre"), "{msg}");
    assert!(msg.contains("restoring"), "{msg}");

    drain.monsters[0].kind = MonsterKind::Wraith;
    drain.monsters[0].hp = 100;
    drain.hit_points = 1;
    drain.mana = drain.max_mana();
    assert!(drain.cast(b'd', 1, 0));
    assert_eq!(drain.monsters[0].hp, 100);
    assert_eq!(drain.hit_points, 1);
    let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
    assert!(msg.contains("immune to necrotic damage"), "{msg}");

    drain.monsters.clear();
    drain.mana = drain.max_mana();
    let mana_before = drain.mana;
    assert!(!drain.cast(b'd', 1, 0));
    assert_eq!(drain.mana, mana_before);
    let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no adjacent enemy"), "{msg}");
}

#[test]
fn cleric_sacred_flame_light_and_turn_undead_work() {
    let mut flame = spell_combat_state(305, CharacterClass::Cleric, 1);
    push_test_monster(&mut flame, 14, 10, MonsterKind::Ogre, 100);
    let mana_before = flame.mana;
    assert!(flame.cast(b'f', 1, 0));
    assert_eq!(flame.mana, mana_before - 3);
    let damage = 100 - flame.monsters[0].hp;
    let wis_bonus = flame.wisdom.max(0) / 2;
    assert!(
        (1 + wis_bonus..=6 + wis_bonus).contains(&damage),
        "sacred flame dealt {damage}"
    );
    let msg = core::str::from_utf8(flame.messages.last().unwrap()).unwrap();
    assert!(msg.contains("sacred flame hits the ogre"), "{msg}");
    assert!(msg.contains("radiant damage"), "{msg}");

    flame.monsters[0].kind = MonsterKind::Skeleton;
    flame.monsters[0].hp = 100;
    flame.mana = flame.max_mana();
    assert!(flame.cast(b'f', 1, 0));
    let damage = 100 - flame.monsters[0].hp;
    let wis_bonus = flame.wisdom.max(0) / 2;
    assert!(
        ((1 + wis_bonus) * 2..=(6 + wis_bonus) * 2).contains(&damage) && damage % 2 == 0,
        "skeleton sacred flame damage {damage}"
    );
    let msg = core::str::from_utf8(flame.messages.last().unwrap()).unwrap();
    assert!(msg.contains("vulnerable to radiant damage"), "{msg}");

    // Light: temporary +5 light radius reveals dark squares.
    let mut light = spell_combat_state(306, CharacterClass::Cleric, 2);
    light.lit = vec![false; W * H];
    let base_radius = light.light_radius();
    let mana_before = light.mana;
    assert!(light.cast(b'l', 0, 0));
    assert_eq!(light.mana, mana_before - 2);
    assert_eq!(light.light_spell_turns, LIGHT_SPELL_DURATION);
    assert_eq!(light.light_radius(), base_radius + 5);
    let visibility = light.compute_visibility();
    assert!(visibility[10 * W + 14], "light spell should reveal nearby dark squares");
    for _ in 0..LIGHT_SPELL_DURATION {
        light.end_turn();
    }
    assert_eq!(light.light_spell_turns, 0);
    assert_eq!(light.light_radius(), base_radius);

    // Turn Undead: nearby undead take doubled holy damage and lose their
    // next action; non-undead and distant monsters are unaffected.
    let mut turn = spell_combat_state(307, CharacterClass::Cleric, 3);
    push_test_monster(&mut turn, 12, 10, MonsterKind::Skeleton, 100);
    push_test_monster(&mut turn, 13, 10, MonsterKind::Wraith, 100);
    push_test_monster(&mut turn, 11, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut turn, 20, 10, MonsterKind::Skeleton, 100);
    let mana_before = turn.mana;
    assert!(turn.cast(b't', 0, 0));
    assert_eq!(turn.mana, mana_before - 5);
    let skeleton_damage = 100 - turn.monsters[0].hp;
    assert_eq!(100 - turn.monsters[1].hp, skeleton_damage);
    assert!(
        (4..=24).contains(&skeleton_damage) && skeleton_damage % 2 == 0,
        "turn undead damage {skeleton_damage}"
    );
    assert_eq!(turn.monsters[2].hp, 100);
    assert_eq!(turn.monsters[3].hp, 100);
    assert_eq!(turn.monsters[0].sleep_turns, 1);
    assert_eq!(turn.monsters[1].sleep_turns, 1);
    assert_eq!(turn.monsters[2].sleep_turns, 0);
    let msg = core::str::from_utf8(turn.messages.last().unwrap()).unwrap();
    assert!(msg.contains("turn undead sears 2 undead"), "{msg}");
    assert!(msg.contains("holy damage"), "{msg}");

    turn.monsters[0].x = 11;
    turn.monsters[0].y = 10;
    turn.monsters[1].x = 30;
    turn.monsters[2].x = 30;
    turn.monsters[2].y = 30;
    turn.monsters[3].x = 30;
    turn.monsters[3].y = 30;
    turn.hit_points = 100;
    turn.monster_turn(0);
    assert_eq!(turn.hit_points, 100, "turned undead should lose its next action");
    assert_eq!(turn.monsters[0].sleep_turns, 0);
    turn.rng = rng_with_first_d20(20);
    turn.monster_turn(0);
    assert!(turn.hit_points < 100, "undead should act again after losing one action");

    turn.monsters.clear();
    turn.mana = turn.max_mana();
    let mana_before = turn.mana;
    assert!(!turn.cast(b't', 0, 0));
    assert_eq!(turn.mana, mana_before);
    let msg = core::str::from_utf8(turn.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no undead within 3 squares"), "{msg}");
}

#[test]
fn bless_and_divine_ward_buff_attacks_and_ac() {
    let mut paladin = spell_combat_state(308, CharacterClass::Paladin, 3);
    let mana_before = paladin.mana;
    assert!(paladin.cast(b'b', 0, 0));
    assert_eq!(paladin.mana, mana_before - 5);
    assert_eq!(paladin.bless_turns, BLESS_DURATION);
    let weapon = Gear::new(ItemKind::IronLongsword);
    let parts = paladin.weapon_damage_parts(Some(weapon), false);
    assert_eq!(parts.bless, 2);
    paladin.rng = rng_with_first_d20(10);
    let (raw, magic, bless) = paladin.player_attack_roll(Some(weapon));
    assert_eq!(raw, 10);
    assert_eq!(magic, 0);
    assert_eq!(bless, 2);
    for _ in 0..BLESS_DURATION {
        paladin.end_turn();
    }
    assert_eq!(paladin.bless_turns, 0);

    let mut ward = spell_combat_state(309, CharacterClass::Paladin, 2);
    let base_ac = ward.armor_class();
    let mana_before = ward.mana;
    assert!(ward.cast(b'w', 0, 0));
    assert_eq!(ward.mana, mana_before - 4);
    assert_eq!(ward.divine_ward_turns, DIVINE_WARD_DURATION);
    assert_eq!(ward.armor_class(), base_ac + 3);
    for _ in 0..DIVINE_WARD_DURATION {
        ward.end_turn();
    }
    assert_eq!(ward.divine_ward_turns, 0);
    assert_eq!(ward.armor_class(), base_ac);
}

#[test]
fn new_spells_unlock_at_the_appropriate_class_levels() {
    let mut wizard = DungeonState::new_with_seed(310);
    wizard.select_class(CharacterClass::Wizard);
    let prompt = wizard.cast_prompt_text();
    assert!(prompt.contains("Firebolt"), "{prompt}");
    for spell in ["Shield", "Sleep", "Blink", "Drain Life"] {
        assert!(!prompt.contains(spell), "level 1 wizard prompt: {prompt}");
    }
    wizard.level = 2;
    assert!(wizard.cast_prompt_text().contains("Shield"));
    wizard.level = 3;
    assert!(wizard.cast_prompt_text().contains("Sleep"));
    wizard.level = 4;
    assert!(wizard.cast_prompt_text().contains("Blink"));
    wizard.level = 5;
    assert!(wizard.cast_prompt_text().contains("Drain Life"));

    let mut cleric = DungeonState::new_with_seed(311);
    cleric.select_class(CharacterClass::Cleric);
    let prompt = cleric.cast_prompt_text();
    assert!(prompt.contains("Sacred Flame"), "{prompt}");
    for spell in ["Light", "Smite", "Turn Undead", "Bless"] {
        assert!(!prompt.contains(spell), "level 1 cleric prompt: {prompt}");
    }
    cleric.level = 2;
    assert!(cleric.cast_prompt_text().contains("Light"));
    cleric.level = 3;
    let prompt = cleric.cast_prompt_text();
    assert!(prompt.contains("Smite"), "{prompt}");
    assert!(prompt.contains("Turn Undead"), "{prompt}");
    cleric.level = 4;
    assert!(cleric.cast_prompt_text().contains("Bless"));

    let mut paladin = DungeonState::new_with_seed(312);
    paladin.select_class(CharacterClass::Paladin);
    let prompt = paladin.cast_prompt_text();
    for spell in ["Divine Ward", "Bless", "Smite"] {
        assert!(!prompt.contains(spell), "level 1 paladin prompt: {prompt}");
    }
    paladin.level = 2;
    assert!(paladin.cast_prompt_text().contains("Divine Ward"));
    paladin.level = 3;
    assert!(paladin.cast_prompt_text().contains("Bless"));
    paladin.level = 5;
    assert!(paladin.cast_prompt_text().contains("Smite"));

    // Using an unlearned spell through the prompt costs nothing.
    let mut low = DungeonState::new_with_seed(313);
    low.select_class(CharacterClass::Wizard);
    low.monsters.clear();
    low.mana = low.max_mana();
    let mana_before = low.mana;
    tick_keys(&mut low, b"c");
    tick_keys(&mut low, b"s");
    assert_eq!(low.mana, mana_before);
    assert!(low.item_prompt.is_none());
    let msg = core::str::from_utf8(low.messages.last().unwrap()).unwrap();
    assert!(msg.contains("not learned Shield"), "{msg}");
}

#[test]
fn level_ten_prompts_for_a_path_and_changes_the_class_title() {
    let mut state = DungeonState::new_with_seed(320);
    state.select_class(CharacterClass::Warrior);
    state.gain_xp(DungeonState::xp_for_next_level(9));
    assert_eq!(state.level, 10);
    assert!(state.choosing_path);
    assert_eq!(state.class_title(), "Warrior");
    tick_keys(&mut state, b"f");
    assert!(!state.choosing_path);
    assert_eq!(state.class_path, Some(ClassPath::Berserker));
    assert_eq!(state.class_title(), "Berserker");
    assert_eq!(state.class_short_title(), "BER");
    assert!(state.format_hud().contains("Berserker"));

    let mut paladin = DungeonState::new_with_seed(321);
    paladin.select_class(CharacterClass::Paladin);
    paladin.gain_xp(DungeonState::xp_for_next_level(9));
    assert!(paladin.choosing_path);
    tick_keys(&mut paladin, b"g");
    assert_eq!(paladin.class_path, Some(ClassPath::Warden));
    assert_eq!(paladin.class_title(), "Warden");
    assert_eq!(paladin.class_short_title(), "WRD");

    for class in [
        CharacterClass::Warrior,
        CharacterClass::Rogue,
        CharacterClass::Paladin,
        CharacterClass::Wizard,
        CharacterClass::Cleric,
    ] {
        let paths = ClassPath::for_class(class);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].class(), class);
        assert_eq!(paths[1].class(), class);
    }
}

#[test]
fn warrior_paths_berserker_and_bulwark_work() {
    let mut berserker = spell_combat_state(322, CharacterClass::Warrior, 10);
    berserker.select_path(ClassPath::Berserker);
    berserker.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    berserker.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelLongsword));
    let plan = berserker.attack_plan();
    assert!(plan.iter().all(|(_, _, penalized)| !*penalized));
    berserker.hit_points = 1;
    let parts = berserker.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
    assert_eq!(parts.bless, 2);
    berserker.hit_points = berserker.max_hp();
    let speed_before = berserker.effective_speed();
    assert!(berserker.cast(b'r', 0, 0));
    assert_eq!(berserker.path_buff_turns, 5);
    assert_eq!(berserker.path_cooldown, 6);
    assert_eq!(berserker.effective_speed(), speed_before + 2);
    assert!(!berserker.cast(b'r', 0, 0));
    berserker.hit_points = berserker.max_hp() - 5;
    let hp_before = berserker.hit_points;
    berserker.monsters.clear();
    berserker.handle_monster_death(2, 2, MonsterKind::Rat, "rat");
    assert!(berserker.hit_points > hp_before);

    let mut bulwark = spell_combat_state(323, CharacterClass::Warrior, 10);
    bulwark.select_path(ClassPath::Bulwark);
    bulwark.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelShield));
    let saved_path = bulwark.class_path;
    bulwark.class_path = None;
    let without_path_ac = bulwark.armor_class();
    bulwark.class_path = saved_path;
    assert_eq!(bulwark.armor_class(), without_path_ac + 2);
    let after_soak = (5 - bulwark.armor_soak_vs(DamageType::Bludgeoning)).max(0);
    let (dealt, _, _) = bulwark.mitigate_incoming(5, DamageType::Bludgeoning);
    assert_eq!(dealt, after_soak.saturating_sub(1));
    let ac_before_stance = bulwark.armor_class();
    assert!(bulwark.cast(b'v', 0, 0));
    assert_eq!(bulwark.path_buff_turns, 5);
    assert_eq!(bulwark.armor_class(), ac_before_stance + 3);
    bulwark.path_cooldown = 0;
    bulwark.monsters.clear();
    push_test_monster(&mut bulwark, 11, 10, MonsterKind::Ogre, 100);
    let strength = bulwark.strength.max(0) / 2;
    assert!(bulwark.cast(b'b', 1, 0));
    let damage = 100 - bulwark.monsters[0].hp;
    assert!((1 + strength..=4 + strength).contains(&damage));
    assert_eq!(bulwark.monsters[0].sleep_turns, 1);
    assert_eq!(bulwark.path_cooldown, 4);
    let msg = core::str::from_utf8(bulwark.messages.last().unwrap()).unwrap();
    assert!(msg.contains("shield bash") && msg.contains("stuns"), "{msg}");
}

#[test]
fn rogue_paths_assassin_and_shadowdancer_work() {
    let make_attacker = |seed: u64, path: Option<ClassPath>| {
        let mut state = spell_combat_state(seed, CharacterClass::Rogue, 10);
        state.strength = 10;
        state.dexterity = 10;
        if let Some(path) = path {
            state.select_path(path);
        }
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::IronLongsword));
        push_test_monster(&mut state, 11, 10, MonsterKind::Ogre, 100);
        state.rng = rng_with_first_d20(20);
        state
    };
    let mut normal = make_attacker(324, None);
    normal.attack_monster(0);
    let normal_damage = 100 - normal.monsters[0].hp;
    let normal_msg = core::str::from_utf8(normal.messages.last().unwrap()).unwrap();
    assert!(normal_msg.contains("Sneak attack!"), "{normal_msg}");
    let mut assassin = make_attacker(325, Some(ClassPath::Assassin));
    assassin.attack_monster(0);
    let assassin_damage = 100 - assassin.monsters[0].hp;
    assert!(
        assassin_damage >= normal_damage + 5,
        "assassin {assassin_damage} vs normal {normal_damage}"
    );
    let msg = core::str::from_utf8(assassin.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Sneak attack!"), "{msg}");
    // Assassin upgrades Sneak Attack so it also applies to wounded targets.
    assassin.rng = rng_with_first_d20(20);
    assassin.attack_monster(0);
    let msg = core::str::from_utf8(assassin.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Sneak attack!"), "{msg}");

    let mut shadow = spell_combat_state(326, CharacterClass::Rogue, 10);
    shadow.select_path(ClassPath::Assassin);
    shadow.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut shadow, 13, 10, MonsterKind::Ogre, 100);
    assert!(shadow.cast(b's', 1, 0));
    assert_eq!((shadow.px, shadow.py), (12, 10));
    assert_eq!(shadow.path_cooldown, 4);
    assert!(shadow.monsters[0].hp < 100);
    let msg = core::str::from_utf8(shadow.messages.last().unwrap()).unwrap();
    assert!(msg.contains("shadow strike"), "{msg}");

    shadow.monsters.clear();
    shadow.path_cooldown = 0;
    push_test_monster(&mut shadow, 13, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut shadow, 14, 10, MonsterKind::Ogre, 100);
    assert!(shadow.cast(b'v', 1, 0));
    assert!(shadow.monsters[0].hp < 100);
    assert!(shadow.monsters[1].hp < 100);
    assert_eq!(shadow.path_cooldown, 4);
    let msg = core::str::from_utf8(shadow.messages.last().unwrap()).unwrap();
    assert!(msg.contains("venom cloud"), "{msg}");

    let mut dancer = spell_combat_state(327, CharacterClass::Rogue, 10);
    dancer.select_path(ClassPath::Shadowdancer);
    let saved_path = dancer.class_path;
    dancer.class_path = None;
    let base_speed = dancer.effective_speed();
    dancer.class_path = saved_path;
    assert_eq!(dancer.effective_speed(), base_speed + 1);
    let (dealt, _, _) = dancer.mitigate_incoming(3, DamageType::Slashing);
    assert!(dealt < 3, "Shadowdancer evasion should reduce damage");
    push_test_monster(&mut dancer, 12, 10, MonsterKind::Ogre, 100);
    assert!(dancer.cast(b'x', 0, 0));
    assert!(dancer.monsters[0].sleep_turns >= 1);
    assert_eq!(dancer.path_cooldown, 4);
    let msg = core::str::from_utf8(dancer.messages.last().unwrap()).unwrap();
    assert!(msg.contains("smoke"), "{msg}");
    dancer.path_cooldown = 0;
    let base_ac = dancer.armor_class();
    assert!(dancer.cast(b'm', 0, 0));
    assert_eq!(dancer.path_buff_turns, 5);
    assert_eq!(dancer.armor_class(), base_ac + 4);
}

#[test]
fn paladin_paths_crusader_and_warden_work() {
    let mut crusader = spell_combat_state(328, CharacterClass::Paladin, 10);
    crusader.select_path(ClassPath::Crusader);
    assert_eq!(crusader.mana_cost(crusader.spell(b's').unwrap()), 3);
    push_test_monster(&mut crusader, 11, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut crusader, 12, 10, MonsterKind::Ogre, 100);
    let mana_before = crusader.mana;
    assert!(crusader.cast(b's', 1, 0));
    assert_eq!(crusader.mana, mana_before - 3);
    assert!(crusader.monsters[0].hp < 100);
    assert!(crusader.monsters[1].hp < 100);
    let msg = core::str::from_utf8(crusader.messages.last().unwrap()).unwrap();
    assert!(msg.contains("splashes"), "{msg}");

    crusader.monsters.clear();
    push_test_monster(&mut crusader, 11, 10, MonsterKind::Ogre, 100);
    crusader.mana = crusader.max_mana();
    assert!(crusader.cast(b'e', 0, 0));
    assert_eq!(crusader.path_buff_turns, 5);
    crusader.end_turn();
    assert_eq!(crusader.monsters[0].hp, 98);
    assert_eq!(crusader.path_buff_turns, 4);
    let msg = core::str::from_utf8(crusader.messages.last().unwrap()).unwrap();
    assert!(msg.contains("consecrated ground"), "{msg}");

    let mut warden = spell_combat_state(329, CharacterClass::Paladin, 10);
    warden.select_path(ClassPath::Warden);
    warden.monsters.clear();
    warden.equipment = [None; SLOT_COUNT];
    warden.hit_points = 1;
    let max_hp = warden.max_hp();
    let wisdom = warden.wisdom;
    let mana_before = warden.mana;
    assert!(warden.cast(b'h', 0, 0));
    assert_eq!(warden.mana, mana_before - 4);
    assert_eq!(
        warden.hit_points,
        (1 + 8 + wisdom / 2 + 4).min(max_hp)
    );
    warden.mana = warden.max_mana();
    let base_ac = warden.armor_class();
    assert!(warden.cast(b'w', 0, 0));
    assert_eq!(warden.divine_ward_turns, DIVINE_WARD_DURATION + 2);
    assert_eq!(warden.armor_class(), base_ac + 5);
    warden.divine_ward_turns = 0;
    warden.mana = warden.max_mana();
    let base_ac = warden.armor_class();
    assert!(warden.cast(b'a', 0, 0));
    assert_eq!(warden.shield_turns, 5);
    assert_eq!(warden.armor_class(), base_ac + 4);
    warden.shield_turns = 0;
    warden.mana = warden.max_mana();
    let base_ac = warden.armor_class();
    assert!(warden.cast(b'e', 0, 0));
    assert_eq!(warden.path_buff_turns, 5);
    assert_eq!(warden.armor_class(), base_ac + 2);
}

#[test]
fn wizard_paths_arcanist_and_necromancer_work() {
    let mut arcanist = spell_combat_state(330, CharacterClass::Wizard, 10);
    arcanist.select_path(ClassPath::Arcanist);
    push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
    arcanist.mana = arcanist.max_mana();
    let mana_before = arcanist.mana;
    assert!(arcanist.cast(b'f', 1, 0));
    let damage = 100 - arcanist.monsters[0].hp;
    let int_bonus = arcanist.intelligence.max(0) / 3;
    assert!(
        (3 + int_bonus..=8 + int_bonus).contains(&damage),
        "arcanist firebolt {damage}"
    );
    assert_eq!(arcanist.mana, mana_before - 2);

    arcanist.monsters[0].hp = 100;
    arcanist.mana = arcanist.max_mana();
    assert!(arcanist.cast(b'm', 1, 0));
    let damage = 100 - arcanist.monsters[0].hp;
    let int_bonus = arcanist.intelligence.max(0) / 4;
    assert!(
        (13 + int_bonus..=16 + int_bonus).contains(&damage),
        "arcanist magic missile {damage}"
    );

    arcanist.monsters.clear();
    push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut arcanist, 14, 10, MonsterKind::Ogre, 100);
    arcanist.mana = arcanist.max_mana();
    let mana_before = arcanist.mana;
    assert!(arcanist.cast(b'q', 1, 0));
    assert_eq!(arcanist.mana, mana_before - 6);
    assert!(arcanist.monsters[0].hp < 100 && arcanist.monsters[1].hp < 100);
    let msg = core::str::from_utf8(arcanist.messages.last().unwrap()).unwrap();
    assert!(msg.contains("fireball explodes"), "{msg}");

    arcanist.monsters.clear();
    push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut arcanist, 14, 10, MonsterKind::Ogre, 100);
    arcanist.mana = arcanist.max_mana();
    assert!(arcanist.cast(b'l', 1, 0));
    assert!(arcanist.monsters[0].hp < 100 && arcanist.monsters[1].hp < 100);
    let msg = core::str::from_utf8(arcanist.messages.last().unwrap()).unwrap();
    assert!(msg.contains("chain lightning"), "{msg}");

    arcanist.mana = arcanist.max_mana();
    assert!(arcanist.cast(b'g', 0, 0));
    assert_eq!(arcanist.shield_turns, 6);
    assert_eq!(arcanist.divine_ward_turns, 6);
    arcanist.path_buff_turns = 0;
    arcanist.mana = arcanist.max_mana();
    let base_speed = arcanist.effective_speed();
    assert!(arcanist.cast(b'h', 0, 0));
    assert_eq!(arcanist.path_buff_turns, 5);
    assert_eq!(arcanist.effective_speed(), base_speed + 2);

    let mut necro = spell_combat_state(331, CharacterClass::Wizard, 10);
    necro.select_path(ClassPath::Necromancer);
    let (dealt, _, halved) = necro.mitigate_incoming(6, DamageType::Necrotic);
    assert!(halved);
    assert_eq!(dealt, 3);
    let (dealt, _, halved) = necro.mitigate_incoming(6, DamageType::Poison);
    assert!(halved);
    assert_eq!(dealt, 3);

    necro.monsters.clear();
    necro.mana = necro.max_mana() - 5;
    let mana_before = necro.mana;
    necro.handle_monster_death(2, 2, MonsterKind::Rat, "rat");
    assert_eq!(necro.mana, mana_before + 1);

    necro.monsters.clear();
    push_test_monster(&mut necro, 13, 10, MonsterKind::Ogre, 100);
    necro.mana = necro.max_mana();
    let mana_before = necro.mana;
    assert!(necro.cast(b'c', 1, 0));
    assert_eq!(necro.mana, mana_before - 4);
    assert!(necro.monsters[0].curse_turns > 0);
    let msg = core::str::from_utf8(necro.messages.last().unwrap()).unwrap();
    assert!(msg.contains("cursed"), "{msg}");

    necro.monsters.clear();
    let base_ac = necro.armor_class();
    necro.mana = necro.max_mana();
    assert!(necro.cast(b'a', 0, 0));
    assert_eq!(necro.path_buff_turns, 6);
    assert_eq!(necro.armor_class(), base_ac + 3);

    necro.monsters.clear();
    push_test_monster(&mut necro, 12, 10, MonsterKind::Rat, 10);
    necro.monsters[0].hp = 0;
    necro.mana = necro.max_mana();
    let mana_before = necro.mana;
    assert!(necro.cast(b'r', 0, 0));
    assert_eq!(necro.mana, mana_before - 6);
    assert!(necro.monsters[0].friendly);
    assert_eq!(necro.monsters[0].hp, 5);
    push_test_monster(&mut necro, 13, 10, MonsterKind::Ogre, 100);
    necro.monster_turn(0);
    assert!(necro.monsters[1].hp < 100);
    let msg = core::str::from_utf8(necro.messages.last().unwrap()).unwrap();
    assert!(msg.contains("undead ally"), "{msg}");
}

#[test]
fn cleric_paths_bishop_and_exorcist_work() {
    let mut bishop = spell_combat_state(332, CharacterClass::Cleric, 10);
    bishop.select_path(ClassPath::Bishop);
    assert_eq!(bishop.mana_cost(bishop.spell(b'h').unwrap()), 3);
    let saved_path = bishop.class_path;
    bishop.class_path = None;
    let base_light = bishop.light_radius();
    bishop.class_path = saved_path;
    assert_eq!(bishop.light_radius(), base_light + 2);
    bishop.monsters.clear();
    bishop.equipment = [None; SLOT_COUNT];
    bishop.hit_points = 1;
    bishop.poisoned_turns = 2;
    bishop.diseased = true;
    let max_hp = bishop.max_hp();
    let wisdom = bishop.wisdom;
    let mana_before = bishop.mana;
    assert!(bishop.cast(b'h', 0, 0));
    assert_eq!(bishop.mana, mana_before - 3);
    assert_eq!(bishop.hit_points, (1 + 8 + wisdom / 2 + 4).min(max_hp));
    assert_eq!(bishop.poisoned_turns, 0);
    assert!(!bishop.diseased);

    bishop.hit_points = 1;
    bishop.poisoned_turns = 2;
    bishop.diseased = true;
    bishop.mana = bishop.max_mana();
    let mana_before = bishop.mana;
    assert!(bishop.cast(b'm', 0, 0));
    assert_eq!(bishop.mana, mana_before - 7);
    assert_eq!(bishop.hit_points, (1 + 20 + wisdom / 2).min(bishop.max_hp()));
    assert_eq!(bishop.poisoned_turns, 0);
    assert!(!bishop.diseased);

    bishop.mana = bishop.max_mana();
    let base_ac = bishop.armor_class();
    assert!(bishop.cast(b'y', 0, 0));
    assert_eq!(bishop.path_buff_turns, 5);
    assert_eq!(bishop.armor_class(), base_ac + 2);

    let mut exorcist = spell_combat_state(333, CharacterClass::Cleric, 10);
    exorcist.select_path(ClassPath::Exorcist);
    push_test_monster(&mut exorcist, 13, 10, MonsterKind::Skeleton, 200);
    exorcist.mana = exorcist.max_mana();
    let mana_before = exorcist.mana;
    assert!(exorcist.cast(b'f', 1, 0));
    let damage = 200 - exorcist.monsters[0].hp;
    let wis_bonus = exorcist.wisdom.max(0) / 2;
    assert!(
        ((5 + wis_bonus) * 2..=(10 + wis_bonus) * 2).contains(&damage) && damage % 2 == 0,
        "exorcist sacred flame vs undead {damage}"
    );
    assert_eq!(exorcist.mana, mana_before - 3);

    exorcist.monsters.clear();
    push_test_monster(&mut exorcist, 12, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut exorcist, 13, 10, MonsterKind::Ogre, 100);
    exorcist.mana = exorcist.max_mana();
    let mana_before = exorcist.mana;
    assert!(exorcist.cast(b'q', 1, 0));
    assert_eq!(exorcist.mana, mana_before - 5);
    assert!(exorcist.monsters[0].hp < 100 && exorcist.monsters[1].hp < 100);
    let msg = core::str::from_utf8(exorcist.messages.last().unwrap()).unwrap();
    assert!(msg.contains("holy fire scorches 2 enemies"), "{msg}");

    exorcist.monsters.clear();
    push_test_monster(&mut exorcist, 13, 10, MonsterKind::Skeleton, 200);
    exorcist.mana = exorcist.max_mana();
    let mana_before = exorcist.mana;
    assert!(exorcist.cast(b'x', 1, 0));
    let damage = 200 - exorcist.monsters[0].hp;
    assert!(
        (32..=78).contains(&damage) && damage % 2 == 0,
        "exorcist banish vs undead {damage}"
    );
    assert_eq!(exorcist.mana, mana_before - 6);
    let msg = core::str::from_utf8(exorcist.messages.last().unwrap()).unwrap();
    assert!(msg.contains("banishment"), "{msg}");
}

#[test]
fn new_classes_have_their_primary_stats_mana_and_paths() {
    let mut ranger = DungeonState::new_with_seed(340);
    tick_keys(&mut ranger, b"a");
    assert_eq!(ranger.class, CharacterClass::Ranger);
    assert!((12..=15).contains(&ranger.dexterity));
    assert_eq!(ranger.max_mana(), 0);
    let bow_parts = ranger.weapon_damage_parts(Some(Gear::new(ItemKind::Bow)), false);
    assert_eq!(bow_parts.ability, ranger.dexterity / 2);

    let mut bard = DungeonState::new_with_seed(341);
    tick_keys(&mut bard, b"m");
    assert_eq!(bard.class, CharacterClass::Bard);
    assert!((12..=15).contains(&bard.charisma));
    assert_eq!(bard.max_mana(), bard.charisma * 2);
    assert_eq!(bard.mana, bard.max_mana());
    let bard_hud = bard.format_hud();
    assert!(bard_hud.contains("Bard") && bard_hud.contains("MP "), "{bard_hud}");
    let base_bard = bard.max_mana();
    bard.gain_xp(20);
    assert_eq!(bard.max_mana(), base_bard + 4);

    let mut druid = DungeonState::new_with_seed(342);
    tick_keys(&mut druid, b"d");
    assert_eq!(druid.class, CharacterClass::Druid);
    assert!((12..=15).contains(&druid.wisdom));
    assert_eq!(druid.max_mana(), druid.wisdom * 2);
    assert_eq!(druid.mana, druid.max_mana());
    let druid_hud = druid.format_hud();
    assert!(druid_hud.contains("Druid") && druid_hud.contains("MP "), "{druid_hud}");

    assert_eq!(CharacterClass::from_u8(5), Some(CharacterClass::Ranger));
    assert_eq!(CharacterClass::from_u8(6), Some(CharacterClass::Bard));
    assert_eq!(CharacterClass::from_u8(7), Some(CharacterClass::Druid));
    assert_eq!(ClassPath::for_class(CharacterClass::Ranger), [ClassPath::Hunter, ClassPath::Beastmaster]);
    assert_eq!(ClassPath::for_class(CharacterClass::Bard), [ClassPath::Minstrel, ClassPath::Swordsinger]);
    assert_eq!(ClassPath::for_class(CharacterClass::Druid), [ClassPath::Shapeshifter, ClassPath::GroveWarden]);
}

#[test]
fn ranger_paths_hunter_and_beastmaster_work() {
    let mut hunter = spell_combat_state(343, CharacterClass::Ranger, 10);
    hunter.select_path(ClassPath::Hunter);
    hunter.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
    push_test_monster(&mut hunter, 13, 10, MonsterKind::Ogre, 100);
    assert!(hunter.cast(b'm', 1, 0));
    assert!(hunter.monsters[0].curse_turns > 0);
    assert_eq!(hunter.path_cooldown, 4);
    let msg = core::str::from_utf8(hunter.messages.last().unwrap()).unwrap();
    assert!(msg.contains("quarry"), "{msg}");
    hunter.path_cooldown = 0;
    let dex = hunter.dexterity.max(0) / 2;
    assert!(hunter.cast(b's', 1, 0));
    let damage = 100 - hunter.monsters[0].hp;
    assert!(
        (1 + dex + 5 + 2..=10 + dex + 5 + 2).contains(&damage),
        "aimed shot damage {damage}"
    );
    assert_eq!(hunter.path_cooldown, 4);

    let mut beast = spell_combat_state(344, CharacterClass::Ranger, 10);
    beast.select_path(ClassPath::Beastmaster);
    assert!(beast.cast(b'c', 0, 0));
    assert_eq!(beast.path_cooldown, 10);
    assert!(beast
        .monsters
        .iter()
        .any(|monster| monster.friendly && monster.kind == MonsterKind::Wolf));
    let companion_index = beast
        .monsters
        .iter()
        .position(|monster| monster.friendly)
        .unwrap();
    beast.monsters[companion_index].hp -= 5;
    let hp_before = beast.monsters[companion_index].hp;
    beast.path_cooldown = 0;
    assert!(beast.cast(b'h', 0, 0));
    assert!(beast.monsters[companion_index].hp > hp_before);
    assert_eq!(beast.path_cooldown, 5);
    let msg = core::str::from_utf8(beast.messages.last().unwrap()).unwrap();
    assert!(msg.contains("companion recovers"), "{msg}");
}

#[test]
fn bard_spells_and_paths_work() {
    let mut bard = spell_combat_state(345, CharacterClass::Bard, 10);
    push_test_monster(&mut bard, 13, 10, MonsterKind::Ogre, 100);
    let cha = bard.charisma.max(0) / 2;
    let mana_before = bard.mana;
    assert!(bard.cast(b'd', 1, 0));
    assert_eq!(bard.mana, mana_before - 3);
    let damage = 100 - bard.monsters[0].hp;
    assert!((1 + cha..=6 + cha).contains(&damage), "whisper damage {damage}");
    let msg = core::str::from_utf8(bard.messages.last().unwrap()).unwrap();
    assert!(msg.contains("dissonant whisper"), "{msg}");
    bard.mana = bard.max_mana();
    assert!(bard.cast(b'v', 0, 0));
    assert_eq!(bard.bless_turns, BLESS_DURATION);

    let mut minstrel = spell_combat_state(346, CharacterClass::Bard, 10);
    minstrel.select_path(ClassPath::Minstrel);
    minstrel.monsters.clear();
    minstrel.equipment = [None; SLOT_COUNT];
    minstrel.mana = minstrel.max_mana();
    assert!(minstrel.cast(b'v', 0, 0));
    assert_eq!(minstrel.bless_turns, BLESS_DURATION + 2);
    minstrel.hit_points = 1;
    minstrel.mana = minstrel.max_mana();
    let cha = minstrel.charisma.max(0) / 2;
    let max_hp = minstrel.max_hp();
    assert!(minstrel.cast(b'h', 0, 0));
    assert_eq!(minstrel.hit_points, (1 + 8 + cha).min(max_hp));
    push_test_monster(&mut minstrel, 13, 10, MonsterKind::Ogre, 100);
    minstrel.mana = minstrel.max_mana();
    let mana_before = minstrel.mana;
    assert!(minstrel.cast(b'y', 1, 0));
    assert_eq!(minstrel.mana, mana_before - 5);
    assert!(minstrel.monsters[0].sleep_turns >= 1);
    let msg = core::str::from_utf8(minstrel.messages.last().unwrap()).unwrap();
    assert!(msg.contains("lullaby"), "{msg}");

    let mut singer = spell_combat_state(347, CharacterClass::Bard, 10);
    singer.select_path(ClassPath::Swordsinger);
    singer.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
    let parts = singer.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    assert_eq!(parts.bless, 2);
    push_test_monster(&mut singer, 11, 10, MonsterKind::Ogre, 100);
    let mana_before = singer.mana;
    assert!(singer.cast(b'f', 1, 0));
    assert_eq!(singer.mana, mana_before - 3);
    assert!(singer.monsters[0].hp < 100);
    let msg = core::str::from_utf8(singer.messages.last().unwrap()).unwrap();
    assert!(msg.contains("blade flourish"), "{msg}");
    singer.monsters.clear();
    push_test_monster(&mut singer, 13, 10, MonsterKind::Ogre, 100);
    singer.mana = singer.max_mana();
    let cha = singer.charisma.max(0) / 2;
    let mana_before = singer.mana;
    assert!(singer.cast(b's', 1, 0));
    assert_eq!(singer.mana, mana_before - 4);
    let damage = 100 - singer.monsters[0].hp;
    assert!(
        (2 + cha..=12 + cha).contains(&damage),
        "sonic slash damage {damage}"
    );
}

#[test]
fn druid_spells_and_paths_work() {
    let mut druid = spell_combat_state(348, CharacterClass::Druid, 10);
    let wis = druid.wisdom.max(0) / 2;
    push_test_monster(&mut druid, 13, 10, MonsterKind::Ogre, 100);
    let mana_before = druid.mana;
    assert!(druid.cast(b'f', 1, 0));
    assert_eq!(druid.mana, mana_before - 3);
    let damage = 100 - druid.monsters[0].hp;
    assert!((1 + wis..=8 + wis).contains(&damage), "thorn bolt damage {damage}");
    druid.mana = druid.max_mana();
    assert!(druid.cast(b'e', 1, 0));
    assert_eq!(druid.monsters[0].sleep_turns, (2 + 10 / 5) as u8);
    let msg = core::str::from_utf8(druid.messages.last().unwrap()).unwrap();
    assert!(msg.contains("entangle"), "{msg}");

    let mut shifter = spell_combat_state(349, CharacterClass::Druid, 10);
    shifter.select_path(ClassPath::Shapeshifter);
    let base_ac = shifter.armor_class();
    let mana_before = shifter.mana;
    assert!(shifter.cast(b'w', 0, 0));
    assert_eq!(shifter.mana, mana_before - 4);
    assert_eq!(shifter.path_buff_turns, 8);
    assert_eq!(shifter.armor_class(), base_ac + 2);
    push_test_monster(&mut shifter, 11, 10, MonsterKind::Ogre, 100);
    shifter.mana = shifter.max_mana();
    let wis = shifter.wisdom.max(0) / 2;
    assert!(shifter.cast(b'r', 1, 0));
    let damage = 100 - shifter.monsters[0].hp;
    assert!((2 + wis..=12 + wis).contains(&damage), "rend damage {damage}");

    let mut grove = spell_combat_state(350, CharacterClass::Druid, 10);
    grove.select_path(ClassPath::GroveWarden);
    let saved_path = grove.class_path;
    grove.class_path = None;
    let without_path = grove.armor_class();
    grove.class_path = saved_path;
    assert_eq!(grove.armor_class(), without_path + 1);
    grove.mana = grove.max_mana();
    let base_ac = grove.armor_class();
    assert!(grove.cast(b'b', 0, 0));
    assert_eq!(grove.path_buff_turns, 6);
    assert_eq!(grove.armor_class(), base_ac + 4);
    grove.monsters.clear();
    push_test_monster(&mut grove, 13, 10, MonsterKind::Ogre, 100);
    push_test_monster(&mut grove, 14, 10, MonsterKind::Ogre, 100);
    grove.mana = grove.max_mana();
    let mana_before = grove.mana;
    assert!(grove.cast(b'q', 1, 0));
    assert_eq!(grove.mana, mana_before - 5);
    assert!(grove.monsters[0].hp < 100 && grove.monsters[1].hp < 100);
    let msg = core::str::from_utf8(grove.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Call Lightning"), "{msg}");
}

#[test]
fn high_level_named_monsters_spawn_in_their_custom_rooms() {
    let mut seen_themes = [false; 10];
    for seed in 0..400u64 {
        let (tiles, rooms, _, _, _) = generate_level(seed, 10);
        let mut rng = GameRng::new(seed ^ 0x7a11);
        let mut mask = 0u16;
        let monsters =
            spawn_monsters(&tiles, &rooms, LevelKind::Normal, 10, &mut rng, &mut mask);
        for room in &rooms {
            let Some(id) = room_theme_named_monster_id(room.theme) else {
                continue;
            };
            let theme_index = HIGH_LEVEL_ROOM_THEMES
                .iter()
                .position(|theme| *theme == room.theme)
                .unwrap();
            let boss = monsters
                .iter()
                .find(|monster| monster.name_id == id)
                .unwrap_or_else(|| panic!("room theme {:?} spawned no boss", room.theme));
            assert!(
                (boss.x as i32) > room.x1
                    && (boss.x as i32) < room.x2
                    && (boss.y as i32) > room.y1
                    && (boss.y as i32) < room.y2,
                "boss should be inside its themed room"
            );
            seen_themes[theme_index] = true;
        }
        if seen_themes.iter().all(|seen| *seen) {
            break;
        }
    }
    assert!(
        seen_themes.iter().all(|seen| *seen),
        "missing high-level room themes: {:?}",
        seen_themes
    );
    let high_level_names = [
        "Vaelthorn, the Ashen Wyrm",
        "Morvath the Soul Drinker",
        "Queen Arachnia",
        "Thromgar the Bonebreaker",
        "Seraphine the Fallen",
        "Bael the Infernal",
        "Korrath the Frostbound",
        "Nyx the Nightmare",
        "Aurelius the Sunward",
        "Malakar the Deathless",
    ];
    for name in high_level_names {
        assert!(
            NAMED_MONSTERS.iter().any(|def| def.name == name),
            "missing named monster {name}"
        );
    }
}

#[test]
fn high_level_unique_items_exist_and_are_powerful() {
    assert_eq!(UNIQUE_ITEMS.len(), 26);
    let mut mask = 0u32;
    let mut rng = GameRng::new(4242);
    let mut seen = [false; UNIQUE_ITEMS.len()];
    for _ in 0..300 {
        if let Some(gear) = take_random_unique(10, &mut rng, &mut mask) {
            seen[gear.unique as usize - 1] = true;
        }
    }
    assert!(seen.iter().all(|seen| *seen));
    assert_eq!(mask, (1u32 << UNIQUE_ITEMS.len()) - 1);
    for id in 17..=26u8 {
        let gear = Gear::unique_gear(id).unwrap();
        assert!(gear.bonus >= 4, "{} should be at least +4", gear.name());
        assert!(gear.name().len() > 3);
    }
    let voidcaller = Gear::unique_gear(17).unwrap();
    assert_eq!(voidcaller.name(), "Voidcaller");
    assert_eq!(voidcaller.damage_type(), DamageType::Necrotic);
    let thunderchild = Gear::unique_gear(18).unwrap();
    assert_eq!(thunderchild.damage_type(), DamageType::Lightning);
    let sylvan = Gear::unique_gear(19).unwrap();
    assert_eq!(sylvan.kind, ItemKind::Longbow);
    let mirrorwall = Gear::unique_gear(24).unwrap();
    assert_eq!(mirrorwall.kind, ItemKind::TowerShield);
    assert_eq!(mirrorwall.ac_bonus(), 4);
}

#[test]
fn high_level_spells_are_learned_and_effective() {
    // Wizard: Disintegrate and Meteor Swarm.
    let mut wizard = spell_combat_state(351, CharacterClass::Wizard, 9);
    push_test_monster(&mut wizard, 13, 10, MonsterKind::Ogre, 200);
    wizard.mana = wizard.max_mana();
    let mana_before = wizard.mana;
    assert!(wizard.cast(b'x', 1, 0));
    assert_eq!(wizard.mana, mana_before - 8);
    let damage = 200 - wizard.monsters[0].hp;
    assert!((10..=31).contains(&damage), "disintegrate damage {damage}");
    wizard.monsters.clear();
    push_test_monster(&mut wizard, 13, 10, MonsterKind::Ogre, 200);
    push_test_monster(&mut wizard, 14, 10, MonsterKind::Ogre, 200);
    wizard.mana = wizard.max_mana();
    assert!(wizard.cast(b'o', 1, 0));
    assert!(wizard.monsters[0].hp < 200 && wizard.monsters[1].hp < 200);
    let msg = core::str::from_utf8(wizard.messages.last().unwrap()).unwrap();
    assert!(msg.contains("meteor swarm"), "{msg}");

    // Cleric: Celestial Shield and Divine Word.
    let mut cleric = spell_combat_state(352, CharacterClass::Cleric, 8);
    cleric.mana = cleric.max_mana();
    let mana_before = cleric.mana;
    assert!(cleric.cast(b'g', 0, 0));
    assert_eq!(cleric.mana, mana_before - 6);
    assert_eq!(cleric.shield_turns, 8);
    assert_eq!(cleric.divine_ward_turns, 8);
    push_test_monster(&mut cleric, 11, 10, MonsterKind::Ogre, 200);
    push_test_monster(&mut cleric, 12, 10, MonsterKind::Ogre, 200);
    cleric.mana = cleric.max_mana();
    assert!(cleric.cast(b'w', 0, 0));
    assert!(cleric.monsters[0].hp < 200 && cleric.monsters[1].hp < 200);
    assert!(cleric.monsters[0].sleep_turns >= 1);

    // Druid: Regrowth and Sunbeam.
    let mut druid = spell_combat_state(353, CharacterClass::Druid, 8);
    druid.monsters.clear();
    druid.equipment = [None; SLOT_COUNT];
    druid.hit_points = 1;
    druid.poisoned_turns = 2;
    let max_hp = druid.max_hp();
    let wisdom = druid.wisdom;
    druid.mana = druid.max_mana();
    let mana_before = druid.mana;
    assert!(druid.cast(b'g', 0, 0));
    assert_eq!(druid.mana, mana_before - 5);
    assert_eq!(druid.hit_points, (1 + 15 + wisdom / 2).min(max_hp));
    assert_eq!(druid.poisoned_turns, 0);
    push_test_monster(&mut druid, 12, 10, MonsterKind::Ogre, 200);
    push_test_monster(&mut druid, 13, 10, MonsterKind::Ogre, 200);
    druid.mana = druid.max_mana();
    assert!(druid.cast(b's', 1, 0));
    assert!(druid.monsters[0].hp < 200 && druid.monsters[1].hp < 200);
    let msg = core::str::from_utf8(druid.messages.last().unwrap()).unwrap();
    assert!(msg.contains("sunbeam"), "{msg}");

    // Bard: Heroic Ballad and Cacophony.
    let mut bard = spell_combat_state(354, CharacterClass::Bard, 8);
    bard.monsters.clear();
    bard.mana = bard.max_mana();
    assert!(bard.cast(b't', 0, 0));
    assert!(bard.bless_turns >= 8);
    assert!(bard.shield_turns >= 6);
    push_test_monster(&mut bard, 11, 10, MonsterKind::Ogre, 200);
    push_test_monster(&mut bard, 12, 10, MonsterKind::Ogre, 200);
    bard.mana = bard.max_mana();
    assert!(bard.cast(b'o', 0, 0));
    assert!(bard.monsters[0].hp < 200 && bard.monsters[1].hp < 200);
    assert!(bard.monsters[0].sleep_turns >= 1);
    let msg = core::str::from_utf8(bard.messages.last().unwrap()).unwrap();
    assert!(msg.contains("cacophony"), "{msg}");

    // Paladin: Hammer of Justice and Divine Retribution.
    let mut paladin = spell_combat_state(355, CharacterClass::Paladin, 9);
    push_test_monster(&mut paladin, 13, 10, MonsterKind::Ogre, 200);
    paladin.mana = paladin.max_mana();
    let mana_before = paladin.mana;
    assert!(paladin.cast(b'j', 1, 0));
    assert_eq!(paladin.mana, mana_before - 7);
    let damage = 200 - paladin.monsters[0].hp;
    assert!((9..=25).contains(&damage), "hammer damage {damage}");
    paladin.monsters.clear();
    push_test_monster(&mut paladin, 11, 10, MonsterKind::Ogre, 200);
    push_test_monster(&mut paladin, 12, 10, MonsterKind::Ogre, 200);
    paladin.hit_points = 1;
    paladin.mana = paladin.max_mana();
    assert!(paladin.cast(b'r', 0, 0));
    assert!(paladin.monsters[0].hp < 200 && paladin.monsters[1].hp < 200);
    assert!(paladin.hit_points > 1);
    let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Divine retribution"), "{msg}");

    // Spells only appear in the cast prompt at their unlock level.
    let mut low_wizard = DungeonState::new_with_seed(356);
    low_wizard.select_class(CharacterClass::Wizard);
    low_wizard.level = 7;
    let prompt = low_wizard.cast_prompt_text();
    assert!(!prompt.contains("Disintegrate") && !prompt.contains("Meteor Swarm"));
    low_wizard.level = 9;
    let prompt = low_wizard.cast_prompt_text();
    assert!(prompt.contains("Disintegrate") && prompt.contains("Meteor Swarm"));
}

#[test]
fn escape_cancels_the_cast_prompt_message() {
    let mut state = DungeonState::new_with_seed(357);
    state.select_class(CharacterClass::Druid);
    state.monsters.clear();
    state.items.clear();
    tick_keys(&mut state, b"c");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
    let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(last.contains("Cast which spell"), "{last}");
    tick_keys(&mut state, &[0x1b]);
    assert!(state.item_prompt.is_none());
    assert!(!state.options.inventory_open);
    let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(last, "Cancelled.");

    // Escaping a direction prompt also clears the prompt text.
    tick_keys(&mut state, b"c");
    tick_keys(&mut state, b"f");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::SpellTarget(b'f'))));
    tick_keys(&mut state, &[0x1b]);
    assert!(state.item_prompt.is_none());
    let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(last, "Cancelled.");
}

#[test]
fn wizard_identify_spell_uses_mana_and_the_shared_target_prompt() {
    let mut state = DungeonState::new_with_seed(276);
    state.select_class(CharacterClass::Wizard);
    state.inventory.clear();
    state.scroll_stacks.clear();
    state.equipment = [None; SLOT_COUNT];

    let mana_before = state.mana;
    assert!(!state.cast(b'i', 0, 0));
    assert_eq!(state.mana, mana_before);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no unidentified items"), "{msg}");

    let mut sword = Gear::new(ItemKind::IronLongsword);
    assert!(!sword.bonus_known);
    sword.letter = b'c';
    state.inventory.push(sword);
    tick_keys(&mut state, b"c");
    tick_keys(&mut state, b"i");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
    assert!(state.options.inventory_open);
    assert_eq!(state.mana, mana_before - 4);
    let turn_before = state.turn;
    state.handle_item_prompt(GameKey::Char(b'c'));
    assert!(state.inventory[0].bonus_known);
    assert_eq!(state.inventory[0].name(), "iron longsword +0");
    assert_eq!(state.turn, turn_before + 1);

    let mut second = Gear::new(ItemKind::SteelLongsword);
    second.letter = b'd';
    state.inventory.push(second);
    state.mana = 4 - 1;
    tick_keys(&mut state, b"c");
    tick_keys(&mut state, b"i");
    assert!(state.item_prompt.is_none());
    assert_eq!(state.mana, 4 - 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Not enough mana"), "{msg}");

    let mut warrior = DungeonState::new_with_seed(277);
    warrior.select_class(CharacterClass::Warrior);
    warrior.inventory.clear();
    warrior.scroll_stacks.clear();
    warrior.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    warrior.inventory.push(sword);
    warrior.mana = 10;
    assert!(!warrior.cast(b'i', 0, 0));
    assert_eq!(warrior.mana, 10);
    let msg = core::str::from_utf8(warrior.messages.last().unwrap()).unwrap();
    assert!(msg.contains("do not know that spell"), "{msg}");
}

#[test]
fn jewelry_has_exactly_one_fixed_effect_and_no_random_plus() {
    for kind in ITEMS.iter().map(|def| def.kind) {
        if !kind.is_jewelry() {
            continue;
        }
        let stat_effect = kind.attribute_bonuses().iter().any(|bonus| *bonus != 0);
        let ac_effect = kind.gear_ac() > 0;
        let sight_effect = kind.sight_bonus() > 0;
        let speed_effect = kind.speed_bonus() > 0;
        let search_effect = kind.search_chance() > 0;
        let effects = usize::from(stat_effect)
            + usize::from(ac_effect)
            + usize::from(sight_effect)
            + usize::from(speed_effect)
            + usize::from(search_effect);
        assert_eq!(effects, 1, "{} must have exactly one effect", kind.name());
        assert_eq!(Gear::with_bonus(kind, 5).bonus, 0, "{} may not have +N", kind.name());
    }

    let mut state = DungeonState::new_with_seed(82);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.dexterity = 10;
    state.strength = 10;

    state.inventory.push(Gear::new(ItemKind::SilverRing));
    assert!(state.equip_carried(0));
    assert_eq!(state.dexterity, 11);
    assert!(state.unequip_slot(GearSlot::LeftRing.index()));
    assert_eq!(state.dexterity, 10);

    // Ring of strength: +2 STR and -1 DEX as its single composite effect.
    state.inventory.clear();
    state.inventory.push(Gear::new(ItemKind::RingOfPower));
    let max_hp = state.max_hp();
    assert!(state.equip_carried(0));
    assert_eq!(state.strength, 12);
    assert_eq!(state.dexterity, 9);
    assert_eq!(state.constitution, 10);
    assert_eq!(state.max_hp(), max_hp);

    // A protection ring gives +1 AC, and never receives a random bonus.
    let mut rng = GameRng::new(9);
    for _ in 0..50 {
        assert_eq!(roll_magic_bonus(ItemKind::CopperRing, 10, &mut rng).bonus, 0);
    }
    state.equipment = [None; SLOT_COUNT];
    let ac_before = state.armor_class();
    state.equipment[GearSlot::LeftRing.index()] =
        Some(Gear::with_bonus(ItemKind::CopperRing, 3));
    assert_eq!(state.armor_class(), ac_before + 1);

    // A light ring extends the light radius.
    state.equipment = [None; SLOT_COUNT];
    let base_sight = state.light_radius();
    state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfLight));
    assert_eq!(state.light_radius(), base_sight + 3);

    // Expanded earring and ring roster covers all six attributes plus
    // deeper AC options and modest trade-off pieces.
    state.equipment = [None; SLOT_COUNT];
    state.inventory.clear();
    state.inventory.push(Gear::new(ItemKind::EarringOfFortitude));
    let hp_before = state.max_hp();
    assert!(state.equip_carried(0));
    assert_eq!(state.constitution, 11);
    assert_eq!(state.max_hp(), hp_before + 2);
    assert_eq!(GearSlot::LeftEarring.label(), "left earring");

    let effect_cases = [
        (ItemKind::EarringOfInsight, [0, 0, 0, 1, 0, 0]),
        (ItemKind::EarringOfWisdom, [0, 0, 0, 0, 1, 0]),
        (ItemKind::EarringOfStrength, [1, 0, 0, 0, 0, 0]),
        (ItemKind::RingOfFocus, [0, 0, 0, 1, 0, 0]),
        (ItemKind::RingOfTheSage, [-1, 0, 0, 1, 1, 0]),
        (ItemKind::RingOfVigor, [1, -1, 1, 0, 0, 0]),
    ];
    for (kind, expected) in effect_cases {
        assert_eq!(kind.attribute_bonuses(), expected, "{}", kind.name());
        assert_eq!(Gear::with_bonus(kind, 4).bonus, 0, "{}", kind.name());
    }
    assert_eq!(ItemKind::EarringOfWarding.gear_ac(), 2);
    assert_eq!(ItemKind::RingOfWarding.gear_ac(), 2);
    assert_eq!(ItemKind::EarringOfWarding.min_depth(), 5);
    assert_eq!(ItemKind::RingOfWarding.min_depth(), 5);
    assert_eq!(ItemKind::EarringOfInsight.article(), "an");
    assert_eq!(ItemKind::RingOfTheSage.article(), "a");
    assert!(GEAR_LOOT.contains(&ItemKind::EarringOfFortitude));
    assert!(GEAR_LOOT.contains(&ItemKind::RingOfVigor));
}
#[test]
fn dual_wielding_attacks_twice_with_penalty_unless_both_light() {
    let mut state = DungeonState::new_with_seed(83);
    state.class = CharacterClass::Warrior;
    state.level = 1;
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.equipment = [None; SLOT_COUNT];
    state.messages.clear();
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 100,
        max_hp: 100, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 0,
        kind: MonsterKind::Rat,
    });

    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelLongsword));
    state.rng = rng_with_requirements(&[(0, 20, 9), (2, 20, 9)]);
    let mut sim = state.rng;
    let _hit1 = sim.next_u32();
    let roll1 = (sim.next_u32() % 8 + 1) as i32;
    let _hit2 = sim.next_u32();
    let roll2 = (sim.next_u32() % 10 + 1) as i32;
    let parts1 = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), true);
    let parts2 = state.weapon_damage_parts(Some(Gear::new(ItemKind::SteelLongsword)), true);
    assert!(parts1.penalized && parts2.penalized);
    let expected = parts1.total_for(roll1) + parts2.total_for(roll2);
    assert!(expected < parts1.total_for(roll1 + 1) + parts2.total_for(roll2 + 1) + 10);
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100 - expected);
    let text: Vec<alloc::string::String> = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    assert_eq!(text.len(), 1, "both hits should merge into one message: {text:?}");
    assert_eq!(
        text[0],
        "You slash the rat twice with your iron longsword and offhand steel longsword."
    );

    state.monsters[0].hp = 100;
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
    state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::RustyDagger));
    state.messages.clear();
    state.rng = rng_with_requirements(&[(0, 20, 9), (2, 20, 9)]);
    let mut sim = state.rng;
    let _hit1 = sim.next_u32();
    let roll1 = (sim.next_u32() % 6 + 1) as i32;
    let _hit2 = sim.next_u32();
    let roll2 = (sim.next_u32() % 4 + 1) as i32;
    let parts1 = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    let parts2 = state.weapon_damage_parts(Some(Gear::new(ItemKind::RustyDagger)), false);
    assert!(!parts1.penalized && !parts2.penalized);
    let expected = parts1.total_for(roll1) + parts2.total_for(roll2);
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100 - expected);
    let text: Vec<alloc::string::String> = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    assert_eq!(text.len(), 1, "both hits should merge into one message: {text:?}");
    assert_eq!(
        text[0],
        "You pierce the rat with your rapier and stab it with your offhand rusty dagger."
    );
}

#[test]
fn action_messages_omit_known_plus_modifiers() {
    let mut state = open_room(CharacterClass::Warrior);
    state.messages.clear();
    state.monsters.clear();
    push_test_monster(&mut state, 6, 15, MonsterKind::Rat, 100);
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::with_bonus(ItemKind::IronLongsword, 1));
    state.equipment[GearSlot::LeftHand.index()] =
        Some(Gear::with_bonus(ItemKind::SteelLongsword, 0));
    state.rng = rng_with_hit_rolls(&[12, 12]);
    state.attack_monster(0);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(
        msg,
        "You slash the rat twice with your iron longsword and offhand steel longsword."
    );
    assert!(!msg.contains("+1") && !msg.contains("+0"), "{msg}");
    assert_eq!(ItemKind::IronLongsword.attack_verb_second_person(), "slash");
    assert_eq!(ItemKind::Rapier.attack_verb_second_person(), "pierce");
    assert_eq!(ItemKind::RustyDagger.attack_verb_second_person(), "stab");

    let mut pickup = open_room(CharacterClass::Warrior);
    pickup.items.clear();
    pickup.inventory.clear();
    pickup.messages.clear();
    pickup.items.push(Item {
        blessing: Blessing::Uncursed,
        x: pickup.px,
        y: pickup.py,
        kind: ItemKind::IronLongsword,
        amount: 0,
        bonus: 2,
        bonus_known: true,
        unique: 0,
        myth_id: 0,
    });
    assert!(pickup.pick_item_at_player());
    let msg = core::str::from_utf8(pickup.messages.last().unwrap()).unwrap();
    assert!(msg.contains("iron longsword"), "{msg}");
    assert!(!msg.contains("+2"), "{msg}");
    let index = pickup
        .inventory
        .iter()
        .position(|gear| gear.kind == ItemKind::IronLongsword)
        .unwrap();
    assert!(pickup.equip_carried(index));
    let msg = core::str::from_utf8(pickup.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You equip the iron longsword"), "{msg}");
    assert!(!msg.contains("+2"), "{msg}");
    assert!(pickup.unequip_slot(GearSlot::RightHand.index()));
    let msg = core::str::from_utf8(pickup.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You remove the iron longsword"), "{msg}");
    assert!(!msg.contains("+2"), "{msg}");
    let index = pickup
        .inventory
        .iter()
        .position(|gear| gear.kind == ItemKind::IronLongsword)
        .unwrap();
    assert!(pickup.drop_inventory_index(index));
    let msg = core::str::from_utf8(pickup.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You drop the iron longsword"), "{msg}");
    assert!(!msg.contains("+2"), "{msg}");
}

#[test]
fn pickup_messages_use_natural_articles() {
    let mut state = DungeonState::new_with_seed(91);
    state.items.clear();
    state.inventory.clear();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::ClothGloves,
        amount: 0,
        bonus: 0, bonus_known: false,
            unique: 0,
        myth_id: 0,
    });
    assert!(state.pick_item_at_player());
    assert_eq!(state.messages.last().unwrap().as_slice(), b"You pick up a pair of cloth gloves.");

    state.inventory.clear();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::LeatherArmor,
        amount: 0,
        bonus: 0, bonus_known: false,
            unique: 0,
        myth_id: 0,
    });
    assert!(state.pick_item_at_player());
    assert_eq!(state.messages.last().unwrap().as_slice(), b"You pick up a suit of leather armor.");

    state.inventory.clear();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::IronBoots,
        amount: 0,
        bonus: 0, bonus_known: false,
            unique: 0,
        myth_id: 0,
    });
    state.describe_current_space();
    assert_eq!(
        state.messages.last().unwrap().as_slice(),
        b"On the ground here: a pair of iron boots."
    );
}

#[test]
fn autorun_stops_on_stairs_down() {
    let mut state = DungeonState::new_with_seed(45);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 5;
    state.py = 6;
    for x in 5..=12 {
        state.tiles[6 * W + x] = TILE_ROOM;
    }
    state.tiles[6 * W + 8] = TILE_STAIRS;
    state.autorun(1, 0);
    assert_eq!((state.px, state.py), (8, 6));
    assert_eq!(state.turn, 3);
}

#[test]
fn equipping_with_full_message_history_does_not_report_cancelled() {
    let mut state = DungeonState::new_with_seed(92);
    state.monsters.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    state.inventory.push(sword);
    for _ in 0..MESSAGE_HISTORY {
        state.set_message("old message");
    }
    state.item_prompt = Some(ItemPrompt::Equip);
    state.handle_item_prompt(GameKey::Char(b'a'));
    let last = state.messages.last().unwrap();
    let text = core::str::from_utf8(last).unwrap();
    assert!(text.contains("You equip the iron longsword"), "{text}");
    assert!(!text.contains("Cancelled"), "{text}");
}

#[test]
fn wearing_and_removing_armor_takes_two_turns() {
    let mut state = DungeonState::new_with_seed(93);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut armor = Gear::new(ItemKind::LeatherArmor);
    armor.letter = b'a';
    state.inventory.push(armor);
    let before = state.turn;
    state.item_prompt = Some(ItemPrompt::Equip);
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, before + 2);
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().kind,
        ItemKind::LeatherArmor
    );
    let before = state.turn;
    state.item_prompt = Some(ItemPrompt::Unequip);
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, before + 2);
    assert_eq!(state.inventory[0].kind, ItemKind::LeatherArmor);

    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    state.inventory.push(sword);
    let before = state.turn;
    state.item_prompt = Some(ItemPrompt::Equip);
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, before + 1);

    let mut ring = Gear::new(ItemKind::RingOfPower);
    ring.letter = b'b';
    state.inventory.push(ring);
    let before = state.turn;
    state.item_prompt = Some(ItemPrompt::Equip);
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert_eq!(state.turn, before + 1);
    assert_eq!(
        state.equipment[GearSlot::LeftRing.index()].unwrap().kind,
        ItemKind::RingOfPower
    );
}

#[test]
fn killing_blows_name_weapon_in_a_natural_sentence() {
    let mut state = DungeonState::new_with_seed(93);
    state.class = CharacterClass::Warrior;
    state.level = 1;
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::RustyDagger));
    state.messages.clear();
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 1,
        max_hp: 1, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 0,
        kind: MonsterKind::Rat,
    });
    state.rng = rng_with_hit_rolls(&[9]);
    state.attack_monster(0);
    let text: Vec<alloc::string::String> = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    assert!(
        text.iter().any(|m| m == "You slay the rat with your rusty dagger."),
        "{text:?}"
    );
    assert!(!text.iter().any(|m| m.contains("dagger slays")), "{text:?}");
}

/// The screen after drawing, as text.
fn screen(draw: impl FnOnce(&mut BTerm<'_, KeyConsole>)) -> alloc::string::String {
    let mut console = KeyConsole { keys: Vec::new() };
    let mut ctx = BTerm::new(&mut console);
    draw(&mut ctx);
    ctx.screen_text()
}

#[test]
fn death_screen_shows_zero_over_max_hp_and_character_stats() {
    let mut state = DungeonState::new_with_seed(94);
    state.select_class(CharacterClass::Warrior);
    state.hit_points = 0;
    state.money = 17;
    state.xp = 9;
    let text = screen(|ctx| state.render_dead(ctx));
    let max_hp = state.max_hp();
    assert!(text.contains(&alloc::format!("HP 0/{}", max_hp)), "{text}");
    assert!(text.contains("Warrior level 1"), "{text}");
    assert!(text.contains("AC "), "{text}");
    assert!(text.contains("XP 9"), "{text}");
    assert!(text.contains("Gold 17"), "{text}");
    assert!(text.contains("STR "), "{text}");
    assert!(text.contains("CHA "), "{text}");
}

#[test]
fn armor_pieces_advance_with_tier_and_accessories_are_reduced() {
    for kind in ITEMS.iter().map(|def| def.kind) {
        if kind.is_gear()
            && !kind.is_weapon()
            && !kind.is_jewelry()
            && kind != ItemKind::Lantern
        {
            assert!(kind.gear_ac() >= 0, "{} has negative AC", kind.name());
        }
    }
    assert!(ItemKind::PaddedArmor.gear_ac() < ItemKind::LeatherArmor.gear_ac());
    assert!(ItemKind::LeatherArmor.gear_ac() < ItemKind::ChainMail.gear_ac());
    assert!(ItemKind::ChainMail.gear_ac() < ItemKind::PlateArmor.gear_ac());
    assert!(ItemKind::PlateArmor.gear_ac() < ItemKind::RunicArmor.gear_ac());

    // Hats, gloves, boots, and trousers lost 1 base AC, never below 0.
    for kind in [
        ItemKind::LeatherCap,
        ItemKind::ClothGloves,
        ItemKind::LeatherGloves,
        ItemKind::ClothTrousers,
        ItemKind::LeatherTrousers,
        ItemKind::SoftBoots,
        ItemKind::LeatherBoots,
        ItemKind::ElvenBoots,
        ItemKind::BootsOfSwiftness,
    ] {
        assert_eq!(kind.gear_ac(), 0, "{} should floor at 0 AC", kind.name());
    }
    assert_eq!(ItemKind::IronHelmet.gear_ac(), 1);
    assert_eq!(ItemKind::HelmOfInsight.gear_ac(), 1);
    assert_eq!(ItemKind::GreatHelm.gear_ac(), 2);
    assert_eq!(ItemKind::GauntletsOfStrength.gear_ac(), 1);
    assert_eq!(ItemKind::StuddedTrousers.gear_ac(), 1);
    assert_eq!(ItemKind::IronBoots.gear_ac(), 1);
}

#[test]
fn magic_weapons_add_to_hit_and_damage_and_magic_armor_adds_ac() {
    let mut state = DungeonState::new_with_seed(95);
    state.class = CharacterClass::Warrior;
    state.level = 1;
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.equipment = [None; SLOT_COUNT];

    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::with_bonus(ItemKind::IronLongsword, 3));
    let parts = state.weapon_damage_parts(Some(Gear::with_bonus(ItemKind::IronLongsword, 3)), false);
    assert_eq!(parts.dice, Dice::new(1, 8));
    assert_eq!(parts.magic, 3);
    assert_eq!(parts.ability, 5);
    assert_eq!(parts.min_total(), 1 + 5 + 3);
    assert_eq!(parts.max_total(), 8 + 5 + 3);
    assert_eq!(
        state.equipment[GearSlot::RightHand.index()].unwrap().to_hit_bonus(),
        3
    );
    state.equipment[GearSlot::RightHand.index()] = None;

    let plain_ac = state.armor_class();
    state.equipment[GearSlot::Armor.index()] =
        Some(Gear::with_bonus(ItemKind::LeatherArmor, 2));
    assert_eq!(state.armor_class(), plain_ac + 2 + 2);

    let mut rng = GameRng::new(7);
    let mut saw_bonus = false;
    for _ in 0..200 {
        let gear = roll_magic_bonus(ItemKind::LeatherArmor, 8, &mut rng);
        assert!(gear.bonus <= 5);
        if gear.bonus > 0 {
            saw_bonus = true;
        }
    }
    assert!(saw_bonus);
}

#[test]
fn debug_log_records_attack_rolls_damage_and_monster_attacks() {
    let mut state = DungeonState::new_with_seed(96);
    state.class = CharacterClass::Warrior;
    state.level = 1;
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::with_bonus(ItemKind::SilveredSword, 1));
    state.px = 10;
    state.py = 10;
    state.messages.clear();
    state.debug_log.clear();
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 40,
        max_hp: 40, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 2,
        kind: MonsterKind::Rat,
    });
    state.rng = rng_with_hit_rolls(&[9, 9]);
    state.attack_monster(0);
    let log = alloc::string::String::from_utf8_lossy(&state.debug_log[0]).into_owned();
    assert!(log.contains("rolled"), "{log}");
    assert!(log.contains("to hit plus 1 magic"), "{log}");
    assert!(log.contains("hit AC 9"), "{log}");
    assert!(log.contains("Player did"), "{log}");
    assert!(log.contains("silvered sword +1"), "{log}");
    assert!(log.contains("still has"), "{log}");

    state.dexterity = 0;
    state.equipment = [None; SLOT_COUNT];
    state.turn = 1;
    state.end_turn();
    let log = state
        .debug_log
        .iter()
        .rev()
        .find(|entry| core::str::from_utf8(entry).unwrap().contains("attacked player"))
        .map(|entry| alloc::string::String::from_utf8_lossy(entry).into_owned())
        .unwrap();
    assert!(log.contains("attacked player"), "{log}");
    assert!(log.contains("against AC"), "{log}");
    assert!(log.contains("rolled"), "{log}");
}

#[test]
fn debug_overlay_renders_stats_to_hit_damage_and_action_log() {
    let mut state = DungeonState::new_with_seed(97);
    state.options.debug_open = true;
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    state.record_debug(alloc::string::String::from(
        "Player attacked a rat with iron longsword, rolled 14 to hit plus 0 magic = 14, hit AC 9.",
    ));
    let text = screen(|ctx| state.render_debug(ctx));
    assert!(text.contains("DEBUG"), "{text}");
    assert!(text.contains("to-hit d20 + 0 magic"), "{text}");
    assert!(text.contains("damage"), "{text}");
    assert!(text.contains("ACTION LOG"), "{text}");
    assert!(text.contains("Player attacked a rat"), "{text}");
}

#[test]
fn player_and_monster_messages_both_remain_visible_with_full_history() {
    let mut state = DungeonState::new_with_seed(98);
    state.class = CharacterClass::Warrior;
    state.px = 10;
    state.py = 10;
    state.dexterity = 0;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 40,
        max_hp: 40, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 2,
        kind: MonsterKind::Rat,
    });
    for _ in 0..MESSAGE_HISTORY {
        state.set_message("old message");
    }
    state.begin_action();
    state.rng = rng_with_hit_rolls(&[9, 10]);
    state.attack_monster(0);
    state.end_turn();
    state.finish_action();

    let visible: Vec<alloc::string::String> = state.messages[state.message_shown.min(state.messages.len())..]
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    assert!(visible.iter().any(|m| m.contains("iron longsword")), "{visible:?}");
    assert!(
        visible.iter().any(|m| m.contains("rat bites you") || m.contains("rat misses you")),
        "{visible:?}"
    );
}

#[test]
fn headwear_does_not_use_the_trap_symbol() {
    for kind in [ItemKind::LeatherCap, ItemKind::IronHelmet, ItemKind::HelmOfInsight] {
        assert_eq!(kind.glyph(), b'[');
        assert_ne!(kind.glyph(), b'^');
    }
}

#[test]
fn short_messages_share_a_display_line() {
    let mut state = DungeonState::new_with_seed(99);
    state.messages.clear();
    state.message_shown = 0;
    state.set_message("You miss the rat.");
    state.set_message("The rat hits you.");
    let (lines, more) = state.wrapped_message_page();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "You miss the rat. The rat hits you.");
    assert!(!more);
}

#[test]
fn hp_colour_turns_yellow_then_red_as_it_drops() {
    let mut state = DungeonState::new_with_seed(100);
    state.constitution = 10;
    state.level = 1;
    state.depth = 1;
    state.hit_points = 24;
    assert_eq!(state.hp_color(), 96);
    state.hit_points = 13;
    assert_eq!(state.hp_color(), 96);
    state.hit_points = 12;
    assert_eq!(state.hp_color(), 93);
    state.hit_points = 7;
    assert_eq!(state.hp_color(), 93);
    state.hit_points = 6;
    assert_eq!(state.hp_color(), 91);
    state.hit_points = 1;
    assert_eq!(state.hp_color(), 91);
}

#[test]
fn gear_letters_stay_sticky_until_dropped() {
    let mut state = DungeonState::new_with_seed(101);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.equipment = [None; SLOT_COUNT];

    let place = |state: &mut DungeonState, kind: ItemKind| {
        state.items.push(Item {
            blessing: Blessing::Uncursed,
            x: state.px,
            y: state.py,
            kind,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
    };
    place(&mut state, ItemKind::IronLongsword);
    place(&mut state, ItemKind::LeatherArmor);
    assert_eq!(state.inventory[0].letter, b'a');
    assert_eq!(state.inventory[1].letter, b'b');

    // Dropping the first item frees 'a'; the remaining gear keeps 'b'.
    assert!(state.drop_inventory_index(0));
    assert_eq!(state.inventory.len(), 1);
    assert_eq!(state.inventory[0].letter, b'b');
    state.items.clear();

    // New loot takes the lowest free letter without disturbing existing gear.
    place(&mut state, ItemKind::Rapier);
    assert_eq!(state.inventory.len(), 2);
    assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::Rapier).unwrap().letter, b'a');
    assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::LeatherArmor).unwrap().letter, b'b');

    // Equipping and unequipping preserves the item's letter.
    let armor_index = state.inventory.iter().position(|g| g.kind == ItemKind::LeatherArmor).unwrap();
    assert!(state.equip_carried(armor_index));
    assert_eq!(state.equipment[GearSlot::Armor.index()].unwrap().letter, b'b');
    assert_eq!(state.slot_for_letter(b'b'), Some(GearSlot::Armor.index()));
    assert!(state.unequip_slot(GearSlot::Armor.index()));
    assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::LeatherArmor).unwrap().letter, b'b');
    assert_eq!(state.carried_index_for_letter(b'b'), Some(1));

    // A potion stack also keeps its assigned letter while it exists.
    place(&mut state, ItemKind::Potion);
    let potion_letter = state.potion_stacks[0].letter;
    assert!(potion_letter >= b'c');
    place(&mut state, ItemKind::IronHelmet);
    assert_eq!(state.potion_stacks[0].letter, potion_letter);
}

#[test]
fn weapon_miss_messages_put_the_monster_before_the_weapon() {
    let state = DungeonState::new_with_seed(102);
    assert_eq!(
        state.attack_misses_description(Some(Gear::new(ItemKind::SilveredSword)), false, "orc", false),
        "You miss the orc with your silvered sword."
    );
    assert_eq!(
        state.attack_misses_description(Some(Gear::new(ItemKind::RustyDagger)), true, "rat", false),
        "You miss the rat with your offhand rusty dagger."
    );
    assert_eq!(state.attack_misses_description(None, false, "rat", false), "You miss the rat.");
}

#[test]
fn looking_at_gear_on_stairs_mentions_both() {
    let mut state = DungeonState::new_with_seed(103);
    state.items.clear();
    state.tiles[state.py * W + state.px] = TILE_STAIRS;
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::IronHelmet,
        amount: 0,
        bonus: 1, bonus_known: true,
            unique: 0,
        myth_id: 0,
    });
    state.describe_current_space();
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("iron helmet +1"), "{text}");
    assert!(text.contains("staircase leads down"), "{text}");
}

#[test]
fn weapon_dice_follow_weapon_type() {
    assert_eq!(ItemKind::RustyDagger.weapon_dice(), Dice::new(1, 4));
    assert_eq!(ItemKind::ShortSword.weapon_dice(), Dice::new(1, 6));
    assert_eq!(ItemKind::IronLongsword.weapon_dice(), Dice::new(1, 8));
    assert_eq!(ItemKind::RunedSword.weapon_dice(), Dice::new(1, 12));
}

#[test]
fn natural_one_always_misses_and_natural_twenty_always_hits() {
    // Player natural 1 misses even against a rat's low AC.
    let mut state = DungeonState::new_with_seed(104);
    state.class = CharacterClass::Warrior;
    state.px = 10;
    state.py = 10;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 40,
        max_hp: 40, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 0,
        kind: MonsterKind::Rat,
    });
    state.rng = rng_with_first_d20(1);
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 40);

    // Monster natural 1 misses even with an overwhelming attack bonus.
    state.dexterity = 0;
    state.monsters[0].attack = 100;
    state.rng = rng_with_first_d20(1);
    let hp = state.hit_points;
    state.monster_turn(0);
    assert_eq!(state.hit_points, hp);

    // Monster natural 20 hits regardless of the player's AC.
    state.hit_points = 24;
    state.monsters[0].attack = 0;
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
    state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelShield));
    state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::IronHelmet));
    state.equipment[GearSlot::Gloves.index()] = Some(Gear::new(ItemKind::GauntletsOfStrength));
    state.equipment[GearSlot::Trousers.index()] = Some(Gear::new(ItemKind::StuddedTrousers));
    state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::IronBoots));
    state.dexterity = 0;
    assert!(state.monsters[0].attack < state.armor_class());
    state.rng = rng_with_first_d20(20);
    state.monster_turn(0);
    assert_eq!(state.hit_points, 24); // attack is 0, but the hit landed

    // Player natural 20 against a target whose AC exceeds the normal total.
    state.monsters[0].kind = MonsterKind::Troll; // AC 14
    state.monsters[0].hp = 100;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
    state.rng = rng_with_first_d20(20);
    let mut sim = state.rng;
    let _natural = sim.next_u32();
    let roll = (sim.next_u32() % 6 + 1) as i32;
    let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
    // 20 vs AC 14 is an automatic hit but only +6 over AC, not a critical.
    let expected = parts.total_for(roll);
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100 - expected);
    assert!(!state
        .messages
        .last()
        .map(|m| core::str::from_utf8(m).unwrap().contains("Critical hit!"))
        .unwrap_or(false));
}

#[test]
fn rolling_ten_over_ac_deals_critical_damage_with_weapon_multiplier() {
    assert_eq!(ItemKind::Rapier.critical_multiplier(), 2);
    assert_eq!(ItemKind::Scythe.critical_multiplier(), 3);
    assert_eq!(ItemKind::IronLongsword.critical_multiplier(), 2);

    let mut state = DungeonState::new_with_seed(105);
    state.class = CharacterClass::Warrior;
    state.px = 10;
    state.py = 10;
    state.level = 1;
    state.strength = 10;
    state.dexterity = 10;
    state.wisdom = 10;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Scythe));
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 100,
        max_hp: 100, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 0,
        kind: MonsterKind::Rat, // AC 9
    });
    // Roll 19 + 0 >= AC 9 + 10 -> critical with a scythe (x3).
    state.rng = rng_with_first_d20(19);
    let mut sim = state.rng;
    let _natural = sim.next_u32();
    let roll = (sim.next_u32() % 10 + 1) as i32;
    let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Scythe)), false);
    let expected = parts.total_for(roll) * 3;
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100 - expected);
}

#[test]
fn trolls_regenerate_and_goblinoids_spawn_in_groups() {
    let mut state = DungeonState::new_with_seed(106);
    state.px = 10;
    state.py = 10;
    state.monsters.clear();
    state.debug_log.clear();
    state.monsters.push(Monster {
        x: 0,
        y: 0,
        hp: 5,
        max_hp: 20, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 0,
        kind: MonsterKind::Troll,
    });
    state.end_turn(); // turn 1: troll regeneration period is 2, so no heal yet
    assert_eq!(state.monsters[0].hp, 5);
    state.end_turn(); // turn 2: heals 1
    assert_eq!(state.monsters[0].hp, 6);
    let log = alloc::string::String::from_utf8_lossy(state.debug_log.last().unwrap()).into_owned();
    assert!(log.contains("regenerated 1"), "{log}");

    let mut saw_group = false;
    for seed in 0..100u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, 4);
        let mut rng = GameRng::new(seed ^ 0xabcd);
        let mut named_mask = 0u16;
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, 4, &mut rng, &mut named_mask);
        for kind in [
            MonsterKind::Goblin,
            MonsterKind::GoblinArcher,
            MonsterKind::Hobgoblin,
            MonsterKind::Orc,
            MonsterKind::OrcArcher,
            MonsterKind::Bugbear,
        ] {
            if monsters.iter().filter(|m| m.kind == kind).count() >= 2 {
                saw_group = true;
            }
        }
    }
    assert!(saw_group, "expected goblinoid warbands at depth 4");
}

#[test]
fn goblin_archers_shoot_from_range_without_moving() {
    let mut state = DungeonState::new_with_seed(107);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.monsters.clear();
    state.messages.clear();
    state.debug_log.clear();
    state.monsters.push(Monster {
        x: 14,
        y: 10,
        hp: 6,
        max_hp: 6, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 2,
        kind: MonsterKind::GoblinArcher,
    });
    state.rng = rng_with_first_d20(20);
    let mut sim = state.rng;
    let _hit = sim.next_u32();
    let damage = (sim.next_u32() % 6 + 1) as i32;
    let hp = state.hit_points;
    state.end_turn();
    assert_eq!(state.hit_points, hp - damage);
    assert_eq!((state.monsters[0].x, state.monsters[0].y), (14, 10));
    let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(message.contains("goblin archer shoots you"), "{message}");
    let log = state
        .debug_log
        .iter()
        .rev()
        .find(|entry| core::str::from_utf8(entry).unwrap().contains("shot player"))
        .map(|entry| alloc::string::String::from_utf8_lossy(entry).into_owned())
        .unwrap();
    assert!(log.contains("shot player"), "{log}");
    assert!(log.contains("1d6"), "{log}");
}

#[test]
fn potion_types_stack_separately_and_cure_poison_and_disease() {
    let mut state = DungeonState::new_with_seed(108);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.constitution = 10;
    state.level = 1;
    state.depth = 1;
    let healthy_max = state.max_hp();
    for kind in [
        ItemKind::CurePoisonPotion,
        ItemKind::CurePoisonPotion,
        ItemKind::CureDiseasePotion,
        ItemKind::Potion,
        ItemKind::Potion,
    ] {
        state.items.push(Item {
            blessing: Blessing::Uncursed,
            x: state.px,
            y: state.py,
            kind,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
    }
    assert_eq!(state.potion_stacks.len(), 3);
    assert_eq!(state.total_potions(), 5);
    assert_eq!(state.carried_len(), 3);

    state.poisoned_turns = 4;
    state.diseased = true;
    assert_eq!(state.max_hp(), healthy_max - 4);
    let poison_letter = state
        .potion_stacks
        .iter()
        .find(|stack| stack.kind == ItemKind::CurePoisonPotion)
        .unwrap()
        .letter;
    let disease_letter = state
        .potion_stacks
        .iter()
        .find(|stack| stack.kind == ItemKind::CureDiseasePotion)
        .unwrap()
        .letter;
    assert!(state.quaff_potion(poison_letter));
    assert_eq!(state.poisoned_turns, 0);
    assert!(state.quaff_potion(disease_letter));
    assert!(!state.diseased);
    assert_eq!(state.max_hp(), healthy_max);
}

#[test]
fn snakes_poison_and_the_poison_ticks_each_turn_until_cured() {
    let mut state = DungeonState::new_with_seed(109);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.dexterity = 0;
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 8,
        max_hp: 8, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 2,
        kind: MonsterKind::Snake,
    });
    state.rng = rng_with_first_d20(20);
    let hp = state.hit_points;
    state.end_turn();
    // 2 bite + 2 venom, then 1 poison tick; poison has 5 turns left.
    assert_eq!(state.hit_points, hp - 5);
    assert_eq!(state.poisoned_turns, 5);
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::CurePoisonPotion,
        count: 1,
        letter: b'a', myth_id: 0 ,
    });
    assert!(state.quaff_potion(b'a'));
    assert_eq!(state.poisoned_turns, 0);
}

#[test]
fn bats_can_disease_the_player_and_cure_disease_restores_max_hp() {
    let mut state = DungeonState::new_with_seed(110);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.dexterity = 0;
    state.constitution = 10;
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 5,
        max_hp: 5, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        attack: 1,
        kind: MonsterKind::Bat,
    });
    // Find a seed where the bat hits naturally and its disease roll succeeds.
    let mut chosen = None;
    for seed in 0..10_000u64 {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 20 + 1 == 20 && rng.next_u32() % 100 < 40 {
            chosen = Some(GameRng::new(seed));
            break;
        }
    }
    state.rng = chosen.unwrap();
    let max_before = state.max_hp();
    state.end_turn();
    assert!(state.diseased);
    assert_eq!(state.max_hp(), max_before - 4);
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::CureDiseasePotion,
        count: 1,
        letter: b'a', myth_id: 0 ,
    });
    assert!(state.quaff_potion(b'a'));
    assert!(!state.diseased);
    assert_eq!(state.max_hp(), max_before);
}

#[test]
fn relative_speed_grants_extra_monster_actions() {
    let mut state = DungeonState::new_with_seed(111);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.speed = 10;
    state.hit_points = 1000;
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 1000,
        max_hp: 1000,
        attack: 0,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        kind: MonsterKind::Rat, // speed 1.2
    });
    state.debug_log.clear();
    for _ in 0..4 {
        state.end_turn();
    }
    let count_actions = |state: &DungeonState| {
        state
            .debug_log
            .iter()
            .filter(|entry| {
                core::str::from_utf8(entry)
                    .map(|text| text.contains("attacked player"))
                    .unwrap_or(false)
            })
            .count()
    };
    assert_eq!(count_actions(&state), 4);
    state.end_turn();
    // Fifth round: 4 * 0.2 remainder reaches 1.0 -> two actions.
    assert_eq!(count_actions(&state), 6);

    // Equipping +0.2 speed makes the player equally fast, so no double action.
    state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::BootsOfSwiftness));
    state.monsters[0].energy = 0;
    state.debug_log.clear();
    for _ in 0..5 {
        state.end_turn();
    }
    assert_eq!(count_actions(&state), 5);
}

#[test]
fn rare_speed_items_increase_player_speed() {
    let mut state = DungeonState::new_with_seed(112);
    state.equipment = [None; SLOT_COUNT];
    state.speed = 10;
    assert_eq!(state.effective_speed(), 10);
    state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::BootsOfSwiftness));
    assert_eq!(state.effective_speed(), 12);
    state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfHaste));
    assert_eq!(state.effective_speed(), 14);

    let mut saw_rare = false;
    let mut rng = GameRng::new(123);
    for _ in 0..2000 {
        let kind = random_gear_loot(8, &mut rng);
        if matches!(kind, ItemKind::BootsOfSwiftness | ItemKind::RingOfHaste) {
            saw_rare = true;
        }
    }
    assert!(saw_rare, "rare speed items should appear on deep levels");
}

#[test]
fn elemental_weapons_trigger_immunities_and_vulnerabilities() {
    assert_eq!(ItemKind::FlamingLongsword.damage_type(), DamageType::Fire);
    assert_eq!(ItemKind::FrostLongsword.damage_type(), DamageType::Cold);
    assert_eq!(ItemKind::IronLongsword.damage_type(), DamageType::Slashing);
    assert_eq!(ItemKind::Rapier.damage_type(), DamageType::Piercing);
    assert_eq!(ItemKind::Warhammer.damage_type(), DamageType::Bludgeoning);
    assert_eq!(ItemKind::FlamingLongsword.damage_type(), DamageType::Fire);
    assert_eq!(ItemKind::FrostLongsword.damage_type(), DamageType::Cold);
    assert_eq!(ItemKind::HolyBlade.damage_type(), DamageType::Holy);
    assert_eq!(ItemKind::UnholyBlade.damage_type(), DamageType::Unholy);
    assert_eq!(ItemKind::RadiantMace.damage_type(), DamageType::Radiant);
    assert_eq!(ItemKind::NecroticScythe.damage_type(), DamageType::Necrotic);
    assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Bludgeoning), 2);
    assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Radiant), 2);
    assert_eq!(MonsterKind::Wraith.damage_multiplier(DamageType::Necrotic), 0);
    assert_eq!(MonsterKind::Wraith.damage_multiplier(DamageType::Radiant), 2);
    assert_eq!(MonsterKind::FrostTroll.damage_multiplier(DamageType::Cold), 0);
    assert_eq!(MonsterKind::FrostTroll.damage_multiplier(DamageType::Fire), 2);
    assert_eq!(MonsterKind::FireImp.damage_multiplier(DamageType::Fire), 0);
    assert_eq!(MonsterKind::FireImp.damage_multiplier(DamageType::Cold), 2);
    assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Poison), 0);
    assert!(MonsterKind::FrostTroll.regenerates());

    let setup = || {
        let mut state = DungeonState::new_with_seed(113);
        state.tiles = vec![TILE_ROOM; W * H];
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.px = 10;
        state.py = 10;
        state.equipment = [None; SLOT_COUNT];
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 100,
            max_hp: 100,
            attack: 0,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
            kind: MonsterKind::FrostTroll,
        });
        state.messages.clear();
        state
    };

    let mut state = setup();
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::FlamingLongsword));
    state.rng = rng_with_hit_rolls(&[14]);
    let mut sim = state.rng;
    let _hit = sim.next_u32();
    let roll = (sim.next_u32() % 8 + 1) as i32;
    let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::FlamingLongsword)), false);
    let expected = parts.total_for(roll) * 2;
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100 - expected);
    let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(message.contains("It is vulnerable to fire damage!"), "{message}");

    let mut killing_state = setup();
    killing_state.monsters[0].hp = 1;
    killing_state.monsters[0].max_hp = 1;
    killing_state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::FlamingLongsword));
    killing_state.rng = rng_with_hit_rolls(&[14]);
    killing_state.attack_monster(0);
    assert!(!killing_state.monsters[0].is_alive());
    let message = killing_state
        .messages
        .iter()
        .rev()
        .filter_map(|m| core::str::from_utf8(m).ok())
        .find(|m| m.contains("You slay"))
        .expect("killing blow message should remain in history");
    assert!(message.contains("It was vulnerable to fire damage!"), "{message}");
    assert!(!message.contains("It is vulnerable"), "{message}");

    let mut state = setup();
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::FrostLongsword));
    state.rng = rng_with_hit_rolls(&[14]);
    state.attack_monster(0);
    assert_eq!(state.monsters[0].hp, 100);
    let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(message.contains("immune to cold"), "{message}");
}

#[test]
fn unique_items_are_named_and_spawn_only_once_per_playthrough() {
    let restbringer = Gear::unique_gear(1).unwrap();
    assert_eq!(restbringer.name(), "Restbringer");
    assert_eq!(restbringer.kind, ItemKind::SteelLongsword);
    assert_eq!(restbringer.damage_type(), DamageType::Holy);
    assert_eq!(restbringer.bonus, 2);

    let mut mask = 0u32;
    let mut rng = GameRng::new(777);
    let mut seen = [false; UNIQUE_ITEMS.len()];
    for _ in 0..200 {
        if let Some(gear) = take_random_unique(10, &mut rng, &mut mask) {
            assert!(gear.unique > 0);
            let index = gear.unique as usize - 1;
            assert!(!seen[index], "{} spawned twice", gear.name());
            seen[index] = true;
        }
    }
    assert!(seen.iter().all(|seen| *seen));
    assert_eq!(mask, (1u32 << UNIQUE_ITEMS.len()) - 1);
    assert!(take_random_unique(10, &mut rng, &mut mask).is_none());
}

#[test]
fn unique_artifact_drop_rates_are_low_on_the_ground_and_from_ordinary_enemies() {
    assert_eq!(unique_ground_chance_per_mille(2), 0);
    assert_eq!(unique_ground_chance_per_mille(3), 40);
    assert_eq!(unique_ground_chance_per_mille(12), 40);
    assert_eq!(unique_monster_chance_per_mille(2, false), 0);
    assert_eq!(unique_monster_chance_per_mille(2, true), 0);
    for depth in 3..=40 {
        let ordinary = unique_monster_chance_per_mille(depth, false);
        let special = unique_monster_chance_per_mille(depth, true);
        assert_eq!(ordinary, 5, "ordinary unique drop at depth {depth}");
        assert!(special > ordinary, "special drop should beat ordinary at depth {depth}");
        assert!(special <= 50, "special unique drop capped at 5% at depth {depth}");
        assert!(unique_ground_chance_per_mille(depth) <= 40);
    }
    assert_eq!(unique_monster_chance_per_mille(10, true), 20);
    assert_eq!(unique_monster_chance_per_mille(40, true), 50);
}

#[test]
fn gear_modifies_ac_and_soaks_specific_damage_types() {
    let mut state = DungeonState::new_with_seed(114);
    state.class = CharacterClass::Warrior;
    state.level = 1;
    state.dexterity = 10;
    state.equipment = [None; SLOT_COUNT];

    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
    let chain_ac = state.armor_class();
    assert_eq!(chain_ac, 14);
    assert_eq!(state.armor_class_vs(DamageType::Slashing), chain_ac + 2);
    assert_eq!(state.armor_class_vs(DamageType::Bludgeoning), chain_ac - 2);
    assert_eq!(state.armor_soak_vs(DamageType::Slashing), 1);
    assert_eq!(state.armor_soak_vs(DamageType::Bludgeoning), 0);

    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::RunicArmor));
    let runic_ac = state.armor_class();
    assert_eq!(runic_ac, 17);
    assert_eq!(state.armor_class_vs(DamageType::Fire), runic_ac + 2);
    assert_eq!(state.armor_class_vs(DamageType::Cold), runic_ac + 2);
    assert_eq!(state.armor_class_vs(DamageType::Unholy), runic_ac - 1);
    assert_eq!(state.armor_soak_vs(DamageType::Fire), 1);
    assert_eq!(state.armor_soak_vs(DamageType::Necrotic), 1);

    // Fire imp hits a runic-armor wearer: 1 point soaked, then fire
    // resistance halves the remaining 2 damage to 1.
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.dexterity = 0;
    state.hit_points = 100;
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 3,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
        kind: MonsterKind::FireImp,
    });
    state.rng = rng_with_first_d20(20);
    state.end_turn();
    assert_eq!(state.hit_points, 99);
}

#[test]
fn paladins_halve_incoming_holy_damage() {
    let make_state = |class: CharacterClass| {
        let mut state = DungeonState::new_with_seed(115);
        state.tiles = vec![TILE_ROOM; W * H];
        state.class = class;
        state.level = 1;
        state.dexterity = 0;
        state.hit_points = 100;
        state.equipment = [None; SLOT_COUNT];
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 12,
            max_hp: 12,
            attack: 10,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0,
            kind: MonsterKind::Zealot,
        });
        state.px = 10;
        state.py = 10;
        state.rng = rng_with_first_d20(20);
        state
    };
    assert_eq!(MonsterKind::Zealot.damage_type(), DamageType::Holy);

    let mut paladin = make_state(CharacterClass::Paladin);
    paladin.end_turn();
    assert_eq!(paladin.hit_points, 95);

    let mut warrior = make_state(CharacterClass::Warrior);
    warrior.end_turn();
    assert_eq!(warrior.hit_points, 90);
}

#[test]
fn named_monsters_spawn_once_with_their_names_and_bonuses() {
    let mut mask = 0u16;
    let mut seen = [false; NAMED_MONSTERS.len()];
    let mut found = 0usize;
    let depth = 10;
    let depth_attack_bonus = (depth as i32 - 1) / 2;
    for seed in 0..500u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, depth);
        let mut rng = GameRng::new(seed ^ 0x55aa);
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, depth, &mut rng, &mut mask);
        for monster in monsters.iter().filter(|m| m.name_id > 0) {
            let index = monster.name_id as usize - 1;
            assert!(!seen[index], "{} spawned twice", monster.name());
            seen[index] = true;
            found += 1;
            let def = named_def(monster.name_id).unwrap();
            assert_eq!(monster.name(), def.name);
            assert_eq!(monster.kind, def.kind);
            assert_eq!(
                monster.attack,
                monster.kind.def().attack + depth_attack_bonus + def.attack_bonus
            );
        }
    }
    assert!(found >= 2);
    assert_eq!(mask, (1u16 << NAMED_MONSTERS.len()) - 1);
}

#[test]
fn monster_tables_and_mythic_roster_are_depth_banded() {
    let mut rng = GameRng::new(0x1234_5678);
    for _ in 0..5000 {
        let kind = choose_monster_kind(5, &mut rng);
        assert!(
            !matches!(kind, MonsterKind::DragonWhelp | MonsterKind::Lich),
            "depth 5 should not spawn {kind:?}"
        );
    }
    for _ in 0..5000 {
        let kind = choose_monster_kind(4, &mut rng);
        assert!(
            !matches!(
                kind,
                MonsterKind::Jiangshi
                    | MonsterKind::Rakshasa
                    | MonsterKind::Oni
                    | MonsterKind::Dullahan
                    | MonsterKind::Wendigo
                    | MonsterKind::Draugr
                    | MonsterKind::Manticore
                    | MonsterKind::FeatheredSerpent
                    | MonsterKind::Taniwha
                    | MonsterKind::Ifrit
            ),
            "depth 4 spawned gated mythic {kind:?}"
        );
    }
    let mut saw_dragon = false;
    let mut saw_lich = false;
    for _ in 0..5000 {
        match choose_monster_kind(7, &mut rng) {
            MonsterKind::DragonWhelp => saw_dragon = true,
            MonsterKind::Lich => saw_lich = true,
            _ => {}
        }
    }
    assert!(saw_dragon && saw_lich, "depth 7 should include dragon whelps and liches");

    let mut saw_late_mythic = false;
    for _ in 0..5000 {
        if matches!(
            choose_monster_kind(8, &mut rng),
            MonsterKind::FeatheredSerpent | MonsterKind::Taniwha | MonsterKind::Ifrit
        ) {
            saw_late_mythic = true;
            break;
        }
    }
    assert!(saw_late_mythic, "depth 8 should unlock late mythic creatures");
}

#[test]
fn named_monsters_are_capped_per_level_and_dead_boss_rooms_get_guards() {
    let mut saw_named = false;
    for seed in 0..200u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, 10);
        let mut rng = GameRng::new(seed ^ 0x77aa);
        let mut mask = 0u16;
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, 10, &mut rng, &mut mask);
        let named_count = monsters.iter().filter(|m| m.name_id > 0).count();
        assert!(named_count <= 1, "level {seed} spawned {named_count} named monsters");
        saw_named |= named_count == 1;
    }
    assert!(saw_named, "expected at least one named spawn");

    let mut checked = false;
    for seed in 0..200u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, 10);
        let Some(room) = rooms
            .iter()
            .find(|room| room_theme_named_monster_id(room.theme).is_some())
        else {
            continue;
        };
        let id = room_theme_named_monster_id(room.theme).unwrap();
        let def = named_def(id).unwrap();
        let mut mask = u16::MAX;
        let mut rng = GameRng::new(seed ^ 0xbeef);
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, 10, &mut rng, &mut mask);
        assert!(!monsters.iter().any(|m| m.name_id > 0));
        let guards = monsters
            .iter()
            .filter(|m| {
                m.kind == def.kind
                    && (m.x as i32) > room.x1
                    && (m.x as i32) < room.x2
                    && (m.y as i32) > room.y1
                    && (m.y as i32) < room.y2
            })
            .count();
        assert!(
            guards >= 1,
            "dead boss room for {} should contain guards",
            def.name
        );
        checked = true;
        break;
    }
    assert!(checked, "expected a high-level themed boss room");
}

#[test]
fn examine_command_reports_gear_properties() {
    let mut state = DungeonState::new_with_seed(116);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut restbringer = Gear::unique_gear(1).unwrap();
    restbringer.letter = b'a';
    state.inventory.push(restbringer);
    let mut chain = Gear::with_bonus(ItemKind::ChainMail, 1);
    chain.letter = b'b';
    state.inventory.push(chain);

    let unique_text = state.examine_item(b'a').unwrap();
    assert!(unique_text.contains("Restbringer"), "{unique_text}");
    assert!(unique_text.contains("unique steel longsword +2"), "{unique_text}");
    assert!(unique_text.contains("holy"), "{unique_text}");
    assert!(unique_text.contains("+2 to hit and damage"), "{unique_text}");

    let armor_text = state.examine_item(b'b').unwrap();
    assert!(armor_text.contains("This chain mail +1 gives 5 AC."), "{armor_text}");
    assert!(armor_text.contains("+2 AC against slashing"), "{armor_text}");
    assert!(armor_text.contains("-2 AC against bludgeoning"), "{armor_text}");
    assert!(armor_text.contains("soaks 1 slashing damage"), "{armor_text}");

    for ch in b"#ex" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Examine)));
}

#[test]
fn closed_doors_block_sight_and_open_when_walked_into() {
    let mut state = DungeonState::new_with_seed(117);
    state.tiles = vec![TILE_ROCK; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 10;
    state.py = 10;
    state.tiles[10 * W + 10] = TILE_ROOM;
    state.tiles[10 * W + 11] = TILE_DOOR;
    state.tiles[10 * W + 12] = TILE_ROOM;
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 11], "closed door next to visible floor should be seen");
    assert!(!visible[10 * W + 12], "closed door should block sight");
    state.player_move(1, 0);
    assert_eq!(state.tiles[10 * W + 11], TILE_DOOR_OPEN);
    assert_eq!((state.px, state.py), (10, 10));
    assert_eq!(state.turn, 1);
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 12], "open door should let sight through");
    // The open doorway can be entered on a later turn.
    state.player_move(1, 0);
    assert_eq!((state.px, state.py), (11, 10));
    assert_eq!(state.turn, 2);

}

#[test]
fn ranged_attackers_advance_when_line_of_sight_is_broken() {
    let mut state = DungeonState::new_with_seed(119);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.tiles[10 * W + 13] = TILE_WALL;
    state.monsters.clear();
    state.messages.clear();
    state.debug_log.clear();
    state.monsters.push(Monster {
        x: 16,
        y: 10,
        hp: 6,
        max_hp: 6,
        attack: 2,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0, legend_id: 0,
        kind: MonsterKind::GoblinArcher,
    });
    state.end_turn();
    assert_eq!(state.monsters[0].x, 15);
    assert_eq!(state.monsters[0].y, 10);
    assert!(!state
        .debug_log
        .iter()
        .any(|entry| core::str::from_utf8(entry).unwrap().contains("shot player")));

    // When the straight path is blocked, it routes around the wall.
    for _ in 0..4 {
        state.end_turn();
    }
    assert!(
        state.monsters[0].x <= 13 && (state.monsters[0].x, state.monsters[0].y) != (14, 10),
        "archer should route around the wall, got ({}, {})",
        state.monsters[0].x,
        state.monsters[0].y
    );
}

#[test]
fn examine_omits_ac_line_for_jewelry_without_ac() {
    let mut state = DungeonState::new_with_seed(120);
    state.inventory.clear();
    let mut haste = Gear::new(ItemKind::RingOfHaste);
    haste.letter = b'a';
    state.inventory.push(haste);
    let mut strength = Gear::new(ItemKind::RingOfPower);
    strength.letter = b'b';
    state.inventory.push(strength);
    let mut protection = Gear::new(ItemKind::CopperRing);
    protection.letter = b'c';
    state.inventory.push(protection);

    let haste_text = state.examine_item(b'a').unwrap();
    assert!(!haste_text.contains("AC"), "{haste_text}");
    assert!(haste_text.contains("speed"), "{haste_text}");

    let strength_text = state.examine_item(b'b').unwrap();
    assert!(!strength_text.contains("AC"), "{strength_text}");
    assert!(strength_text.contains("STR +2"), "{strength_text}");

    let protection_text = state.examine_item(b'c').unwrap();
    assert!(protection_text.contains("1 AC"), "{protection_text}");
}

#[test]
fn multiple_ground_items_prompt_for_pickup_choice() {
    let mut state = DungeonState::new_with_seed(121);
    state.monsters.clear();
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 12, bonus: 0, bonus_known: false, unique: 0, myth_id: 0 });
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 1, bonus_known: false, unique: 0, myth_id: 0 });
    state.items.push(Item { blessing: Blessing::Uncursed, x: state.px, y: state.py, kind: ItemKind::Potion, amount: 0, bonus: 0, bonus_known: false, unique: 0, myth_id: 0 });

    assert!(!state.start_pickup());
    assert!(state.pickup_list);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Pickup)));
    assert_eq!(state.items.len(), 3);
    assert_eq!(state.turn, 0);

    // Letter b selects the second listed item (the sword).
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(!state.pickup_list);
    assert_eq!(state.items.len(), 2);
    assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
    assert_eq!(state.inventory[0].bonus, 1);
    assert_eq!(state.turn, 1);

    // Two items remain, so another chooser opens; then a single item
    // remaining is picked up immediately without a prompt.
    assert!(!state.start_pickup());
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.items.len(), 1);
    assert!(state.potion_stacks.is_empty() || state.total_potions() == 0);
    assert!(state.start_pickup());
    assert_eq!(state.total_potions(), 1);
    assert!(state.items.is_empty());
}

#[test]
fn natural_regeneration_is_based_on_constitution() {
    let mut state = DungeonState::new_with_seed(122);
    state.monsters.clear();
    state.constitution = 10;
    assert_eq!(state.regeneration_period(), 5);
    state.hit_points = state.max_hp() - 5;
    let before = state.hit_points;
    for _ in 0..4 {
        state.end_turn();
    }
    assert_eq!(state.hit_points, before, "CON 10 regenerates only every 5 turns");
    state.end_turn();
    assert_eq!(state.hit_points, before + 1);

    state.constitution = 20;
    assert_eq!(state.regeneration_period(), 2);
    state.constitution = 5;
    assert_eq!(state.regeneration_period(), 10);
    state.constitution = 12;
    state.diseased = true; // disease suppresses natural regeneration
    assert_eq!(state.regeneration_period(), 0);
    state.diseased = false;
    state.poisoned_turns = 3;
    assert_eq!(state.regeneration_period(), 0);
    state.poisoned_turns = 0;
    assert_eq!(state.regeneration_period(), 4);

    // Monsters use the same Constitution-based cadence.
    assert_eq!(MonsterKind::Rat.regeneration_period(), 5);
    assert_eq!(MonsterKind::Troll.regeneration_period(), 2);
    assert_eq!(MonsterKind::Lich.regeneration_period(), 0);

    let mut state = DungeonState::new_with_seed(123);
    state.px = 20;
    state.py = 20;
    state.turn = 4;
    state.monsters.clear();
    state.monsters.push(Monster { x: 0, y: 0, hp: 5, max_hp: 10, attack: 0, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0, kind: MonsterKind::Rat });
    state.monsters.push(Monster { x: 1, y: 0, hp: 5, max_hp: 10, attack: 0, energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None, name_id: 0, legend_id: 0, kind: MonsterKind::Skeleton });
    state.end_turn(); // turn 5
    assert_eq!(state.monsters[0].hp, 6);
    assert_eq!(state.monsters[1].hp, 5);
}

#[test]
fn poison_and_disease_suppress_natural_regeneration_until_cured() {
    let mut state = DungeonState::new_with_seed(124);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.constitution = 20; // would normally heal every 2 turns

    state.diseased = true;
    state.hit_points = state.max_hp() - 5;
    let hp = state.hit_points;
    for _ in 0..4 {
        state.end_turn();
    }
    assert_eq!(state.hit_points, hp, "disease should prevent regeneration");
    state.diseased = false;
    state.hit_points = state.max_hp() - 5;
    let hp = state.hit_points;
    state.end_turn();
    state.end_turn();
    assert!(state.hit_points > hp, "regeneration resumes once cured");

    state.poisoned_turns = 4;
    let hp = state.hit_points;
    state.debug_log.clear();
    for _ in 0..3 {
        state.end_turn();
    }
    assert!(state.hit_points <= hp, "poison should prevent regeneration");
    let log = alloc::string::String::from_utf8_lossy(state.debug_log.last().unwrap()).into_owned();
    assert!(!log.contains("Natural regeneration"), "{log}");
    state.poisoned_turns = 0;
    state.hit_points = state.max_hp() - 3;
    let hp = state.hit_points;
    state.end_turn();
    state.end_turn();
    assert_eq!(state.hit_points, hp + 1, "regeneration resumes after poison cures");
}

#[test]
fn monster_lore_tracks_encounters_and_reports_abilities() {
    let mut state = DungeonState::new_with_seed(123);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.monsters.clear();
    state.monsters.push(Monster {
        x: 12,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 3,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0, legend_id: 0,
        kind: MonsterKind::FireImp,
    });
    let visibility = state.compute_visibility();
    state.note_visible_monsters(&visibility);
    let entries = state.encountered_monsters();
    assert!(entries.contains(&EncounteredMonster::Kind(MonsterKind::FireImp)));
    let info = state.monster_info(EncounteredMonster::Kind(MonsterKind::FireImp)).join(" ");
    assert!(info.contains("fire imp"), "{info}");
    assert!(info.contains("immune to flame"), "{info}");
    assert!(info.contains("immune to fire and unholy damage"), "{info}");
    assert!(info.contains("vulnerable to cold and holy damage"), "{info}");
    assert!(!info.contains("HP "), "{info}");
    assert!(!info.contains("AC "), "{info}");
    assert!(!info.contains("XP "), "{info}");
    assert!(!info.contains("Abilities:"), "{info}");

    for ch in b"#monster" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    assert!(state.monster_list);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Monster)));

    // Every unique artifact and named monster has a one-sentence description.
    for def in UNIQUE_ITEMS {
        assert!(!def.description.is_empty());
        assert!(def.description.ends_with('.'));
    }
    for def in NAMED_MONSTERS {
        assert!(!def.description.is_empty());
        assert!(def.description.ends_with('.'));
    }
    for def in MONSTERS.iter() {
        assert!(!def.description.is_empty());
    }
    for def in MYTH_ITEMS.iter() {
        assert!(!def.name.is_empty());
        assert!(def.name.is_ascii());
        assert!(!def.description.is_empty());
        assert!(def.description.ends_with('.'));
        assert!(def.description.is_ascii());
    }
}

#[test]
fn vowel_ware_uses_an_article() {
    assert_eq!(ItemKind::CopperEarring.article(), "an");
    assert_eq!(ItemKind::EarringOfLight.article(), "an");
    assert_eq!(ItemKind::IronLongsword.article(), "an");
    assert_eq!(ItemKind::ClothGloves.article(), "a pair of");
}

#[test]
fn generated_doors_begin_both_open_and_closed() {
    let mut open = 0usize;
    let mut closed = 0usize;
    for seed in 0..30u64 {
        let (tiles, _, _, _, _) = generate_level(seed, 1);
        open += tiles.iter().filter(|tile| **tile == TILE_DOOR_OPEN).count();
        closed += tiles.iter().filter(|tile| **tile == TILE_DOOR).count();
    }
    assert!(open > 0, "expected some generated open doors");
    assert!(closed > 0, "expected some generated closed doors");
}

#[test]
fn about_a_tenth_of_generated_doors_are_hidden() {
    let mut open = 0usize;
    let mut closed = 0usize;
    let mut hidden = 0usize;
    for seed in 0..120u64 {
        for depth in 1..=4u32 {
            let (tiles, _, _, _, _) = generate_level(seed, depth);
            open += tiles.iter().filter(|tile| **tile == TILE_DOOR_OPEN).count();
            closed += tiles.iter().filter(|tile| **tile == TILE_DOOR).count();
            hidden += tiles.iter().filter(|tile| **tile == TILE_HIDDEN_DOOR).count();
        }
    }
    let total = open + closed + hidden;
    assert!(hidden > 0, "expected hidden doors to generate");
    assert!(
        hidden * 100 >= total * 5 && hidden * 100 <= total * 16,
        "hidden doors {hidden} should be roughly a tenth of {total} doors"
    );
}

#[test]
fn search_discovers_nearby_hidden_items_and_doors() {
    let mut state = DungeonState::new_with_seed(15);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.chests.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.explored = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.tiles[10 * W + 11] = TILE_HIDDEN_DOOR;
    state.hidden_items = vec![
        Item {
            blessing: Blessing::Uncursed,
            x: 11,
            y: 10,
            kind: ItemKind::Gold,
            amount: 12,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        },
        Item {
            blessing: Blessing::Uncursed,
            x: 15,
            y: 10,
            kind: ItemKind::Potion,
            amount: 0,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        },
    ];
    let turn_before = state.turn;
    tick_keys(&mut state, b"s");
    assert_eq!(state.turn, turn_before + 1);
    assert_eq!(state.tiles[10 * W + 11], TILE_DOOR);
    assert_eq!(state.hidden_items.len(), 1);
    assert!(state
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Gold && item.amount == 12));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("hidden item"), "{msg}");
    assert!(msg.contains("hidden door"), "{msg}");
}

#[test]
fn ring_of_seeking_can_perform_a_free_search_each_turn() {
    let mut success_seed = None;
    let mut fail_seed = None;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        let roll = rng.next_u32() % 100;
        if roll < RING_OF_SEEKING_SEARCH_CHANCE {
            if success_seed.is_none() {
                success_seed = Some(seed);
            }
        } else if fail_seed.is_none() {
            fail_seed = Some(seed);
        }
        if success_seed.is_some() && fail_seed.is_some() {
            break;
        }
    }
    let success_seed = success_seed.unwrap();
    let fail_seed = fail_seed.unwrap();

    let setup = |seed: u64| {
        let mut state = DungeonState::new_with_seed(18);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.items.clear();
        state.chests.clear();
        state.hidden_items.clear();
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.explored = vec![true; W * H];
        state.px = 10;
        state.py = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::LeftRing.index()] =
            Some(Gear::new(ItemKind::RingOfSeeking));
        state.tiles[10 * W + 9] = TILE_HIDDEN_DOOR;
        state.hidden_items.push(Item {
            blessing: Blessing::Uncursed,
            x: 11,
            y: 10,
            kind: ItemKind::Gold,
            amount: 9,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        });
        state.rng = GameRng::new(seed);
        state
    };

    let mut success = setup(success_seed);
    let turn_before = success.turn;
    success.end_turn();
    assert_eq!(success.turn, turn_before + 1);
    assert_eq!(success.tiles[10 * W + 9], TILE_DOOR);
    assert!(success.hidden_items.is_empty());
    assert!(success
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Gold && item.amount == 9));
    let msg = core::str::from_utf8(success.messages.last().unwrap()).unwrap();
    assert!(msg.contains("hidden item") && msg.contains("hidden door"), "{msg}");

    let mut failed = setup(fail_seed);
    let turn_before = failed.turn;
    failed.end_turn();
    assert_eq!(failed.turn, turn_before + 1);
    assert_eq!(failed.tiles[10 * W + 9], TILE_HIDDEN_DOOR);
    assert_eq!(failed.hidden_items.len(), 1);
    assert!(!failed
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Gold));

    let mut ring = Gear::new(ItemKind::RingOfSeeking);
    ring.letter = b'a';
    failed.inventory.clear();
    failed.inventory.push(ring);
    let text = failed.examine_item(b'a').unwrap();
    assert!(text.contains("search") && text.contains("10%"), "{text}");
    assert_eq!(ItemKind::RingOfSeeking.search_chance(), 10);
}

#[test]
fn chests_spawn_with_one_to_three_items_and_can_be_looted() {
    for seed in 0..40u64 {
        let state = DungeonState::new_with_seed(seed);
        assert_eq!(state.chests.len(), 1, "seed {seed}");
        let chest = &state.chests[0];
        assert!((1..=3).contains(&chest.contents.len()));
        assert_eq!(state.tiles[chest.y * W + chest.x], TILE_CHEST);
    }

    let mut state = DungeonState::new_with_seed(16);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    let chest_x = 11;
    let chest_y = 10;
    state.tiles[chest_y * W + chest_x] = TILE_CHEST;
    state.chests.push(Chest {
        x: chest_x,
        y: chest_y,
        contents: vec![
            Item {
                blessing: Blessing::Uncursed,
                x: 0,
                y: 0,
                kind: ItemKind::Gold,
                amount: 17,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                bonus_known: false,
            },
            Item {
                blessing: Blessing::Uncursed,
                x: 0,
                y: 0,
                kind: ItemKind::Potion,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                bonus_known: false,
            },
        ],
    });
    let turn_before = state.turn;
    for ch in b"#loot" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    assert_eq!(state.turn, turn_before + 1);
    assert!(state.chests.is_empty());
    assert_eq!(state.tiles[chest_y * W + chest_x], TILE_ROOM);
    assert!(state
        .items
        .iter()
        .any(|item| item.x == chest_x && item.y == chest_y && item.kind == ItemKind::Gold));
    assert!(state
        .items
        .iter()
        .any(|item| item.x == chest_x && item.y == chest_y && item.kind == ItemKind::Potion));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("loot") && msg.contains("17 gold"), "{msg}");

    // Looting without a nearby chest is refused and does not take a turn.
    let mut empty = DungeonState::new_with_seed(17);
    empty.monsters.clear();
    empty.chests.clear();
    let turn_before = empty.turn;
    assert!(!empty.loot_chest());
    assert_eq!(empty.turn, turn_before);
    let msg = core::str::from_utf8(empty.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no chest"), "{msg}");
}

#[test]
fn unique_artifacts_are_named_without_an_article() {
    let mut state = DungeonState::new_with_seed(124);
    state.items.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let emberbrand = Gear::unique_gear(3).unwrap();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: emberbrand.kind,
        amount: 0,
        bonus: emberbrand.bonus, bonus_known: false,
        unique: emberbrand.unique,
        myth_id: 0,
    });
    state.describe_current_space();
    assert_eq!(
        state.messages.last().unwrap().as_slice(),
        b"On the ground here: Emberbrand."
    );
    assert!(state.pick_item_at_player());
    assert_eq!(
        state.messages.last().unwrap().as_slice(),
        b"You pick up Emberbrand."
    );
    let index = state.inventory.iter().position(|g| g.unique == 3).unwrap();
    assert!(state.equip_carried(index));
    let equip = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(equip, "You equip Emberbrand (right hand).");
    assert!(state.unequip_slot(GearSlot::RightHand.index()));
    let unequip = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(unequip, "You remove Emberbrand.");
}

#[test]
fn legendary_roster_is_imported_and_encounterable() {
    assert!(LEGENDS.len() > 650, "imported {} legends", LEGENDS.len());
    for def in LEGENDS {
        assert!(!def.name.is_empty());
        assert!(def.name.is_ascii());
        assert!(!def.description.is_empty());
        assert!(def.description.ends_with('.'));
        assert!(def.description.starts_with("A legendary "));
        assert!(!def.description.contains("catalogued"));
        assert!(!def.description.contains("lore"));
        assert!(def.min_depth >= 3 && def.min_depth <= 6);
    }
    let mut found = None;
    for seed in 0..100u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, 6);
        let mut rng = GameRng::new(seed ^ 0x1234);
        let mut named_mask = 0u16;
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, 6, &mut rng, &mut named_mask);
        if let Some(monster) = monsters.into_iter().find(|m| m.legend_id > 0) {
            found = Some(monster);
            break;
        }
    }
    let mut monster = found.expect("a legendary creature should spawn at depth 6");
    let def = LEGENDS.get(monster.legend_id as usize - 1).unwrap();
    assert_eq!(monster.name(), def.name);
    assert_eq!(monster.legend().unwrap().glyph, def.glyph);

    let mut state = DungeonState::new_with_seed(125);
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 10;
    state.py = 10;
    state.monsters.clear();
    monster.x = 12;
    monster.y = 10;
    let id = monster.legend_id;
    state.monsters.push(monster);
    let visibility = state.compute_visibility();
    state.note_visible_monsters(&visibility);
    assert!(state.encountered_legends.contains(&id));
    assert!(state
        .encountered_monsters()
        .contains(&EncounteredMonster::Legend(id)));
    let info = state.monster_info(EncounteredMonster::Legend(id)).join(" ");
    assert!(info.contains(def.name), "{info}");
    assert!(
        info.contains("legendary"),
        "legend prose should include its description: {info}"
    );
    assert!(!info.contains("catalogued"), "{info}");
    let anansi_id = LEGENDS
        .iter()
        .position(|legend| legend.name == "Anansi")
        .unwrap() as u16
        + 1;
    let anansi = state
        .monster_info(EncounteredMonster::Legend(anansi_id))
        .join(" ");
    assert!(
        anansi.starts_with(
            "Anansi is a legendary spider. It regenerates damage, and its attacks carry venom."
        ),
        "{anansi}"
    );
    assert!(anansi.contains("Chronicle:"), "{anansi}");
}

#[test]
fn long_messages_word_wrap_and_page_without_mid_word_breaks() {
    let mut state = DungeonState::new_with_seed(126);
    state.messages.clear();
    state.message_shown = 0;
    state.message_line_offset = 0;
    let text = "The mundane battleaxe has a broad hammered iron edge, and does 1d10 of slashing damage, with a potential for x2 critical hits, which makes it a reliable weapon for a careful adventurer exploring the deeper corridors of the dungeon.";
    state.set_message(text);
    let mut collected = alloc::string::String::new();
    let mut pages = 0;
    loop {
        let (lines, more) = state.wrapped_message_page();
        for line in lines.iter().take(MESSAGE_LINES) {
            assert!(line.text.len() <= MESSAGE_WIDTH, "line too long: {}", line.text);
            if !collected.is_empty() {
                collected.push(' ');
            }
            collected.push_str(&line.text);
        }
        pages += 1;
        if !more {
            break;
        }
        state.acknowledge_messages();
        assert!(pages < 20, "pagination did not advance");
    }
    assert!(pages > 1);
    assert_eq!(collected, text);
}

#[test]
fn mythic_roster_is_complete_and_has_appropriate_base_items() {
    assert!(MYTH_ITEMS.len() > 850, "imported {} mythological objects", MYTH_ITEMS.len());
    let mut names: Vec<&str> = Vec::new();
    for def in MYTH_ITEMS {
        assert!(!names.iter().any(|name| name.eq_ignore_ascii_case(def.name)), "duplicate {}", def.name);
        names.push(def.name);
        assert!(def.base.is_gear() || def.base.is_potion(), "{} has unusable base", def.name);
        assert!(def.bonus <= 5, "{} bonus too high", def.name);
        assert!(def.min_depth >= 2 && def.min_depth <= 8, "{} depth {}", def.name, def.min_depth);
        if def.base.is_potion() {
            assert_eq!(def.bonus, 0);
            assert_eq!(def.attributes, [0; 6]);
        }
    }
    for required in ["Excalibur", "Mjolnir", "Aegis", "Tarnhelm", "Holy Grail", "Yggdrasil", "Tyrfing"] {
        assert!(MYTH_ITEMS.iter().any(|def| def.name == required), "missing {required}");
    }
    let aegis = MYTH_ITEMS.iter().find(|def| def.name == "Aegis").unwrap();
    assert_eq!(aegis.base, ItemKind::TowerShield);
    assert!(aegis.bonus >= 2);
    let tyrfing = MYTH_ITEMS.iter().find(|def| def.name == "Tyrfing").unwrap();
    assert_eq!(tyrfing.damage_type, Some(DamageType::Unholy));
    let mjolnir = MYTH_ITEMS.iter().find(|def| def.name == "Mjolnir").unwrap();
    assert_eq!(mjolnir.damage_type, Some(DamageType::Radiant));
}

#[test]
fn mythic_objects_spawn_at_most_once_per_playthrough() {
    let mut rng = GameRng::new(909);
    let mut mask = vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
    let mut count = 0usize;
    while let Some(gear) = take_random_myth(10, &mut rng, &mut mask) {
        assert!(gear.myth_id > 0);
        let def = gear.myth_def().expect("myth metadata");
        assert_eq!(gear.name(), def.name);
        assert_eq!(gear.kind, def.base);
        assert!(!UNIQUE_ITEMS.iter().any(|unique| unique.name.eq_ignore_ascii_case(def.name)));
        count += 1;
        assert!(count <= MYTH_ITEMS.len());
    }
    assert!(count > 800, "only {count} mythic objects were reachable");
    assert!(take_random_myth(10, &mut rng, &mut mask).is_none());
    assert_eq!(take_random_myth(1, &mut rng, &mut vec![0; (MYTH_ITEMS.len() + 63) / 64]), None);
}

#[test]
fn mythic_gear_keeps_identity_and_attributes_when_equipped_and_examined() {
    let mut state = DungeonState::new_with_seed(131);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    let id = MYTH_ITEMS.iter().position(|def| def.name == "Aegis").unwrap() as u16 + 1;
    let mut aegis = Gear::myth_gear(id).unwrap();
    aegis.letter = b'a';
    state.inventory.push(aegis);
    let text = state.examine_item(b'a').unwrap();
    assert!(text.contains("Aegis"), "{text}");
    assert!(text.contains("legendary tower shield +3"), "{text}");
    assert!(text.contains("ward off every blow"), "{text}");
    assert!(text.contains("CON +1"), "{text}");

    let before = state.constitution;
    assert!(state.equip_carried(0));
    assert_eq!(state.constitution, before + 1);
    let equipped = state.equipment[GearSlot::LeftHand.index()].unwrap();
    assert_eq!(equipped.myth_id, id);
    assert_eq!(equipped.name(), "Aegis");
    assert_eq!(state.messages.last().unwrap().as_slice(), b"You equip Aegis (left hand).");
    assert!(state.unequip_slot(GearSlot::LeftHand.index()));
    assert_eq!(state.constitution, before);

    let index = state.inventory.iter().position(|gear| gear.myth_id == id).unwrap();
    assert!(state.drop_inventory_index(index));
    let dropped = state.items.iter().find(|item| item.myth_id == id).unwrap();
    assert_eq!(state.pickup_item_label(dropped), "Aegis");
    state.items.retain(|item| item.myth_id != id);
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::TowerShield,
        amount: 0,
        bonus: 3, bonus_known: false,
        unique: 0,
        myth_id: id,
    });
    state.describe_current_space();
    assert!(core::str::from_utf8(state.messages.last().unwrap()).unwrap().contains("Aegis"));
    assert!(state.pick_item_at_player());
    assert_eq!(state.inventory.last().unwrap().myth_id, id);
}

#[test]
fn mythic_potions_keep_their_names_and_examine_text() {
    let mut state = DungeonState::new_with_seed(132);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    let id = MYTH_ITEMS.iter().position(|def| def.name == "Aether").unwrap() as u16 + 1;
    let def = myth_def(id).unwrap();
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::Potion,
        amount: 0,
        bonus: 0, bonus_known: false,
        unique: 0,
        myth_id: id,
    });
    assert!(state.pick_item_at_player());
    assert_eq!(state.potion_stacks.len(), 1);
    assert_eq!(state.potion_stacks[0].myth_id, id);
    assert_eq!(state.potion_stacks[0].name(), def.name);
    let letter = state.potion_stacks[0].letter;
    let text = state.examine_item(letter).unwrap();
    assert!(text.contains(def.name), "{text}");
    assert!(text.contains(def.description.trim_end_matches('.')), "{text}");
    assert!(text.contains("restores"), "{text}");
    assert!(state.quaff_potion(letter));
    assert!(state.potion_stacks.is_empty());
}

#[test]
fn custom_rooms_for_medusa_and_minotaur_generate_with_guardians() {
    let mut saw_statue_room = false;
    let mut saw_maze_room = false;
    for seed in 0..400u64 {
        let (tiles, rooms, _, level_kind, _) = generate_level(seed, 4);
        if level_kind == LevelKind::GoblinCamp {
            continue;
        }
        for (room_index, room) in rooms.iter().enumerate() {
            match room.theme {
                RoomTheme::MedusaGallery => {
                    let mut statues = 0usize;
                    let mut floor = 0usize;
                    for y in (room.y1 + 1)..room.y2 {
                        for x in (room.x1 + 1)..room.x2 {
                            match tiles[(y as usize) * W + x as usize] {
                                TILE_STATUE => statues += 1,
                                TILE_ROOM => floor += 1,
                                _ => {}
                            }
                        }
                    }
                    assert!(statues >= 2, "Medusa room needs statues, found {statues}");
                    assert!(floor > statues, "Medusa room needs walkable floor");
                    let mut rng = GameRng::new(seed ^ 0x77);
                    let mut mask = 0u16;
                    let monsters =
                        spawn_monsters(&tiles, &rooms, LevelKind::Normal, 4, &mut rng, &mut mask);
                    let medusa = monsters
                        .iter()
                        .find(|m| m.name() == "Medusa")
                        .expect("Medusa should guard her statue gallery");
                    assert!(medusa.legend_id > 0);
                    assert!(
                        (medusa.x as i32) > room.x1
                            && (medusa.x as i32) < room.x2
                            && (medusa.y as i32) > room.y1
                            && (medusa.y as i32) < room.y2,
                        "Medusa spawned outside room {room_index}"
                    );
                    assert_eq!(tiles[medusa.y * W + medusa.x], TILE_ROOM);
                    let mut state = DungeonState::new_with_seed(seed);
                    state.tiles = tiles.clone();
                    let ys = (room.y1 + 1)..room.y2;
                    let xs = (room.x1 + 1)..room.x2;
                    let mut checked = false;
                    'statue_check: for y in ys {
                        for x in xs.clone() {
                            if state.tile(x as usize, y as usize) == TILE_STATUE {
                                assert!(!state.is_walkable(x, y));
                                checked = true;
                                break 'statue_check;
                            }
                        }
                    }
                    assert!(checked);
                    saw_statue_room = true;
                }
                RoomTheme::MinotaurMaze => {
                    let interior_w = (room.x2 - room.x1 - 1) as usize;
                    let interior_h = (room.y2 - room.y1 - 1) as usize;
                    let mut walls = 0usize;
                    let mut floors = 0usize;
                    let mut start = None;
                    for y in (room.y1 + 1)..room.y2 {
                        for x in (room.x1 + 1)..room.x2 {
                            match tiles[(y as usize) * W + x as usize] {
                                TILE_WALL => walls += 1,
                                TILE_ROOM => {
                                    floors += 1;
                                    if start.is_none() {
                                        start = Some((x, y));
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    assert!(walls > 0, "maze room needs interior walls");
                    assert!(floors > 0, "maze room needs a path");
                    // Every floor square must be connected to every other.
                    let mut visited = vec![false; interior_w * interior_h];
                    let mut queue = Vec::new();
                    let start = start.unwrap();
                    let local = |x: i32, y: i32| {
                        ((y - (room.y1 + 1)) as usize) * interior_w
                            + (x - (room.x1 + 1)) as usize
                    };
                    queue.push(start);
                    visited[local(start.0, start.1)] = true;
                    let mut head = 0usize;
                    while head < queue.len() {
                        let (cx, cy) = queue[head];
                        head += 1;
                        for (dx, dy) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
                            let nx = cx + dx;
                            let ny = cy + dy;
                            if nx <= room.x1 || ny <= room.y1 || nx >= room.x2 || ny >= room.y2 {
                                continue;
                            }
                            let slot = local(nx, ny);
                            if !visited[slot] && tiles[(ny as usize) * W + nx as usize] == TILE_ROOM {
                                visited[slot] = true;
                                queue.push((nx, ny));
                            }
                        }
                    }
                    assert_eq!(queue.len(), floors, "maze floor should be fully connected");
                    // Ensure each door has a walkable inner neighbor.
                    for y in room.y1..=room.y2 {
                        for x in room.x1..=room.x2 {
                            if x != room.x1 && x != room.x2 && y != room.y1 && y != room.y2 {
                                continue;
                            }
                            let tile = tiles[(y as usize) * W + x as usize];
                            if tile != TILE_DOOR && tile != TILE_DOOR_OPEN {
                                continue;
                            }
                            let (ix, iy) = if x == room.x1 {
                                (x + 1, y)
                            } else if x == room.x2 {
                                (x - 1, y)
                            } else if y == room.y1 {
                                (x, y + 1)
                            } else {
                                (x, y - 1)
                            };
                            assert_eq!(
                                tiles[(iy as usize) * W + ix as usize], TILE_ROOM,
                                "door at ({x},{y}) must open into the maze"
                            );
                        }
                    }
                    let mut rng = GameRng::new(seed ^ 0x99);
                    let mut mask = 0u16;
                    let monsters =
                        spawn_monsters(&tiles, &rooms, LevelKind::Normal, 4, &mut rng, &mut mask);
                    let minotaur = monsters
                        .iter()
                        .find(|m| {
                            m.kind == MonsterKind::Minotaur
                                && (m.x as i32) > room.x1
                                && (m.x as i32) < room.x2
                                && (m.y as i32) > room.y1
                                && (m.y as i32) < room.y2
                        })
                        .expect("a minotaur should guard the maze");
                    assert_eq!(tiles[minotaur.y * W + minotaur.x], TILE_ROOM);
                    saw_maze_room = true;
                }
                _ => {}
            }
        }
        if saw_statue_room && saw_maze_room {
            break;
        }
    }
    assert!(saw_statue_room, "no Medusa statue gallery generated");
    assert!(saw_maze_room, "no Minotaur maze generated");
}

#[test]
fn bottom_status_displays_poison_and_disease() {
    let mut state = DungeonState::new_with_seed(145);
    state.select_class(CharacterClass::Warrior);
    assert_eq!(state.condition_status(), None);
    state.poisoned_turns = 1;
    assert_eq!(state.condition_status().unwrap(), " Status: Poisoned (1 turn)");
    state.poisoned_turns = 4;
    assert_eq!(state.condition_status().unwrap(), " Status: Poisoned (4 turns)");
    state.diseased = true;
    assert_eq!(
        state.condition_status().unwrap(),
        " Status: Poisoned (4 turns), Diseased"
    );
    state.poisoned_turns = 0;
    assert_eq!(state.condition_status().unwrap(), " Status: Diseased");

    state.poisoned_turns = 3;
    state.diseased = true;
    let visibility = vec![false; W * H];
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert!(text.contains("Status: Poisoned (3 turns), Diseased"), "{text}");
    assert!(text.contains("? Help"), "status line should point to help: {text}");

    state.poisoned_turns = 0;
    state.diseased = false;
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert!(!text.contains("Status:"), "{text}");
    assert!(text.contains("? Help"), "status line should point to help: {text}");
}

#[test]
fn additional_custom_rooms_generate_with_their_monsters() {
    let mut saw_crypt = false;
    let mut saw_nest = false;
    let mut saw_burrow = false;
    for seed in 0..700u64 {
        for depth in 2..=6u32 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, depth);
            if level_kind != LevelKind::Normal {
                continue;
            }
            for room in &rooms {
                match room.theme {
                    RoomTheme::LichCrypt => {
                        let (mut bones, mut graves) = (0usize, 0usize);
                        for y in (room.y1 + 1)..room.y2 {
                            for x in (room.x1 + 1)..room.x2 {
                                match tiles[(y as usize) * W + x as usize] {
                                    TILE_BONES => bones += 1,
                                    TILE_GRAVE => graves += 1,
                                    _ => {}
                                }
                            }
                        }
                        assert!(bones > 0, "Lich crypt needs bones");
                        assert!(graves >= 2, "Lich crypt needs gravestones");
                        let mut rng = GameRng::new(seed ^ 0x1111);
                        let mut mask = 0u16;
                        let monsters = spawn_monsters(
                            &tiles,
                            &rooms,
                            LevelKind::Normal,
                            depth,
                            &mut rng,
                            &mut mask,
                        );
                        let lich = monsters
                            .iter()
                            .find(|m| {
                                m.kind == MonsterKind::Lich
                                    && (m.x as i32) > room.x1
                                    && (m.x as i32) < room.x2
                                    && (m.y as i32) > room.y1
                                    && (m.y as i32) < room.y2
                            })
                            .expect("a Lich should guard the crypt");
                        assert!(is_room_floor(tiles[lich.y * W + lich.x]));
                        saw_crypt = true;
                    }
                    RoomTheme::SpiderNest => {
                        let mut webs = 0usize;
                        for y in (room.y1 + 1)..room.y2 {
                            for x in (room.x1 + 1)..room.x2 {
                                if tiles[(y as usize) * W + x as usize] == TILE_WEB {
                                    webs += 1;
                                }
                            }
                        }
                        assert!(webs > 0, "spider nest needs webs");
                        let mut rng = GameRng::new(seed ^ 0x2222);
                        let mut mask = 0u16;
                        let monsters = spawn_monsters(
                            &tiles,
                            &rooms,
                            LevelKind::Normal,
                            depth,
                            &mut rng,
                            &mut mask,
                        );
                        let spiders = monsters
                            .iter()
                            .filter(|m| {
                                m.kind == MonsterKind::GiantSpider
                                    && (m.x as i32) > room.x1
                                    && (m.x as i32) < room.x2
                                    && (m.y as i32) > room.y1
                                    && (m.y as i32) < room.y2
                            })
                            .count();
                        assert!(spiders >= 2, "expected multiple spiders, got {spiders}");
                        saw_nest = true;
                    }
                    RoomTheme::GoblinBurrow => {
                        let (mut fires, mut bones) = (0usize, 0usize);
                        for y in (room.y1 + 1)..room.y2 {
                            for x in (room.x1 + 1)..room.x2 {
                                match tiles[(y as usize) * W + x as usize] {
                                    TILE_CAMPFIRE => fires += 1,
                                    TILE_BONES => bones += 1,
                                    _ => {}
                                }
                            }
                        }
                        assert!(fires > 0, "goblin burrow needs a campfire");
                        assert!(bones > 0, "goblin burrow needs refuse/bones");
                        let mut rng = GameRng::new(seed ^ 0x3333);
                        let mut mask = 0u16;
                        let monsters = spawn_monsters(
                            &tiles,
                            &rooms,
                            LevelKind::Normal,
                            depth,
                            &mut rng,
                            &mut mask,
                        );
                        let goblinoids = monsters
                            .iter()
                            .filter(|m| {
                                m.kind.is_goblinoid()
                                    && (m.x as i32) > room.x1
                                    && (m.x as i32) < room.x2
                                    && (m.y as i32) > room.y1
                                    && (m.y as i32) < room.y2
                            })
                            .count();
                        assert!(goblinoids >= 3, "expected a goblin warband, got {goblinoids}");
                        saw_burrow = true;
                    }
                    _ => {}
                }
            }
        }
        if saw_crypt && saw_nest && saw_burrow {
            break;
        }
    }
    assert!(saw_crypt, "no Lich crypt generated");
    assert!(saw_nest, "no spider nest generated");
    assert!(saw_burrow, "no goblin burrow generated");
}

#[test]
fn goblin_camp_is_a_large_cavern_full_of_goblinoids() {
    let mut found = None;
    for seed in 0..500u64 {
        let generated = generate_level(seed, 3);
        if generated.3 == LevelKind::GoblinCamp {
            found = Some((seed, generated));
            break;
        }
    }
    let (seed, (tiles, rooms, stairs, kind, _lit)) = found.expect("a goblin camp level should generate");
    assert_eq!(kind, LevelKind::GoblinCamp);
    assert_eq!(rooms.len(), 2);
    let camp = &rooms[1];
    assert!(camp.x2 - camp.x1 >= 30, "camp should be wide");
    assert!(camp.y2 - camp.y1 >= 20, "camp should be tall");
    let mut cave_floor = 0usize;
    let mut campfires = 0usize;
    let mut bones = 0usize;
    for y in (camp.y1 + 1)..camp.y2 {
        for x in (camp.x1 + 1)..camp.x2 {
            match tiles[(y as usize) * W + x as usize] {
                TILE_ROOM => cave_floor += 1,
                TILE_BONES => { cave_floor += 1; bones += 1; }
                TILE_CAMPFIRE => campfires += 1,
                _ => {}
            }
        }
    }
    assert!(cave_floor > 150, "camp cavern too small: {cave_floor}");
    assert!(
        cave_floor < ((camp.x2 - camp.x1 - 1) * (camp.y2 - camp.y1 - 1)) as usize,
        "camp should be a cavern, not a full rectangle"
    );
    assert!(campfires >= 1, "camp needs fires");
    assert!(bones >= 1, "camp needs bones");
    assert_eq!(tiles[stairs.1 * W + stairs.0], TILE_STAIRS);

    let mut rng = GameRng::new(seed ^ 0x4444);
    let mut mask = 0u16;
    let monsters = spawn_monsters(&tiles, &rooms, kind, 3, &mut rng, &mut mask);
    let goblinoids = monsters.iter().filter(|m| m.kind.is_goblinoid()).count();
    assert!(goblinoids >= 8, "camp should contain lots of goblinoids, got {goblinoids}");
    assert_eq!(goblinoids, monsters.len(), "camp should be goblinoid-specific");
    for monster in &monsters {
        assert!(
            (monster.x as i32) > camp.x1
                && (monster.x as i32) < camp.x2
                && (monster.y as i32) > camp.y1
                && (monster.y as i32) < camp.y2,
            "camp monster spawned outside the cavern"
        );
        assert!(is_room_floor(tiles[monster.y * W + monster.x]));
    }

    let (tiles_again, _, _, kind_again, _) = generate_level(seed, 3);
    assert_eq!(kind_again, LevelKind::GoblinCamp);
    assert_eq!(tiles, tiles_again);
}

#[test]
fn spider_hollow_is_a_webbed_cavern_full_of_giant_spiders() {
    let mut found = None;
    for seed in 0..500u64 {
        let generated = generate_level(seed, 4);
        if generated.3 == LevelKind::SpiderHollow {
            found = Some((seed, generated));
            break;
        }
    }
    let (seed, (tiles, rooms, stairs, kind, _lit)) =
        found.expect("a spider hollow level should generate");
    assert_eq!(kind, LevelKind::SpiderHollow);
    assert_eq!(rooms.len(), 2);
    let hollow = &rooms[1];
    let mut webs = 0usize;
    let mut bones = 0usize;
    for y in (hollow.y1 + 1)..hollow.y2 {
        for x in (hollow.x1 + 1)..hollow.x2 {
            match tiles[(y as usize) * W + x as usize] {
                TILE_WEB => webs += 1,
                TILE_BONES => bones += 1,
                _ => {}
            }
        }
    }
    assert!(webs > 30, "spider hollow should be covered in webs, got {webs}");
    assert!(bones > 0, "spider hollow should have prey remains");
    assert_eq!(tiles[stairs.1 * W + stairs.0], TILE_STAIRS);

    let mut rng = GameRng::new(seed ^ 0x5555);
    let mut mask = 0u16;
    let monsters = spawn_monsters(&tiles, &rooms, kind, 4, &mut rng, &mut mask);
    assert!(monsters.len() >= 8, "expected a large spider brood, got {}", monsters.len());
    assert!(
        monsters.iter().all(|m| m.kind == MonsterKind::GiantSpider),
        "spider hollow should be spider-specific"
    );
    for monster in &monsters {
        assert!(
            (monster.x as i32) > hollow.x1
                && (monster.x as i32) < hollow.x2
                && (monster.y as i32) > hollow.y1
                && (monster.y as i32) < hollow.y2
        );
        assert!(is_room_floor(tiles[monster.y * W + monster.x]));
    }
}

#[test]
fn look_cursor_mode_describes_map_targets_without_taking_turns() {
    let mut state = DungeonState::new_with_seed(150);
    state.tiles = vec![TILE_ROOM; W * H];
    state.explored = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 10;
    state.py = 10;
    state.turn = 7;
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: 10,
        y: 10,
        kind: ItemKind::Gold,
        amount: 12,
        bonus: 0, bonus_known: false,
        unique: 0,
        myth_id: 0,
    });
    state.monsters.push(Monster {
        x: 12,
        y: 10,
        hp: 8,
        max_hp: 8,
        attack: 3,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Goblin,
    });
    state.start_look_mode();
    assert_eq!(state.look_cursor, Some((10, 10)));
    assert_eq!(state.turn, 7);
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("You are here"), "{text}");
    assert!(text.contains("12 gold"), "{text}");

    state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
    assert_eq!(state.look_cursor, Some((11, 10)));
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("open dungeon floor"), "{text}");
    assert_eq!(state.turn, 7);

    state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
    assert_eq!(state.look_cursor, Some((12, 10)));
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("goblin"), "{text}");
    assert!(text.contains("HP 8/8"), "{text}");
    assert_eq!(state.turn, 7);

    // Cursor overlay renders as a yellow X.
    let visibility = vec![true; W * H];
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert!(text.contains("X"));

    for _ in 0..3 {
        state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
    }
    assert_eq!(state.look_cursor, Some((15, 10)));
    state.explored[10 * W + 15] = false;
    let text = state.describe_look_at(15, 10);
    assert!(text.contains("Unexplored darkness"), "{text}");
    state.explored[10 * W + 15] = true;
    state.tiles[10 * W + 15] = TILE_STATUE;
    let text = state.describe_look_at(15, 10);
    assert!(text.contains("statue"), "{text}");

    state.handle_look_cursor(GameKey::Char(0x1b));
    assert_eq!(state.look_cursor, None);
    assert_eq!(state.turn, 7);
}

#[test]
fn lantern_must_be_held_in_a_hand_and_gives_the_base_light() {
    let mut state = DungeonState::new_with_seed(160);
    let left = state.equipment[GearSlot::LeftHand.index()].expect("starter lantern");
    assert_eq!(left.kind, ItemKind::Lantern);
    assert_eq!(state.light_radius(), 5);
    let text = state.examine_item(left.letter).unwrap();
    assert!(text.contains("light radius by 5"), "{text}");

    // Moving the lantern into the pack removes its light.
    assert!(state.unequip_slot(GearSlot::LeftHand.index()));
    assert_eq!(state.light_radius(), 0);
    let lantern_index = state
        .inventory
        .iter()
        .position(|gear| gear.kind == ItemKind::Lantern)
        .unwrap();
    assert!(state.inventory[lantern_index].letter == left.letter);
    assert_eq!(state.light_radius(), 0);

    // Equipping a light ring still works, and re-equipping the lantern restores it.
    state.inventory.push(Gear::new(ItemKind::RingOfLight));
    let ring_index = state.inventory.len() - 1;
    assert!(state.equip_carried(ring_index));
    assert_eq!(state.light_radius(), 3);
    let lantern_index = state
        .inventory
        .iter()
        .position(|gear| gear.kind == ItemKind::Lantern)
        .unwrap();
    assert!(state.equip_carried(lantern_index));
    assert_eq!(state.light_radius(), 8);
}

#[test]
fn lit_rooms_reveal_on_line_of_sight_while_dark_rooms_need_light() {
    let mut state = DungeonState::new_with_seed(161);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![false; W * H];
    state.explored = vec![false; W * H];
    state.monsters.clear();
    state.items.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 5;
    state.py = 10;
    // A far-away lit patch is visible without any light if line of sight is clear.
    for x in 20..=23 {
        state.lit[10 * W + x] = true;
    }
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 20], "lit square should reveal through line of sight");
    assert!(visible[10 * W + 23]);
    assert!(!visible[10 * W + 6], "dark square needs light");

    // A wall blocks line of sight even to a lit square behind it.
    state.tiles[10 * W + 15] = TILE_WALL;
    let visible = state.compute_visibility();
    assert!(!visible[10 * W + 20], "lit room should still obey line of sight");
    state.tiles[10 * W + 15] = TILE_ROOM;

    // Holding the lantern reveals nearby dark squares, but not far dark ones.
    let mut lantern = Gear::new(ItemKind::Lantern);
    lantern.letter = b'a';
    state.equipment[GearSlot::LeftHand.index()] = Some(lantern);
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 8], "dark square in lantern range should be visible");
    assert!(!visible[10 * W + 12], "dark square outside lantern range stays hidden");
    assert!(visible[10 * W + 20], "lit square remains visible");
}

#[test]
fn fire_items_monsters_and_campfires_light_their_surroundings() {
    let mut state = DungeonState::new_with_seed(162);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![false; W * H];
    state.explored = vec![false; W * H];
    state.monsters.clear();
    state.items.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 5;
    state.py = 10;

    // A burning sword on the ground illuminates itself and nearby squares.
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: 15,
        y: 10,
        kind: ItemKind::FlamingLongsword,
        amount: 0,
        bonus: 0, bonus_known: false,
        unique: 0,
        myth_id: 0,
    });
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 15], "burning item should glow in the dark");
    assert!(visible[10 * W + 17], "flame light radius should reach two squares");
    assert!(!visible[10 * W + 18], "beyond flame light should stay dark");

    // A fire monster also lights the squares around it.
    state.items.clear();
    state.monsters.push(Monster {
        x: 20,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 3,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::FireImp,
    });
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 20], "fire monster should be visible by its own flame");
    assert!(visible[10 * W + 22], "fire monster lights adjacent squares");
    assert!(!visible[10 * W + 23]);

    // An equipped burning weapon gives its bearer a little light.
    state.monsters.clear();
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::FlamingLongsword));
    assert_eq!(state.light_radius(), 2);
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 7]);
    assert!(!visible[10 * W + 8]);

    // Campfires are light sources as well.
    state.equipment = [None; SLOT_COUNT];
    state.tiles[10 * W + 25] = TILE_CAMPFIRE;
    let visible = state.compute_visibility();
    assert!(visible[10 * W + 25]);
    assert!(visible[10 * W + 28], "campfire light should reach three squares");
    assert!(!visible[10 * W + 29]);
}

#[test]
fn generated_levels_include_both_lit_and_dark_rooms() {
    let mut saw_lit_room = false;
    let mut saw_dark_room = false;
    for seed in 0..40u64 {
        let (tiles, rooms, _, _, lit) = generate_level(seed, 1);
        for room in &rooms {
            let mut interior_floor = 0usize;
            let mut interior_lit = 0usize;
            for y in (room.y1 + 1)..room.y2 {
                for x in (room.x1 + 1)..room.x2 {
                    let index = (y as usize) * W + x as usize;
                    if is_room_floor(tiles[index]) {
                        interior_floor += 1;
                        if lit[index] {
                            interior_lit += 1;
                        }
                    }
                }
            }
            if interior_floor == 0 {
                continue;
            }
            if room.lit {
                saw_lit_room = true;
                assert_eq!(interior_lit, interior_floor, "lit room should have lit floor");
            } else {
                saw_dark_room = true;
                assert_eq!(interior_lit, 0, "dark room should have no lit floor");
            }
        }
    }
    assert!(saw_lit_room, "expected some generated lit rooms");
    assert!(saw_dark_room, "expected some generated dark rooms");
}

#[test]
fn monster_lore_describes_abilities_in_prose_without_stat_blocks() {
    let state = DungeonState::new_with_seed(170);
    let mirefang = state
        .monster_info(EncounteredMonster::Named(1))
        .join(" ");
    assert_eq!(
        mirefang,
        "Mirefang is a diseased dire bat whose bite spreads fever. It moves quickly, and regenerates damage."
    );
    for forbidden in ["HP ", "AC ", "XP ", "attack ", "speed ", "Abilities:", "Immune:", "Vulnerable:"] {
        assert!(!mirefang.contains(forbidden), "unexpected stat text in {mirefang}");
    }

    let skeleton = state
        .monster_info(EncounteredMonster::Kind(MonsterKind::Skeleton))
        .join(" ");
    assert!(skeleton.contains("bones resist blades"), "{skeleton}");
    assert!(skeleton.contains("immune to poison and necrotic damage"), "{skeleton}");
    assert!(skeleton.contains("vulnerable to bludgeoning, holy, and radiant damage"), "{skeleton}");

    let troll = state
        .monster_info(EncounteredMonster::Kind(MonsterKind::Troll))
        .join(" ");
    assert!(!troll.contains("HP "), "{troll}");
    assert!(!troll.contains("Abilities:"), "{troll}");
    assert!(!troll.contains("regenerates damage."), "already described wounds knitting: {troll}");
}

struct KeyConsole {
    keys: Vec<u8>,
}

impl Console for KeyConsole {
    fn write_byte(&mut self, _byte: u8) {}
    fn poll_byte(&mut self) -> Option<u8> {
        if self.keys.is_empty() {
            None
        } else {
            Some(self.keys.remove(0))
        }
    }
}

fn tick_keys(state: &mut DungeonState, keys: &[u8]) {
    let mut console = KeyConsole {
        keys: keys.to_vec(),
    };
    let mut ctx = BTerm::new(&mut console);
    let _ = state.tick(&mut ctx);
}

fn tick_screen(state: &mut DungeonState, keys: &[u8]) -> alloc::string::String {
    let mut console = KeyConsole {
        keys: keys.to_vec(),
    };
    let mut ctx = BTerm::new(&mut console);
    let _ = state.tick(&mut ctx);
    ctx.screen_text()
}

#[test]
fn overlay_toggles_keep_the_current_message_visible() {
    let mut state = DungeonState::new_with_seed(180);
    state.select_class(CharacterClass::Warrior);
    state.messages.clear();
    state.message_serial = 0;
    state.set_message("The rat bites you.");
    state.message_shown = 0;
    state.message_line_offset = 0;

    tick_keys(&mut state, b"i");
    assert!(state.options.inventory_open);
    assert_eq!(state.message_shown, 0);
    let (lines, more) = state.wrapped_message_page();
    assert!(!more);
    assert!(lines.iter().any(|line| line.text.contains("The rat bites you.")));

    tick_keys(&mut state, b"O");
    assert!(state.options.menu_open);
    assert!(!state.options.inventory_open);
    assert_eq!(state.message_shown, 0);
    let (lines, more) = state.wrapped_message_page();
    assert!(!more);
    assert!(lines.iter().any(|line| line.text.contains("The rat bites you.")));
}

#[test]
fn extended_command_removes_inventory_options_and_help_overlays() {
    for overlay in ["inventory", "inventory prompt", "options", "help"] {
        let mut state = DungeonState::new_with_seed(181);
        state.select_class(CharacterClass::Warrior);
        match overlay {
            "inventory" => state.options.inventory_open = true,
            "inventory prompt" => {
                state.options.inventory_open = true;
                state.item_prompt = Some(ItemPrompt::Equip);
            }
            "options" => state.options.menu_open = true,
            "help" => state.options.help_open = true,
            _ => {}
        }
        tick_keys(&mut state, b"#");
        assert!(!state.options.inventory_open, "{overlay} should close on #");
        assert!(!state.options.menu_open, "{overlay} should close on #");
        assert!(!state.options.help_open, "{overlay} should close on #");
        assert!(state.item_prompt.is_none(), "{overlay} prompt should close on #");
        assert_eq!(state.command_buf, vec![b'#']);
        let (lines, _) = state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("Command: #")));
    }
}

#[test]
fn help_overlay_fits_the_side_panel_without_wrapping_or_overflow() {
    fn strip_sgr(line: &str) -> alloc::string::String {
        let mut plain = alloc::string::String::new();
        let mut chars = line.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                for next in chars.by_ref() {
                    if next == 'm' {
                        break;
                    }
                }
            } else {
                plain.push(ch);
            }
        }
        plain
    }

    let mut state = open_room(CharacterClass::Warrior);
    state.options.help_open = true;
    state.threads = vec![
        plot_thread(
            plotlines::LAST_SURVEY_ID,
            plotlines::STAGE_COMPLETE,
            0,
            0,
            [1, 2, 3, 0],
        ),
        plot_thread(
            plotlines::UNPAID_TOLL_ID,
            plotlines::STAGE_MIDDLE,
            0,
            0,
            [1, 2, 3, 0],
        ),
    ];
    let text = screen(|ctx| state.render_side_panel(ctx));
    let rows: Vec<alloc::string::String> = text.lines().map(strip_sgr).collect();
    for (index, row) in rows.iter().enumerate() {
        let left: alloc::string::String = row.chars().take(42).collect();
        assert!(
            left.trim().is_empty(),
            "help overlay wrapped into column 0 on row {index}: {row:?}"
        );
        if index >= 36 {
            assert!(
                row.trim().is_empty(),
                "help overlay drew below its assigned area on row {index}: {row:?}"
            );
        }
    }
    let joined = rows.join("\n");
    for expected in [
        "HELP",
        "Move: hjkl/yubn/arrows/1-9",
        "Recruit #recruit",
        "Companions #companions",
        "History #history  Stash #stash (D1)",
        "THREADS",
        "The Last Survey",
        "Complete. New stairs are charted.",
        "The Unpaid Toll",
        "Unpaid. Find Nib's counting house.",
    ] {
        assert!(joined.contains(expected), "help missing {expected:?}:\n{joined}");
    }
}

#[test]
fn long_paged_messages_are_not_redisplayed_after_silent_moves() {
    let mut state = DungeonState::new_with_seed(190);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.px = 10;
    state.py = 10;
    state.messages.clear();
    state.message_serial = 0;
    state.message_shown = 0;
    state.message_line_offset = 0;
    let long = "This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely. This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely. This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely.";
    state.set_message(long);
    assert!(state.has_more_messages());

    let mut pages = 0;
    while state.has_more_messages() {
        tick_keys(&mut state, b" ");
        pages += 1;
        assert!(pages < 10, "message paging did not finish");
    }
    assert!(pages >= 1);

    // A silent move must clear the paged message rather than restart it.
    tick_keys(&mut state, b"l");
    assert_eq!((state.px, state.py), (11, 10));
    assert_eq!(state.message_shown, state.messages.len());
    let (lines, more) = state.wrapped_message_page();
    assert!(lines.is_empty(), "long message was redisplayed: {:?}", lines.iter().map(|l| &l.text).collect::<Vec<_>>());
    assert!(!more);
}

#[test]
fn radiant_mace_is_intrinsically_magical_and_sheds_one_square_of_light() {
    let mut state = DungeonState::new_with_seed(200);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut mace = Gear::new(ItemKind::RadiantMace);
    mace.letter = b'a';
    state.inventory.push(mace);
    let text = state.examine_item(b'a').unwrap();
    assert!(text.contains("magical radiant mace"), "{text}");
    assert!(!text.contains("mundane"), "{text}");
    assert!(text.contains("light radius by 1 square"), "{text}");
    assert!(text.contains("radiant"), "{text}");
    assert_eq!(state.light_radius(), 0);
    assert!(state.equip_carried(0));
    assert_eq!(state.light_radius(), 1);
}

#[test]
fn named_monsters_are_never_given_a_leading_the() {
    let mut state = DungeonState::new_with_seed(201);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 10;
    state.py = 10;
    state.dexterity = 0;
    state.hit_points = 100;
    state.monsters.push(Monster {
        x: 11,
        y: 10,
        hp: 200,
        max_hp: 200,
        attack: 3,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 4,
        legend_id: 0,
        kind: MonsterKind::Zealot,
    });
    state.messages.clear();
    state.rng = rng_with_first_d20(1);
    state.attack_monster(0);
    let miss = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(miss, "You miss Saint Pell the Unyielding.");
    assert!(!miss.contains("the Saint"), "{miss}");

    state.messages.clear();
    state.rng = rng_with_first_d20(20);
    state.end_turn();
    let attack = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(attack, "Saint Pell the Unyielding smites you.");
    assert!(!attack.contains("The Saint"), "{attack}");

    let basic = Monster::new(MonsterKind::Goblin, 11, 10, 1);
    assert!(!basic.has_proper_name());
    assert!(state.monsters[0].has_proper_name());
    assert_eq!(
        DungeonState::monster_subject(basic.name(), false),
        "The goblin"
    );
}

#[test]
fn rear_monster_detours_diagonally_around_an_ally_blocking_the_line() {
    let mut state = DungeonState::new_with_seed(210);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.hit_points = 100;
    state.monsters.clear();
    state.items.clear();
    state.monsters.push(Monster::new(MonsterKind::Goblin, 11, 10, 1));
    state.monsters.push(Monster::new(MonsterKind::Goblin, 12, 10, 1));
    state.rng = rng_with_first_d20(1);
    state.end_turn();
    assert_eq!((state.monsters[0].x, state.monsters[0].y), (11, 10));
    assert_eq!(state.monsters[1].x, 11);
    assert!(
        state.monsters[1].y == 9 || state.monsters[1].y == 11,
        "rear goblin should step diagonally around its ally, got {:?}",
        (state.monsters[1].x, state.monsters[1].y)
    );
}

#[test]
fn messages_flow_across_sentence_boundaries_without_hard_breaks() {
    let mut state = DungeonState::new_with_seed(211);
    state.messages.clear();
    state.message_shown = 0;
    state.message_line_offset = 0;
    state.set_message("You miss the skeleton with your Emberbrand.");
    state.set_message("Your offhand radiant mace smashes the skeleton. It is vulnerable to radiant damage!");
    state.set_message("The skeleton claws you.");
    let (lines, more) = state.wrapped_message_page();
    assert!(!more);
    assert!(lines.len() >= 2);
    for line in &lines {
        assert!(line.text.len() <= MESSAGE_WIDTH, "line too long: {}", line.text);
    }
    assert!(
        lines[0].text.contains("Your offhand"),
        "next sentence should continue on the first line: {}",
        lines[0].text
    );
    assert!(!lines[0].text.ends_with("Emberbrand."));
    let mut combined = alloc::string::String::new();
    for line in &lines {
        if !combined.is_empty() {
            combined.push(' ');
        }
        combined.push_str(&line.text);
    }
    assert_eq!(
        combined,
        "You miss the skeleton with your Emberbrand. Your offhand radiant mace smashes the skeleton. It is vulnerable to radiant damage! The skeleton claws you."
    );
}

#[test]
fn corner_walls_connect_to_open_and_closed_doors_alike() {
    let mut state = DungeonState::new_with_seed(212);
    state.tiles = vec![TILE_ROCK; W * H];
    // A corner wall with a wall to the south and a doorway to the east.
    state.tiles[5 * W + 5] = TILE_WALL;
    state.tiles[6 * W + 5] = TILE_WALL;
    state.tiles[5 * W + 6] = TILE_DOOR;
    assert_eq!(state.wall_glyph(5, 5), 0xDA, "closed door keeps corner");
    state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
    assert_eq!(state.wall_glyph(5, 5), 0xDA, "open door keeps corner");

    // The same holds for the other corner orientation.
    state.tiles = vec![TILE_ROCK; W * H];
    state.tiles[5 * W + 5] = TILE_WALL;
    state.tiles[4 * W + 5] = TILE_WALL;
    state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
    assert_eq!(state.wall_glyph(5, 5), 0xC0, "north/east corner connects");
}

#[test]
fn every_item_has_weight_and_strength_sets_carrying_capacity() {
    for kind in ITEMS.iter().map(|def| def.kind) {
        if kind.is_jewelry() {
            assert_eq!(kind.weight(), 0, "{} should be weightless", kind.name());
        } else {
            assert!(kind.weight() > 0, "{} has no weight", kind.name());
        }
    }
    assert!(ItemKind::PlateArmor.weight() > ItemKind::Potion.weight());
    let mut state = DungeonState::new_with_seed(213);
    state.strength = 10;
    assert_eq!(state.max_carry_weight(), 22);
    state.strength = 15;
    assert_eq!(state.max_carry_weight(), 33);
    state.level = 6;
    assert_eq!(state.max_carry_weight(), 38);
    state.level = 1;

    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.clear();
    state.money = 0;
    let mut lantern = Gear::new(ItemKind::Lantern);
    lantern.letter = b'a';
    state.equipment[GearSlot::LeftHand.index()] = Some(lantern);
    let mut sword = Gear::new(ItemKind::SteelLongsword);
    sword.letter = b'b';
    state.inventory.push(sword);
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 3,
        letter: b'c',
        myth_id: 0,
    });
    state.money = 250;
    // lantern 2 + sword 3 + 3 potions + 3 weight units of gold
    assert_eq!(state.carried_weight(), 11);
    let mut ring = Gear::new(ItemKind::RingOfPower);
    ring.letter = b'd';
    state.inventory.push(ring);
    assert_eq!(state.carried_weight(), 11, "jewelry should add no weight");
}

#[test]
fn overweight_penalizes_speed_and_shows_in_status_line() {
    let mut state = DungeonState::new_with_seed(214);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.clear();
    state.money = 0;
    state.strength = 10;
    state.speed = 10;
    assert!(!state.is_overweight());
    assert_eq!(state.effective_speed(), 10);
    assert_eq!(state.condition_status(), None);

    // Carry 23 weight units against a capacity of 22.
    let mut armor = Gear::new(ItemKind::PlateArmor);
    armor.letter = b'a';
    state.equipment[GearSlot::Armor.index()] = Some(armor);
    let mut shield = Gear::new(ItemKind::TowerShield);
    shield.letter = b'b';
    state.equipment[GearSlot::LeftHand.index()] = Some(shield);
    let mut sword = Gear::new(ItemKind::SteelLongsword);
    sword.letter = b'c';
    state.equipment[GearSlot::RightHand.index()] = Some(sword);
    let mut lantern = Gear::new(ItemKind::Lantern);
    lantern.letter = b'd';
    state.equipment[GearSlot::Head.index()] = Some(lantern);
    // plate 9 + tower shield 5 + sword 3 + lantern 2 = 19; add four potions.
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 4,
        letter: b'e',
        myth_id: 0,
    });
    assert_eq!(state.carried_weight(), 23);
    assert!(state.is_overweight());
    assert_eq!(state.encumbrance_speed_penalty(), 1);
    assert_eq!(state.effective_speed(), 9);
    assert_eq!(state.condition_status().unwrap(), " Status: Overweight");

    state.poisoned_turns = 2;
    state.diseased = true;
    assert_eq!(
        state.condition_status().unwrap(),
        " Status: Overweight, Poisoned (2 turns), Diseased"
    );
}

#[test]
fn dexterity_ac_follows_dnd_modifier_table_and_typed_armor_never_goes_negative() {
    let mut state = DungeonState::new_with_seed(215);
    state.class = CharacterClass::Warrior;
    state.equipment = [None; SLOT_COUNT];
    for (dex, expected_modifier) in [
        (8, -1),
        (9, -1),
        (10, 0),
        (11, 0),
        (12, 1),
        (13, 1),
        (14, 2),
        (15, 2),
        (16, 3),
        (17, 3),
        (18, 4),
        (19, 4),
        (20, 5),
    ] {
        state.dexterity = dex;
        assert_eq!(
            state.armor_class(),
            10 + expected_modifier,
            "DEX {dex} should give {expected_modifier} AC"
        );
    }

    // Light armor caps the positive modifier at +5; medium at +2; heavy at 0.
    state.dexterity = 20;
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::LeatherArmor));
    assert_eq!(state.armor_class(), 10 + 2 + 5);
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
    assert_eq!(state.armor_class(), 10 + 4 + 2);
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
    assert_eq!(state.armor_class(), 10 + 6);

    // A zero-base hat with a type penalty must not reduce AC below base.
    state.dexterity = 10;
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::LeatherCap));
    let leather_cap_base = state.armor_class();
    assert_eq!(leather_cap_base, 10);
    assert_eq!(state.armor_class_vs(DamageType::Fire), leather_cap_base);
    assert_eq!(state.armor_class_vs(DamageType::Cold), leather_cap_base + 1);

    state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::IronHelmet));
    let iron_helm_base = state.armor_class();
    assert_eq!(iron_helm_base, 11);
    assert_eq!(state.armor_class_vs(DamageType::Bludgeoning), iron_helm_base - 1);
    assert_eq!(state.armor_class_vs(DamageType::Slashing), iron_helm_base + 1);
}

#[test]
fn scrolls_stack_identify_and_enchant_worn_armor() {
    let mut state = DungeonState::new_with_seed(220);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    assert_eq!(ItemKind::ScrollEnchantArmor.glyph(), b'?');
    assert!(ItemKind::ScrollEnchantArmor.is_scroll());
    assert!(!ItemKind::ScrollEnchantArmor.is_potion());

    for _ in 0..2 {
        state.items.push(Item {
            blessing: Blessing::Uncursed,
            x: state.px,
            y: state.py,
            kind: ItemKind::ScrollEnchantArmor,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
    }
    assert_eq!(state.scroll_stacks.len(), 1);
    assert_eq!(state.scroll_stacks[0].kind, ItemKind::ScrollEnchantArmor);
    assert_eq!(state.scroll_stacks[0].count, 2);
    let label = state.scroll_label(ItemKind::ScrollEnchantArmor);
    assert!(
        SCROLL_LABELS.contains(&label),
        "label should come from the gibberish pool: {label}"
    );
    assert_eq!(
        state.scroll_stack_name(state.scroll_stacks[0]),
        alloc::format!("2 scrolls labeled {label}")
    );
    assert_eq!(state.carried_weight(), 2);
    let scroll_letter = state.scroll_stacks[0].letter;

    // Unidentified scrolls show their gibberish label when examined.
    let unknown = state.examine_item(scroll_letter).unwrap();
    assert!(unknown.contains(label), "{unknown}");
    assert!(unknown.contains("unknown"), "{unknown}");

    // Only worn armor pieces can be enchanted; weapons, jewelry, and lanterns are skipped.
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::SteelLongsword));
    state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::CopperRing));
    state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::Lantern));
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));

    assert!(state.read_scroll(scroll_letter));
    assert!(state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
    assert_eq!(state.scroll_stacks[0].count, 1);
    assert_eq!(
        state.scroll_stack_name(state.scroll_stacks[0]),
        "scroll of enchant armor"
    );
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().bonus,
        1
    );
    assert_eq!(
        state.equipment[GearSlot::RightHand.index()].unwrap().bonus,
        0
    );
    assert_eq!(
        state.equipment[GearSlot::LeftRing.index()].unwrap().bonus,
        0
    );
    let messages = state
        .messages
        .iter()
        .rev()
        .take(3)
        .filter_map(|m| core::str::from_utf8(m).ok())
        .collect::<Vec<_>>();
    assert!(
        messages.iter().any(|m| m.contains("scroll of enchant armor")),
        "{messages:?}"
    );
    assert!(
        messages.iter().any(|m| m.contains("chain mail") && m.contains("+1")),
        "{messages:?}"
    );

    // Once identified, the name remains known and further readings stack correctly.
    assert!(state.read_scroll(scroll_letter));
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().bonus,
        2
    );
    assert!(state.scroll_stacks.is_empty());
    let checked = state.examine_item(scroll_letter);
    assert!(checked.is_none());
}

#[test]
fn enchant_armor_can_destroy_armor_above_plus_three() {
    assert_eq!(DungeonState::enchant_destruction_chance(3), 0);
    assert_eq!(DungeonState::enchant_destruction_chance(4), 30);
    assert_eq!(DungeonState::enchant_destruction_chance(5), 60);
    assert_eq!(DungeonState::enchant_destruction_chance(6), 90);
    assert_eq!(DungeonState::enchant_destruction_chance(7), 100);

    let make_state = || {
        let mut state = DungeonState::new_with_seed(221);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::Armor.index()] =
            Some(Gear::with_bonus(ItemKind::ChainMail, 3));
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantArmor,
            count: 1,
            letter: b'b',
        });
        state
    };

    let mut destroyed = make_state();
    let mut seed = 0u64;
    destroyed.rng = loop {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 100 < 30 {
            break GameRng::new(seed);
        }
        seed += 1;
    };
    assert!(destroyed.read_scroll(b'b'));
    assert!(destroyed.equipment[GearSlot::Armor.index()].is_none());
    let text = core::str::from_utf8(destroyed.messages.last().unwrap()).unwrap();
    assert!(text.contains("destroyed"), "{text}");

    let mut survived = make_state();
    let mut seed = 0u64;
    survived.rng = loop {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 100 >= 30 {
            break GameRng::new(seed);
        }
        seed += 1;
    };
    assert!(survived.read_scroll(b'b'));
    assert_eq!(
        survived.equipment[GearSlot::Armor.index()].unwrap().bonus,
        4
    );
}

#[test]
fn destroy_armor_removes_one_worn_piece_and_reverts_its_bonuses() {
    let mut state = DungeonState::new_with_seed(222);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.strength = 10;
    let mut gloves = Gear::new(ItemKind::GauntletsOfStrength);
    gloves.letter = b'a';
    state.inventory.push(gloves);
    assert!(state.equip_carried(0));
    assert_eq!(state.strength, 12);
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollDestroyArmor,
        count: 2,
        letter: b'b',
    });
    assert!(state.read_scroll(b'b'));
    assert!(state.equipment[GearSlot::Gloves.index()].is_none());
    assert_eq!(state.strength, 10);
    assert_eq!(state.scroll_stacks[0].count, 1);
    assert!(state.is_scroll_identified(ItemKind::ScrollDestroyArmor));
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("gauntlets of strength") && text.contains("destroyed"), "{text}");

    // Reading the last scroll with no armor still consumes it.
    assert!(state.read_scroll(b'b'));
    assert!(state.scroll_stacks.is_empty());
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("no worn armor"), "{text}");
}

#[test]
fn reading_scrolls_has_a_command_prompt_and_rarity_ordering() {
    let mut state = DungeonState::new_with_seed(223);
    state.select_class(CharacterClass::Warrior);
    tick_keys(&mut state, b"r");
    assert!(state.options.inventory_open);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::ReadScroll)));
    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("Read which scroll")));

    for roll in 0..8 {
        assert_eq!(
            scroll_kind_for_roll(roll),
            Some(ItemKind::ScrollIdentify)
        );
    }
    for roll in 8..13 {
        assert_eq!(
            scroll_kind_for_roll(roll),
            Some(ItemKind::ScrollEnchantArmor)
        );
    }
    for roll in 13..15 {
        assert_eq!(
            scroll_kind_for_roll(roll),
            Some(ItemKind::ScrollDestroyArmor)
        );
    }
    for roll in 15..20 {
        assert_eq!(
            scroll_kind_for_roll(roll),
            Some(ItemKind::ScrollEnchantWeapon)
        );
    }
    for roll in 20..22 {
        assert_eq!(
            scroll_kind_for_roll(roll),
            Some(ItemKind::ScrollDestroyWeapon)
        );
    }
    assert_eq!(scroll_kind_for_roll(22), None);
    for roll in 0..35 {
        assert_eq!(
            monster_scroll_kind_for_roll(roll),
            ItemKind::ScrollIdentify
        );
    }
    assert_eq!(
        monster_scroll_kind_for_roll(35),
        ItemKind::ScrollEnchantArmor
    );
    assert_eq!(
        monster_scroll_kind_for_roll(92),
        ItemKind::ScrollEnchantWeapon
    );
    assert_eq!(
        monster_scroll_kind_for_roll(93),
        ItemKind::ScrollDestroyWeapon
    );

    let mut identify = 0usize;
    let mut enchant_armor = 0usize;
    let mut destroy_armor = 0usize;
    let mut enchant_weapon = 0usize;
    let mut destroy_weapon = 0usize;
    for seed in 0..500u64 {
        let (tiles, rooms, _, _, _) = generate_level(seed, 4);
        let mut rng = GameRng::new(seed ^ 0xabc);
        let mut unique = 0u32;
        let mut myth = alloc::vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
        let items = spawn_items(
            &tiles,
            &rooms,
            4,
            &mut rng,
            &mut unique,
            &mut myth,
        );
        for item in items {
            match item.kind {
                ItemKind::ScrollIdentify => identify += 1,
                ItemKind::ScrollEnchantArmor => enchant_armor += 1,
                ItemKind::ScrollDestroyArmor => destroy_armor += 1,
                ItemKind::ScrollEnchantWeapon => enchant_weapon += 1,
                ItemKind::ScrollDestroyWeapon => destroy_weapon += 1,
                _ => {}
            }
        }
    }
    assert!(identify > 0);
    assert!(enchant_armor > 0);
    assert!(destroy_armor > 0);
    assert!(enchant_weapon > 0);
    assert!(destroy_weapon > 0);
    assert!(enchant_armor > destroy_armor);
    assert!(enchant_weapon > destroy_weapon);
}

#[test]
fn unidentified_scroll_labels_are_randomized_per_game() {
    let spell_kinds = [
        ItemKind::ScrollEnchantArmor,
        ItemKind::ScrollDestroyArmor,
        ItemKind::ScrollEnchantWeapon,
        ItemKind::ScrollDestroyWeapon,
        ItemKind::ScrollIdentify,
        ItemKind::ScrollRecall,
    ];
    let mut seen: Vec<[u8; 6]> = Vec::new();
    for seed in 0..64u64 {
        let state = DungeonState::new_with_seed(seed);
        let labels = state.scroll_labels;
        for index in 0..labels.len() {
            assert!((labels[index] as usize) < SCROLL_LABELS.len());
            for earlier in 0..index {
                assert_ne!(
                    labels[earlier], labels[index],
                    "each spell needs a distinct alias"
                );
            }
            assert_eq!(
                state.scroll_label(spell_kinds[index]),
                SCROLL_LABELS[labels[index] as usize]
            );
        }
        seen.push(labels);
    }
    assert!(
        seen.iter().any(|labels| *labels != seen[0]),
        "scroll aliases should vary between games"
    );
}

#[test]
fn unidentified_armor_still_gives_its_base_ac() {
    let mut state = DungeonState::new_with_seed(266);
    state.select_class(CharacterClass::Warrior);
    state.dexterity = 10;
    state.equipment = [None; SLOT_COUNT];
    let base_ac = state.armor_class();
    let mut armor = Gear::with_bonus(ItemKind::ChainMail, 2);
    armor.bonus_known = false;
    state.equipment[GearSlot::Armor.index()] = Some(armor);
    // Chain mail has 4 base AC; the hidden +2 must not apply yet.
    assert_eq!(state.armor_class(), base_ac + 4);
    state.equipment[GearSlot::Armor.index()]
        .as_mut()
        .unwrap()
        .bonus_known = true;
    assert_eq!(state.armor_class(), base_ac + 6);

    let mut plate = Gear::with_bonus(ItemKind::PlateArmor, 3);
    plate.bonus_known = false;
    state.equipment[GearSlot::Armor.index()] = Some(plate);
    assert_eq!(state.armor_class(), base_ac + 6);
}

#[test]
fn monster_dropped_weapons_and_armor_are_identified() {
    let mut saw_gear_drop = false;
    for seed in 0..200u64 {
        let mut state = DungeonState::new_with_seed(300);
        state.select_class(CharacterClass::Warrior);
        state.depth = 5;
        state.charisma = 100;
        state.items.clear();
        state.unique_mask = u32::MAX;
        state.mythic_mask = vec![u64::MAX; state.mythic_mask.len()];
        state.rng = GameRng::new(seed);
        state.handle_monster_death(state.px, state.py, MonsterKind::Rat, "rat");
        let gear_items: Vec<_> = state
            .items
            .iter()
            .filter(|item| item.kind.is_weapon() || item.kind.can_be_enchanted_armor())
            .collect();
        if !gear_items.is_empty() {
            for item in gear_items {
                assert!(
                    item.bonus_known,
                    "monster-dropped {} should be identified",
                    item.kind.name()
                );
            }
            saw_gear_drop = true;
            break;
        }
    }
    assert!(saw_gear_drop, "expected a monster to drop armor or a weapon");

    let mut saw_goblin_drop = false;
    for seed in 0..200u64 {
        let mut state = DungeonState::new_with_seed(301);
        state.select_class(CharacterClass::Warrior);
        state.depth = 3;
        state.charisma = 100;
        state.items.clear();
        state.unique_mask = u32::MAX;
        state.mythic_mask = vec![u64::MAX; state.mythic_mask.len()];
        state.rng = GameRng::new(seed);
        state.handle_monster_death(state.px, state.py, MonsterKind::Goblin, "goblin");
        for item in &state.items {
            if item.kind == ItemKind::GoblinSword || item.kind == ItemKind::GoblinArmor {
                assert!(item.bonus_known, "goblinoid drop should be identified");
                saw_goblin_drop = true;
            }
        }
        if saw_goblin_drop {
            break;
        }
    }
    assert!(saw_goblin_drop, "expected a goblinoid gear drop");

    for seed in 0..200u64 {
        let mut rng = GameRng::new(seed);
        let ground_gear = roll_magic_bonus(ItemKind::IronLongsword, 5, &mut rng);
        assert!(!ground_gear.bonus_known, "ground gear must need identification");
    }
}

#[test]
fn found_gear_hides_bonus_until_identified_per_item() {
    let mut state = DungeonState::new_with_seed(264);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.scroll_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.strength = 10;
    state.dexterity = 10;
    state.level = 1;

    // Loot generation creates unidentified gear; obvious magic names stay.
    let mut rng = GameRng::new(7);
    let mut saw_magic = false;
    for _ in 0..200 {
        let gear = roll_magic_bonus(ItemKind::IronLongsword, 8, &mut rng);
        assert!(!gear.bonus_known);
        if gear.bonus > 0 {
            saw_magic = true;
            assert_eq!(gear.name(), "iron longsword");
            assert_eq!(gear.to_hit_bonus(), 0);
            assert_eq!(gear.damage_bonus(), 0);
        }
    }
    assert!(saw_magic);
    let hidden = Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::IronLongsword,
        amount: 0,
        bonus: 1,
        unique: 0,
        myth_id: 0,
        bonus_known: false,
    };
    assert_eq!(state.pickup_item_label(&hidden), "iron longsword");
    let hidden_gear = hidden.gear().unwrap();
    assert_eq!(hidden_gear.name(), "iron longsword");
    let parts = state.weapon_damage_parts(Some(hidden_gear), false);
    assert_eq!(parts.magic, 0);
    let mut known_gear = hidden_gear;
    known_gear.bonus_known = true;
    assert_eq!(known_gear.name(), "iron longsword +1");
    let parts = state.weapon_damage_parts(Some(known_gear), false);
    assert_eq!(parts.magic, 1);

    let obvious_magic = Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ItemKind::FlamingLongsword,
        amount: 0,
        bonus: 1,
        unique: 0,
        myth_id: 0,
        bonus_known: false,
    };
    assert_eq!(state.pickup_item_label(&obvious_magic), "flaming longsword");

    // Per-item identification: identifying one longsword does not reveal
    // another unidentified longsword +1.
    let mut sword_a = Gear::with_bonus(ItemKind::IronLongsword, 1);
    sword_a.bonus_known = false;
    sword_a.letter = b'c';
    let mut sword_b = Gear::with_bonus(ItemKind::IronLongsword, 1);
    sword_b.bonus_known = false;
    sword_b.letter = b'd';
    let mut armor = Gear::with_bonus(ItemKind::ChainMail, 2);
    armor.bonus_known = false;
    armor.letter = b'e';
    let mut ring = Gear::new(ItemKind::RingOfPower);
    assert!(!ring.bonus_known);
    ring.letter = b'f';
    state.inventory.push(sword_a);
    state.inventory.push(sword_b);
    state.inventory.push(ring);
    state.equipment[GearSlot::Armor.index()] = Some(armor);
    let examine_before = state.examine_item(b'c').unwrap();
    assert!(examine_before.contains("not been identified"), "{examine_before}");
    assert!(!examine_before.contains("+1"), "{examine_before}");
    assert_eq!(state.inventory[0].to_hit_bonus(), 0);
    // Jewelry works even while unidentified.
    let strength_before = state.strength;
    assert!(state.equip_carried(2));
    let ring_slot = state.slot_for_letter(b'f').unwrap();
    assert!(!state.equipment[ring_slot].unwrap().bonus_known);
    assert_eq!(state.strength, strength_before + 2);
    let ac_before_armor = state.armor_class();

    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 3,
        letter: b'b',
    });
    state.item_prompt = Some(ItemPrompt::ReadScroll);
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
    state.handle_item_prompt(GameKey::Char(b'c'));
    assert!(state.inventory[0].bonus_known);
    assert_eq!(state.inventory[0].name(), "iron longsword +1");
    assert_eq!(state.inventory[0].to_hit_bonus(), 1);
    assert_eq!(state.inventory[1].name(), "iron longsword");
    assert!(!state.inventory[1].bonus_known);
    assert_eq!(state.inventory[1].to_hit_bonus(), 0);
    let examine_after = state.examine_item(b'c').unwrap();
    assert!(examine_after.contains("iron longsword +1"), "{examine_after}");

    // Identifying worn armor reveals and activates its bonus.
    state.item_prompt = Some(ItemPrompt::ReadScroll);
    state.handle_item_prompt(GameKey::Char(b'b'));
    state.handle_item_prompt(GameKey::Char(b'e'));
    assert_eq!(state.equipment[GearSlot::Armor.index()].unwrap().name(), "chain mail +2");
    assert_eq!(state.armor_class(), ac_before_armor + 2);

    // Identifying equipped jewelry reveals +0 but its effect still works.
    state.item_prompt = Some(ItemPrompt::ReadScroll);
    state.handle_item_prompt(GameKey::Char(b'b'));
    state.handle_item_prompt(GameKey::Char(b'f'));
    assert_eq!(state.equipment[ring_slot].unwrap().name(), "ring of strength +0");
    assert_eq!(state.strength, strength_before + 2);

    // Dropping and picking up an identified item keeps its known bonus.
    assert!(state.drop_inventory_index(0));
    let dropped = state.items.last().unwrap();
    assert!(dropped.bonus_known);
    assert_eq!(state.pickup_item_label(dropped), "iron longsword +1");
    assert!(state.pick_item_at_player());
    assert!(state.inventory.iter().any(|gear| {
        gear.kind == ItemKind::IronLongsword && gear.bonus == 1 && gear.bonus_known
    }));
    let picked = state
        .inventory
        .iter()
        .find(|gear| gear.kind == ItemKind::IronLongsword && gear.bonus == 1 && gear.bonus_known)
        .unwrap();
    assert_eq!(picked.name(), "iron longsword +1");

    // An identified mundane item is shown as +0.
    let mut plain = DungeonState::new_with_seed(265);
    plain.inventory.clear();
    plain.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::SteelLongsword);
    sword.letter = b'a';
    plain.inventory.push(sword);
    assert_eq!(plain.inventory[0].name(), "steel longsword");
    assert!(plain.identify_item(b'a'));
    assert_eq!(plain.inventory[0].name(), "steel longsword +0");
    let msg = core::str::from_utf8(plain.messages.last().unwrap()).unwrap();
    assert!(msg.contains("steel longsword +0"), "{msg}");
}

#[test]
fn identify_scroll_reveals_another_unidentified_item() {
    let mut state = DungeonState::new_with_seed(262);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 2,
        letter: b'b',
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantArmor,
        count: 1,
        letter: b'c',
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollDestroyWeapon,
        count: 1,
        letter: b'd',
    });
    let armor_label = state.scroll_label(ItemKind::ScrollEnchantArmor);
    assert!(!state.is_scroll_identified(ItemKind::ScrollIdentify));
    assert!(!state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
    let turn_before = state.turn;

    // Reading an unidentified identify scroll reveals itself, consumes one
    // copy, and prompts for another unidentified item.
    state.item_prompt = Some(ItemPrompt::ReadScroll);
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(state.is_scroll_identified(ItemKind::ScrollIdentify));
    assert_eq!(state.turn, turn_before);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
    assert!(state.options.inventory_open);
    assert_eq!(state.scroll_stacks[0].count, 1);
    assert!(!state.is_scroll_identified(ItemKind::ScrollEnchantArmor));

    // Already-identified targets are refused and the prompt stays open.
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
    assert_eq!(state.turn, turn_before);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("already identified"), "{msg}");

    // Choosing the unidentified armor scroll reveals it and ends the turn.
    state.handle_item_prompt(GameKey::Char(b'c'));
    assert!(state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
    assert!(!state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
    assert_eq!(state.turn, turn_before + 1);
    assert!(state.item_prompt.is_none());
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains(armor_label), "{msg}");
    assert!(msg.contains("scroll of enchant armor"), "{msg}");
    assert_eq!(state.scroll_stacks.len(), 3);
    assert_eq!(state.scroll_stacks[0].kind, ItemKind::ScrollIdentify);
    assert_eq!(state.scroll_stacks[0].count, 1);
    assert_eq!(state.scroll_stacks[1].kind, ItemKind::ScrollEnchantArmor);
    assert_eq!(state.scroll_stacks[1].count, 1);

    // The remaining identified identify scroll can reveal the last scroll.
    state.item_prompt = Some(ItemPrompt::ReadScroll);
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
    state.handle_item_prompt(GameKey::Char(b'd'));
    assert!(state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
    assert_eq!(state.scroll_stacks.len(), 2);
    assert!(!state
        .scroll_stacks
        .iter()
        .any(|stack| stack.kind == ItemKind::ScrollIdentify));
    assert_eq!(state.turn, turn_before + 2);

    // With nothing left to identify, reading identify consumes it cleanly.
    let mut empty = DungeonState::new_with_seed(263);
    empty.select_class(CharacterClass::Warrior);
    empty.scroll_stacks.clear();
    empty.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 1,
        letter: b'b',
    });
    assert!(empty.read_scroll(b'b'));
    assert!(empty.scroll_stacks.is_empty());
    assert!(empty.item_prompt.is_none());
    let msg = core::str::from_utf8(empty.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no unidentified items"), "{msg}");
}

#[test]
fn weapon_scrolls_enchant_and_destroy_wielded_weapons() {
    let mut state = DungeonState::new_with_seed(260);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::SteelLongsword));
    state.equipment[GearSlot::Armor.index()] =
        Some(Gear::new(ItemKind::ChainMail));
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantWeapon,
        count: 2,
        letter: b'b',
    });
    let label = state.scroll_label(ItemKind::ScrollEnchantWeapon);
    assert!(state.scroll_stack_name(state.scroll_stacks[0]).contains(label));
    assert!(state.read_scroll(b'b'));
    assert!(state.is_scroll_identified(ItemKind::ScrollEnchantWeapon));
    assert_eq!(
        state.equipment[GearSlot::RightHand.index()].unwrap().bonus,
        1
    );
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().bonus,
        0
    );
    assert_eq!(state.scroll_stacks[0].count, 1);
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("steel longsword") && text.contains("+1"), "{text}");

    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollDestroyWeapon,
        count: 1,
        letter: b'c',
    });
    assert!(state.read_scroll(b'c'));
    assert!(state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
    assert!(state.equipment[GearSlot::RightHand.index()].is_none());
    assert!(state.equipment[GearSlot::Armor.index()].is_some());
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("steel longsword") && text.contains("destroyed"), "{text}");

    // Weapon scrolls do not touch armor.
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollDestroyWeapon,
        count: 1,
        letter: b'd',
    });
    assert!(state.read_scroll(b'd'));
    assert!(state.equipment[GearSlot::Armor.index()].is_some());
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("no wielded weapon"), "{text}");

    // Enchant weapon cannot target armor-only equipment either.
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantWeapon,
        count: 1,
        letter: b'e',
    });
    assert!(state.read_scroll(b'e'));
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().bonus,
        0
    );
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("no wielded weapon"), "{text}");
}

#[test]
fn enchant_weapon_can_destroy_a_weapon_above_plus_three() {
    let mut state = DungeonState::new_with_seed(261);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::with_bonus(ItemKind::SteelLongsword, 3));
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantWeapon,
        count: 1,
        letter: b'b',
    });
    let mut seed = 0u64;
    state.rng = loop {
        let mut rng = GameRng::new(seed);
        if rng.next_u32() % 100 < 30 {
            break GameRng::new(seed);
        }
        seed += 1;
    };
    assert!(state.read_scroll(b'b'));
    assert!(state.equipment[GearSlot::RightHand.index()].is_none());
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("destroyed"), "{text}");
}

#[test]
fn food_stacks_eat_and_e_opens_eating_prompt() {
    let mut state = DungeonState::new_with_seed(230);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    for _ in 0..2 {
        state.items.push(Item {
            blessing: Blessing::Uncursed,
            x: state.px,
            y: state.py,
            kind: ItemKind::FoodApple,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
    }
    assert_eq!(state.food_stacks.len(), 1);
    assert_eq!(state.food_stacks[0].kind, ItemKind::FoodApple);
    assert_eq!(state.food_stacks[0].count, 2);
    assert_eq!(state.food_stacks[0].name(), "2 red apples");
    assert_eq!(state.carried_weight(), 2);
    let letter = state.food_stacks[0].letter;
    let examined = state.examine_item(letter).unwrap();
    assert!(examined.contains("120 satiety"), "{examined}");

    state.satiety = 150;
    assert_eq!(state.hunger_stage(), HungerStage::Hungry);
    assert!(state.eat_food(letter));
    assert_eq!(state.satiety, 270);
    assert_eq!(state.food_stacks[0].count, 1);
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("red apple"), "{text}");
    assert!(state.eat_food(letter));
    assert_eq!(state.satiety, 390);
    assert!(state.food_stacks.is_empty());

    let mut prompt_state = DungeonState::new_with_seed(231);
    prompt_state.select_class(CharacterClass::Warrior);
    tick_keys(&mut prompt_state, b"e");
    assert!(prompt_state.options.inventory_open);
    assert!(matches!(prompt_state.item_prompt, Some(ItemPrompt::Eat)));
    let (lines, _) = prompt_state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("Eat which food")));
    prompt_state.item_prompt = None;
    tick_keys(&mut prompt_state, b"w");
    assert!(matches!(prompt_state.item_prompt, Some(ItemPrompt::Equip)));
}

#[test]
fn hunger_progresses_status_and_starvation_kills() {
    let mut state = DungeonState::new_with_seed(232);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT]
    ;
    assert_eq!(state.satiety, MAX_SATIETY);
    assert_eq!(state.hunger_stage(), HungerStage::WellFed);
    assert_eq!(state.condition_status(), None);

    state.satiety = HUNGER_HUNGRY_AT;
    assert_eq!(state.hunger_stage(), HungerStage::Hungry);
    assert_eq!(state.condition_status().unwrap(), " Status: Hungry");

    state.satiety = HUNGER_VERY_HUNGRY_AT;
    state.poisoned_turns = 1;
    state.diseased = true;
    assert_eq!(state.hunger_stage(), HungerStage::VeryHungry);
    assert_eq!(
        state.condition_status().unwrap(),
        " Status: Poisoned (1 turn), Diseased, Very Hungry"
    );

    state.poisoned_turns = 0;
    state.diseased = false;
    state.satiety = 0;
    state.hit_points = 1;
    assert_eq!(state.hunger_stage(), HungerStage::Starving);
    state.end_turn();
    assert!(!state.is_dead());
    state.end_turn();
    assert!(state.is_dead());
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("starve to death"), "{text}");
}

#[test]
fn base_hunger_is_slower_and_jewelry_scales_hunger_with_power() {
    assert_eq!(HUNGER_PER_TURN, 1);
    assert_eq!(ItemKind::CopperRing.hunger_increase_percent(), 5);
    assert_eq!(ItemKind::RingOfWarding.hunger_increase_percent(), 10);
    assert_eq!(ItemKind::RingOfPower.hunger_increase_percent(), 15);
    assert_eq!(ItemKind::RingOfHaste.hunger_increase_percent(), 25);
    assert!(
        ItemKind::CopperRing.hunger_increase_percent()
            < ItemKind::RingOfWarding.hunger_increase_percent()
    );
    assert!(
        ItemKind::RingOfWarding.hunger_increase_percent()
            < ItemKind::RingOfPower.hunger_increase_percent()
    );
    assert!(
        ItemKind::RingOfPower.hunger_increase_percent()
            < ItemKind::RingOfHaste.hunger_increase_percent()
    );

    let make_state = || {
        let mut state = DungeonState::new_with_seed(20);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.items.clear();
        state.hidden_items.clear();
        state.chests.clear();
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.equipment = [None; SLOT_COUNT];
        state.satiety = MAX_SATIETY;
        state
    };
    let mut plain = make_state();
    for _ in 0..10 {
        plain.end_turn();
    }
    assert_eq!(plain.satiety, MAX_SATIETY - 10);

    let mut hasted = make_state();
    hasted.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfHaste));
    assert_eq!(hasted.jewelry_hunger_percent(), 25);
    for _ in 0..10 {
        hasted.end_turn();
    }
    assert_eq!(hasted.satiety, MAX_SATIETY - 12);
    let mut ring = Gear::new(ItemKind::RingOfHaste);
    ring.letter = b'a';
    hasted.inventory.push(ring);
    let text = hasted.examine_item(b'a').unwrap();
    assert!(text.contains("hunger rate by 25%"), "{text}");

    hasted.equipment[GearSlot::RightRing.index()] = Some(Gear::new(ItemKind::RingOfPower));
    hasted.equipment[GearSlot::LeftEarring.index()] =
        Some(Gear::new(ItemKind::EarringOfFortitude));
    assert_eq!(hasted.jewelry_hunger_percent(), 45);
}

#[test]
fn food_spawns_goblinoids_drop_meals_and_beasts_yield_meat_from_corpses() {
    let mut food_kinds = alloc::collections::BTreeSet::new();
    for seed in 0..300u64 {
        let (tiles, rooms, _, _, _) = generate_level(seed, 4);
        let mut rng = GameRng::new(seed ^ 0x1a2b);
        let mut unique = 0u32;
        let mut myth = alloc::vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
        let items = spawn_items(
            &tiles,
            &rooms,
            4,
            &mut rng,
            &mut unique,
            &mut myth,
        );
        for item in items {
            if item.kind.is_food() {
                food_kinds.insert(item.kind as u8);
            }
        }
    }
    assert!(
        food_kinds.len() >= 3,
        "expected various foods on dungeon floors, got {} kinds",
        food_kinds.len()
    );

    // Beasts leave butchering corpses instead of dropping raw meat directly.
    assert_eq!(MonsterKind::Rat.direct_meat_drop(), None);
    assert_eq!(MonsterKind::Bat.direct_meat_drop(), None);
    assert_eq!(MonsterKind::Wolf.direct_meat_drop(), None);
    assert_eq!(MonsterKind::Goblin.direct_meat_drop(), None);

    let mut kills = 0usize;
    let mut seed = 0u64;
    while kills < 300 {
        let mut state = DungeonState::new_with_seed(233 + seed);
        seed += 1;
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.items.clear();
        state.corpses.clear();
        state.monsters.clear();
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::with_bonus(ItemKind::SteelLongsword, 5));
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 1,
            max_hp: 1,
            attack: 0,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Rat,
        });
        state.rng = GameRng::new(0x9e37_79b9 ^ seed);
        state.attack_monster(0);
        if state.monsters[0].hp <= 0 {
            kills += 1;
            assert!(
                !state
                    .items
                    .iter()
                    .any(|item| item.kind == ItemKind::FoodMeat),
                "rats should not drop raw meat directly"
            );
            assert!(
                state
                    .corpses
                    .iter()
                    .any(|corpse| corpse.x == 11
                        && corpse.y == 10
                        && corpse.meat == ItemKind::MeatRodent),
                "a killed rat should leave a butchering corpse"
            );
        }
    }
    assert_eq!(kills, 300);

    // Goblinoids sometimes drop a prepared meal when killed.
    let mut meal_dropped = false;
    for seed in 0..300u64 {
        let mut state = DungeonState::new_with_seed(seed);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.items.clear();
        state.monsters.clear();
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::with_bonus(ItemKind::SteelLongsword, 5));
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 1,
            max_hp: 1,
            attack: 0,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Goblin,
        });
        state.rng = GameRng::new(seed ^ 0xbeef);
        state.attack_monster(0);
        if state.monsters[0].hp <= 0
            && state.items.iter().any(|item| item.kind.is_food())
        {
            meal_dropped = true;
            break;
        }
    }
    assert!(meal_dropped, "goblins should sometimes drop a meal");
}

#[test]
fn eat_quaff_and_equip_prompts_gray_out_inapplicable_inventory_items() {
    let mut state = DungeonState::new_with_seed(287);
    state.select_class(CharacterClass::Warrior);
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 1,
        letter: b'c',
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 1,
        letter: b'd',
        myth_id: 0,
    });
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'e';
    state.inventory.push(sword);
    let mut shield = Gear::new(ItemKind::SteelShield);
    shield.letter = b'f';
    state.equipment[GearSlot::LeftHand.index()] = Some(shield);
    state.options.inventory_open = true;

    let render = |state: &DungeonState| {
        screen(|ctx| state.render_side_panel(ctx))
    };

    state.item_prompt = Some(ItemPrompt::Eat);
    let text = render(&state);
    assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("d - food ration"), "{text}");
    assert!(!text.contains("\x1b[90md - food ration"), "{text}");
    assert!(text.contains("\x1b[90me - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mf - LH:"), "{text}");

    state.item_prompt = Some(ItemPrompt::Quaff);
    let text = render(&state);
    assert!(text.contains("b - healing potion"), "{text}");
    assert!(!text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("\x1b[90md - food ration"), "{text}");
    assert!(text.contains("\x1b[90me - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mf - LH:"), "{text}");

    state.item_prompt = Some(ItemPrompt::Equip);
    let text = render(&state);
    assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("\x1b[90md - food ration"), "{text}");
    assert!(text.contains("e - iron longsword"), "{text}");
    assert!(!text.contains("\x1b[90me - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mf - LH:"), "{text}");

    state.item_prompt = Some(ItemPrompt::ReadScroll);
    let text = render(&state);
    assert!(text.contains("\x1b[90m$ - "), "{text}");
    assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("c - ") && !text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("\x1b[90md - food ration"), "{text}");
    assert!(text.contains("\x1b[90me - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mf - LH:"), "{text}");

    state.item_prompt = Some(ItemPrompt::Drop);
    let text = render(&state);
    assert!(text.contains("b - healing potion"), "{text}");
    assert!(!text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("c - "), "{text}");
    assert!(!text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("d - food ration"), "{text}");
    assert!(!text.contains("\x1b[90md - food ration"), "{text}");
    assert!(text.contains("e - iron longsword"), "{text}");
    assert!(!text.contains("\x1b[90me - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mf - LH:"), "{text}");
}

#[test]
fn mythical_foods_are_eaten_with_e_while_drinks_are_quaffed_with_q() {
    let mut state = DungeonState::new_with_seed(240);
    state.select_class(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.satiety = 100;

    let golden_id = MYTH_ITEMS
        .iter()
        .position(|def| def.name == "Golden apple")
        .unwrap() as u16
        + 1;
    let golden = myth_def(golden_id).unwrap();
    assert!(golden.food);
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: golden.base,
        amount: 0,
        bonus: 0, bonus_known: false,
        unique: 0,
        myth_id: golden_id,
    });
    assert_eq!(state.items[0].glyph(), b'%');
    assert!(state.pick_item_at_player());
    assert_eq!(state.food_stacks.len(), 1);
    assert!(state.potion_stacks.is_empty());
    assert_eq!(state.food_stacks[0].name(), "Golden apple");
    let letter = state.food_stacks[0].letter;
    let examined = state.examine_item(letter).unwrap();
    assert!(examined.contains("Golden apple"), "{examined}");
    assert!(examined.contains("satiety"), "{examined}");
    let status = state.condition_status().unwrap();
    assert!(status.contains("Very Hungry"), "{status}");
    assert!(status.contains("Sanity"), "{status}");

    // q refuses mythical food.
    assert!(!state.quaff_potion(letter));
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("eat it with e"), "{text}");
    assert_eq!(state.food_stacks.len(), 1);

    // e eats it and restores satiety.
    assert!(state.eat_food(letter));
    assert!(state.food_stacks.is_empty());
    assert_eq!(state.satiety, 350);
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("Golden apple"), "{text}");

    // Mythological drinks remain potions used with q.
    let ambrosia_id = MYTH_ITEMS
        .iter()
        .position(|def| def.name == "Ambrosia")
        .unwrap() as u16
        + 1;
    let ambrosia = myth_def(ambrosia_id).unwrap();
    assert!(!ambrosia.food);
    state.items.push(Item {
        blessing: Blessing::Uncursed,
        x: state.px,
        y: state.py,
        kind: ambrosia.base,
        amount: 0,
        bonus: 0, bonus_known: false,
        unique: 0,
        myth_id: ambrosia_id,
    });
    assert!(!state.items[0].is_myth_food());
    assert!(state.pick_item_at_player());
    assert_eq!(state.potion_stacks.len(), 1);
    assert!(state.food_stacks.is_empty());
    let potion_letter = state.potion_stacks[0].letter;
    assert!(!state.eat_food(potion_letter));
    let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(text.contains("quaff it with q"), "{text}");
    assert!(state.quaff_potion(potion_letter));
}

#[test]
fn ranged_weapons_have_ideal_poor_and_impossible_ranges() {
    let bow = ItemKind::Bow.ranged_profile().unwrap();
    assert_eq!(bow.band(1), RangeBand::Poor);
    assert_eq!(bow.band(2), RangeBand::Poor);
    assert_eq!(bow.band(3), RangeBand::Ideal);
    assert_eq!(bow.band(5), RangeBand::Ideal);
    assert_eq!(bow.band(6), RangeBand::Poor);
    assert_eq!(bow.band(7), RangeBand::Poor);
    assert_eq!(bow.band(8), RangeBand::Impossible);
    assert_eq!(bow.hit_penalty(4), 0);
    assert_eq!(bow.hit_penalty(2), -2);
    assert_eq!(bow.damage_after_range(10, 4), 10);
    assert_eq!(bow.damage_after_range(10, 2), 5);
    assert_eq!(bow.damage_after_range(10, 8), 0);

    let siege = ItemKind::SiegeBallista.ranged_profile().unwrap();
    assert_eq!(siege.band(1), RangeBand::Impossible);
    assert_eq!(siege.band(2), RangeBand::Impossible);
    assert_eq!(siege.band(3), RangeBand::Poor);
    assert_eq!(siege.band(4), RangeBand::Ideal);
    assert_eq!(siege.band(8), RangeBand::Ideal);
    assert_eq!(siege.band(10), RangeBand::Poor);
    assert_eq!(siege.band(11), RangeBand::Impossible);
    assert!(ItemKind::Bow.is_ranged_weapon());
    assert!(ItemKind::SiegeBallista.is_ranged_weapon());
    assert!(ItemKind::Bow.weapon_uses_dexterity());
    assert!(!ItemKind::IronLongsword.is_ranged_weapon());
}

#[test]
fn ranged_monsters_prefer_ideal_range_and_use_melee_adjacent() {
    let make_state = |archer_x: usize, roll: i32| {
        let mut state = DungeonState::new_with_seed(250);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.items.clear();
        state.monsters.clear();
        state.equipment = [None; SLOT_COUNT];
        state.dexterity = 10;
        state.hit_points = 100;
        state.px = 10;
        state.py = 10;
        state.monsters.push(Monster {
            x: archer_x,
            y: 10,
            hp: 20,
            max_hp: 20,
            attack: 2,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::GoblinArcher,
        });
        state.rng = rng_with_first_d20(roll as u32);
        state
    };

    // Ideal range 3-5: attack 2, d20 roll 9 => 11 vs AC 10 hits.
    let mut ideal = make_state(14, 9);
    ideal.end_turn();
    assert!(ideal.hit_points < 100, "ideal-range shot should hit");
    let msg = core::str::from_utf8(ideal.messages.last().unwrap()).unwrap();
    assert!(msg.contains("goblin archer shoots you"), "{msg}");
    assert!(!msg.contains("poorly ranged"), "{msg}");

    // Too close (distance 2): same roll with -2 penalty misses.
    let mut close = make_state(12, 9);
    close.end_turn();
    assert_eq!(close.hit_points, 100);
    let msg = core::str::from_utf8(close.messages.last().unwrap()).unwrap();
    assert!(msg.contains("misses"), "{msg}");
    assert!(msg.contains("poorly ranged"), "{msg}");

    // Too far but still within max range 6: same penalty misses.
    let mut far = make_state(16, 9);
    far.end_turn();
    assert_eq!(far.hit_points, 100);
    let msg = core::str::from_utf8(far.messages.last().unwrap()).unwrap();
    assert!(msg.contains("misses"), "{msg}");
    assert!(msg.contains("poorly ranged"), "{msg}");

    // Beyond max range: it advances instead of firing.
    let mut beyond = make_state(17, 9);
    beyond.end_turn();
    assert_eq!(beyond.hit_points, 100);
    assert_eq!(beyond.monsters[0].x, 16);
    assert_eq!(beyond.monsters[0].y, 10);

    // Adjacent archers switch to melee instead of shooting.
    let mut adjacent = make_state(11, 20);
    adjacent.end_turn();
    let msg = core::str::from_utf8(adjacent.messages.last().unwrap()).unwrap();
    assert!(msg.contains("goblin archer strikes you"), "{msg}");
    assert!(!msg.contains("shoots"), "{msg}");
}

#[test]
fn player_ranged_weapons_apply_range_penalties_and_siege_minimum_range() {
    let mut state = DungeonState::new_with_seed(251);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.items.clear();
    state.monsters.clear();
    state.equipment = [None; SLOT_COUNT];
    state.dexterity = 10;
    state.strength = 10;
    state.level = 1;
    state.px = 10;
    state.py = 10;
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
    assert!(state.wielded_weapon().is_none());
    assert!(state.equipped_ranged_weapon().is_some());
    state.monsters.push(Monster {
        x: 14,
        y: 10,
        hp: 100,
        max_hp: 100,
        attack: 0,
        energy: 0, ability_cooldown: 0, intent: 0, windup: 0, sleep_turns: 0, curse_turns: 0, friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Rat,
    });

    let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Bow)), false);
    state.rng = rng_with_first_d20(20);
    let mut sim = state.rng;
    let _hit = sim.next_u32();
    let roll = (sim.next_u32() % 8 + 1) as i32;
    let ideal_damage = parts.total_for(roll);
    assert!(state.player_fire(1, 0));
    assert_eq!(state.monsters[0].hp, 100 - ideal_damage);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(msg, "You hit the rat with your bow.");
    assert!(!msg.contains("poorly ranged"), "{msg}");

    // At distance 2 a normal bow is poorly ranged: half damage.
    state.monsters[0].x = 12;
    state.monsters[0].hp = 100;
    state.rng = rng_with_first_d20(20);
    let mut sim = state.rng;
    let _hit = sim.next_u32();
    let roll = (sim.next_u32() % 8 + 1) as i32;
    let poor_damage = (parts.total_for(roll) / 2).max(1);
    assert!(state.player_fire(1, 0));
    assert_eq!(state.monsters[0].hp, 100 - poor_damage);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("poorly ranged"), "{msg}");

    // A siege ballista cannot be used at 1 or 2 spaces.
    state.equipment[GearSlot::RightHand.index()] =
        Some(Gear::new(ItemKind::SiegeBallista));
    state.monsters[0].x = 12;
    state.monsters[0].hp = 100;
    state.rng = rng_with_first_d20(20);
    assert!(state.player_fire(1, 0));
    assert_eq!(state.monsters[0].hp, 100);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("too close"), "{msg}");

    // At ideal distance the siege ballista works and can kill via the ranged path.
    state.monsters[0].x = 14;
    state.monsters[0].hp = 1;
    state.rng = rng_with_first_d20(20);
    let xp_before = state.xp;
    assert!(state.player_fire(1, 0));
    assert!(!state.monsters[0].is_alive());
    assert_eq!(state.xp, xp_before);

    // f enters firing mode and a direction key fires.
    let mut prompt_state = DungeonState::new_with_seed(252);
    prompt_state.select_class(CharacterClass::Warrior);
    prompt_state.equipment = [None; SLOT_COUNT];
    prompt_state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
    prompt_state.tiles = vec![TILE_ROOM; W * H];
    prompt_state.lit = vec![true; W * H];
    prompt_state.monsters.clear();
    tick_keys(&mut prompt_state, b"f");
    assert!(prompt_state.fire_mode);
    let (lines, _) = prompt_state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("Fire which direction")));
    tick_keys(&mut prompt_state, b"l");
    assert!(!prompt_state.fire_mode);
}

#[test]
fn tables_are_consistent() {
    for (index, item) in ITEMS.iter().enumerate() {
        assert_eq!(item.kind as usize, index, "{}", item.name);
    }
    // No character may have two spells on the same key.
    let mut state = DungeonState::new_with_seed(1);
    for class in (0..8).filter_map(CharacterClass::from_u8) {
        state.select_class(class);
        for path in ClassPath::for_class(class) {
            state.class_path = Some(path);
            let mut keys = alloc::collections::BTreeSet::new();
            for spell in SPELLS.iter().filter(|spell| spell.belongs_to(&state)) {
                assert!(keys.insert(spell.key), "{} shares its key", spell.name);
            }
            assert!(!keys.is_empty() && state.spell(b'?').is_none());
        }
    }
}

#[test]
fn smite_and_drain_life_spare_companions() {
    for (class, key) in [(CharacterClass::Wizard, b'd'), (CharacterClass::Cleric, b's')] {
        let mut state = open_room(class);
        state.level = 10;
        state.mana = 50;
        let (x, y) = (state.px + 1, state.py);
        push_test_monster(&mut state, x, y, MonsterKind::Wolf, 10);
        state.monsters[0].friendly = true;
        assert!(!state.cast(key, 1, 0));
        assert_eq!((state.mana, state.monsters[0].hp), (50, 10));
    }
}

fn plot_thread(
    id: u8,
    stage: u8,
    branch: u8,
    flags: u8,
    sites: [u8; 4],
) -> plotlines::ThreadSlot {
    plotlines::ThreadSlot {
        id,
        stage,
        branch,
        flags,
        sites,
    }
}

fn isolated_plot_state(seed: u64) -> DungeonState {
    let mut state = DungeonState::new_with_seed(seed);
    state.select_class(CharacterClass::Warrior);
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.explored = vec![false; W * H];
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.plot_sites.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.px = 5;
    state.py = 5;
    state.threads = vec![plot_thread(
        plotlines::LAST_SURVEY_ID,
        0,
        0,
        0,
        [1, 4, 6, 0],
    )];
    state
}

fn last_message<'a>(state: &'a DungeonState) -> &'a str {
    core::str::from_utf8(state.messages.last().unwrap()).unwrap()
}

#[test]
fn last_survey_camp_and_cairn_choices_advance_the_thread() {
    let mut camp = isolated_plot_state(1);
    camp.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::SurveyCamp,
    });
    camp.player_move(1, 0);
    assert_eq!(camp.threads[0].stage, plotlines::STAGE_STARTED);
    assert!(camp.plot_sites.is_empty());
    assert!(camp.messages.iter().any(|message| {
        core::str::from_utf8(message)
            .unwrap()
            .contains("unfinished chart")
    }));

    let mut kit = isolated_plot_state(2);
    kit.depth = 4;
    kit.threads[0].stage = plotlines::STAGE_STARTED;
    kit.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::SurveyCairn,
    });
    kit.player_move(1, 0);
    assert!(matches!(kit.item_prompt, Some(ItemPrompt::SurveyCairn)));
    assert_eq!(kit.threads[0].stage, plotlines::STAGE_STARTED);
    assert!(kit.plot_sites.len() == 1);
    kit.handle_item_prompt(GameKey::Char(b'k'));
    assert_eq!(kit.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(kit.threads[0].branch, plotlines::SURVEY_BRANCH_KIT);
    assert!(kit.potion_stacks.iter().any(|stack| stack.kind == ItemKind::Potion));
    assert!(kit.plot_sites.is_empty());
    assert!(last_message(&kit).contains("healing potion"));

    let mut bearings = isolated_plot_state(3);
    bearings.depth = 4;
    bearings.threads[0].stage = plotlines::STAGE_STARTED;
    bearings.tiles[10 * W + 10] = TILE_STAIRS;
    bearings.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::SurveyCairn,
    });
    bearings.player_move(1, 0);
    bearings.handle_item_prompt(GameKey::Char(b'b'));
    assert_eq!(bearings.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(bearings.threads[0].branch, plotlines::SURVEY_BRANCH_BEARINGS);
    assert!(bearings.explored[10 * W + 10]);
    assert!(!bearings.explored[0]);
    assert!(last_message(&bearings).contains("stairs on this floor"));
}

#[test]
fn last_survey_cancelling_the_cairn_prompt_leaves_the_choice_available() {
    let mut state = isolated_plot_state(4);
    state.depth = 4;
    state.threads[0].stage = plotlines::STAGE_STARTED;
    state.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::SurveyCairn,
    });
    state.player_move(1, 0);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::SurveyCairn)));
    state.item_prompt = None;
    assert_eq!(state.threads[0].stage, plotlines::STAGE_STARTED);
    assert_eq!(state.plot_sites.len(), 1);
    state.item_prompt = Some(ItemPrompt::SurveyCairn);
    state.handle_item_prompt(GameKey::Char(b'k'));
    assert_eq!(state.threads[0].stage, plotlines::STAGE_MIDDLE);
}

#[test]
fn last_survey_opponent_completion_unlocks_the_chart_boon() {
    let mut state = isolated_plot_state(5);
    state.depth = 6;
    state.threads[0].stage = plotlines::STAGE_MIDDLE;
    state.threads[0].branch = plotlines::SURVEY_BRANCH_BEARINGS;
    state.plot_sites.push(plotlines::PlotSite {
        x: 10,
        y: 10,
        kind: plotlines::PlotSiteKind::BlankSpot,
    });
    state.handle_monster_death(10, 10, MonsterKind::Rakshasa, "The Unmapped");
    assert_eq!(state.threads[0].stage, plotlines::STAGE_COMPLETE);
    assert!(state.plot_sites.is_empty());
    assert!(state.messages.iter().any(|message| {
        core::str::from_utf8(message)
            .unwrap()
            .starts_with("Thread complete: The Last Survey")
    }));

    // A normal kill does not touch the thread.
    let mut ordinary = isolated_plot_state(6);
    ordinary.threads[0].stage = plotlines::STAGE_MIDDLE;
    ordinary.threads[0].branch = plotlines::SURVEY_BRANCH_KIT;
    ordinary.handle_monster_death(5, 5, MonsterKind::Goblin, "goblin");
    assert_eq!(ordinary.threads[0].stage, plotlines::STAGE_MIDDLE);

    // The real melee path passes the monster's proper name through to
    // death handling, which must complete the thread too.
    let mut melee = isolated_plot_state(7);
    melee.threads[0].stage = plotlines::STAGE_MIDDLE;
    melee.threads[0].branch = plotlines::SURVEY_BRANCH_KIT;
    melee.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::BlankSpot,
    });
    let def = plotlines::opponent_by_name_id(plotlines::UNMAPPED_NAME_ID).unwrap();
    let mut opponent = Monster::new(def.kind, 6, 5, 6);
    opponent.hp = 1;
    opponent.max_hp = 1;
    opponent.name_id = def.name_id;
    melee.monsters.push(opponent);
    melee.rng = rng_with_first_d20(20);
    melee.attack_monster(0);
    assert_eq!(melee.threads[0].stage, plotlines::STAGE_COMPLETE);
    assert!(melee.plot_sites.is_empty());

    state.depth = 7;
    state.descend();
    let (sx, sy) = state.stairs_pos().expect("new level has stairs");
    assert!(state.explored[sy * W + sx]);
}

#[test]
fn unpaid_toll_paid_and_refused_branches() {
    let toll = plot_thread(
        plotlines::UNPAID_TOLL_ID,
        0,
        0,
        0,
        [2, 5, 7, 0],
    );
    let mut paid = isolated_plot_state(20);
    paid.threads = vec![toll];
    paid.depth = 2;
    paid.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::WreckedWagon,
    });
    paid.player_move(1, 0);
    assert_eq!(paid.threads[0].stage, plotlines::STAGE_STARTED);
    assert!(paid.plot_sites.is_empty());

    paid.depth = 5;
    paid.px = 5;
    paid.py = 5;
    paid.money = 100;
    paid.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::TollHouse,
    });
    paid.player_move(1, 0);
    assert!(matches!(paid.item_prompt, Some(ItemPrompt::TollHouse)));
    paid.handle_item_prompt(GameKey::Char(b'p'));
    assert_eq!(paid.money, 40);
    assert_eq!(paid.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(paid.threads[0].branch, plotlines::TOLL_BRANCH_PAID);
    assert!(paid.plot_sites.is_empty());
    assert!(paid.monsters.is_empty());

    paid.depth = 7;
    paid.plot_sites.push(plotlines::PlotSite {
        x: 8,
        y: 8,
        kind: plotlines::PlotSiteKind::CountingHouse,
    });
    paid.handle_monster_death(8, 8, MonsterKind::Bugbear, "Nib the Tallyman");
    assert_eq!(paid.threads[0].stage, plotlines::STAGE_COMPLETE);
    assert!(paid.plot_sites.is_empty());
    assert!(paid.messages.iter().any(|message| {
        core::str::from_utf8(message)
            .unwrap()
            .starts_with("Thread complete: The Unpaid Toll")
    }));
    paid.items.push(Item {
        x: paid.px,
        y: paid.py,
        kind: ItemKind::Gold,
        amount: 20,
        bonus: 0,
        unique: 0,
        myth_id: 0,
        blessing: Blessing::Uncursed,
        bonus_known: false,
    });
    let index = paid
        .items
        .iter()
        .position(|item| item.kind == ItemKind::Gold)
        .unwrap();
    assert!(paid.pick_item_at(index));
    assert_eq!(paid.money, 64);
    assert!(last_message(&paid).contains("24 gold"));

    let mut refused = isolated_plot_state(21);
    refused.threads = vec![plot_thread(
        plotlines::UNPAID_TOLL_ID,
        plotlines::STAGE_STARTED,
        0,
        0,
        [2, 5, 7, 0],
    )];
    refused.depth = 5;
    refused.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::TollHouse,
    });
    refused.player_move(1, 0);
    refused.money = 10;
    refused.handle_item_prompt(GameKey::Char(b'p'));
    assert!(matches!(refused.item_prompt, Some(ItemPrompt::TollHouse)));
    assert_eq!(refused.threads[0].stage, plotlines::STAGE_STARTED);
    assert!(refused.monsters.is_empty());
    refused.handle_item_prompt(GameKey::Char(b'r'));
    assert_eq!(refused.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(refused.threads[0].branch, plotlines::TOLL_BRANCH_REFUSED);
    assert_eq!(refused.monsters.len(), 2);
    assert!(refused
        .monsters
        .iter()
        .all(|monster| monster.kind == MonsterKind::Hobgoblin));
}

#[test]
fn empty_seat_proofs_and_one_time_death_save() {
    let mut state = isolated_plot_state(30);
    state.threads = vec![plot_thread(
        plotlines::EMPTY_SEAT_ID,
        0,
        0,
        0,
        [4, 5, 6, 9],
    )];
    state.depth = 4;
    state.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::LaidTable,
    });
    state.player_move(1, 0);
    assert_eq!(state.threads[0].stage, plotlines::STAGE_STARTED);
    assert_eq!(state.threads[0].seat_proofs(), 1);

    state.depth = 5;
    state.plot_sites.push(plotlines::PlotSite {
        x: 10,
        y: 10,
        kind: plotlines::PlotSiteKind::Larder,
    });
    state.handle_monster_death(10, 10, MonsterKind::Ogre, "The Cook");
    assert_eq!(state.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(state.threads[0].seat_proofs(), 2);
    assert!(state.plot_sites.is_empty());

    state.depth = 6;
    state.px = 4;
    state.py = 5;
    state.plot_sites.push(plotlines::PlotSite {
        x: 5,
        y: 5,
        kind: plotlines::PlotSiteKind::Cellar,
    });
    state.player_move(1, 0);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Cellar)));
    state.handle_item_prompt(GameKey::Char(b'd'));
    assert_eq!(state.threads[0].seat_proofs(), 3);
    assert!(state.threads[0].flags & plotlines::SEAT_PROOF_CELLAR != 0);
    assert!(state.bless_turns > 0);
    assert!(state.plot_sites.is_empty());

    state.depth = 9;
    state.plot_sites.push(plotlines::PlotSite {
        x: 10,
        y: 10,
        kind: plotlines::PlotSiteKind::HeadOfTable,
    });
    state.handle_monster_death(10, 10, MonsterKind::Jiangshi, "The Host");
    assert_eq!(state.threads[0].stage, plotlines::STAGE_COMPLETE);
    assert_eq!(state.threads[0].seat_proofs(), 3);
    assert!(state.plot_sites.is_empty());
    state.hit_points = 3;
    state.apply_damage(10);
    assert_eq!(state.hit_points, 1);
    assert!(state.threads[0].flags & plotlines::SEAT_BOON_SPENT != 0);
    assert!(last_message(&state).contains("Death will wait"));
    state.apply_damage(10);
    assert_eq!(state.hit_points, 0);

    // Taking the bottle grants the proof and wakes the named Steward.
    let mut bottle = isolated_plot_state(31);
    bottle.threads = vec![plot_thread(
        plotlines::EMPTY_SEAT_ID,
        plotlines::STAGE_STARTED,
        0,
        0,
        [4, 5, 6, 9],
    )];
    bottle.depth = 6;
    bottle.plot_sites.push(plotlines::PlotSite {
        x: 6,
        y: 5,
        kind: plotlines::PlotSiteKind::Cellar,
    });
    bottle.player_move(1, 0);
    bottle.handle_item_prompt(GameKey::Char(b't'));
    assert_eq!(bottle.threads[0].stage, plotlines::STAGE_MIDDLE);
    assert_eq!(bottle.threads[0].seat_proofs(), 2);
    assert!(bottle.plot_sites.is_empty());
    let steward = bottle
        .monsters
        .iter()
        .find(|monster| monster.name() == "The Steward")
        .expect("taking the bottle wakes the Steward");
    assert_eq!(steward.kind, MonsterKind::Wraith);
}

fn placed_thread_floor(
    seed: u64,
    depth: u32,
    thread: plotlines::ThreadSlot,
) -> DungeonState {
    let mut state = DungeonState::new_with_seed(seed);
    state.select_class(CharacterClass::Warrior);
    let (tiles, rooms, _stairs, _kind, lit) = generate_level(state.seed, depth);
    state.depth = depth;
    state.tiles = tiles;
    state.lit = lit;
    state.explored = vec![false; W * H];
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.plot_sites.clear();
    state.px = 0;
    state.py = 0;
    state.threads = vec![thread];
    state.place_plot_sites(&rooms);
    state
}

#[test]
fn thread_final_sites_spawn_the_right_opponents_and_adds() {
    let paid = placed_thread_floor(
        40,
        8,
        plot_thread(
            plotlines::UNPAID_TOLL_ID,
            plotlines::STAGE_MIDDLE,
            plotlines::TOLL_BRANCH_PAID,
            0,
            [2, 5, 8, 0],
        ),
    );
    assert_eq!(paid.monsters.len(), 1);
    assert_eq!(paid.monsters[0].name(), "Nib the Tallyman");

    let refused = placed_thread_floor(
        40,
        8,
        plot_thread(
            plotlines::UNPAID_TOLL_ID,
            plotlines::STAGE_MIDDLE,
            plotlines::TOLL_BRANCH_REFUSED,
            0,
            [2, 5, 8, 0],
        ),
    );
    assert_eq!(refused.monsters.len(), 3);
    assert!(refused
        .monsters
        .iter()
        .any(|monster| monster.name() == "Nib the Tallyman"));
    assert_eq!(
        refused
            .monsters
            .iter()
            .filter(|monster| monster.kind == MonsterKind::Hobgoblin)
            .count(),
        2
    );

    let cook = placed_thread_floor(
        40,
        5,
        plot_thread(
            plotlines::EMPTY_SEAT_ID,
            plotlines::STAGE_STARTED,
            0,
            0,
            [4, 5, 6, 9],
        ),
    );
    assert_eq!(cook.monsters.len(), 1);
    assert_eq!(cook.monsters[0].name(), "The Cook");

    let two_proofs = placed_thread_floor(
        40,
        9,
        plot_thread(
            plotlines::EMPTY_SEAT_ID,
            plotlines::STAGE_MIDDLE,
            0,
            plotlines::SEAT_PROOF_LARDER,
            [4, 5, 6, 9],
        ),
    );
    assert_eq!(two_proofs.monsters.len(), 3);
    assert!(two_proofs
        .monsters
        .iter()
        .any(|monster| monster.name() == "The Host"));
    assert_eq!(
        two_proofs
            .monsters
            .iter()
            .filter(|monster| monster.kind == MonsterKind::Skeleton)
            .count(),
        2
    );

    let three_proofs = placed_thread_floor(
        40,
        9,
        plot_thread(
            plotlines::EMPTY_SEAT_ID,
            plotlines::STAGE_MIDDLE,
            0,
            plotlines::SEAT_PROOF_LARDER | plotlines::SEAT_PROOF_CELLAR,
            [4, 5, 6, 9],
        ),
    );
    assert_eq!(three_proofs.monsters.len(), 1);
    assert_eq!(three_proofs.monsters[0].name(), "The Host");
}

#[test]
fn other_threads_run_on_scheduled_generated_floors() {
    let mut tested_toll = false;
    let mut tested_seat = false;
    for seed in 0..300u64 {
        let mut state = DungeonState::new_with_seed(seed);
        let toll = state
            .threads
            .iter()
            .copied()
            .find(|thread| thread.id == plotlines::UNPAID_TOLL_ID);
        let seat = state
            .threads
            .iter()
            .copied()
            .find(|thread| thread.id == plotlines::EMPTY_SEAT_ID);
        if toll.is_none() && seat.is_none() {
            continue;
        }
        let max_depth = toll
            .map(|thread| thread.sites[2] as u32)
            .into_iter()
            .chain(seat.map(|thread| thread.sites[3] as u32))
            .max()
            .unwrap();
        for depth in 1..=max_depth {
            assert_eq!(state.depth, depth);
            if let Some(thread) = toll {
                if depth == thread.sites[0] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::WreckedWagon)
                        .expect("wagon should be placed on its floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                    let current = state
                        .threads
                        .iter()
                        .find(|slot| slot.id == plotlines::UNPAID_TOLL_ID)
                        .unwrap();
                    assert_eq!(current.stage, plotlines::STAGE_STARTED);
                }
                if depth == thread.sites[1] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::TollHouse)
                        .expect("toll house should be placed on its floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                    assert!(state.resolve_toll_house(b'r'));
                    state.item_prompt = None;
                }
                if depth == thread.sites[2] as u32 {
                    assert!(state
                        .plot_sites
                        .iter()
                        .any(|site| site.kind == plotlines::PlotSiteKind::CountingHouse));
                    assert!(state
                        .monsters
                        .iter()
                        .any(|monster| monster.is_alive()
                            && monster.name() == "Nib the Tallyman"));
                }
            }
            if let Some(thread) = seat {
                if depth == thread.sites[0] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::LaidTable)
                        .expect("table should be placed on its floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                }
                if depth == thread.sites[1] as u32 {
                    assert!(state
                        .plot_sites
                        .iter()
                        .any(|site| site.kind == plotlines::PlotSiteKind::Larder));
                    let (cx, cy) = state
                        .monsters
                        .iter()
                        .find(|monster| monster.is_alive() && monster.name() == "The Cook")
                        .map(|monster| (monster.x, monster.y))
                        .expect("the Cook should guard the larder");
                    state.handle_monster_death(cx, cy, MonsterKind::Ogre, "The Cook");
                    let current = state
                        .threads
                        .iter()
                        .find(|slot| slot.id == plotlines::EMPTY_SEAT_ID)
                        .unwrap();
                    assert_eq!(current.stage, plotlines::STAGE_MIDDLE);
                    assert!(current.flags & plotlines::SEAT_PROOF_LARDER != 0);
                }
                if depth == thread.sites[2] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::Cellar)
                        .expect("cellar should be placed on its floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                    assert!(state.resolve_cellar(b'd'));
                    state.item_prompt = None;
                    let current = state
                        .threads
                        .iter()
                        .find(|slot| slot.id == plotlines::EMPTY_SEAT_ID)
                        .unwrap();
                    assert_eq!(current.seat_proofs(), 3);
                }
                if depth == thread.sites[3] as u32 {
                    assert!(state
                        .plot_sites
                        .iter()
                        .any(|site| site.kind == plotlines::PlotSiteKind::HeadOfTable));
                    assert!(state
                        .monsters
                        .iter()
                        .any(|monster| monster.is_alive() && monster.name() == "The Host"));
                }
            }
            if depth < max_depth {
                state.descend();
            }
        }
        tested_toll |= toll.is_some();
        tested_seat |= seat.is_some();
        if tested_toll && tested_seat {
            break;
        }
    }
    assert!(tested_toll, "no generated run included The Unpaid Toll");
    assert!(tested_seat, "no generated run included The Empty Seat");
}

#[test]
fn last_survey_sites_appear_on_the_scheduled_generated_floors() {
    let mut tested = 0;
    for seed in 0..200u64 {
        let mut state = DungeonState::new_with_seed(seed);
        let Some(thread) = state
            .threads
            .iter()
            .copied()
            .find(|thread| thread.id == plotlines::LAST_SURVEY_ID)
        else {
            continue;
        };
        assert!(thread.is_valid());
        for depth in 1..=thread.sites[2] as u32 {
            assert_eq!(state.depth, depth);
            if depth == thread.sites[0] as u32 {
                let site = *state
                    .plot_sites
                    .iter()
                    .find(|site| site.kind == plotlines::PlotSiteKind::SurveyCamp)
                    .expect("camp should be placed by its scheduled floor");
                state.px = site.x;
                state.py = site.y;
                state.trigger_plot_site();
                assert_eq!(
                    state
                        .threads
                        .iter()
                        .find(|thread| thread.id == plotlines::LAST_SURVEY_ID)
                        .unwrap()
                        .stage,
                    plotlines::STAGE_STARTED
                );
            }
            if depth == thread.sites[1] as u32 {
                let site = *state
                    .plot_sites
                    .iter()
                    .find(|site| site.kind == plotlines::PlotSiteKind::SurveyCairn)
                    .expect("cairn should be placed by its scheduled floor");
                state.px = site.x;
                state.py = site.y;
                state.trigger_plot_site();
                assert!(state.resolve_survey_cairn(b'b'));
                state.item_prompt = None;
            }
            if depth == thread.sites[2] as u32 {
                assert!(state
                    .plot_sites
                    .iter()
                    .any(|site| site.kind == plotlines::PlotSiteKind::BlankSpot));
                assert!(state
                    .monsters
                    .iter()
                    .any(|monster| monster.is_alive() && monster.name() == "The Unmapped"));
            } else {
                state.descend();
            }
        }
        tested += 1;
        if tested == 3 {
            break;
        }
    }
    assert_eq!(tested, 3);
}

#[test]
fn thread_schedules_use_normal_run_floors() {
    for seed in 0..200u64 {
        let threads = plotlines::initial_threads(seed, |depth| {
            level_kind_at_depth(seed, depth) == LevelKind::Normal
        });
        assert_eq!(threads.len(), 2);
        for thread in threads {
            for depth in thread.sites.iter().copied().filter(|&depth| depth != 0) {
                assert_eq!(
                    level_kind_at_depth(seed, depth as u32),
                    LevelKind::Normal,
                    "seed {seed} thread {} depth {depth}",
                    thread.id
                );
            }
        }
    }
}

#[test]
fn dropping_money_prompts_for_amount_and_places_gold() {
    let mut state = DungeonState::new_with_seed(15);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.money = 250;
    let turn_before = state.turn;
    tick_keys(&mut state, b"d");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Drop)));
    tick_keys(&mut state, b"$");
    assert!(state.money_drop_input.is_some());
    let (lines, _) = state.wrapped_message_page();
    assert!(lines
        .iter()
        .any(|line| line.text.contains("Drop how many coins")));
    tick_keys(&mut state, b"2");
    tick_keys(&mut state, b"5");
    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("25_")));
    tick_keys(&mut state, b"\n");
    assert_eq!(state.money, 225);
    assert_eq!(state.turn, turn_before + 1);
    assert!(state.money_drop_input.is_none());
    assert!(state.items.iter().any(|item| {
        item.kind == ItemKind::Gold
            && item.amount == 25
            && item.x == state.px
            && item.y == state.py
    }));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You drop 25 gold"), "{msg}");

    state.items.clear();
    let turn_before = state.turn;
    tick_keys(&mut state, b"d");
    tick_keys(&mut state, b"$");
    tick_keys(&mut state, b"9");
    tick_keys(&mut state, b"9");
    tick_keys(&mut state, b"9");
    tick_keys(&mut state, b"\n");
    assert_eq!(state.money, 225);
    assert_eq!(state.turn, turn_before);
    assert!(state.money_drop_input.is_some());
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("only have 225 gold"), "{msg}");
    tick_keys(&mut state, b"\x08");
    tick_keys(&mut state, b"\x08");
    tick_keys(&mut state, b"\x08");
    tick_keys(&mut state, b"9");
    tick_keys(&mut state, b"\n");
    assert_eq!(state.money, 216);
    assert_eq!(state.turn, turn_before + 1);

    let mut big = DungeonState::new_with_seed(16);
    big.money = 70_000;
    big.items.clear();
    assert!(big.drop_money(70_000));
    assert_eq!(big.money, 0);
    assert_eq!(big.items.len(), 2);
    assert_eq!(
        big.items.iter().map(|item| item.amount as u32).sum::<u32>(),
        70_000
    );
    assert!(big.items.iter().all(|item| item.kind == ItemKind::Gold));
}

#[test]
fn cast_prompt_question_mark_opens_spell_description_overlay() {
    let mut state = DungeonState::new_with_seed(358);
    state.select_class(CharacterClass::Wizard);
    state.monsters.clear();
    tick_keys(&mut state, b"c");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
    let prompt = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(prompt.contains("? help"), "{prompt}");
    tick_keys(&mut state, b"?");
    assert!(state.spell_help_open);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));

    let render = |state: &DungeonState| screen(|ctx| state.render_spell_help(ctx));
    let text = render(&state);
    assert!(text.contains("SPELLS -- Wizard level 1"), "{text}");
    assert!(text.contains("Magic Missile"), "{text}");
    assert!(text.contains("1d4 + level + INT/4 force"), "{text}");
    assert!(text.contains("Shield") && text.contains("Lv2"), "{text}");
    assert!(text.contains("(locked)"), "{text}");
    assert!(!text.contains("Fireball"), "{text}");
    assert!(text.contains("Press ? or Esc"), "{text}");

    // Closing the overlay returns to the cast prompt.
    tick_keys(&mut state, b"?");
    assert!(!state.spell_help_open);
    assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
    let prompt = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(prompt.contains("Cast which spell?"), "{prompt}");
    tick_keys(&mut state, &[0x1b]);
    assert!(state.item_prompt.is_none());
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert_eq!(msg, "Cancelled.");

    // Path abilities and cooldown-based abilities are described too.
    let mut arcanist = DungeonState::new_with_seed(359);
    arcanist.select_class(CharacterClass::Wizard);
    arcanist.level = 10;
    arcanist.select_path(ClassPath::Arcanist);
    arcanist.monsters.clear();
    tick_keys(&mut arcanist, b"c");
    arcanist.acknowledge_messages();
    tick_keys(&mut arcanist, b"?");
    assert!(arcanist.spell_help_open);
    let text = render(&arcanist);
    assert!(text.contains("SPELLS -- Arcanist level 10"), "{text}");
    assert!(text.contains("Fireball"), "{text}");
    assert!(text.contains("3d6 + level/2 fire"), "{text}");
    tick_keys(&mut arcanist, &[0x1b]);
    assert!(!arcanist.spell_help_open);
    assert!(matches!(arcanist.item_prompt, Some(ItemPrompt::CastSpell)));

    let mut berserker = DungeonState::new_with_seed(360);
    berserker.select_class(CharacterClass::Warrior);
    berserker.level = 10;
    berserker.select_path(ClassPath::Berserker);
    berserker.monsters.clear();
    tick_keys(&mut berserker, b"c");
    berserker.acknowledge_messages();
    tick_keys(&mut berserker, b"?");
    assert!(berserker.spell_help_open);
    let text = render(&berserker);
    assert!(text.contains("Rage"), "{text}");
    assert!(text.contains("cooldown"), "{text}");
}

#[test]
fn whetstone_applies_once_for_plus_two_up_to_five_without_breaking() {
    let whetstone_id = MYTH_ITEMS
        .iter()
        .position(|def| def.name == WHETSTONE_MYTH_NAME)
        .unwrap() as u16
        + 1;
    let make_state = |bonus: u8, weapon: bool| {
        let mut state = DungeonState::new_with_seed(389);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 1,
            letter: b'a',
            myth_id: whetstone_id,
        });
        if weapon {
            let mut sword = Gear::with_bonus(ItemKind::IronLongsword, bonus);
            sword.letter = b'b';
            state.equipment[GearSlot::RightHand.index()] = Some(sword);
        }
        state
    };

    let mut state = make_state(3, true);
    let turn_before = state.turn;
    tick_keys(&mut state, b"a");
    assert!(matches!(state.item_prompt, Some(ItemPrompt::Apply)));
    tick_keys(&mut state, b"a");
    assert!(state.potion_stacks.is_empty());
    assert_eq!(
        state.equipment[GearSlot::RightHand.index()].unwrap().bonus,
        5
    );
    assert!(
        state.equipment[GearSlot::RightHand.index()]
            .unwrap()
            .bonus_known
    );
    assert_eq!(state.turn, turn_before + 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Whetstone") && msg.contains("+5"), "{msg}");

    // The cap is +5: a +4 weapon rises only one point, and +5 refuses.
    let mut capped = make_state(4, true);
    assert!(capped.apply_carried_item(b'a'));
    assert_eq!(
        capped.equipment[GearSlot::RightHand.index()].unwrap().bonus,
        5
    );
    assert!(capped.potion_stacks.is_empty());

    let mut at_max = make_state(5, true);
    assert!(!at_max.apply_carried_item(b'a'));
    assert_eq!(
        at_max.equipment[GearSlot::RightHand.index()].unwrap().bonus,
        5
    );
    assert_eq!(at_max.potion_stacks.len(), 1);
    let msg = core::str::from_utf8(at_max.messages.last().unwrap()).unwrap();
    assert!(msg.contains("already enchanted to +5"), "{msg}");

    // No wielded weapon leaves the whetstone unused.
    let mut unarmed = make_state(0, false);
    assert!(!unarmed.apply_carried_item(b'a'));
    assert_eq!(unarmed.potion_stacks.len(), 1);
    let msg = core::str::from_utf8(unarmed.messages.last().unwrap()).unwrap();
    assert!(msg.contains("must wield a weapon"), "{msg}");

    // It cannot be quaffed, and examining it explains how to use it.
    let mut examined = make_state(0, false);
    assert!(!examined.quaff_potion(b'a'));
    assert_eq!(examined.potion_stacks.len(), 1);
    let msg = core::str::from_utf8(examined.messages.last().unwrap()).unwrap();
    assert!(msg.contains("apply it with a"), "{msg}");
    let text = examined.examine_item(b'a').unwrap();
    assert!(text.contains("Whetstone of Tudwal Tudglyd"), "{text}");
    assert!(text.contains("Apply it with a"), "{text}");
}

#[test]
fn item_descriptions_do_not_name_mythology_sources() {
    let banned = [
        "mythology",
        "myth",
        "myths",
        "folklore",
        "religion",
        "religions",
        "romance",
        "legend",
        "legends",
        "tradition",
        "traditions",
        "norse",
        "greek",
        "roman",
        "egypt",
        "egyptian",
        "japanese",
        "hindu",
        "irish",
        "british",
        "mesoamerica",
        "mesoamerican",
        "chinese",
        "celtic",
        "persian",
        "arabic",
        "yoruba",
        "slavic",
        "jewish",
        "christian",
        "islamic",
        "buddhist",
    ];
    for description in UNIQUE_ITEMS
        .iter()
        .map(|def| def.description)
        .chain(MYTH_ITEMS.iter().map(|def| def.description))
    {
        for word in description.split(|ch: char| !ch.is_ascii_alphabetic()) {
            let lower = word.to_ascii_lowercase();
            assert!(
                !banned.contains(&lower.as_str()),
                "item description names a mythology source: {description}"
            );
        }
    }
}

struct SaveConsole {
    keys: Vec<u8>,
    save: Option<Vec<u8>>,
    deleted: bool,
}

impl Console for SaveConsole {
    fn write_byte(&mut self, _byte: u8) {}

    fn poll_byte(&mut self) -> Option<u8> {
        if self.keys.is_empty() {
            None
        } else {
            Some(self.keys.remove(0))
        }
    }

    fn save_slot(&mut self, bytes: &[u8]) -> bool {
        self.save = Some(bytes.to_vec());
        true
    }

    fn load_slot(&mut self) -> Option<Vec<u8>> {
        self.save.clone()
    }

    fn delete_slot(&mut self) -> bool {
        self.deleted = true;
        self.save = None;
        true
    }
}

#[test]
fn saving_prompts_space_to_quit_and_startup_offers_one_shot_reload() {
    let mut state = DungeonState::new_with_seed(390);
    state.select_class(CharacterClass::Wizard);
    state.money = 77;
    state.turn = 12;
    let mut console = SaveConsole {
        keys: b"S".to_vec(),
        save: None,
        deleted: false,
    };
    {
        let mut ctx = BTerm::new(&mut console);
        assert!(matches!(state.tick(&mut ctx), TickResult::Continue));
    }
    assert!(state.save_quit_prompt);
    let saved_bytes = console.save.clone().expect("save should be stored");
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Game saved"), "{msg}");
    assert!(msg.contains("SPACE"), "{msg}");

    console.keys.push(b' ');
    {
        let mut ctx = BTerm::new(&mut console);
        assert!(matches!(state.tick(&mut ctx), TickResult::Quit));
    }

    let mut fresh = DungeonState::new_with_seed(391);
    let mut startup = SaveConsole {
        keys: Vec::new(),
        save: Some(saved_bytes.clone()),
        deleted: false,
    };
    let screen = {
        let mut ctx = BTerm::new(&mut startup);
        assert!(matches!(fresh.tick(&mut ctx), TickResult::Continue));
        ctx.screen_text()
    };
    assert!(screen.contains("Reload the saved game?"), "{screen}");
    assert!(fresh.choosing_class);
    assert!(startup.save.is_some());

    startup.keys.push(b'n');
    {
        let mut ctx = BTerm::new(&mut startup);
        assert!(matches!(fresh.tick(&mut ctx), TickResult::Continue));
    }
    assert!(startup.save.is_some());
    assert!(fresh.choosing_class);

    let mut loaded = DungeonState::new_with_seed(392);
    let mut accept = SaveConsole {
        keys: b"y".to_vec(),
        save: Some(saved_bytes),
        deleted: false,
    };
    {
        let mut ctx = BTerm::new(&mut accept);
        assert!(matches!(loaded.tick(&mut ctx), TickResult::Continue));
    }
    assert_eq!(loaded.class, CharacterClass::Wizard);
    assert_eq!(loaded.money, 77);
    assert_eq!(loaded.turn, 12);
    assert!(!loaded.choosing_class);
    assert!(accept.deleted);
    assert!(accept.save.is_none());
    let msg = core::str::from_utf8(loaded.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Game loaded") && msg.contains("deleted"), "{msg}");

    accept.keys.clear();
    {
        let mut ctx = BTerm::new(&mut accept);
        assert!(matches!(loaded.tick(&mut ctx), TickResult::Continue));
    }
    assert!(loaded.startup_save_checked);
    assert!(loaded.startup_reload_prompt.is_none());
}

#[test]
fn identify_prompt_whitens_unidentified_and_grays_identified_items() {
    let mut state = DungeonState::new_with_seed(288);
    state.select_class(CharacterClass::Warrior);
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.money = 50;
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantArmor,
        count: 1,
        letter: b'c',
    });
    state.mark_scroll_identified(ItemKind::ScrollEnchantArmor);
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 1,
        letter: b'd',
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 1,
        letter: b'e',
        myth_id: 0,
    });
    let mut hidden_weapon = Gear::with_bonus(ItemKind::IronLongsword, 2);
    hidden_weapon.bonus_known = false;
    hidden_weapon.letter = b'f';
    state.inventory.push(hidden_weapon);
    let mut known_weapon = Gear::with_bonus(ItemKind::IronLongsword, 2);
    known_weapon.letter = b'g';
    state.inventory.push(known_weapon);
    let mut hidden_armor = Gear::with_bonus(ItemKind::LeatherArmor, 1);
    hidden_armor.bonus_known = false;
    hidden_armor.letter = b'h';
    state.equipment[GearSlot::Armor.index()] = Some(hidden_armor);
    let mut known_shield = Gear::with_bonus(ItemKind::SteelShield, 1);
    known_shield.letter = b'i';
    state.equipment[GearSlot::LeftHand.index()] = Some(known_shield);
    state.options.inventory_open = true;
    state.item_prompt = Some(ItemPrompt::IdentifyTarget);

    let text = screen(|ctx| state.render_side_panel(ctx));
    assert!(text.contains("\x1b[90m$ - 50 gold"), "{text}");
    assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
    assert!(text.contains("\x1b[90mc - "), "{text}");
    assert!(text.contains("d - ") && !text.contains("\x1b[90md - "), "{text}");
    assert!(text.contains("\x1b[90me - food ration"), "{text}");
    assert!(text.contains("f - iron longsword"), "{text}");
    assert!(!text.contains("\x1b[90mf - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mg - iron longsword +2"), "{text}");
    assert!(text.contains("h - Armor: leather armor"), "{text}");
    assert!(!text.contains("\x1b[90mh - Armor: leather armor"), "{text}");
    assert!(text.contains("\x1b[90mi - LH: steel shield +1"), "{text}");
}


#[test]
fn traps_generate_are_discovered_by_search_and_can_trigger() {
    let mut generated_traps = 0usize;
    for seed in 0..40u64 {
        let generated = DungeonState::new_with_seed(seed);
        generated_traps += generated
            .tiles
            .iter()
            .filter(|tile| trap_from_tile(**tile).is_some())
            .count();
    }
    assert!(generated_traps > 20, "expected generated traps, got {generated_traps}");

    let mut search = DungeonState::new_with_seed(23);
    search.select_class(CharacterClass::Warrior);
    search.monsters.clear();
    search.items.clear();
    search.hidden_items.clear();
    search.chests.clear();
    search.tiles = vec![TILE_ROOM; W * H];
    search.lit = vec![true; W * H];
    search.explored = vec![true; W * H];
    search.px = 10;
    search.py = 10;
    search.tiles[10 * W + 11] = trap_tile(TrapKind::Spike, true);
    tick_keys(&mut search, b"s");
    assert!(matches!(
        trap_from_tile(search.tiles[10 * W + 11]),
        Some((TrapKind::Spike, false))
    ));
    let msg = core::str::from_utf8(search.messages.last().unwrap()).unwrap();
    assert!(msg.contains("hidden trap"), "{msg}");

    let mut disarmed = false;
    for seed in 0..1000u64 {
        search.rng = GameRng::new(seed);
        search.perform_search(false);
        if search.tiles[10 * W + 11] == TILE_ROOM {
            disarmed = true;
            break;
        }
    }
    assert!(disarmed, "a revealed adjacent trap should eventually be disarmed");

    let mut victim = DungeonState::new_with_seed(24);
    victim.select_class(CharacterClass::Warrior);
    victim.monsters.clear();
    victim.tiles = vec![TILE_ROOM; W * H];
    victim.lit = vec![true; W * H];
    victim.px = 10;
    victim.py = 10;
    victim.hit_points = victim.max_hp();
    victim.tiles[10 * W + 11] = trap_tile(TrapKind::Spike, true);
    let hp_before = victim.hit_points;
    victim.player_move(1, 0);
    assert!(victim.hit_points < hp_before);
    assert_eq!(victim.tiles[10 * W + 11], TILE_ROOM);
    let msg = core::str::from_utf8(victim.messages.last().unwrap()).unwrap();
    assert!(msg.contains("trap"), "{msg}");
}

#[test]
fn status_effects_and_resistances_work() {
    let mut state = DungeonState::new_with_seed(25);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.turn = 0;

    let normal_visible = state.compute_visibility().iter().filter(|v| **v).count();
    state.blinded_turns = 2;
    let blinded_visible = state.compute_visibility().iter().filter(|v| **v).count();
    assert!(blinded_visible < normal_visible);
    assert!(blinded_visible <= 9);

    state.confused_turns = 2;
    state.stunned_turns = 1;
    state.end_turn();
    assert_eq!(state.confused_turns, 1);
    assert_eq!(state.blinded_turns, 1);
    assert_eq!(state.stunned_turns, 0);
    state.end_turn();
    assert_eq!(state.confused_turns, 0);
    assert_eq!(state.blinded_turns, 0);

    state.confused_turns = 1;
    let mut chosen = None;
    for seed in 0..100u64 {
        let mut rng = GameRng::new(seed);
        let direction = (rng.next_u32() as usize) % 8;
        if direction != 1 {
            chosen = Some(seed);
            break;
        }
    }
    state.rng = GameRng::new(chosen.unwrap());
    state.px = 10;
    state.py = 10;
    state.player_move(1, 0);
    assert_ne!((state.px, state.py), (11, 10));

    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::RunicArmor));
    assert_ne!(state.resistance_mask() & RESIST_FIRE, 0);
    assert_ne!(state.resistance_mask() & RESIST_COLD, 0);
    assert_ne!(state.resistance_mask() & RESIST_MAGIC, 0);
    let (fire_damage, _, _) = state.mitigate_incoming(10, DamageType::Fire);
    assert!(fire_damage <= 5, "fire resistance should halve damage, got {fire_damage}");
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::Robes));
    assert_ne!(state.resistance_mask() & RESIST_MAGIC, 0);
    assert_eq!(state.resistance_mask() & RESIST_FIRE, 0);
}

#[test]
fn prayer_offers_a_deterministic_valid_boon_draft() {
    let mut first = DungeonState::new_with_seed(28);
    first.god = God::Dawnmother;
    first.monsters.clear();
    first.pray_cooldown = 0;
    first.rng = GameRng::new(777);
    assert!(first.pray());
    let draft = first.boon_choice.clone().expect("boon draft");
    assert!(!draft.offered.is_empty() && draft.offered.len() <= 3);
    for (index, id) in draft.offered.iter().enumerate() {
        let def = boon_def(*id).expect("valid boon");
        assert_eq!(def.god, God::Dawnmother);
        assert!(!draft.offered[..index].contains(id));
        assert!(def.max_rank > 0);
    }
    // The epic boon requires both of its prerequisites.
    assert!(!draft.offered.contains(&5));

    let mut second = DungeonState::new_with_seed(28);
    second.god = God::Dawnmother;
    second.monsters.clear();
    second.pray_cooldown = 0;
    second.rng = GameRng::new(777);
    assert!(second.pray());
    assert_eq!(second.boon_choice, Some(draft));

    // Declining spends the prayer and cooldown but leaves ranks unchanged.
    let cooldown = first.pray_cooldown;
    first.skip_boon_draft();
    assert!(first.boon_choice.is_none());
    assert_eq!(first.pray_cooldown, cooldown);
    assert!(first.boon_ranks.iter().all(|rank| *rank == 0));
    assert!(!first.pray());
}

#[test]
fn boon_choices_apply_effects_and_no_gifts_ends_drafting() {
    let mut state = DungeonState::new_with_seed(29);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.god = God::Dawnmother;
    state.pray_cooldown = 0;
    state.rng = GameRng::new(1234);
    assert!(state.pray());
    let draft = state.boon_choice.clone().expect("draft");
    // Force a known option to test selection and immediate effect.
    state.boon_choice = Some(BoonDraft { offered: vec![0, 2, 4] });
    let hp_before = state.max_hp();
    let ac_before = state.armor_class();
    assert!(state.choose_boon_slot(0)); // Sunlit Vigor
    assert_eq!(state.boon_rank(0), 1);
    assert_eq!(state.max_hp(), hp_before + state.level as i32);
    state.boon_choice = Some(BoonDraft { offered: vec![0, 2, 4] });
    assert!(state.choose_boon_slot(1)); // Morning Ward
    assert_eq!(state.armor_class(), ac_before + 1);
    assert!(state.boon_rank(2) == 1);
    // Rank cap is enforced.
    state.boon_choice = Some(BoonDraft { offered: vec![0] });
    assert!(state.choose_boon_slot(0));
    state.boon_choice = Some(BoonDraft { offered: vec![0] });
    assert!(!state.choose_boon_slot(0));
    // Synergy becomes available once prerequisites are held.
    state.boon_choice = Some(BoonDraft { offered: vec![5] });
    assert!(state.choose_boon_slot(0));
    assert_eq!(state.boon_rank(5), 1);
    assert!(state.boon_save_depth == 0);
    state.hit_points = 1;
    state.apply_damage(50);
    assert_eq!(state.hit_points, 1);
    assert_eq!(state.boon_save_depth, state.depth);

    // With every boon maxed there is no draft and a clear message.
    let mut exhausted = DungeonState::new_with_seed(30);
    exhausted.god = God::Dawnmother;
    exhausted.monsters.clear();
    for def in BOONS.iter().filter(|def| def.god == God::Dawnmother) {
        exhausted.boon_ranks[def.id as usize] = def.max_rank;
    }
    exhausted.pray_cooldown = 0;
    assert!(exhausted.pray());
    assert!(exhausted.boon_choice.is_none());
    let msg = core::str::from_utf8(exhausted.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no more gifts"), "{msg}");
    assert!(!draft.offered.is_empty());
}

#[test]
fn boons_modify_cooldown_healing_and_duskfather_ranged_damage() {
    let make = || {
        let mut state = DungeonState::new_with_seed(31);
        state.select_class(CharacterClass::Wizard);
        state.monsters.clear();
        state.god = God::Duskfather;
        state.wisdom = 10;
        state
    };
    let mut plain = make();
    plain.rng = GameRng::new(99);
    let normal_cooldown = plain.roll_pray_cooldown();
    let mut patient = make();
    patient.boon_ranks[9] = 2; // Night's Patience rank 2
    patient.rng = GameRng::new(99);
    let reduced_cooldown = patient.roll_pray_cooldown();
    assert!(reduced_cooldown < normal_cooldown);
    assert_eq!(reduced_cooldown, normal_cooldown * 80 / 100);

    let mut healer = make();
    healer.hit_points = 1;
    healer.boon_ranks[1] = 2; // Warm Ember rank 2
    let healed = healer.heal_player(10);
    assert_eq!(healed, 12);
    assert_eq!(healer.hit_points, 13);
}

#[test]
fn patron_blessed_and_cursed_gear_affects_standing() {
    let mut state = DungeonState::new_with_seed(29);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.god = God::Dawnmother;
    state.god_standing = 0;
    state.turn = 0;

    let mut sword = Gear::with_bonus(ItemKind::IronLongsword, 1);
    sword.blessing = Blessing::Blessed(God::Dawnmother);
    sword.letter = b'a';
    state.equipment = [None; SLOT_COUNT];
    state.equipment[GearSlot::RightHand.index()] = Some(sword);
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, 1);

    assert_eq!(
        God::Dawnmother.relation_to(God::Duskfather),
        GodRelation::Enemy
    );
    assert_eq!(
        God::Duskfather.relation_to(God::Dawnmother),
        GodRelation::Enemy
    );
    assert_eq!(God::Odin.relation_to(God::Brigid), GodRelation::Friend);
    assert_eq!(God::Ra.relation_to(God::Amaterasu), GodRelation::Family);
    assert_eq!(God::Dawnmother.relation_to(God::Ra), GodRelation::Neutral);

    // A weapon blessed by an enemy of the patron offends the patron just as a
    // weapon cursed by the patron does.
    state.god = God::Duskfather;
    state.god_standing = 0;
    state.turn = 0;
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, -1);

    // A blessing from a neutral god has no effect.
    let mut neutral = Gear::with_bonus(ItemKind::IronLongsword, 1);
    neutral.blessing = Blessing::Blessed(God::Odin);
    neutral.letter = b'a';
    state.equipment[GearSlot::RightHand.index()] = Some(neutral);
    state.god = God::Duskfather;
    state.god_standing = 0;
    state.turn = 0;
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, 0);

    // Friends and family are treated like the patron's own blessing.
    let mut friend = Gear::with_bonus(ItemKind::IronLongsword, 1);
    friend.blessing = Blessing::Blessed(God::Brigid);
    friend.letter = b'a';
    state.equipment[GearSlot::RightHand.index()] = Some(friend);
    state.god = God::Odin;
    state.god_standing = 0;
    state.turn = 0;
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, 1);

    let mut family = Gear::with_bonus(ItemKind::IronLongsword, 1);
    family.blessing = Blessing::Blessed(God::Amaterasu);
    family.letter = b'a';
    state.equipment[GearSlot::RightHand.index()] = Some(family);
    state.god = God::Ra;
    state.god_standing = 0;
    state.turn = 0;
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, 1);

    // A curse from the patron angers them.
    state.god = God::Dawnmother;
    state.god_standing = 0;
    state.turn = 0;
    let mut cursed = Gear::with_bonus(ItemKind::IronLongsword, 1);
    cursed.blessing = Blessing::Cursed(God::Dawnmother);
    cursed.letter = b'a';
    state.equipment[GearSlot::RightHand.index()] = Some(cursed);
    for _ in 0..10 {
        state.end_turn();
    }
    assert_eq!(state.god_standing, -1);
    assert!(state
        .conduct_lines()
        .iter()
        .any(|line| line.contains("Patron: Dawnmother  Standing: -1")));
}

#[test]
fn item_blessings_affect_gear_and_are_revealed_by_identification() {
    let mut saw_blessed = false;
    let mut saw_cursed = false;
    for seed in 0..300u64 {
        let state = DungeonState::new_with_seed(seed);
        for item in state.items.iter().chain(state.hidden_items.iter()).chain(state.chests.iter().flat_map(|chest| chest.contents.iter())) {
            if item.kind.is_identifiable_gear() {
                if matches!(item.blessing, Blessing::Blessed(_)) {
                    saw_blessed = true;
                }
                if matches!(item.blessing, Blessing::Cursed(_)) {
                    saw_cursed = true;
                }
            }
        }
        if saw_blessed && saw_cursed {
            break;
        }
    }
    assert!(saw_blessed && saw_cursed, "expected both blessed and cursed loot");

    let mut state = DungeonState::new_with_seed(26);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.px = 10;
    state.py = 10;
    state.tiles = vec![TILE_ROOM; W * H];

    let mut blessed_sword = Gear::with_bonus(ItemKind::IronLongsword, 1);
    blessed_sword.bonus_known = false;
    blessed_sword.blessing = Blessing::Blessed(God::Dawnmother);
    blessed_sword.letter = b'a';
    let mut cursed_armor = Gear::with_bonus(ItemKind::LeatherArmor, 2);
    cursed_armor.bonus_known = false;
    cursed_armor.blessing = Blessing::Cursed(God::Duskfather);
    cursed_armor.letter = b'b';
    state.inventory.push(blessed_sword);
    state.inventory.push(cursed_armor);

    assert!(!state.inventory[0].name().contains("blessed"));
    assert!(state.examine_item(b'a').unwrap().contains("not been identified"));
    assert!(state.identify_item(b'a'));
    assert!(state.inventory[0].name().contains("blessed by Dawnmother"), "{}", state.inventory[0].name());
    let blessed_text = state.examine_item(b'a').unwrap();
    assert!(blessed_text.contains("blessed by Dawnmother"), "{blessed_text}");
    assert!(blessed_text.contains("+2 damage against undead"), "{blessed_text}");
    assert!(state.identify_item(b'b'));
    assert!(state.inventory[1].name().contains("cursed by Duskfather"), "{}", state.inventory[1].name());
    assert!(state.examine_item(b'b').unwrap().contains("It is cursed by Duskfather."));
    assert_eq!(state.inventory[0].to_hit_bonus(), 2);
    assert_eq!(state.inventory[1].ac_bonus(), 1);

    assert!(state.equip_carried(0));
    assert_eq!(
        state.equipment[GearSlot::RightHand.index()].unwrap().to_hit_bonus(),
        2
    );
    assert!(state.equip_carried(0));
    assert_eq!(
        state.equipment[GearSlot::Armor.index()].unwrap().ac_bonus(),
        1
    );
    assert!(!state.unequip_slot(GearSlot::Armor.index()));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("clings tightly"), "{msg}");
    assert!(state.equipment[GearSlot::Armor.index()].is_some());
}

#[test]
fn monsters_cast_special_abilities_on_cooldown() {
    let mut state = DungeonState::new_with_seed(27);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.hit_points = state.max_hp();
    state.monsters.push(Monster {
        x: 14,
        y: 10,
        hp: 30,
        max_hp: 30,
        attack: 6,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Lich,
    });
    let hp_before = state.hit_points;
    state.monster_turn(0);
    assert_eq!(state.hit_points, hp_before);
    assert_eq!(state.monsters[0].intent, MonsterSpell::NecroticBolt.id() + 1);
    assert_eq!(state.monsters[0].windup, 2);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("gathering power for necrotic bolt"), "{msg}");
    state.monster_turn(0);
    assert_eq!(state.hit_points, hp_before);
    assert_eq!(state.monsters[0].windup, 1);
    state.monster_turn(0);
    assert!(state.hit_points < hp_before);
    assert_eq!(state.monsters[0].ability_cooldown, 3);
    assert_eq!(state.monsters[0].intent, 0);
    assert_eq!(state.monsters[0].windup, 0);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("necrotic energy"), "{msg}");

    state.monsters.clear();
    state.blinded_turns = 0;
    state.hit_points = state.max_hp();
    state.equipment = [None; SLOT_COUNT];
    state.monsters.push(Monster {
        x: 13,
        y: 10,
        hp: 22,
        max_hp: 22,
        attack: 4,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Sphinx,
    });
    state.monster_turn(0);
    assert_eq!(state.blinded_turns, 0);
    assert_eq!(state.monsters[0].windup, 2);
    let look = DungeonState::monster_look_text(&state.monsters[0]);
    assert!(
        look.contains("gathering power for confounding riddle (casts in 2 turn(s))"),
        "{look}"
    );
    state.monster_turn(0);
    assert_eq!(state.blinded_turns, 0);
    assert_eq!(state.monsters[0].windup, 1);
    state.monster_turn(0);
    assert_eq!(state.blinded_turns, 4);
    assert_eq!(state.monsters[0].ability_cooldown, 4);
    state.monster_turn(0);
    assert_eq!(state.blinded_turns, 4);
    assert_eq!(state.monsters[0].ability_cooldown, 3);

    state.monsters[0].x = 13;
    state.monsters[0].y = 10;
    state.monsters[0].ability_cooldown = 0;
    state.blinded_turns = 0;
    state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::Robes));
    state.monster_turn(0);
    state.monster_turn(0);
    state.monster_turn(0);
    assert_eq!(state.blinded_turns, 0);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("wards it off"), "{msg}");
}

#[test]
fn monster_windup_pauses_out_of_range_or_los_and_sleep_cancels_it() {
    let mut state = DungeonState::new_with_seed(28);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.hit_points = state.max_hp();
    state.monsters.push(Monster {
        x: 14,
        y: 10,
        hp: 30,
        max_hp: 30,
        attack: 6,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Lich,
    });
    state.monster_turn(0);
    assert_eq!(state.monsters[0].windup, 2);
    let hp_before = state.hit_points;
    // Out of spell range: the windup pauses and does not cast.
    state.px = 40;
    state.monster_turn(0);
    assert_eq!(state.monsters[0].windup, 2);
    assert_eq!(state.hit_points, hp_before);
    // Range returns, but a wall blocks line of sight: still paused.
    state.px = 10;
    state.tiles[10 * W + 12] = TILE_WALL;
    state.monster_turn(0);
    assert_eq!(state.monsters[0].windup, 2);
    assert_eq!(state.hit_points, hp_before);
    // Sleep clears the armed spell.
    state.tiles[10 * W + 12] = TILE_ROOM;
    state.monsters[0].sleep_turns = 1;
    state.monster_turn(0);
    assert_eq!(state.monsters[0].sleep_turns, 0);
    assert_eq!(state.monsters[0].intent, 0);
    assert_eq!(state.monsters[0].windup, 0);
}

#[test]
fn descending_and_ascending_preserve_level_state() {
    let mut state = DungeonState::new_with_seed(28);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.explored = vec![true; W * H];
    state.px = 11;
    state.py = 10;
    state.tiles[10 * W + 11] = TILE_STAIRS;
    let original_tiles = state.tiles.clone();
    let original_turn = state.turn;

    state.try_descend();
    assert_eq!(state.depth, 2);
    let up = state.up_stairs_pos().expect("new level needs up stairs");
    assert_eq!((state.px, state.py), up);
    assert_eq!(state.tiles[up.1 * W + up.0], TILE_STAIRS_UP);
    state.tiles[7 * W + 7] = TILE_BONES;
    assert_eq!(state.levels.len(), 1);
    assert_eq!(state.levels[0].as_ref().unwrap().tiles, original_tiles);

    state.try_ascend();
    assert_eq!(state.depth, 1);
    assert_eq!(state.tiles, original_tiles);
    assert_eq!((state.px, state.py), (11, 10));
    assert_eq!(state.turn, original_turn);

    state.try_descend();
    assert_eq!(state.depth, 2);
    assert_eq!(state.tiles[7 * W + 7], TILE_BONES);
    assert_eq!((state.px, state.py), up);

    state.try_ascend();
    assert_eq!(state.depth, 1);
    assert_eq!(state.up_stairs_pos(), None);
    state.try_ascend();
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no stairs leading up"), "{msg}");
}

#[test]
fn shops_spawn_trade_and_preserve_stock() {
    let mut generated_shops = 0usize;
    for seed in 0..80u64 {
        generated_shops += DungeonState::new_with_seed(seed).shops.len();
    }
    assert!(generated_shops > 5, "expected dungeon shops, got {generated_shops}");

    let mut state = DungeonState::new_with_seed(29);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.tiles[10 * W + 11] = TILE_SHOPKEEPER;
    let sword = Item {
        x: 0,
        y: 0,
        kind: ItemKind::IronLongsword,
        amount: 0,
        bonus: 0,
        unique: 0,
        myth_id: 0,
        bonus_known: true,
        blessing: Blessing::Uncursed,
    };
    state.shops.push(Shop {
        x: 11,
        y: 10,
        kind: ShopKind::Merchant,
        stock: vec![sword],
    });
    state.money = 100;
    state.open_shop();
    assert_eq!(state.shop_at, Some(0));
    assert_eq!(state.item_prompt, Some(ItemPrompt::ShopMenu));
    let price = DungeonState::item_value(&sword);
    assert!(price > 0 && price <= 100, "price {price}");
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.money, 100 - price);
    assert!(state.shops[0].stock.is_empty());
    assert_eq!(state.inventory.len(), 1);
    assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You buy"), "{msg}");

    state.handle_item_prompt(GameKey::Char(b's'));
    assert_eq!(state.item_prompt, Some(ItemPrompt::ShopSell));
    let letter = state.inventory[0].letter;
    state.handle_item_prompt(GameKey::Char(letter));
    assert_eq!(state.inventory.len(), 0);
    assert_eq!(state.shops[0].stock.len(), 1);
    let sell_price = (price / 2).max(1);
    assert_eq!(state.money, 100 - price + sell_price);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You sell"), "{msg}");

    state.money = 0;
    state.handle_item_prompt(GameKey::Char(0x1b));
    assert_eq!(state.shop_at, None);
    state.open_shop();
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.shops[0].stock.len(), 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("cannot afford"), "{msg}");
}

#[test]
fn alignment_piety_and_conducts_track_player_actions() {
    let mut state = DungeonState::new_with_seed(30);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    assert_eq!(state.alignment, Alignment::Neutral);
    assert_eq!(state.piety, 25);
    assert_eq!(state.conducts_broken, 0);
    assert!(state.format_hud().contains("Neutral P25"));

    state.items.push(Item {
        x: state.px,
        y: state.py,
        kind: ItemKind::Gold,
        amount: 5,
        bonus: 0,
        unique: 0,
        myth_id: 0,
        bonus_known: false,
        blessing: Blessing::Uncursed,
    });
    assert!(state.pick_item_at_player());
    assert_ne!(state.conducts_broken & CONDUCT_POVERTY, 0);

    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodMeat,
        count: 1,
        letter: b'z',
        myth_id: 0,
    });
    assert!(state.eat_food(b'z'));
    assert_ne!(state.conducts_broken & CONDUCT_VEGETARIAN, 0);

    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollEnchantArmor,
        count: 1,
        letter: b'y',
    });
    let _ = state.read_scroll(b'y');
    assert_ne!(state.conducts_broken & CONDUCT_ILLITERATE, 0);

    state.handle_monster_death(10, 10, MonsterKind::Rat, "rat");
    assert_ne!(state.conducts_broken & CONDUCT_PACIFIST, 0);

    state.god = God::Dawnmother;
    state.pray_cooldown = 0;
    state.hit_points = 1;
    state.poisoned_turns = 0;
    state.diseased = false;
    state.satiety = MAX_SATIETY;
    assert!(state.pray());
    assert_ne!(state.conducts_broken & CONDUCT_ATHEIST, 0);
    assert_eq!(state.alignment, Alignment::Lawful);
    assert!(state.piety > 25);

    let piety_before = state.piety;
    state.pray_cooldown = 10;
    assert!(!state.pray());
    assert!(state.piety < piety_before);

    state.god = God::Duskfather;
    state.alignment = Alignment::Chaotic;
    state.piety = 60;
    state.pray_cooldown = 0;
    state.shield_turns = 0;
    state.bless_turns = 0;
    assert!(state.pray());
    assert!(state.shield_turns >= 7, "shield {}", state.shield_turns);
    assert!(state.bless_turns >= 7);

    let lines = state.conduct_lines();
    assert!(lines.iter().any(|line| line.contains("poverty - broken")));
    assert!(lines.iter().any(|line| line.contains("Alignment: Chaotic")));
}

#[test]
fn companions_can_be_recruited_follow_across_levels_and_factions_skirmish() {
    let mut success_seed = None;
    let mut fail_seed = None;
    for seed in 0..1000u64 {
        let mut rng = GameRng::new(seed);
        let roll = rng.next_u32() % 100;
        if roll < 50 && success_seed.is_none() {
            success_seed = Some(seed);
        } else if roll >= 87 && fail_seed.is_none() {
            fail_seed = Some(seed);
        }
        if success_seed.is_some() && fail_seed.is_some() {
            break;
        }
    }
    let success_seed = success_seed.unwrap();
    let fail_seed = fail_seed.unwrap();

    let wolf = |x: usize, y: usize| Monster {
        x,
        y,
        hp: 12,
        max_hp: 12,
        attack: 3,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Wolf,
    };

    let mut state = DungeonState::new_with_seed(31);
    state.select_class(CharacterClass::Ranger);
    state.monsters.clear();
    state.items.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.lit = vec![true; W * H];
    state.px = 10;
    state.py = 10;
    state.charisma = 15;
    state.level = 1;
    state.monsters.push(wolf(11, 10));
    state.rng = GameRng::new(fail_seed);
    assert!(!state.try_recruit_companion());
    assert!(!state.monsters[0].friendly);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("refuses"), "{msg}");

    state.rng = GameRng::new(success_seed);
    assert!(state.try_recruit_companion());
    assert!(state.monsters[0].friendly);
    assert_eq!(state.monsters[0].faction(), Faction::Player);
    assert_eq!(state.monsters[0].kind.faction(), Faction::Beast);
    assert!(state.companion_report()[0].contains("wolf"));

    state.tiles[10 * W + 11] = TILE_STAIRS;
    state.px = 11;
    state.py = 10;
    state.descend();
    assert_eq!(state.depth, 2);
    assert_eq!(
        state.monsters.iter().filter(|m| m.friendly && m.kind == MonsterKind::Wolf).count(),
        1
    );
    assert!(
        state.levels[0]
            .as_ref()
            .unwrap()
            .monsters
            .iter()
            .all(|m| !m.friendly),
        "companions should travel with the player, not remain in the old level"
    );
    state.ascend();
    assert_eq!(state.depth, 1);
    assert_eq!(
        state.monsters.iter().filter(|m| m.friendly && m.kind == MonsterKind::Wolf).count(),
        1
    );

    state.monsters.clear();
    state.px = 10;
    state.py = 10;
    state.monsters.push(Monster {
        x: 12,
        y: 10,
        hp: 10,
        max_hp: 10,
        attack: 6,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Rat,
    });
    state.monsters.push(Monster {
        x: 13,
        y: 10,
        hp: 14,
        max_hp: 14,
        attack: 3,
        energy: 0,
        ability_cooldown: 0, intent: 0, windup: 0,
        sleep_turns: 0,
        curse_turns: 0,
        friendly: false, awareness: 2, last_noise: None,
        name_id: 0,
        legend_id: 0,
        kind: MonsterKind::Skeleton,
    });
    let skeleton_hp = state.monsters[1].hp;
    state.monster_turn(0);
    assert!(state.monsters[1].hp < skeleton_hp);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("attacks the skeleton"), "{msg}");
    assert!(DungeonState::monster_look_text(&state.monsters[1]).contains("undead faction"));
}

#[test]
fn skills_train_with_level_points_and_improve_combat() {
    let mut state = DungeonState::new_with_seed(32);
    state.select_class(CharacterClass::Wizard);
    state.monsters.clear();
    state.items.clear();
    state.skills = [0; 4];
    state.skill_points = 0;
    let base_mana = state.max_mana();
    let base_ac = state.armor_class();
    state.gain_xp(20);
    assert_eq!(state.level, 2);
    assert_eq!(state.skill_points, 1);
    state.handle_item_prompt(GameKey::Char(b'm'));
    assert_eq!(state.skills[Skill::Melee.index()], 0);
    state.item_prompt = Some(ItemPrompt::Train);
    state.handle_item_prompt(GameKey::Char(b'm'));
    assert_eq!(state.skills[Skill::Melee.index()], 1);
    assert_eq!(state.skill_points, 0);
    assert!(!state.train_skill(Skill::Melee));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("no skill points"), "{msg}");

    state.skill_points = 20;
    assert!(state.train_skill(Skill::Armor));
    assert_eq!(state.armor_class(), base_ac + 1);
    assert!(state.train_skill(Skill::Arcana));
    assert!(state.train_skill(Skill::Arcana));
    assert_eq!(state.max_mana(), base_mana + 4 + 4);
    for _ in 0..6 {
        let _ = state.train_skill(Skill::Ranged);
    }
    assert_eq!(state.skills[Skill::Ranged.index()], 5);
    assert!(!state.train_skill(Skill::Ranged));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("mastered"), "{msg}");

    let weapon = Some(Gear::new(ItemKind::IronLongsword));
    let parts = state.weapon_damage_parts(weapon, false);
    let resolved = state.roll_weapon_damage(weapon, false);
    assert_eq!(
        resolved.total,
        parts.total_for(resolved.roll) + state.skill_rank(Skill::Melee)
    );
    let lines = state.skill_lines();
    assert!(lines.iter().any(|line| line.contains("Melee [m]: rank 1")));
    assert!(lines.iter().any(|line| line.contains("Unspent skill points")));
}

#[test]
fn death_cause_codes_and_hall_of_legends_overlay_render() {
    assert_eq!(death_cause_code("You starve to death."), DEATH_CAUSE_STARVATION);
    assert_eq!(death_cause_code("The poison kills you."), DEATH_CAUSE_POISON);
    assert_eq!(death_cause_code("A spike trap stabs you."), DEATH_CAUSE_TRAP);
    assert_eq!(
        death_cause_code("A dragon breathes fire at you!"),
        DEATH_CAUSE_MONSTER_SPELL
    );
    assert_eq!(
        death_cause_code("The ogre attacks you."),
        DEATH_CAUSE_MONSTER_MELEE
    );
    assert_eq!(death_cause_code("Something strange happens."), DEATH_CAUSE_OTHER);

    let mut state = DungeonState::new_with_seed(36);
    state.select_class(CharacterClass::Rogue);
    state.depth = 4;
    state.deepest_depth = 6;
    state.level = 5;
    state.money = 77;
    state.options.run_history.push(RunRecord {
        class: CharacterClass::Rogue,
        path: Some(ClassPath::Assassin),
        level: 5,
        depth: 4,
        turns: 321,
        gold: 77,
        cause: DEATH_CAUSE_TRAP,
        seed: state.seed,
    });
    let text = screen(|ctx| state.render_history(ctx));
    assert!(text.contains("HALL OF LEGENDS"), "{text}");
    assert!(text.contains("Rogue - Assassin"), "{text}");
    assert!(text.contains("Cause: trap"), "{text}");
    assert!(text.contains("321"), "{text}");
    let options = screen(|ctx| state.render_side_panel(ctx)); // not open; keep helper compiled
    let _ = options;
    state.options.menu_open = true;
    let text = screen(|ctx| state.render_side_panel(ctx));
    assert!(text.contains("R Hall of Legends (1 run)"), "{text}");
}

#[test]
fn death_recap_bones_and_scoreboard_are_recorded_and_loaded() {
    #[derive(Default)]
    struct StorageConsole {
        bones: Option<Vec<u8>>,
        scores: Option<Vec<u8>>,
        options: Option<Vec<u8>>,
    }
    impl Console for StorageConsole {
        fn write_byte(&mut self, _byte: u8) {}
        fn poll_byte(&mut self) -> Option<u8> {
            None
        }
        fn save_bones(&mut self, bytes: &[u8]) -> bool {
            self.bones = Some(bytes.to_vec());
            true
        }
        fn load_bones(&mut self) -> Option<Vec<u8>> {
            self.bones.clone()
        }
        fn save_scores(&mut self, bytes: &[u8]) -> bool {
            self.scores = Some(bytes.to_vec());
            true
        }
        fn load_scores(&mut self) -> Option<Vec<u8>> {
            self.scores.clone()
        }
        fn save_options(&mut self, bytes: &[u8]) -> bool {
            self.options = Some(bytes.to_vec());
            true
        }
        fn load_options(&mut self) -> Option<Vec<u8>> {
            self.options.clone()
        }
    }

    let mut console = StorageConsole::default();
    let mut state = DungeonState::new_with_seed(33);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.depth = 2;
    state.deepest_depth = 3;
    state.level = 3;
    state.money = 25;
    state.xp = 50;
    state.alignment = Alignment::Lawful;
    state.piety = 60;
    state.conducts_broken = CONDUCT_VEGETARIAN;
    for index in 0..15 {
        state.record_recap(alloc::format!("moment {}", index));
    }
    state.hit_points = 0;
    state.set_message("A dragon breathes fire at you for 9 damage!");
    state.set_message("You die in the dungeon.");
    state.record_death_and_store(&mut console);
    let recap = state.death_recap.clone().expect("death recap");
    assert_eq!(recap.depth, 2);
    assert_eq!(recap.score, state.current_score());
    assert!(recap.killer.contains("dragon"));
    assert_eq!(recap.conducts_intact, 4);
    assert_eq!(state.scoreboard.len(), 1);
    assert_eq!(state.scoreboard[0].score, recap.score);
    assert_eq!(state.recap_log.len(), 12);
    assert_eq!(state.options.run_history.count, 1);
    let record = state.options.run_history.records()[0];
    assert_eq!(record.class, CharacterClass::Warrior);
    assert_eq!(record.path, None);
    assert_eq!(record.level, 3);
    assert_eq!(record.depth, 2);
    assert_eq!(record.gold, 25);
    assert_eq!(record.cause, DEATH_CAUSE_MONSTER_SPELL);
    assert_eq!(record.seed, state.seed);
    let mut decoded_options = DisplayOptions::default();
    assert!(crate::save::decode_options(
        console.options.as_ref().unwrap(),
        &mut decoded_options
    ));
    assert_eq!(decoded_options.run_history.count, 1);
    assert_eq!(decoded_options.run_history.records()[0], record);

    let bones = crate::save::decode_bones(console.bones.as_ref().unwrap()).unwrap();
    assert_eq!(bones.depth, 2);
    assert_eq!(bones.class, CharacterClass::Warrior);
    assert_eq!(bones.score, recap.score);
    assert_eq!(
        crate::save::decode_scores(console.scores.as_ref().unwrap()).unwrap().len(),
        1
    );

    let mut higher = DungeonState::new_with_seed(34);
    higher.options = state.options;
    higher.select_class(CharacterClass::Wizard);
    higher.depth = 5;
    higher.deepest_depth = 5;
    higher.level = 8;
    higher.money = 400;
    higher.xp = 2000;
    higher.hit_points = 0;
    higher.set_message("A lich drains the life from you.");
    higher.record_death_and_store(&mut console);
    assert_eq!(higher.scoreboard.len(), 2);
    assert!(higher.scoreboard[0].score >= higher.scoreboard[1].score);
    assert_eq!(higher.scoreboard[0].class, CharacterClass::Wizard);
    assert_eq!(higher.options.run_history.count, 2);
    assert_eq!(higher.options.run_history.records()[0].class, CharacterClass::Wizard);
    assert_eq!(higher.options.run_history.records()[1].depth, 2);
    // Re-recording is blocked by the death recap guard.
    higher.record_death_and_store(&mut console);
    assert_eq!(higher.options.run_history.count, 2);

    let text = screen(|ctx| higher.render_dead(ctx));
    assert!(text.contains("Killed by"), "{text}");
    assert!(text.contains("on depth 5"), "{text}");
    assert!(text.contains("Score"), "{text}");
    assert!(text.contains("High scores:"), "{text}");
    assert!(text.contains("WIZ"), "{text}");
    assert!(text.contains("Seed 0x"), "{text}");
    assert!(text.contains("Deepest depth 5"), "{text}");
    assert!(text.contains("Press q to return to class selection."), "{text}");

    let mut fresh = DungeonState::new_with_seed(35);
    fresh.select_class(CharacterClass::Warrior);
    fresh.monsters.clear();
    fresh.items.clear();
    fresh.tiles = vec![TILE_ROOM; W * H];
    fresh.lit = vec![true; W * H];
    fresh.explored = vec![true; W * H];
    fresh.px = 10;
    fresh.py = 10;
    let mut record = bones;
    record.depth = fresh.depth;
    fresh.pending_bones = Some(record);
    assert!(fresh.try_spawn_bones());
    assert!(fresh.tiles.contains(&TILE_BONES));
    assert!(fresh
        .monsters
        .iter()
        .any(|monster| monster.kind == MonsterKind::Skeleton));
    assert!(fresh.items.iter().any(|item| item.kind == ItemKind::Gold));
    let msg = core::str::from_utf8(fresh.messages.last().unwrap()).unwrap();
    assert!(msg.contains("bones of a fallen Warrior (level 3)"), "{msg}");
    assert!(!msg.contains("You die in the dungeon"), "{msg}");

    let mut reload_console = StorageConsole {
        bones: console.bones.clone(),
        scores: console.scores.clone(),
        options: console.options.clone(),
    };
    let mut load_state = DungeonState::new_with_seed(37);
    load_state.select_class(CharacterClass::Warrior);
    load_state.monsters.clear();
    load_state.items.clear();
    load_state.tiles = vec![TILE_ROOM; W * H];
    load_state.lit = vec![true; W * H];
    load_state.px = 10;
    load_state.py = 10;
    load_state.bones_checked = false;
    load_state.load_bones_from_storage(&mut reload_console);
    assert_eq!(
        load_state.pending_bones.as_ref().map(|record| record.depth),
        Some(5)
    );
}

fn auto_travel_test_map(state: &mut DungeonState) {
    state.equipment = [None; SLOT_COUNT];
    state.lit = vec![false; W * H];
    state.tiles = vec![TILE_WALL; W * H];
    state.explored = vec![true; W * H];
    state.monsters.clear();
    state.items.clear();
    state.hidden_items.clear();
    state.chests.clear();
    state.shops.clear();
    state.plot_sites.clear();
    state.notes.clear();
    state.px = 5;
    state.py = 10;
    state.turn = 0;
    state.hit_points = state.max_hp();
    state.satiety = MAX_SATIETY;
}

#[test]
fn auto_explore_moves_to_nearest_frontier_and_reports_when_done() {
    let mut state = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut state);
    state.explored = vec![false; W * H];
    for x in 4..=10 {
        for y in 9..=11 {
            let index = y * W + x;
            state.tiles[index] = if y == 10 && x >= 5 {
                TILE_CORRIDOR
            } else {
                TILE_WALL
            };
            state.explored[index] = true;
        }
    }
    // The unexplored column beyond x=10 is the frontier, while the surrounding
    // walls are already known so they do not create earlier frontier tiles.
    state.start_auto_explore();
    assert_eq!((state.px, state.py), (10, 10));
    assert_eq!(state.turn, 5);
    assert!(!state.autorunning);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Nothing left to explore here."), "{msg}");

    let mut complete = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut complete);
    complete.tiles = vec![TILE_ROOM; W * H];
    complete.explored = vec![true; W * H];
    complete.start_auto_explore();
    assert_eq!(complete.turn, 0);
    let msg = core::str::from_utf8(complete.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Nothing left to explore here."), "{msg}");
}

#[test]
fn auto_explore_avoids_known_traps_when_an_alternative_exists() {
    let mut state = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut state);
    for x in 5..=11 {
        state.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    for x in 5..=10 {
        state.tiles[11 * W + x] = TILE_CORRIDOR;
    }
    state.tiles[12 * W + 10] = TILE_CORRIDOR;
    state.explored[10 * W + 12] = false;
    state.tiles[10 * W + 8] = trap_tile(TrapKind::Spike, false);
    state.start_auto_explore();
    assert_eq!((state.px, state.py), (11, 10));
    assert_eq!(
        state.tiles[10 * W + 8],
        trap_tile(TrapKind::Spike, false)
    );
    assert_eq!(state.turn, 8);

    let mut trapped = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut trapped);
    for x in 5..=11 {
        trapped.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    trapped.tiles[12 * W + 10] = TILE_CORRIDOR;
    trapped.explored[10 * W + 12] = false;
    trapped.tiles[10 * W + 8] = trap_tile(TrapKind::Spike, false);
    trapped.start_auto_explore();
    assert_eq!((trapped.px, trapped.py), (5, 10));
    assert_eq!(trapped.turn, 0);
    let msg = core::str::from_utf8(trapped.messages.last().unwrap()).unwrap();
    assert!(msg.contains("known trap"), "{msg}");
}

#[test]
fn auto_explore_interrupts_on_hostile_hunger_and_damage() {
    let mut hostile = open_room(CharacterClass::Warrior);
    hostile.lit = vec![true; W * H];
    hostile.explored = vec![true; W * H];
    push_test_monster(&mut hostile, 10, 15, MonsterKind::Orc, 10);
    hostile.turn = 0;
    hostile.start_auto_explore();
    assert_eq!(hostile.turn, 0);
    let msg = core::str::from_utf8(hostile.messages.last().unwrap()).unwrap();
    assert!(msg.contains("enemies in sight"), "{msg}");

    let mut hungry = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut hungry);
    for x in 5..=15 {
        hungry.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    hungry.tiles[10 * W + 16] = TILE_CORRIDOR;
    hungry.explored[10 * W + 16] = false;
    hungry.satiety = HUNGER_HUNGRY_AT + 1;
    hungry.start_auto_explore();
    assert_eq!((hungry.px, hungry.py), (6, 10));
    assert_eq!(hungry.turn, 1);
    assert_eq!(hungry.hunger_stage(), HungerStage::Hungry);

    let mut poisoned = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut poisoned);
    for x in 5..=15 {
        poisoned.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    poisoned.tiles[10 * W + 16] = TILE_CORRIDOR;
    poisoned.explored[10 * W + 16] = false;
    poisoned.poisoned_turns = 1;
    let hp_before = poisoned.hit_points;
    poisoned.start_auto_explore();
    assert_eq!((poisoned.px, poisoned.py), (6, 10));
    assert_eq!(poisoned.turn, 1);
    assert!(poisoned.hit_points < hp_before);
}

#[test]
fn travel_look_mode_chooser_and_interrupts_work() {
    let mut state = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut state);
    for x in 5..=15 {
        state.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    state.start_look_mode();
    for _ in 0..5 {
        state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
    }
    assert_eq!(state.look_cursor, Some((10, 10)));
    state.handle_look_cursor(GameKey::Char(b't'));
    assert_eq!(state.look_cursor, None);
    assert_eq!((state.px, state.py), (10, 10));
    assert_eq!(state.turn, 5);

    let mut chooser = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut chooser);
    for x in 5..=15 {
        chooser.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    chooser.tiles[10 * W + 8] = TILE_STAIRS;
    chooser.tiles[10 * W + 9] = TILE_SHOPKEEPER;
    chooser.open_travel_chooser();
    let choices = chooser.travel_choices.as_ref().expect("travel menu");
    assert!(choices.len() >= 2);
    assert!(choices
        .iter()
        .any(|choice| choice.label.starts_with(b"Stairs down")));
    assert!(choices.iter().any(|choice| choice.label == b"Shop"));
    let rendered = screen(|ctx| chooser.render_side_panel(ctx));
    assert!(rendered.contains("TRAVEL"), "{rendered}");
    assert!(rendered.contains("Stairs down"), "{rendered}");
    chooser.handle_travel_chooser(GameKey::Char(0x1b));
    assert!(chooser.travel_choices.is_none());
    chooser.open_travel_chooser();
    chooser.handle_travel_chooser(GameKey::Char(b'a'));
    assert!(chooser.travel_choices.is_none());
    assert_eq!((chooser.px, chooser.py), (8, 10));

    let mut blocked = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut blocked);
    for x in 5..=15 {
        blocked.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    blocked.travel_to(9, 10);
    assert_eq!((blocked.px, blocked.py), (9, 10));
    assert_eq!(blocked.turn, 4);
    // Unexplored destinations are refused without spending turns.
    blocked.explored[10 * W + 9] = false;
    blocked.travel_to(9, 10);
    assert_eq!(blocked.turn, 4);
    let msg = core::str::from_utf8(blocked.messages.last().unwrap()).unwrap();
    assert!(msg.contains("unexplored"), "{msg}");
}

#[test]
fn level_notes_edit_look_render_save_and_persist_across_levels() {
    let mut state = open_room(CharacterClass::Warrior);
    auto_travel_test_map(&mut state);
    for x in 5..=15 {
        state.tiles[10 * W + x] = TILE_CORRIDOR;
    }
    tick_keys(&mut state, b"#");
    for ch in b"note" {
        tick_keys(&mut state, &[*ch]);
    }
    tick_keys(&mut state, b"\n");
    assert!(state.note_edit.is_some());
    for ch in b"trap here" {
        tick_keys(&mut state, &[*ch]);
    }
    tick_keys(&mut state, b"\n");
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.notes[0].text, b"trap here");
    assert_eq!((state.notes[0].x, state.notes[0].y), (5, 10));

    state.start_note_at(5, 10);
    for _ in 0..50 {
        state.handle_note_edit(GameKey::Char(b'x'));
    }
    state.handle_note_edit(GameKey::Char(b'\n'));
    assert_eq!(state.notes.len(), 2);
    assert_eq!(state.notes[1].text.len(), NOTE_MAX);
    // Empty notes are ignored.
    state.start_note_at(5, 10);
    state.handle_note_edit(GameKey::Char(b'\x1b'));
    assert_eq!(state.notes.len(), 2);
    state.start_note_at(5, 10);
    state.handle_note_edit(GameKey::Char(b'\n'));
    assert_eq!(state.notes.len(), 2);

    state.explored[10 * W + 5] = true;
    let description = state.describe_look_at(5, 10);
    assert!(description.contains("Note: trap here"), "{description}");

    let mut persisted = DungeonState::new_with_seed(0x4242);
    persisted.select_class(CharacterClass::Warrior);
    persisted.notes.push(Note {
        x: 7,
        y: 8,
        text: b"first floor".to_vec(),
    });
    persisted.descend();
    persisted.notes.push(Note {
        x: 9,
        y: 9,
        text: b"second floor".to_vec(),
    });
    let encoded = crate::save::encode(&persisted);
    let mut loaded = crate::save::decode(&encoded).expect("notes survive save");
    assert_eq!(loaded.notes[0].text, b"second floor");
    loaded.ascend();
    assert_eq!(loaded.notes[0].text, b"first floor");
    loaded.descend();
    assert_eq!(loaded.notes[0].text, b"second floor");
}

#[test]
fn brewing_consumes_inputs_rejects_invalid_pairs_and_esc_costs_no_turn() {
    let mut state = open_room(CharacterClass::Warrior);
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.jars.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 2,
        letter: b'b',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 2,
        letter: b'd',
        myth_id: 0,
    });
    let choices = state.brewable_recipes();
    assert!(choices.contains(&0));
    assert!(choices.contains(&2));
    assert!(!choices.contains(&1));

    state.turn = 0;
    state.item_prompt = Some(ItemPrompt::Brew);
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, 1);
    assert!(state.potion_stacks.iter().all(|stack| stack.kind != ItemKind::Potion));
    let brewed = state
        .potion_stacks
        .iter()
        .find(|stack| stack.kind == ItemKind::GreaterHealingPotion)
        .expect("greater healing potion");
    assert_eq!(brewed.count, 1);
    let brewed_letter = brewed.letter;
    assert!((b'a'..=b'z').contains(&brewed_letter));
    assert_ne!(brewed_letter, b'd');

    // Esc cancels a brew prompt without consuming inputs or a turn.
    let turn_before = state.turn;
    state.item_prompt = Some(ItemPrompt::Brew);
    state.handle_item_prompt(GameKey::Char(0x1b));
    assert_eq!(state.turn, turn_before);
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::FoodRation)
            .unwrap()
            .count,
        2
    );

    // Brew the rations into hearty stew, preserving the existing letter.
    state.item_prompt = Some(ItemPrompt::Brew);
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, turn_before + 1);
    let stew = state
        .food_stacks
        .iter()
        .find(|stack| stack.kind == ItemKind::HeartyStew)
        .expect("hearty stew");
    assert_eq!(stew.count, 1);
    assert!((b'a'..=b'z').contains(&stew.letter));
    assert_ne!(stew.letter, brewed_letter);

    // An incomplete pair is rejected without changing anything.
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::CurePoisonPotion,
        count: 1,
        letter: b'c',
        myth_id: 0,
    });
    assert!(!state.brewable_recipes().contains(&1));
    let turn_before = state.turn;
    assert!(!state.brew_recipe(1));
    assert_eq!(state.turn, turn_before);
    assert_eq!(state.potion_stacks.len(), 2);
    assert_eq!(state.potion_stacks[1].kind, ItemKind::CurePoisonPotion);
    assert_eq!(state.potion_stacks[1].count, 1);
}

#[test]
fn jars_enforce_capacity_round_trip_and_healing_empties_all_charges() {
    let mut state = open_room(CharacterClass::Warrior);
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.scroll_stacks.clear();
    state.jars.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    assert_eq!(JarKind::Holding.capacity(), 5);
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 7,
        letter: b'a',
        myth_id: 0,
    });
    state.jars.push(Jar::new(JarKind::Holding, b'c'));
    for _ in 0..5 {
        assert!(state.put_item_in_jar(b'c', b'a'));
    }
    assert_eq!(state.jars[0].used_units(), 5);
    assert!(!state.put_item_in_jar(b'c', b'a'));
    assert_eq!(state.jars[0].used_units(), 5);
    assert_eq!(state.potion_stacks[0].count, 2);
    assert!(state.get_item_from_jar(b'c', b'a'));
    assert_eq!(state.jars[0].used_units(), 4);
    assert_eq!(state.potion_stacks[0].count, 3);

    let overlay = screen(|ctx| {
        state.options.inventory_open = true;
        state.render_side_panel(ctx);
    });
    assert!(overlay.contains("Holding jar [4/5 items]"), "{overlay}");

    // A non-empty jar cannot be dropped.
    assert!(!state.drop_jar(b'c'));
    assert_eq!(state.jars.len(), 1);
    for _ in 0..4 {
        assert!(state.get_item_from_jar(b'c', b'a'));
    }
    assert!(state.drop_jar(b'c'));
    assert!(state.jars.is_empty());
    assert!(state
        .items
        .iter()
        .any(|item| item.kind == ItemKind::Jar && item.amount == JarKind::Holding as u16));

    // A healing jar applies every stored charge at once.
    let mut healer = open_room(CharacterClass::Warrior);
    healer.potion_stacks.clear();
    healer.jars.clear();
    healer.inventory.clear();
    healer.equipment = [None; SLOT_COUNT];
    healer.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 3,
        letter: b'a',
        myth_id: 0,
    });
    healer.jars.push(Jar::new(JarKind::Healing, b'c'));
    assert!(healer.put_item_in_jar(b'c', b'a'));
    assert!(healer.put_item_in_jar(b'c', b'a'));
    assert!(healer.put_item_in_jar(b'c', b'a'));
    healer.hit_points = 1;
    let hp_before = healer.hit_points;
    assert!(healer.quaff_potion(b'c'));
    assert!(healer.hit_points > hp_before);
    assert!(healer.jars[0].contents.is_empty());
    assert_eq!(healer.jars[0].used_units(), 0);
}

#[test]
fn take_from_jar_prompt_lists_contents_and_letters_take_that_stack() {
    let mut state = open_room(CharacterClass::Warrior);
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.scroll_stacks.clear();
    state.jars.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 2,
        letter: b'a',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.jars.push(Jar::new(JarKind::Holding, b'c'));
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert!(state.put_item_in_jar(b'c', b'b'));

    state.options.inventory_open = true;
    state.item_prompt = Some(ItemPrompt::GetJar);
    state.handle_item_prompt(GameKey::Char(b'c'));
    assert_eq!(state.item_prompt, Some(ItemPrompt::GetJarItem(b'c')));

    let panel = screen(|ctx| state.render_side_panel(ctx));
    assert!(panel.contains("HOLDING JAR [3/5]"), "{panel}");
    assert!(panel.contains("a - healing potion x2"), "{panel}");
    assert!(panel.contains("b - food ration"), "{panel}");
    assert!(panel.contains("Take which item? [a-z]"), "{panel}");

    // The listed letter selects the matching jar slot.
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert_eq!(state.jars[0].contents.len(), 1);
    assert_eq!(state.jars[0].contents[0].kind, ItemKind::Potion);
    assert_eq!(state.jars[0].contents[0].count, 2);
    assert!(state
        .food_stacks
        .iter()
        .any(|stack| stack.kind == ItemKind::FoodRation && stack.count == 1));
}

#[test]
fn examining_a_jar_describes_its_contents_and_empty_state() {
    let mut state = open_room(CharacterClass::Warrior);
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.scroll_stacks.clear();
    state.jars.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 2,
        letter: b'a',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.jars.push(Jar::new(JarKind::Holding, b'c'));
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert!(state.put_item_in_jar(b'c', b'b'));

    state.options.inventory_open = true;
    state.item_prompt = Some(ItemPrompt::Examine);
    state.handle_item_prompt(GameKey::Char(b'c'));
    let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(message.contains("Holding jar [3/5 items]"), "{message}");
    assert!(message.contains("healing potion x2"), "{message}");
    assert!(message.contains("food ration"), "{message}");
    assert!(!message.contains("food ration x1"), "{message}");

    state.jars.push(Jar::new(JarKind::Healing, b'd'));
    let empty = state.examine_item(b'd').unwrap();
    assert_eq!(empty, "Healing jar [0/3 healing]: empty.");
    assert!(state.examine_item(b'z').is_none());
}

#[test]
fn synthesis_jars_combine_after_twenty_turns_and_failed_pairs_stay_unchanged() {
    let mut state = open_room(CharacterClass::Warrior);
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.jars.clear();
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 2,
        letter: b'a',
        myth_id: 0,
    });
    state.jars.push(Jar::new(JarKind::Synthesis, b'c'));
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert_eq!(state.jars[0].timer, 0);
    assert!(state.put_item_in_jar(b'c', b'a'));
    assert_eq!(state.jars[0].timer, SYNTHESIS_TURNS);
    // Prompts do not advance the turn or the jar timer.
    state.item_prompt = Some(ItemPrompt::Brew);
    state.handle_item_prompt(GameKey::Char(0x1b));
    assert_eq!(state.jars[0].timer, SYNTHESIS_TURNS);
    for _ in 0..SYNTHESIS_TURNS {
        state.end_turn();
    }
    assert_eq!(state.jars[0].timer, 0);
    assert_eq!(state.jars[0].contents.len(), 1);
    assert_eq!(state.jars[0].contents[0].kind, ItemKind::GreaterHealingPotion);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("combines its contents"), "{msg}");

    let mut failed = open_room(CharacterClass::Warrior);
    failed.potion_stacks.clear();
    failed.food_stacks.clear();
    failed.jars.clear();
    failed.inventory.clear();
    failed.equipment = [None; SLOT_COUNT];
    failed.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    failed.food_stacks.push(FoodStack {
        kind: ItemKind::FoodApple,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    failed.jars.push(Jar::new(JarKind::Synthesis, b'c'));
    assert!(failed.put_item_in_jar(b'c', b'a'));
    assert!(failed.put_item_in_jar(b'c', b'b'));
    for _ in 0..SYNTHESIS_TURNS {
        failed.end_turn();
    }
    assert_eq!(failed.jars[0].contents.len(), 2);
    assert!(failed
        .jars[0]
        .contents
        .iter()
        .any(|stack| stack.kind == ItemKind::Potion));
    assert!(failed
        .jars[0]
        .contents
        .iter()
        .any(|stack| stack.kind == ItemKind::FoodApple));
    let msg = core::str::from_utf8(failed.messages.last().unwrap()).unwrap();
    assert!(msg.contains("cannot combine"), "{msg}");
}

#[test]
fn monster_houses_generate_sleeping_and_wake_together() {
    let mut house = None;
    for seed in 0..5000u64 {
        let (tiles, rooms, _, kind, _) = generate_level(seed, 6);
        if rooms
            .iter()
            .any(|room| room.theme == RoomTheme::MonsterHouse)
        {
            house = Some((seed, tiles, rooms, kind));
            break;
        }
    }
    let (seed, tiles, rooms, kind) = house.expect("at least one monster house seed");
    let again = generate_level(seed, 6);
    assert_eq!(again.0, tiles);
    assert_eq!(
        again.1.iter().map(|room| room.theme).collect::<Vec<_>>(),
        rooms.iter().map(|room| room.theme).collect::<Vec<_>>()
    );
    assert_eq!(kind, LevelKind::Normal);
    for depth in [1u32, 4, 8, 9] {
        for probe in 0..80u64 {
            let (_, rooms, _, _, _) = generate_level(probe, depth);
            assert!(
                rooms
                    .iter()
                    .all(|room| room.theme != RoomTheme::MonsterHouse),
                "monster house appeared at depth {depth} seed {probe}"
            );
        }
    }

    let house_room = rooms
        .iter()
        .find(|room| room.theme == RoomTheme::MonsterHouse)
        .unwrap()
        .clone();
    let mut rng = GameRng::new(seed ^ 0x1234_5678);
    let mut mask = 0u16;
    let monsters = spawn_monsters(&tiles, &rooms, kind, 6, &mut rng, &mut mask);
    let inside: Vec<_> = monsters
        .iter()
        .filter(|monster| {
            (monster.x as i32) > house_room.x1
                && (monster.x as i32) < house_room.x2
                && (monster.y as i32) > house_room.y1
                && (monster.y as i32) < house_room.y2
        })
        .collect();
    assert!(inside.len() >= 12, "house held only {} monsters", inside.len());
    assert!(inside.iter().all(|monster| monster.sleep_turns >= 8));

    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    state.house_door_slam_shown = false;
    push_test_monster(&mut state, 5, 5, MonsterKind::Orc, 10);
    state.monsters.last_mut().unwrap().sleep_turns = 12;
    push_test_monster(&mut state, 10, 10, MonsterKind::Goblin, 10);
    state.monsters.last_mut().unwrap().sleep_turns = 14;
    push_test_monster(&mut state, 50, 25, MonsterKind::Rat, 10);
    state.monsters.last_mut().unwrap().sleep_turns = 11;
    state.wake_monster(0);
    assert_eq!(state.monsters[0].sleep_turns, 0);
    assert_eq!(state.monsters[1].sleep_turns, 0);
    assert_eq!(state.monsters[2].sleep_turns, 11);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("The door slams shut!"), "{msg}");
}

#[test]
fn talent_points_prereqs_path_gating_and_loadout_work() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    state.gain_xp(DungeonState::xp_for_next_level(1));
    assert_eq!(state.level, 2);
    assert_eq!(state.talent_points, 1);
    state.gain_xp(DungeonState::xp_for_next_level(2) - state.xp);
    assert_eq!(state.level, 3);
    assert_eq!(state.talent_points, 2);

    state.talent_points = 10;
    assert!(state.spend_talent(0));
    assert_eq!(state.talent_rank(0), 1);
    assert_eq!(state.talent_points, 9);
    assert!(state.spend_talent(1));
    assert_eq!(state.talent_rank(1), 1);
    assert!(state.spend_talent(1));
    assert_eq!(state.talent_rank(1), 2);
    assert!(!state.spend_talent(1), "max rank enforced");
    assert!(!state.spend_talent(3), "prerequisite enforced");
    assert!(!state.spend_talent(8), "other-class id rejected");

    assert!(state.spend_talent(2));
    assert!(state.spend_talent(3));
    let points_before = state.talent_points;
    assert!(!state.spend_talent(6), "path required");
    assert_eq!(state.talent_points, points_before);
    state.class_path = Some(ClassPath::Berserker);
    assert!(state.spend_talent(6));
    assert_eq!(state.talent_rank(6), 1);
    assert_eq!(state.talent_points, points_before - 1);

    // Loadout capacity grows at level 10 and unknown talents are rejected.
    let mut loadout = open_room(CharacterClass::Warrior);
    loadout.monsters.clear();
    loadout.talent_points = 20;
    for id in [0, 1, 2, 3, 4, 5] {
        assert!(loadout.spend_talent(id));
    }
    assert!(loadout.toggle_prepared_talent(1));
    assert!(loadout.toggle_prepared_talent(3));
    assert_eq!(loadout.prepared_actives.len(), 2);
    assert!(!loadout.toggle_prepared_talent(5), "slots full at low level");
    assert!(!loadout.toggle_prepared_talent(0), "passive cannot be prepared");
    loadout.level = 10;
    assert_eq!(loadout.talent_slots(), 3);
    assert!(loadout.toggle_prepared_talent(5));
    assert_eq!(loadout.prepared_actives.len(), 3);
    assert!(loadout.toggle_prepared_talent(3));
    assert_eq!(loadout.prepared_actives, vec![1, 5]);
    push_test_monster(&mut loadout, 5, 14, MonsterKind::Orc, 10);
    loadout.lit = vec![true; W * H];
    assert!(!loadout.toggle_prepared_talent(3), "cannot swap in combat");
}

#[test]
fn active_talents_check_costs_targets_cooldowns_and_hit_cleanly() {
    let key = DungeonState::prepared_talent_key(0);

    // PowerStrike: adjacent strike, cooldown, no-target case.
    let mut strike = open_room(CharacterClass::Warrior);
    strike.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    strike.lit = vec![true; W * H];
    strike.talent_ranks[1] = 1;
    strike.prepared_actives.push(1);
    push_test_monster(&mut strike, 6, 15, MonsterKind::Orc, 100);
    assert!(strike.cast(key, 1, 0));
    assert!(strike.monsters[0].hp < 100);
    assert_eq!(strike.talent_cooldowns[1], 3);
    assert!(!strike.cast(key, 1, 0));
    strike.monsters.clear();
    for _ in 0..3 {
        strike.end_turn();
    }
    assert_eq!(strike.talent_cooldowns[1], 0);
    assert!(!strike.cast(key, 1, 0));
    assert_eq!(strike.talent_cooldowns[1], 0);

    // Shield: self buff, persistent until cooldown expires.
    let mut shield = open_room(CharacterClass::Warrior);
    shield.talent_ranks[3] = 1;
    shield.prepared_actives.push(3);
    let base_ac = shield.armor_class();
    assert!(shield.cast(key, 0, 0));
    assert_eq!(shield.shield_turns, 5);
    assert_eq!(shield.armor_class(), base_ac + 4);
    assert_eq!(shield.talent_cooldowns[3], 5);
    assert!(!shield.cast(key, 0, 0));

    // Heal: refuses at full HP without spending, heals and cools down otherwise.
    let mut heal = open_room(CharacterClass::Warrior);
    heal.talent_ranks[5] = 1;
    heal.prepared_actives.push(5);
    heal.hit_points = heal.max_hp();
    assert!(!heal.cast(key, 0, 0));
    assert_eq!(heal.talent_cooldowns[5], 0);
    heal.hit_points = 1;
    assert!(heal.cast(key, 0, 0));
    assert!(heal.hit_points > 1);
    assert_eq!(heal.talent_cooldowns[5], 4);
    assert!(!heal.cast(key, 0, 0));

    // Bolt (Wizard): no mana, no target, then a successful cast.
    let mut bolt = open_room(CharacterClass::Wizard);
    bolt.lit = vec![true; W * H];
    bolt.talent_ranks[29] = 1;
    bolt.prepared_actives.push(29);
    push_test_monster(&mut bolt, 8, 15, MonsterKind::Orc, 100);
    bolt.mana = 0;
    assert!(!bolt.cast(key, 1, 0));
    assert_eq!(bolt.monsters[0].hp, 100);
    bolt.mana = 10;
    bolt.monsters.clear();
    assert!(!bolt.cast(key, 1, 0));
    assert_eq!(bolt.mana, 10);
    push_test_monster(&mut bolt, 8, 15, MonsterKind::Orc, 100);
    assert!(bolt.cast(key, 1, 0));
    assert_eq!(bolt.mana, 6);
    assert!(bolt.monsters[0].hp < 100);
}

#[test]
fn passive_talents_modify_hp_ac_mana_and_damage() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    let base_hp = state.max_hp();
    let base_ac = state.armor_class();
    state.talent_ranks[4] = 2;
    state.talent_ranks[2] = 3;
    assert_eq!(state.max_hp(), base_hp + 8);
    assert_eq!(state.armor_class(), base_ac + 3);

    let mut wizard = open_room(CharacterClass::Wizard);
    let base_mana = wizard.max_mana();
    wizard.talent_ranks[28] = 2;
    assert_eq!(wizard.max_mana(), base_mana + 4);

    let mut plain = open_room(CharacterClass::Warrior);
    plain.monsters.clear();
    plain.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut plain, 6, 15, MonsterKind::Orc, 100);
    plain.rng = rng_with_first_d20(19);
    plain.attack_monster(0);
    let plain_damage = 100 - plain.monsters[0].hp;

    let mut mighty = open_room(CharacterClass::Warrior);
    mighty.monsters.clear();
    mighty.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut mighty, 6, 15, MonsterKind::Orc, 100);
    mighty.talent_ranks[0] = 2;
    mighty.rng = rng_with_first_d20(19);
    mighty.attack_monster(0);
    let mighty_damage = 100 - mighty.monsters[0].hp;
    assert_eq!(mighty_damage, plain_damage + 2);
}

#[test]
fn talent_screen_spends_prepares_and_renders() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    state.talent_points = 2;
    tick_keys(&mut state, b"v");
    assert!(state.talent_screen);
    let text = screen(|ctx| state.render_current(ctx));
    assert!(text.contains("TALENTS"), "{text}");
    assert!(text.contains("Points: 2"), "{text}");
    assert!(text.contains("Active slots: 0/2"), "{text}");
    tick_keys(&mut state, b"\n");
    assert_eq!(state.talent_rank(0), 1);
    assert_eq!(state.talent_points, 1);
    tick_keys(&mut state, b"j");
    tick_keys(&mut state, b"+");
    assert_eq!(state.talent_rank(1), 1);
    assert_eq!(state.talent_points, 0);
    tick_keys(&mut state, b"p");
    assert_eq!(state.prepared_actives, vec![1]);
    let prompt = state.cast_prompt_text();
    assert!(prompt.contains("A Crushing Blow"), "{prompt}");
    tick_keys(&mut state, b"\x1b");
    assert!(!state.talent_screen);

    for ch in b"#talents" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    assert!(state.talent_screen);
}

#[test]
fn butchering_leaves_corpses_for_mortal_monsters_only_and_blade_yields_meat() {
    let mut state = open_room(CharacterClass::Warrior);
    state.items.clear();
    state.food_stacks.clear();
    state.corpses.clear();
    state.world_turn = 7;
    state.spawn_corpse(6, 15, MonsterKind::Wolf);
    assert_eq!(state.corpses.len(), 1);
    assert_eq!(state.corpses[0].meat, ItemKind::MeatBeast);
    assert_eq!(
        state.corpses[0].rot_turn,
        7 + CORPSE_FRESH_TURNS
    );
    state.spawn_corpse(6, 15, MonsterKind::Skeleton);
    state.spawn_corpse(6, 15, MonsterKind::Lich);
    assert_eq!(state.corpses.len(), 1);

    // No weapon refuses without spending a turn.
    let mut bare = open_room(CharacterClass::Warrior);
    bare.equipment = [None; SLOT_COUNT];
    bare.monsters.clear();
    bare.corpses.clear();
    bare.spawn_corpse(6, 15, MonsterKind::Wolf);
    bare.turn = 0;
    assert!(!bare.start_butcher());
    assert_eq!(bare.turn, 0);
    assert_eq!(bare.corpses.len(), 1);

    // Blunt weapon fails without spending a turn.
    let mut blunt = open_room(CharacterClass::Warrior);
    blunt.equipment = [None; SLOT_COUNT];
    blunt.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Warhammer));
    blunt.monsters.clear();
    blunt.corpses.clear();
    blunt.items.clear();
    blunt.spawn_corpse(5, 15, MonsterKind::Wolf);
    blunt.turn = 0;
    assert!(!blunt.start_butcher());
    assert_eq!(blunt.turn, 0);
    assert_eq!(blunt.corpses.len(), 1);

    // A blade butchers the corpse, takes a turn, and automatically takes
    // the meat even with auto-pickup off. Other ground items stay put.
    let mut blade = open_room(CharacterClass::Warrior);
    blade.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    blade.monsters.clear();
    blade.corpses.clear();
    blade.items.clear();
    blade.food_stacks.clear();
    blade.options.autopickup = AutoPickup::Off;
    blade.items.push(Item {
        x: blade.px,
        y: blade.py,
        kind: ItemKind::LeatherCap,
        amount: 0,
        bonus: 0,
        bonus_known: false,
        unique: 0,
        myth_id: 0,
        blessing: Blessing::Uncursed,
    });
    blade.spawn_corpse(6, 15, MonsterKind::Wolf);
    blade.turn = 0;
    tick_keys(&mut blade, b"B");
    assert_eq!(blade.turn, 1);
    assert!(blade.corpses.is_empty());
    assert!(blade.items.iter().any(|item| item.kind == ItemKind::LeatherCap));
    assert!(
        blade
            .items
            .iter()
            .all(|item| item.kind != ItemKind::MeatBeast)
    );
    assert_eq!(
        blade
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::MeatBeast)
            .unwrap()
            .count,
        2
    );

    // Auto-pickup moves the meat into a food stack with a valid letter.
    let mut picky = open_room(CharacterClass::Warrior);
    picky.options.autopickup = AutoPickup::from_text(b"All");
    picky.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    picky.monsters.clear();
    picky.corpses.clear();
    picky.items.clear();
    picky.food_stacks.clear();
    picky.spawn_corpse(5, 15, MonsterKind::Rat);
    assert!(picky.start_butcher());
    assert!(picky.items.is_empty());
    assert_eq!(picky.food_stacks.len(), 1);
    assert_eq!(picky.food_stacks[0].kind, ItemKind::MeatRodent);
    assert_eq!(picky.food_stacks[0].count, 2);
    assert!((b'a'..=b'z').contains(&picky.food_stacks[0].letter));
}

#[test]
fn raw_meat_can_disease_cooked_never_and_satiety_differs() {
    let mut disease_seed = 0u64;
    for seed in 0..10_000u64 {
        if GameRng::new(seed).next_u32() % 100 < 30 {
            disease_seed = seed;
            break;
        }
    }
    let mut raw = open_room(CharacterClass::Warrior);
    raw.food_stacks.clear();
    raw.food_stacks.push(FoodStack {
        kind: ItemKind::MeatBeast,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    raw.satiety = 100;
    raw.diseased = false;
    raw.rng = GameRng::new(disease_seed);
    assert!(raw.eat_food(b'a'));
    assert!(raw.diseased, "seeded raw meat should cause disease");
    assert_eq!(raw.satiety, 100 + 150);

    let mut cooked = open_room(CharacterClass::Warrior);
    cooked.food_stacks.clear();
    cooked.food_stacks.push(FoodStack {
        kind: ItemKind::CookedBeast,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    cooked.satiety = 100;
    cooked.diseased = false;
    cooked.rng = GameRng::new(disease_seed);
    assert!(cooked.eat_food(b'a'));
    assert!(!cooked.diseased, "cooked meat never spreads disease");
    assert_eq!(cooked.satiety, 100 + 330);
    assert!(cooked.satiety > raw.satiety);
}

#[test]
fn corpses_rot_disappear_and_round_trip_in_saves() {
    let mut state = open_room(CharacterClass::Warrior);
    state.corpses.clear();
    state.world_turn = 0;
    state.explored[10 * W + 6] = true;
    state.tiles[10 * W + 6] = TILE_ROOM;
    state.spawn_corpse(6, 10, MonsterKind::Wolf);
    state.world_turn = CORPSE_FRESH_TURNS - 1;
    state.tick_corpses();
    assert_eq!(state.corpses.len(), 1);
    assert!(!state.corpse_rotten(&state.corpses[0]));
    let description = state.describe_look_at(6, 10);
    assert!(description.contains("fresh wolf corpse"), "{description}");
    // Standing on the corpse reports it with `:` as well.
    state.px = 6;
    state.py = 10;
    state.describe_current_space();
    let current = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(current.contains("fresh wolf corpse"), "{current}");
    assert!(!current.contains("floor here is empty"), "{current}");
    state.world_turn = CORPSE_FRESH_TURNS;
    state.tick_corpses();
    assert_eq!(state.corpses.len(), 1);
    assert!(state.corpse_rotten(&state.corpses[0]));
    let description = state.describe_look_at(6, 10);
    assert!(description.contains("rotten wolf corpse"), "{description}");
    state.world_turn = CORPSE_FRESH_TURNS + CORPSE_ROTTEN_TURNS;
    state.tick_corpses();
    assert!(state.corpses.is_empty());

    let mut persisted = open_room(CharacterClass::Warrior);
    persisted.corpses.clear();
    persisted.world_turn = 1234;
    persisted.tinderbox = false;
    persisted.spawn_corpse(6, 10, MonsterKind::Rat);
    let bytes = crate::save::encode(&persisted);
    let mut loaded = crate::save::decode(&bytes).expect("corpse save round trip");
    assert_eq!(loaded.world_turn, 1234);
    assert!(!loaded.tinderbox);
    assert_eq!(loaded.corpses, persisted.corpses);
    // Corpse snapshots survive changing levels.
    loaded.descend();
    assert!(loaded.corpses.is_empty());
    loaded.ascend();
    assert_eq!(loaded.corpses.len(), 1);
    assert_eq!(loaded.corpses[0].meat, ItemKind::MeatRodent);
}

#[test]
fn cooking_needs_heat_consumes_raw_and_adds_cooked_food() {
    let mut state = open_room(CharacterClass::Warrior);
    state.food_stacks.clear();
    state.potion_stacks.clear();
    state.items.clear();
    state.tinderbox = false;
    state.tiles[15 * W + 6] = TILE_WALL;
    state.food_stacks.push(FoodStack {
        kind: ItemKind::MeatBeast,
        count: 2,
        letter: b'a',
        myth_id: 0,
    });
    state.turn = 0;
    assert!(!state.start_cook());
    assert_eq!(state.turn, 0);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("tinderbox or a nearby campfire"), "{msg}");

    // A nearby campfire works without a tinderbox.
    state.tiles[15 * W + 6] = TILE_CAMPFIRE;
    assert!(!state.start_cook());
    assert_eq!(state.item_prompt, Some(ItemPrompt::Cook));
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.turn, 1);
    assert!(state.item_prompt.is_none());
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::MeatBeast)
            .unwrap()
            .count,
        1
    );
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::CookedBeast)
            .unwrap()
            .count,
        1
    );

    // Tinderbox lets you cook anywhere.
    let mut boxed = open_room(CharacterClass::Warrior);
    boxed.food_stacks.clear();
    boxed.potion_stacks.clear();
    boxed.items.clear();
    boxed.tinderbox = true;
    boxed.tiles = vec![TILE_WALL; W * H];
    boxed.food_stacks.push(FoodStack {
        kind: ItemKind::MeatDrake,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    boxed.turn = 0;
    assert!(!boxed.start_cook());
    assert_eq!(boxed.item_prompt, Some(ItemPrompt::Cook));
    boxed.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(boxed.turn, 1);
    assert!(boxed
        .food_stacks
        .iter()
        .any(|stack| stack.kind == ItemKind::CookedDrake));

    // Nothing raw: no prompt and no turn.
    let mut empty = open_room(CharacterClass::Warrior);
    empty.food_stacks.clear();
    empty.turn = 0;
    assert!(!empty.start_cook());
    assert!(empty.item_prompt.is_none());
    assert_eq!(empty.turn, 0);
}

#[test]
fn first_descent_awards_depth_xp_once_and_redescending_is_free() {
    let mut state = open_room(CharacterClass::Warrior);
    state.deepest_depth = 1;
    state.level = 1;
    state.xp = 0;
    state.descend();
    assert_eq!(state.depth, 2);
    assert_eq!(state.deepest_depth, 2);
    assert_eq!(state.xp, DungeonState::depth_xp(2));
    assert_eq!(state.xp, 25);
    let xp_after_first = state.xp;
    let level_after_first = state.level;
    assert_eq!(state.level, 2);

    state.ascend();
    assert_eq!(state.depth, 1);
    state.descend();
    assert_eq!(state.depth, 2);
    assert_eq!(state.xp, xp_after_first);
    assert_eq!(state.level, level_after_first);

    state.descend();
    assert_eq!(state.depth, 3);
    assert_eq!(state.deepest_depth, 3);
    assert_eq!(state.xp, DungeonState::depth_xp(3));
    assert_eq!(state.xp, 100);
}

#[test]
fn descending_with_negative_reputation_weights_spawns_after_tiles_are_ready() {
    let mut weighted_any = false;
    for seed in 0..32u64 {
        let mut baseline = DungeonState::new_with_seed(seed);
        baseline.select_class(CharacterClass::Warrior);
        baseline.descend();

        let mut penalized = DungeonState::new_with_seed(seed);
        penalized.select_class(CharacterClass::Warrior);
        for faction in WorldFaction::ALL {
            penalized.reputation[faction.index()] = -100;
        }
        penalized.descend();

        assert_eq!(penalized.depth, 2);
        assert_eq!(penalized.tiles.len(), W * H);
        assert!(penalized.monsters.len() >= baseline.monsters.len());
        if penalized.monsters.len() > baseline.monsters.len() {
            weighted_any = true;
        }
    }
    assert!(weighted_any, "expected some seeds to spawn extra monsters");
}

#[test]
fn kill_xp_is_zero_for_normals_and_small_for_named_and_legends() {
    let mut state = open_room(CharacterClass::Warrior);
    state.level = 10;
    state.xp = 0;
    state.deepest_depth = state.depth;
    state.handle_monster_death(5, 5, MonsterKind::Goblin, "goblin");
    assert_eq!(state.xp, 0);
    let named = NAMED_MONSTERS[0].name;
    state.handle_monster_death(5, 5, NAMED_MONSTERS[0].kind, named);
    assert_eq!(state.xp, 10);
    let legend = crate::legendary::LEGENDS[0].name;
    state.handle_monster_death(5, 5, crate::legendary::LEGENDS[0].base, legend);
    assert_eq!(state.xp, 20);
}

#[test]
fn unaware_targets_take_sneak_extra_damage_and_attacks_alert_neighbours() {
    let mut unaware = open_room(CharacterClass::Rogue);
    unaware.monsters.clear();
    unaware.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut unaware, 6, 15, MonsterKind::Orc, 100);
    unaware.monsters[0].max_hp = 100;
    unaware.monsters[0].hp = 90;
    unaware.monsters[0].awareness = AWARENESS_UNAWARE;
    push_test_monster(&mut unaware, 7, 15, MonsterKind::Goblin, 100);
    unaware.monsters[1].awareness = AWARENESS_UNAWARE;
    unaware.rng = rng_with_first_d20(19);
    unaware.attack_monster(0);
    let unaware_damage = 90 - unaware.monsters[0].hp;
    assert_eq!(unaware.monsters[0].awareness, AWARENESS_AWARE);
    assert_eq!(unaware.monsters[1].awareness, AWARENESS_AWARE);

    let mut aware = open_room(CharacterClass::Rogue);
    aware.monsters.clear();
    aware.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut aware, 6, 15, MonsterKind::Orc, 100);
    aware.monsters[0].max_hp = 100;
    aware.monsters[0].hp = 90;
    aware.monsters[0].awareness = AWARENESS_AWARE;
    aware.rng = rng_with_first_d20(19);
    aware.attack_monster(0);
    let aware_damage = 90 - aware.monsters[0].hp;
    assert!(
        unaware_damage > aware_damage,
        "unaware {unaware_damage} should beat aware {aware_damage}"
    );
}

#[test]
fn stealth_noise_radius_and_awareness_investigation_work() {
    let mut rogue = open_room(CharacterClass::Rogue);
    rogue.equipment = [None; SLOT_COUNT];
    rogue.dexterity = 14;
    let mut heavy = open_room(CharacterClass::Warrior);
    heavy.equipment = [None; SLOT_COUNT];
    heavy.dexterity = 14;
    heavy.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
    assert!(rogue.stealth_rating() > heavy.stealth_rating());
    assert!(rogue.noise_radius(2) < heavy.noise_radius(2));

    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    push_test_monster(&mut state, 10, 15, MonsterKind::Orc, 100);
    state.monsters[0].awareness = AWARENESS_SUSPICIOUS;
    state.monsters[0].last_noise = Some((state.px as u8, state.py as u8));
    state.monsters[0].sleep_turns = 0;
    state.monster_turn(0);
    assert!(
        state.monsters[0].x < 10,
        "suspicious monster should move toward noise"
    );
    state.monsters[0].awareness = AWARENESS_UNAWARE;
    state.monsters[0].sleep_turns = 0;
    state.monsters[0].last_noise = None;
    // Find a deterministic roll that notices a noise event.
    let mut noise_seed = 0u64;
    for seed in 0..10_000u64 {
        if GameRng::new(seed).next_u32() % 20 + 1 >= 18 {
            noise_seed = seed;
            break;
        }
    }
    state.rng = GameRng::new(noise_seed);
    state.strike_awareness_noise_for_test(noise_seed);
    assert_eq!(state.monsters[0].awareness, AWARENESS_AWARE);
}

trait AwarenessTestExt {
    fn strike_awareness_noise_for_test(&mut self, seed: u64);
}

impl AwarenessTestExt for DungeonState {
    fn strike_awareness_noise_for_test(&mut self, seed: u64) {
        // Use a low-stealth setup so the high seeded roll succeeds.
        self.class = CharacterClass::Warrior;
        self.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
        self.equipment[GearSlot::LeftHand.index()] = None;
        self.equipment[GearSlot::RightHand.index()] = None;
        self.dexterity = 8;
        self.rng = GameRng::new(seed);
        let radius = self.noise_radius(5);
        self.make_noise((self.px, self.py), radius);
    }
}

#[test]
fn awareness_survives_save_round_trip() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    push_test_monster(&mut state, 8, 15, MonsterKind::Orc, 10);
    state.monsters[0].awareness = AWARENESS_SUSPICIOUS;
    let bytes = crate::save::encode(&state);
    let loaded = crate::save::decode(&bytes).expect("awareness survives save");
    assert_eq!(loaded.monsters[0].awareness, AWARENESS_SUSPICIOUS);
    assert_eq!(loaded.monsters[0].last_noise, None);
}

#[test]
fn world_chronicle_is_deterministic_and_seeded() {
    let first = world_chronicle(1234);
    let second = world_chronicle(1234);
    assert_eq!(first, second);
    assert_eq!(first.len(), 10);
    assert_ne!(world_chronicle(1234), world_chronicle(5678));
    let known_legend = LEGENDS[0].name;
    let known_item = MYTH_ITEMS[0].name;
    let mentions_world = first.iter().any(|line| {
        LEGENDS.iter().any(|def| line.contains(def.name))
            || MYTH_ITEMS.iter().any(|def| line.contains(def.name))
    });
    assert!(mentions_world);
    let _ = (known_legend, known_item);
}

#[test]
fn reputation_shifts_from_kills_prayer_and_clamps_with_threshold_message() {
    let mut state = open_room(CharacterClass::Warrior);
    state.level = 10;
    state.handle_monster_death(5, 5, MonsterKind::Orc, "orc");
    assert_eq!(state.reputation(WorldFaction::Order), -2);
    assert!(state.deeds.iter().any(|deed| deed.kind == DEED_KILL));
    for _ in 0..80 {
        state.handle_monster_death(5, 5, MonsterKind::Orc, "orc");
    }
    assert_eq!(state.reputation(WorldFaction::Order), -100);
    let messages: Vec<alloc::string::String> = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    assert!(messages
        .iter()
        .any(|m| m.contains("The Order will remember that.")));
    state.handle_monster_death(5, 5, MonsterKind::Orc, "orc");
    assert_eq!(state.reputation(WorldFaction::Order), -100);

    let mut prayer = open_room(CharacterClass::Warrior);
    prayer.god = God::Dawnmother;
    prayer.shift_reputation_from_prayer();
    assert_eq!(prayer.reputation(WorldFaction::Order), 1);
    assert_eq!(prayer.reputation(WorldFaction::Shadow), 0);
    prayer.god = God::Duskfather;
    prayer.shift_reputation_from_prayer();
    assert_eq!(prayer.reputation(WorldFaction::Shadow), 1);
}

#[test]
fn shop_prices_track_faction_reputation_and_zero_rep_spawning_is_stable() {
    let mut state = open_room(CharacterClass::Warrior);
    let sword = Item {
        x: 0,
        y: 0,
        kind: ItemKind::IronLongsword,
        amount: 0,
        bonus: 0,
        bonus_known: true,
        unique: 0,
        myth_id: 0,
        blessing: Blessing::Uncursed,
    };
    let base = state.shop_price(&sword);
    state.reputation[WorldFaction::Order.index()] = 100;
    let cheap = state.shop_price(&sword);
    assert!(cheap < base, "positive rep should lower price {cheap} < {base}");
    state.reputation[WorldFaction::Order.index()] = -100;
    let expensive = state.shop_price(&sword);
    assert!(expensive > base, "negative rep should raise price {expensive} > {base}");
    state.reputation[WorldFaction::Order.index()] = 0;
    assert_eq!(state.shop_price(&sword), base);

    let mut a = DungeonState::new_with_seed(0);
    let mut b = DungeonState::new_with_seed(0);
    a.descend();
    b.descend();
    assert_eq!(a.monsters, b.monsters);
}

#[test]
fn history_overlay_shows_chronicle_and_deeds_without_a_turn() {
    let mut state = open_room(CharacterClass::Warrior);
    state.turn = 5;
    state.record_deed(DEED_DEPTH, 3, 3, 5);
    for ch in b"#history" {
        state.handle_command_key(GameKey::Char(*ch));
    }
    state.handle_command_key(GameKey::Char(b'\n'));
    assert!(state.world_history_open);
    assert_eq!(state.turn, 5);
    let text = screen(|ctx| state.render_current(ctx));
    assert!(text.contains("HISTORY"), "{text}");
    assert!(text.contains("CHRONICLE"), "{text}");
    assert!(text.contains("YOUR DEEDS"), "{text}");
    assert!(text.contains("You reached depth 3."), "{text}");
    assert!(text.contains("FACTION STANDING"), "{text}");
    tick_keys(&mut state, b"\x1b");
    assert!(!state.world_history_open);
    assert_eq!(state.turn, 5);
}

#[test]
fn reputation_deeds_and_mythic_lore_survive_saves() {
    let mut state = open_room(CharacterClass::Warrior);
    state.reputation = [12, -34, 56, -78];
    state.record_deed(DEED_DEPTH, 4, 4, 99);
    state.record_deed(DEED_MYTHIC, 1, 4, 100);
    let bytes = crate::save::encode(&state);
    let loaded = crate::save::decode(&bytes).expect("history survives save");
    assert_eq!(loaded.reputation, state.reputation);
    assert_eq!(loaded.deeds, state.deeds);
    assert_eq!(world_chronicle(loaded.seed), world_chronicle(state.seed));
    assert!(!loaded.world_history_open);

    let mut myth = open_room(CharacterClass::Warrior);
    myth.inventory.clear();
    let mut gear = Gear::myth_gear(1).expect("first mythic gear");
    gear.letter = b'a';
    myth.inventory.push(gear);
    let text = myth.examine_item(b'a').unwrap();
    assert!(text.contains("Chronicle:"), "{text}");
    myth.items.clear();
    myth.items.push(Item {
        x: myth.px,
        y: myth.py,
        kind: ItemKind::Gold,
        amount: 1,
        bonus: 0,
        bonus_known: false,
        unique: 0,
        myth_id: 1,
        blessing: Blessing::Uncursed,
    });
    myth.items[0].kind = ItemKind::Potion;
    assert!(myth.pick_item_at(0));
    assert!(myth.deeds.iter().any(|deed| deed.kind == DEED_MYTHIC && deed.id == 1));
}

#[test]
fn home_vault_deposits_and_withdraws_gear_and_stacks_and_saves() {
    let mut state = open_room(CharacterClass::Warrior);
    state.items.clear();
    state.stash.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.scroll_stacks.clear();
    state.jars.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::with_bonus(ItemKind::IronLongsword, 2);
    sword.letter = b'a';
    state.inventory.push(sword);
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 3,
        letter: b'b',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::CookedBeast,
        count: 2,
        letter: b'c',
        myth_id: 0,
    });
    assert!(state.stash_deposit(b'a'));
    assert!(state.stash_deposit(b'b'));
    assert!(state.stash_deposit(b'c'));
    assert!(state.inventory.is_empty());
    assert!(state.potion_stacks.is_empty());
    assert!(state.food_stacks.is_empty());
    assert_eq!(state.stash.len(), 3);

    // Withdraw stack and gear via the vault handler (uppercase letters).
    assert!(state.stash_withdraw(1));
    assert_eq!(state.potion_stacks.len(), 1);
    assert_eq!(state.potion_stacks[0].count, 3);
    assert!(state.stash_withdraw(1));
    assert_eq!(state.food_stacks[0].kind, ItemKind::CookedBeast);
    assert_eq!(state.food_stacks[0].count, 2);
    assert!(state.stash_withdraw(0));
    assert_eq!(state.inventory.len(), 1);
    assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
    assert_eq!(state.inventory[0].bonus, 2);
    assert!(state.inventory[0].bonus_known);

    state.open_stash();
    assert!(state.stash_open);
    let text = screen(|ctx| state.render_current(ctx));
    assert!(text.contains("HOME VAULT"), "{text}");
    assert!(text.contains("STASH"), "{text}");
    assert!(text.contains("CARRIED"), "{text}");
    tick_keys(&mut state, b"\x1b");
    assert!(!state.stash_open);

    // Deposit the sword via the UI letter and serialize.
    state.open_stash();
    let sword_letter = state.inventory[0].letter;
    tick_keys(&mut state, &[sword_letter]);
    assert!(state.inventory.is_empty());
    assert!(state.stash.iter().any(|item| item.kind == ItemKind::IronLongsword));
    tick_keys(&mut state, b"\x1b");
    assert!(!state.stash_open);
    let bytes = crate::save::encode(&state);
    let loaded = crate::save::decode(&bytes).expect("stash survives save");
    assert_eq!(loaded.stash, state.stash);
    assert_eq!(loaded.recall_depth, state.recall_depth);
}

#[test]
fn word_of_recall_travels_between_depth_one_and_deepest_levels() {
    let mut state = DungeonState::new_with_seed(0x5151);
    state.select_class(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.scroll_stacks.clear();
    state.potion_stacks.clear();
    state.food_stacks.clear();
    state.jars.clear();
    assert_eq!(state.depth, 1);
    // Refuses at depth 1 before any deeper depth is known.
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollRecall,
        count: 1,
        letter: b'a',
    });
    assert!(!state.read_scroll(b'a'));
    assert_eq!(state.scroll_stacks[0].count, 1);

    // Leave a marker on depth 1, descend, and recall back from depth 2.
    state.tiles[0] = TILE_WALL;
    state.descend();
    assert_eq!(state.depth, 2);
    assert_eq!(state.deepest_depth, 2);
    let xp_after_descent = state.xp;
    state.tiles[1] = TILE_CAMPFIRE;
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollRecall,
        count: 1,
        letter: b'b',
    });
    assert!(state.read_scroll(b'b'));
    assert_eq!(state.depth, 1);
    assert_eq!(state.recall_depth, 2);
    assert_eq!(state.tiles[0], TILE_WALL);
    assert_eq!(state.deepest_depth, 2);
    assert_eq!(state.xp, xp_after_descent);
    assert!(state
        .scroll_stacks
        .iter()
        .all(|stack| stack.kind != ItemKind::ScrollRecall || stack.count == 1));

    // Recall from depth 1 returns to depth 2 with its level state intact.
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollRecall,
        count: 1,
        letter: b'c',
    });
    assert!(state.read_scroll(b'c'));
    assert_eq!(state.depth, 2);
    assert_eq!(state.tiles[1], TILE_CAMPFIRE);
    assert_eq!(state.xp, xp_after_descent);
    assert_eq!(state.deepest_depth, 2);
    assert!(state.is_scroll_identified(ItemKind::ScrollRecall));
    assert!(SCROLL_LABELS.contains(&state.scroll_label(ItemKind::ScrollRecall)));
}

#[test]
fn sanity_thresholds_penalties_and_starting_values_work() {
    let mut state = open_room(CharacterClass::Warrior);
    assert_eq!(state.sanity, 100);
    state.sanity = 75;
    assert_eq!(state.sanity_tier(), "Uneasy");
    assert_eq!(state.sanity_to_hit_penalty(), 0);
    assert_eq!(state.sanity_ac_penalty(), 0);
    state.sanity = 74;
    assert_eq!(state.sanity_tier(), "Shaken");
    assert_eq!(state.sanity_to_hit_penalty(), -1);
    assert_eq!(state.sanity_ac_penalty(), -1);
    state.sanity = 75;
    let base_ac = state.armor_class();
    state.sanity = 50;
    assert_eq!(state.sanity_ac_penalty(), -1);
    state.sanity = 49;
    assert_eq!(state.sanity_tier(), "Disturbed");
    assert_eq!(state.sanity_to_hit_penalty(), -2);
    assert_eq!(state.armor_class(), base_ac - 1);
    state.sanity = 24;
    assert_eq!(state.sanity_tier(), "Broken");
    assert_eq!(state.sanity_to_hit_penalty(), -3);
    assert_eq!(state.sanity_ac_penalty(), -2);

    let mut wizard = open_room(CharacterClass::Wizard);
    wizard.sanity = 50;
    let full_mana = wizard.max_mana();
    wizard.sanity = 49;
    assert_eq!(wizard.max_mana(), full_mana * 90 / 100);

    let mut necro = open_room(CharacterClass::Wizard);
    necro.level = 10;
    necro.select_path(ClassPath::Necromancer);
    assert_eq!(necro.sanity, 80);
    let before = necro.sanity;
    necro.change_sanity(50, "test");
    assert_eq!(necro.sanity, 100);
    necro.change_sanity(-1000, "test");
    assert_eq!(necro.sanity, 0);
    assert!(necro.madness_turns >= 3);
    let _ = before;
}

#[test]
fn madness_episode_actions_reset_sanity_and_survive_saves() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    state.tiles = vec![TILE_ROOM; W * H];
    state.px = 30;
    state.py = 15;
    state.turn = 0;
    state.change_sanity(-100, "shock");
    assert_eq!(state.sanity, 0);
    let episode = state.madness_turns;
    assert!((3..=5).contains(&episode), "episode {episode}");
    let text = screen(|ctx| state.render_current(ctx));
    assert!(text.contains("Madness"), "{text}");

    let bytes = crate::save::encode(&state);
    let mut loaded = crate::save::decode(&bytes).expect("madness persists");
    assert_eq!(loaded.madness_turns, episode);
    assert_eq!(loaded.sanity, 0);
    let mut turns_run = 0u8;
    while loaded.madness_turns > 0 {
        let before = loaded.turn;
        tick_keys(&mut loaded, b".");
        assert_eq!(loaded.turn, before + 1, "madness should consume a turn");
        turns_run += 1;
        assert!(turns_run <= 10, "madness episode did not end");
    }
    assert_eq!(turns_run, episode);
    assert_eq!(loaded.sanity, 15);
    let msg = core::str::from_utf8(loaded.messages.last().unwrap()).unwrap();
    assert!(msg.contains("madness passes"), "{msg}");
    assert_eq!(loaded.condition_status().unwrap().contains("Sanity 15"), true);
}

#[test]
fn sanity_drains_once_per_horror_and_dawnmother_restores_it() {
    let mut legend = open_room(CharacterClass::Warrior);
    legend.monsters.clear();
    let mut def = Monster::new_legend(1, 8, 15, 1).expect("legend");
    def.awareness = AWARENESS_AWARE;
    legend.monsters.push(def);
    let visibility = vec![true; W * H];
    legend.sanity = 100;
    legend.note_visible_monsters(&visibility);
    assert_eq!(legend.sanity, 98);
    legend.note_visible_monsters(&visibility);
    assert_eq!(legend.sanity, 98, "legend horror drains only once");

    let mut friendly = open_room(CharacterClass::Warrior);
    friendly.monsters.clear();
    let mut friendly_def = Monster::new_legend(2, 8, 15, 1).expect("legend");
    friendly_def.friendly = true;
    friendly.monsters.push(friendly_def);
    friendly.note_visible_monsters(&visibility);
    assert_eq!(friendly.sanity, 100);

    let mut myth = open_room(CharacterClass::Warrior);
    myth.sanity = 100;
    myth.trigger_mythic_horror(1);
    let after_first = myth.sanity;
    assert!(after_first < 100);
    myth.trigger_mythic_horror(1);
    assert_eq!(myth.sanity, after_first);

    let mut prayer = open_room(CharacterClass::Warrior);
    prayer.monsters.clear();
    prayer.god = God::Dawnmother;
    prayer.piety = 50;
    prayer.sanity = 40;
    prayer.hit_points = prayer.max_hp();
    prayer.pray_cooldown = 0;
    prayer.satiety = MAX_SATIETY;
    assert!(prayer.pray());
    assert!(prayer.sanity >= 55, "sanity was {}", prayer.sanity);

    let mut eater = open_room(CharacterClass::Warrior);
    eater.food_stacks.clear();
    eater.food_stacks.push(FoodStack {
        kind: ItemKind::CookedAberration,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    eater.sanity = 50;
    assert!(eater.eat_food(b'a'));
    assert_eq!(eater.sanity, 48);
}

#[test]
fn sanity_madness_and_horror_bits_round_trip_in_saves() {
    let mut state = open_room(CharacterClass::Warrior);
    state.sanity = 42;
    state.madness_turns = 2;
    state.horror_seen[0] = 0b1010_0101;
    let bytes = crate::save::encode(&state);
    let loaded = crate::save::decode(&bytes).expect("sanity survives save");
    assert_eq!(loaded.sanity, 42);
    assert_eq!(loaded.madness_turns, 2);
    assert_eq!(loaded.horror_seen, state.horror_seen);
    assert!(loaded.condition_status().unwrap().contains("Madness"));
}

#[test]
fn seed_entry_parses_decimal_and_hex_and_rebuilds_identical_state() {
    assert_eq!(parse_seed("12345"), Some(12345));
    assert_eq!(parse_seed("0x10"), Some(16));
    assert_eq!(parse_seed(" 0XFF "), Some(255));
    assert_eq!(parse_seed(""), None);
    assert_eq!(parse_seed("xyz"), None);
    assert_eq!(parse_seed("0x"), None);
    assert_eq!(parse_seed("12z"), None);

    let mut entered = DungeonState::new_with_seed(1);
    tick_keys(&mut entered, b"e");
    assert!(entered.seed_input.is_some());
    for ch in b"0x1234" {
        tick_keys(&mut entered, &[*ch]);
    }
    tick_keys(&mut entered, b"\n");
    assert_eq!(entered.seed, 0x1234);
    assert_eq!(entered.challenge_seed, 0x1234);
    let fresh = DungeonState::new_with_seed(0x1234);
    assert_eq!(entered.tiles, fresh.tiles);
    assert_eq!(entered.monsters, fresh.monsters);
    assert_eq!(entered.scroll_labels, fresh.scroll_labels);

    let mut invalid = DungeonState::new_with_seed(1);
    tick_keys(&mut invalid, b"e");
    for ch in b"zz" {
        tick_keys(&mut invalid, &[*ch]);
    }
    tick_keys(&mut invalid, b"\n");
    assert!(invalid.seed_input.is_some());
    let msg = core::str::from_utf8(invalid.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Invalid seed"), "{msg}");
    tick_keys(&mut invalid, b"\x1b");
    assert!(invalid.seed_input.is_none());
}

#[test]
fn renown_and_perks_purchase_activate_cap_and_persist_in_options() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.renown = 100;
    assert!(state.buy_perk(PERK_HEIRLOOM));
    assert_eq!(state.options.perk_ranks[PERK_HEIRLOOM], 1);
    assert_eq!(state.options.renown, 75);
    assert_ne!(state.options.active_perks & (1 << PERK_HEIRLOOM), 0);
    assert!(state.buy_perk(PERK_HEIRLOOM));
    assert_eq!(state.options.perk_ranks[PERK_HEIRLOOM], 2);
    assert_eq!(state.options.renown, 50);
    assert!(state.buy_perk(PERK_FIELD_KIT));
    assert_eq!(state.options.renown, 10);
    assert_eq!(state.options.perk_ranks[PERK_FIELD_KIT], 1);
    assert!(!state.buy_perk(PERK_SECOND_WIND), "insufficient renown");
    assert_eq!(state.options.renown, 10);
    assert!(!state.buy_perk(PERK_PRODIGY), "prodigy costs 50");
    // Two purchased perks were auto-activated; a third does not activate.
    let active_count = (0..PERK_COUNT)
        .filter(|&index| state.options.active_perks & (1 << index) != 0)
        .count();
    assert_eq!(active_count, 2);
    assert!(state.toggle_active_perk(PERK_HEIRLOOM));
    assert_eq!(state.options.active_perks & (1 << PERK_HEIRLOOM), 0);
    assert!(state.toggle_active_perk(PERK_HEIRLOOM));
    // Options round trip keeps renown and perk state.
    let bytes = crate::save::encode_options(&state.options);
    let mut loaded = DisplayOptions::default();
    assert!(crate::save::decode_options(&bytes, &mut loaded));
    assert_eq!(loaded.renown, state.options.renown);
    assert_eq!(loaded.perk_ranks, state.options.perk_ranks);
    assert_eq!(loaded.active_perks, state.options.active_perks);
}

#[test]
fn legacy_renown_grants_once_and_perks_apply_and_second_wind_triggers_once() {
    #[derive(Default)]
    struct OptionsConsole {
        options: Option<Vec<u8>>,
    }
    impl Console for OptionsConsole {
        fn write_byte(&mut self, _byte: u8) {}
        fn poll_byte(&mut self) -> Option<u8> {
            None
        }
        fn save_options(&mut self, bytes: &[u8]) -> bool {
            self.options = Some(bytes.to_vec());
            true
        }
        fn load_options(&mut self) -> Option<Vec<u8>> {
            self.options.clone()
        }
    }

    let mut options_console = OptionsConsole::default();
    let mut dead = open_room(CharacterClass::Warrior);
    dead.depth = 3;
    dead.level = 4;
    dead.money = 150;
    dead.hit_points = 0;
    dead.set_message("A trap kills you.");
    dead.record_death_and_store(&mut options_console);
    let expected = 3 * 10 + 4 * 5 + 1;
    assert_eq!(dead.options.renown, expected);
    dead.record_death_and_store(&mut options_console);
    assert_eq!(dead.options.renown, expected);

    let mut state = DungeonState::new_with_seed(0x2222);
    state.options.perk_ranks = [2, 1, 1, 1, 1];
    state.options.active_perks = (1 << PERK_HEIRLOOM) | (1 << PERK_FIELD_KIT);
    state.select_class(CharacterClass::Warrior);
    assert_eq!(state.money, 40);
    assert!(state
        .potion_stacks
        .iter()
        .any(|stack| stack.kind == ItemKind::Potion && stack.count >= 1));

    let mut scholar = DungeonState::new_with_seed(0x2223);
    scholar.options.perk_ranks = [0, 0, 1, 0, 1];
    scholar.options.active_perks = (1 << PERK_WELL_READ) | (1 << PERK_PRODIGY);
    scholar.select_class(CharacterClass::Warrior);
    assert!(scholar
        .scroll_stacks
        .iter()
        .any(|stack| stack.kind == ItemKind::ScrollIdentify && stack.count >= 1));
    assert!(scholar.talent_points >= 1);

    let mut survivor = DungeonState::new_with_seed(0x2224);
    survivor.options.perk_ranks = [0, 0, 0, 1, 0];
    survivor.options.active_perks = 1 << PERK_SECOND_WIND;
    survivor.select_class(CharacterClass::Warrior);
    assert!(!survivor.second_wind_used);
    survivor.hit_points = 5;
    survivor.apply_damage(99);
    assert_eq!(survivor.hit_points, 1);
    assert!(survivor.second_wind_used);
    survivor.apply_damage(99);
    assert_eq!(survivor.hit_points, 0);
}

#[test]
fn class_select_screen_uses_two_columns_and_explains_legacy_systems() {
    fn strip_sgr(line: &str) -> alloc::string::String {
        let mut plain = alloc::string::String::new();
        let mut chars = line.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                for next in chars.by_ref() {
                    if next == 'm' {
                        break;
                    }
                }
            } else {
                plain.push(ch);
            }
        }
        plain
    }

    let mut state = DungeonState::new_with_seed(1);
    state.options.renown = 42;
    state.options.active_perks = 1 << PERK_HEIRLOOM;
    let text = screen(|ctx| state.render_class_select(ctx));
    let rows: Vec<alloc::string::String> = text.lines().map(strip_sgr).collect();
    for (index, row) in rows.iter().enumerate() {
        assert!(
            row.trim_end().chars().count() <= 79,
            "class select row {index} too long: {row:?}"
        );
    }
    assert!(rows[1].contains("CHOOSE A CHARACTER CLASS"), "{text}");
    assert!(
        rows[3].contains("W - Warrior") && rows[3].contains("Z - Wizard"),
        "{text}"
    );
    assert!(
        rows[6].contains("R - Rogue") && rows[6].contains("A - Ranger"),
        "{text}"
    );
    assert!(
        rows[9].contains("P - Paladin") && rows[9].contains("M - Bard"),
        "{text}"
    );
    assert!(
        rows[12].contains("C - Cleric") && rows[12].contains("D - Druid"),
        "{text}"
    );
    assert!(rows[15].contains("Press W, R, P, C, Z, A, M, or D to begin."), "{text}");
    assert!(rows[17].contains("LEGACY & CHALLENGES"), "{text}");
    assert!(rows[18].contains("Renown: 42"), "{text}");
    assert!(rows[18].contains("depth*10 + level*5 + gold/100"), "{text}");
    assert!(rows[19].contains("Perks (K):"), "{text}");
    assert!(rows[19].contains("1 of 2 active"), "{text}");
    assert!(rows[20].contains("Seed (E):"), "{text}");
    assert!(rows[21].contains("Challenges (1-4):"), "{text}");
    assert!(rows[23].contains("Seed: random"), "{text}");
    assert!(rows[24].contains("1 Weekly Challenge #1"), "{text}");
    assert!(rows[27].contains("4 Weekly Challenge #4"), "{text}");
    assert!(
        rows.iter().skip(28).all(|row| row.trim().is_empty()),
        "class select screen overflowed past row 27:\n{text}"
    );
}

#[test]
fn featured_challenge_records_only_improve_and_class_select_keys_work() {
    let mut state = DungeonState::new_with_seed(1);
    state.select_class(CharacterClass::Warrior);
    state.challenge_seed = FEATURED_CHALLENGES[0].1;
    state.options.challenge_records[0].seed = state.challenge_seed;
    state.depth = 3;
    state.level = 4;
    state.turn = 100;
    state.options.renown = 0;
    let _ = state.grant_run_renown();
    let record = state.options.challenge_records[0];
    assert_eq!(record.best_depth, 3);
    assert_eq!(record.best_level, 4);
    assert_eq!(record.best_turns, 100);

    state.depth = 2;
    state.level = 5;
    state.turn = 50;
    let _ = state.grant_run_renown();
    let record = state.options.challenge_records[0];
    assert_eq!(record.best_depth, 3);
    assert_eq!(record.best_level, 5);
    assert_eq!(record.best_turns, 50);

    state.depth = 1;
    state.level = 1;
    state.turn = 500;
    let _ = state.grant_run_renown();
    let record = state.options.challenge_records[0];
    assert_eq!(record.best_depth, 3);
    assert_eq!(record.best_level, 5);
    assert_eq!(record.best_turns, 50);

    // Class select K opens perks, E opens seed entry, 1 starts challenge 1.
    let mut choosing = DungeonState::new_with_seed(9);
    tick_keys(&mut choosing, b"k");
    assert!(choosing.perk_screen);
    tick_keys(&mut choosing, b"\x1b");
    assert!(!choosing.perk_screen);
    tick_keys(&mut choosing, b"1");
    assert!(choosing.choosing_class);
    assert_eq!(choosing.seed, FEATURED_CHALLENGES[0].1);
    assert_eq!(choosing.challenge_seed, FEATURED_CHALLENGES[0].1);
    tick_keys(&mut choosing, b"w");
    assert!(!choosing.choosing_class);
    assert_eq!(choosing.class, CharacterClass::Warrior);
}

fn rendered_cell_color(text: &str, row: usize, col: usize) -> u8 {
    let line = text.lines().nth(row).expect("screen row");
    let mut color = 0u8;
    let mut column = 0usize;
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            let mut digits = alloc::string::String::new();
            for next in chars.by_ref() {
                if next == 'm' {
                    break;
                }
                if next.is_ascii_digit() {
                    digits.push(next);
                }
            }
            color = digits.parse().unwrap_or(0);
        } else {
            if column == col {
                return color;
            }
            column += 1;
        }
    }
    color
}

#[test]
fn visual_polish_dims_remembered_tiles_and_items() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.graphical_tiles = false;
    state.options.color = true;
    state.px = 10;
    state.py = 10;
    state.tiles = vec![TILE_WALL; W * H];
    state.explored = vec![true; W * H];
    state.messages.clear();
    state.message_shown = 0;
    let mut visibility = vec![false; W * H];
    visibility[10 * W + 10] = true;
    visibility[10 * W + 11] = true;
    let map_row = 5 + 10;

    let visible = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(
        rendered_cell_color(&visible, map_row, 11),
        37,
        "row={:?}",
        visible.lines().nth(map_row)
    );

    visibility[10 * W + 11] = false;
    let remembered = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&remembered, map_row, 11), 90);

    state.items.push(Item {
        x: 11,
        y: 10,
        kind: ItemKind::Gold,
        amount: 5,
        bonus: 0,
        bonus_known: false,
        unique: 0,
        myth_id: 0,
        blessing: Blessing::Uncursed,
    });
    visibility[10 * W + 11] = true;
    let visible_item = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&visible_item, map_row, 11), 93);
    visibility[10 * W + 11] = false;
    let remembered_item = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&remembered_item, map_row, 11), 33);
}

#[test]
fn visual_polish_ages_message_lines_and_highlights_more() {
    let mut state = open_room(CharacterClass::Warrior);
    let mut long = vec![b'A'; 78];
    long.extend(vec![b'B'; 78]);
    long.extend(vec![b'C'; 78]);
    state.messages = vec![long];
    state.message_serial = 1;
    state.action_serial = 0;
    state.message_shown = 0;
    state.message_line_offset = 0;
    let visibility = vec![false; W * H];
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&text, 1, 0), 97);
    assert_eq!(rendered_cell_color(&text, 2, 0), 97);
    assert_eq!(rendered_cell_color(&text, 3, 0), 97);
    state.message_serial = 0;
    state.action_serial = 0;
    state.begin_action();
    state.finish_action();
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&text, 1, 0), 90);
    assert_eq!(rendered_cell_color(&text, 2, 0), 90);
    assert_eq!(rendered_cell_color(&text, 3, 0), 90);
}

#[test]
fn visual_polish_only_highlights_messages_from_the_current_turn() {
    let mut state = open_room(CharacterClass::Warrior);
    state.messages.clear();
    state.message_serial = 0;
    state.action_serial = 0;
    state.message_shown = 0;
    state.message_line_offset = 0;
    let visibility = vec![false; W * H];

    state.begin_action();
    state.set_message("First turn message.");
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&text, 1, 0), 97);

    // A silent next action redraws the old message, but it is no longer
    // from the current turn so it must not be bright white.
    state.begin_action();
    state.finish_action();
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&text, 1, 0), 90);

    state.begin_action();
    state.set_message("Second turn message.");
    let text = screen(|ctx| state.render(ctx, &visibility));
    assert_eq!(rendered_cell_color(&text, 1, 0), 97);
}

struct ClockConsole {
    now: u64,
}

impl Console for ClockConsole {
    fn write_byte(&mut self, _byte: u8) {}
    fn poll_byte(&mut self) -> Option<u8> {
        None
    }
    fn now_ms(&mut self) -> u64 {
        self.now
    }
}

#[test]
fn visual_polish_schedules_flicker_and_pulses_low_health() {
    let mut state = open_room(CharacterClass::Warrior);
    assert_eq!(state.next_deadline(0), None);
    state.tiles[10 * W + 6] = TILE_CAMPFIRE;
    assert_eq!(state.next_deadline(0), Some(160));
    assert_eq!(state.next_deadline(159), Some(160));
    assert_eq!(state.next_deadline(160), Some(320));
    state.options.color = false;
    assert_eq!(state.next_deadline(0), None);
    state.options.color = true;
    state.tiles = vec![TILE_ROOM; W * H];
    state.hit_points = 1;
    assert_eq!(state.next_deadline(0), Some(160));

    // The campfire cell changes from red to yellow on its flicker frame.
    state.hit_points = state.max_hp();
    state.tiles[10 * W + 6] = TILE_CAMPFIRE;
    state.explored = vec![true; W * H];
    state.messages.clear();
    state.message_shown = 0;
    let visibility = vec![true; W * H];
    let fire_color = |now: u64| -> u8 {
        let mut console = ClockConsole { now };
        let mut ctx = BTerm::new(&mut console);
        state.render(&mut ctx, &visibility);
        rendered_cell_color(&ctx.screen_text(), 5 + 10, 6)
    };
    assert_eq!(fire_color(0), 91);
    assert_eq!(fire_color(320), 93);

    // Low health pulses between bright and dark red.
    state.tiles = vec![TILE_ROOM; W * H];
    state.hit_points = 1;
    let hp_color_at = |now: u64| -> u8 {
        let mut console = ClockConsole { now };
        let mut ctx = BTerm::new(&mut console);
        state.render(&mut ctx, &visibility);
        rendered_cell_color(&ctx.screen_text(), 36, 1)
    };
    assert_eq!(hp_color_at(0), 91);
    assert_eq!(hp_color_at(320), 31);
    assert_eq!(hp_color_at(640), 91);
    assert_eq!(super::render::dim_color(37), 90);
    assert_eq!(super::render::dim_color(92), 32);
    assert_eq!(super::render::dim_color(97), 37);
    assert!(matches!(super::render::flame_color(4, 7, 0), 91 | 93));
}

#[test]
fn class_select_redraws_immediately_after_challenge_seed_and_perk_keys() {
    let mut state = DungeonState::new_with_seed(1);
    let screen_text = tick_screen(&mut state, b"1");
    let seed = FEATURED_CHALLENGES[0].1;
    assert_eq!(state.challenge_seed, seed);
    assert!(
        screen_text.contains(&alloc::format!("Seed: 0x{:016x}", seed)),
        "{screen_text}"
    );

    let mut seed_state = DungeonState::new_with_seed(1);
    let screen_text = tick_screen(&mut seed_state, b"e");
    assert!(screen_text.contains("Seed: _"), "{screen_text}");
    let screen_text = tick_screen(&mut seed_state, b"1");
    assert!(screen_text.contains("Seed: 1_"), "{screen_text}");
    let screen_text = tick_screen(&mut seed_state, b"\n");
    assert_eq!(seed_state.seed, 1);
    assert!(
        screen_text.contains("Seed: 0x0000000000000001"),
        "{screen_text}"
    );

    let mut perks = DungeonState::new_with_seed(1);
    let screen_text = tick_screen(&mut perks, b"k");
    assert!(perks.perk_screen);
    assert!(screen_text.contains("LEGACY PERKS"), "{screen_text}");
    let screen_text = tick_screen(&mut perks, b"q");
    assert!(!perks.perk_screen);
    assert!(screen_text.contains("CHOOSE A CHARACTER CLASS"), "{screen_text}");
}

#[test]
fn help_overlay_closes_on_gameplay_command() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.help_open = true;
    tick_keys(&mut state, b".");
    assert!(!state.options.help_open);
    assert_eq!(state.turn, 1);

    tick_keys(&mut state, b"?");
    assert!(state.options.help_open);
    tick_keys(&mut state, b"?");
    assert!(!state.options.help_open);
}

#[test]
fn equip_closes_inventory_only_when_w_opened_it() {
    let mut state = open_room(CharacterClass::Warrior);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    state.inventory.push(sword);
    tick_keys(&mut state, b"w");
    assert!(state.options.inventory_open);
    assert_eq!(state.item_prompt, Some(ItemPrompt::Equip));
    tick_keys(&mut state, b"a");
    assert!(!state.options.inventory_open);
    assert!(state.item_prompt.is_none());
    assert!(state.equipment[GearSlot::RightHand.index()].is_some());

    let mut already_open = open_room(CharacterClass::Warrior);
    already_open.inventory.clear();
    already_open.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    already_open.inventory.push(sword);
    tick_keys(&mut already_open, b"i");
    assert!(already_open.options.inventory_open);
    tick_keys(&mut already_open, b"w");
    assert_eq!(already_open.item_prompt, Some(ItemPrompt::Equip));
    tick_keys(&mut already_open, b"a");
    assert!(already_open.options.inventory_open);
    assert!(already_open.equipment[GearSlot::RightHand.index()].is_some());
}

#[test]
fn bumping_blocked_floor_objects_explains_how_to_interact() {
    for (tile, expected) in [
        (TILE_CHEST, "#loot"),
        (TILE_STATUE, "statue"),
        (TILE_GRAVE, "gravestone"),
        (TILE_CAMPFIRE, "campfire"),
    ] {
        let mut state = open_room(CharacterClass::Warrior);
        state.tiles[state.py * W + state.px + 1] = tile;
        let before = (state.px, state.py);
        tick_keys(&mut state, b"l");
        assert_eq!((state.px, state.py), before);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains(expected), "{tile}: {msg}");
    }
}

#[test]
fn butcher_message_precedes_auto_pickup_messages() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.autopickup = AutoPickup::from_text(b"All");
    state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    state.monsters.clear();
    state.corpses.clear();
    state.items.clear();
    state.food_stacks.clear();
    state.messages.clear();
    state.spawn_corpse(5, 15, MonsterKind::Rat);
    state.begin_action();
    assert!(state.start_butcher());
    state.finish_action();
    let texts: Vec<alloc::string::String> = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect();
    let butcher = texts
        .iter()
        .position(|m| m.contains("You butcher the"))
        .expect("butcher message");
    let pickup = texts
        .iter()
        .position(|m| m.contains("You pick up"))
        .expect("pickup message");
    assert!(butcher < pickup, "{texts:?}");
}

#[test]
fn walls_beside_hidden_door_appear_only_after_searching() {
    let mut state = DungeonState::new_with_seed(6);
    state.tiles = vec![TILE_ROCK; W * H];
    state.lit = vec![true; W * H];
    state.monsters.clear();
    state.px = 6;
    state.py = 5;
    state.tiles[5 * W + 5] = TILE_ROOM;
    state.tiles[5 * W + 6] = TILE_ROOM;
    state.tiles[5 * W + 7] = TILE_HIDDEN_DOOR;
    state.tiles[4 * W + 7] = TILE_WALL;
    state.tiles[6 * W + 7] = TILE_WALL;
    state.tiles[4 * W + 6] = TILE_WALL;
    state.tiles[6 * W + 6] = TILE_WALL;
    let visible = state.compute_visibility();
    assert!(visible[5 * W + 7], "hidden door itself looks like a wall");
    assert!(
        !visible[4 * W + 7],
        "wall next to hidden door should stay hidden before searching"
    );
    assert!(
        !visible[6 * W + 7],
        "wall next to hidden door should stay hidden before searching"
    );
    state.search();
    assert_eq!(state.tiles[5 * W + 7], TILE_DOOR);
    let visible = state.compute_visibility();
    assert!(visible[4 * W + 7], "searching reveals the door and its walls");
    assert!(visible[6 * W + 7], "searching reveals the door and its walls");
}

#[test]
fn examine_rewrites_blessed_gear_into_concise_sentences() {
    let mut state = open_room(CharacterClass::Warrior);
    state.inventory.clear();
    let mut cap = Gear::with_bonus(ItemKind::LeatherCap, 0);
    cap.letter = b'a';
    cap.blessing = Blessing::Blessed(God::Ishtar);
    state.inventory.push(cap);
    let text = state.examine_item(b'a').unwrap();
    assert_eq!(
        text,
        "This fashionable leather cap gives 1 AC against cold. Because it is blessed by Ishtar, you gain +2 damage against uninjured foes."
    );
}

#[test]
fn sanity_loss_messages_explain_their_cause() {
    let mut state = open_room(CharacterClass::Warrior);
    state.sanity = 80;
    state.change_sanity(-2, "legendary horror");
    let messages: alloc::string::String = state
        .messages
        .iter()
        .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(messages.contains("sanity"), "{messages}");
    assert!(messages.contains("legendary horror"), "{messages}");
    assert_eq!(state.sanity, 78);
}

#[test]
fn ctrl_p_pages_back_through_previous_messages() {
    let mut state = open_room(CharacterClass::Warrior);
    state.messages.clear();
    state.message_serial = 0;
    state.action_serial = 0;
    state.message_shown = 0;
    state.message_line_offset = 0;
    state.message_history_page = 0;
    state.begin_action();
    state.set_message("You hear an older message.");
    state.finish_action();
    state.begin_action();
    state.set_message("The newest action happened.");
    state.finish_action();

    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("newest action")), "{lines:?}");

    tick_keys(&mut state, &[0x10]);
    assert_eq!(state.message_history_page, 1);
    assert!(!state.has_more_messages());
    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("older message")), "{lines:?}");
    assert!(!lines.iter().any(|line| line.text.contains("newest action")), "{lines:?}");

    tick_keys(&mut state, &[0x0e]);
    assert_eq!(state.message_history_page, 0);
    let (lines, _) = state.wrapped_message_page();
    assert!(lines.iter().any(|line| line.text.contains("newest action")), "{lines:?}");

    let text = tick_screen(&mut state, &[0x10]);
    assert!(text.contains("--history--"), "{text}");
    let text = tick_screen(&mut state, &[0x1b]);
    assert!(!text.contains("--history--"), "{text}");
    assert_eq!(state.message_history_page, 0);
}

#[test]
fn larger_font_choices_round_trip_through_options() {
    assert_eq!(FontChoice::from_u8(3), Some(FontChoice::Large8x8));
    assert_eq!(FontChoice::from_u8(4), Some(FontChoice::Large9x14));
    assert_eq!(FontChoice::Large8x8.kernel_index(), 3);
    assert_eq!(FontChoice::Large9x14.short_label(), "18x28");
    let mut options = DisplayOptions::default();
    options.font = FontChoice::Large9x14;
    let bytes = crate::save::encode_options(&options);
    let mut loaded = DisplayOptions::default();
    assert!(crate::save::decode_options(&bytes, &mut loaded));
    assert_eq!(loaded.font, FontChoice::Large9x14);
}

#[test]
fn drop_prompt_accepts_a_quantity_prefix_for_stacks() {
    let mut state = open_room(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 12,
        letter: b'a',
        myth_id: 0,
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 5,
        letter: b'b',
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodApple,
        count: 4,
        letter: b'c',
        myth_id: 0,
    });
    state.item_prompt = Some(ItemPrompt::Drop);
    state.item_prompt_count = 0;
    state.begin_action();
    state.handle_item_prompt(GameKey::Char(b'9'));
    assert_eq!(state.item_prompt, Some(ItemPrompt::Drop));
    assert_eq!(state.item_prompt_count, 9);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Drop 9"), "{msg}");
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(state.potion_stacks[0].count, 3);
    assert_eq!(
        state
            .items
            .iter()
            .filter(|item| item.kind == ItemKind::Potion && item.x == state.px && item.y == state.py)
            .count(),
        9
    );
    assert_eq!(state.turn, 1);
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("You drop 9"), "{msg}");

    // Counts clamp to what is actually in the stack.
    state.item_prompt = Some(ItemPrompt::Drop);
    state.item_prompt_count = 0;
    state.begin_action();
    state.handle_item_prompt(GameKey::Char(b'9'));
    state.handle_item_prompt(GameKey::Char(b'9'));
    assert_eq!(state.item_prompt_count, 99);
    state.handle_item_prompt(GameKey::Char(b'b'));
    assert!(state.scroll_stacks.is_empty());
    assert_eq!(
        state
            .items
            .iter()
            .filter(|item| item.kind == ItemKind::ScrollIdentify)
            .count(),
        5
    );

    // Non-stack gear ignores the count and drops the single item.
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'd';
    state.inventory.push(sword);
    state.item_prompt = Some(ItemPrompt::Drop);
    state.item_prompt_count = 0;
    state.begin_action();
    state.handle_item_prompt(GameKey::Char(b'9'));
    state.handle_item_prompt(GameKey::Char(b'd'));
    assert!(state.inventory.is_empty());
    assert!(state.items.iter().any(|item| item.kind == ItemKind::IronLongsword));
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.letter == b'c')
            .unwrap()
            .count,
        4
    );
}

#[test]
fn cook_prompt_accepts_a_quantity_prefix() {
    let mut state = open_room(CharacterClass::Warrior);
    state.food_stacks.clear();
    state.potion_stacks.clear();
    state.items.clear();
    state.tinderbox = true;
    state.food_stacks.push(FoodStack {
        kind: ItemKind::MeatBeast,
        count: 5,
        letter: b'a',
        myth_id: 0,
    });
    state.begin_action();
    assert!(!state.start_cook());
    assert_eq!(state.item_prompt, Some(ItemPrompt::Cook));
    state.handle_item_prompt(GameKey::Char(b'3'));
    assert_eq!(state.item_prompt, Some(ItemPrompt::Cook));
    let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
    assert!(msg.contains("Cook 3"), "{msg}");
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::MeatBeast)
            .unwrap()
            .count,
        2
    );
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::CookedBeast)
            .unwrap()
            .count,
        3
    );
    assert_eq!(state.turn, 1);

    // Asking for more than remains cooks the rest of the stack.
    state.begin_action();
    assert!(!state.start_cook());
    state.handle_item_prompt(GameKey::Char(b'9'));
    state.handle_item_prompt(GameKey::Char(b'a'));
    assert!(state
        .food_stacks
        .iter()
        .all(|stack| stack.kind != ItemKind::MeatBeast));
    assert_eq!(
        state
            .food_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::CookedBeast)
            .unwrap()
            .count,
        5
    );
}

#[test]
fn inventory_shows_blessed_items_in_light_yellow_without_suffix() {
    let mut state = open_room(CharacterClass::Warrior);
    state.inventory.clear();
    state.equipment = [None; SLOT_COUNT];
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    sword.bonus = 1;
    sword.bonus_known = true;
    sword.blessing = Blessing::Blessed(God::Zeus);
    state.inventory.push(sword);
    state.options.inventory_open = true;
    let text = screen(|ctx| state.render_side_panel(ctx));
    assert!(text.contains("a - iron longsword +1"), "{text}");
    assert!(!text.contains("blessed by Zeus"), "{text}");
    assert!(text.contains("\x1b[93ma - iron longsword +1"), "{text}");
    assert!(text.contains("\x1b[96mCarried:"), "{text}");
    assert!(text.contains("\x1b[96mEquipped:"), "{text}");
    assert!(!text.contains("\x1b[93mCarried:"), "{text}");
    assert!(!text.contains("\x1b[93mEquipped:"), "{text}");
}

#[test]
fn boon_selection_redraws_the_game_immediately() {
    let mut state = open_room(CharacterClass::Warrior);
    state.god = God::Dawnmother;
    state.messages.clear();
    state.message_shown = 0;
    state.boon_choice = Some(BoonDraft { offered: vec![0] });
    let text = tick_screen(&mut state, b"a");
    assert!(state.boon_choice.is_none());
    assert_eq!(state.boon_rank(0), 1);
    assert!(!text.contains("Choose a boon"), "{text}");
    assert!(text.contains("You gain"), "{text}");

    state.boon_choice = Some(BoonDraft { offered: vec![2] });
    let rank_before = state.boon_rank(2);
    let text = tick_screen(&mut state, &[0x1b]);
    assert!(state.boon_choice.is_none());
    assert_eq!(state.boon_rank(2), rank_before);
    assert!(!text.contains("Choose a boon"), "{text}");
}

#[test]
fn cook_prompt_only_highlights_raw_meat_and_fits_the_panel() {
    let mut state = open_room(CharacterClass::Warrior);
    state.items.clear();
    state.inventory.clear();
    state.potion_stacks.clear();
    state.scroll_stacks.clear();
    state.food_stacks.clear();
    state.equipment = [None; SLOT_COUNT];
    state.money = 12;
    state.tinderbox = true;
    state.food_stacks.push(FoodStack {
        kind: ItemKind::MeatBeast,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::CookedBeast,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.food_stacks.push(FoodStack {
        kind: ItemKind::FoodRation,
        count: 1,
        letter: b'c',
        myth_id: 0,
    });
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::Potion,
        count: 1,
        letter: b'd',
        myth_id: 0,
    });
    state.scroll_stacks.push(ScrollStack {
        kind: ItemKind::ScrollIdentify,
        count: 1,
        letter: b'e',
    });
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'f';
    state.inventory.push(sword);
    let mut shield = Gear::new(ItemKind::SteelShield);
    shield.letter = b'g';
    state.equipment[GearSlot::LeftHand.index()] = Some(shield);

    assert!(!state.start_cook());
    let text = screen(|ctx| state.render_side_panel(ctx));
    assert!(text.contains("a - raw beast meat"), "{text}");
    assert!(!text.contains("\x1b[90ma - raw beast meat"), "{text}");
    assert!(text.contains("\x1b[90mb - cooked beast meat"), "{text}");
    assert!(text.contains("\x1b[90mc - food ration"), "{text}");
    assert!(text.contains("\x1b[90md - healing potion"), "{text}");
    assert!(text.contains("\x1b[90me - "), "{text}");
    assert!(text.contains("\x1b[90mf - iron longsword"), "{text}");
    assert!(text.contains("\x1b[90mg - LH:"), "{text}");
    assert!(text.contains("\x1b[90m$ - 12 gold"), "{text}");
    assert!(text.contains("Cook which raw meat? [a-z, Esc]"), "{text}");

    state.handle_item_prompt(GameKey::Char(b'2'));
    let text = screen(|ctx| state.render_side_panel(ctx));
    assert!(text.contains("Cook 2 of raw meat? [a-z, Esc]"), "{text}");
}

#[test]
fn eating_humanoid_meat_angers_most_gods_raw_and_cooked() {
    let mut angry_gods = 0;
    for god in God::ALL {
        for kind in [ItemKind::MeatHumanoid, ItemKind::CookedHumanoid] {
            let mut state = open_room(CharacterClass::Warrior);
            state.god = god;
            state.god_standing = 0;
            state.piety = 50;
            state.food_stacks.clear();
            state.food_stacks.push(FoodStack {
                kind,
                count: 1,
                letter: b'a',
                myth_id: 0,
            });
            assert!(state.eat_food(b'a'));
            if god.abhors_cannibalism() {
                assert_eq!(
                    state.god_standing,
                    -CANNIBALISM_STANDING_PENALTY,
                    "{god:?} {kind:?}"
                );
                assert_eq!(state.piety, 50 - CANNIBALISM_PIETY_PENALTY);
                let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
                assert!(msg.contains("angry"), "{msg}");
            } else {
                assert_eq!(state.god_standing, 0, "{god:?} {kind:?}");
                assert_eq!(state.piety, 50);
                let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
                assert!(!msg.contains("angry"), "{msg}");
            }
        }
        if god.abhors_cannibalism() {
            angry_gods += 1;
        }
    }
    assert_eq!(angry_gods, 10, "most gods should be angered by cannibalism");
    assert!(!God::Dawnmother.abhors_cannibalism());
    assert!(!God::Duskfather.abhors_cannibalism());

    // Other meat does not anger a human god.
    let mut state = open_room(CharacterClass::Warrior);
    state.god = God::Zeus;
    state.god_standing = 0;
    state.piety = 50;
    state.food_stacks.clear();
    state.food_stacks.push(FoodStack {
        kind: ItemKind::MeatBeast,
        count: 1,
        letter: b'a',
        myth_id: 0,
    });
    assert!(state.eat_food(b'a'));
    assert_eq!(state.god_standing, 0);
    assert_eq!(state.piety, 50);
}

#[test]
fn spell_kills_omit_exact_damage_dealt() {
    fn kill_message(state: &DungeonState) -> alloc::string::String {
        state
            .messages
            .iter()
            .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
            .find(|m| m.contains("slays"))
            .expect("kill message")
    }

    let mut bolt = spell_combat_state(431, CharacterClass::Wizard, 1);
    push_test_monster(&mut bolt, 14, 10, MonsterKind::Ogre, 1);
    bolt.messages.clear();
    assert!(bolt.cast(b'f', 1, 0));
    let msg = kill_message(&bolt);
    assert_eq!(msg, "Your firebolt slays the ogre.");

    let mut smite = spell_combat_state(432, CharacterClass::Cleric, 3);
    push_test_monster(&mut smite, 11, 10, MonsterKind::Ogre, 1);
    smite.messages.clear();
    assert!(smite.cast(b's', 1, 0));
    let msg = kill_message(&smite);
    assert_eq!(msg, "Your smite slays the ogre.");

    let mut drain = spell_combat_state(433, CharacterClass::Wizard, 5);
    push_test_monster(&mut drain, 11, 10, MonsterKind::Ogre, 1);
    drain.hit_points = 1;
    drain.messages.clear();
    assert!(drain.cast(b'd', 1, 0));
    let msg = kill_message(&drain);
    assert!(msg.contains("drain life slays the ogre"), "{msg}");
    assert!(!msg.contains("necrotic damage"), "{msg}");

    let mut ray = spell_combat_state(434, CharacterClass::Wizard, 8);
    push_test_monster(&mut ray, 14, 10, MonsterKind::Ogre, 1);
    ray.messages.clear();
    assert!(ray.cast(b'x', 1, 0));
    let msg = kill_message(&ray);
    assert_eq!(msg, "Your disintegrate ray slays the ogre.");

    let mut bash = spell_combat_state(435, CharacterClass::Warrior, 10);
    bash.select_path(ClassPath::Bulwark);
    bash.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelShield));
    push_test_monster(&mut bash, 11, 10, MonsterKind::Ogre, 1);
    bash.messages.clear();
    assert!(bash.cast(b'b', 1, 0));
    let msg = kill_message(&bash);
    assert_eq!(msg, "Your shield bash slays the ogre.");

    let mut shadow = spell_combat_state(436, CharacterClass::Rogue, 10);
    shadow.select_path(ClassPath::Assassin);
    shadow.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
    push_test_monster(&mut shadow, 12, 10, MonsterKind::Ogre, 1);
    shadow.messages.clear();
    assert!(shadow.cast(b's', 1, 0));
    let msg = kill_message(&shadow);
    assert_eq!(msg, "Your shadow strike slays the ogre.");
}

#[test]
fn death_screen_waits_for_q_then_returns_to_class_select() {
    let mut state = open_room(CharacterClass::Warrior);
    state.options.font = FontChoice::Bold8x8;
    state.hit_points = 0;
    state.set_message("You die in the dungeon.");

    let text = tick_screen(&mut state, b" ");
    assert!(state.is_dead());
    assert!(state.death_recap.is_some());
    assert!(text.contains("You are dead."), "{text}");
    assert!(
        text.contains("Press q to return to class selection."),
        "{text}"
    );

    let text = tick_screen(&mut state, b"x");
    assert!(state.is_dead());
    assert!(text.contains("You are dead."), "{text}");

    let text = tick_screen(&mut state, b"q");
    assert!(state.choosing_class);
    assert!(!state.is_dead());
    assert!(state.death_recap.is_none());
    assert_eq!(state.options.font, FontChoice::Bold8x8);
    assert!(text.contains("CHOOSE A CHARACTER CLASS"), "{text}");
}

#[test]
fn monster_glyphs_and_colors_follow_nethack() {
    let expected = [
        (MonsterKind::Rat, b'r', 33u8),
        (MonsterKind::Goblin, b'o', 37),
        (MonsterKind::Orc, b'o', 91),
        (MonsterKind::Ogre, b'O', 33),
        (MonsterKind::Troll, b'T', 33),
        (MonsterKind::Hobgoblin, b'o', 33),
        (MonsterKind::Bugbear, b'h', 33),
        (MonsterKind::Bat, b'B', 33),
        (MonsterKind::Snake, b'S', 33),
        (MonsterKind::Wraith, b'W', 90),
        (MonsterKind::Skeleton, b'Z', 97),
        (MonsterKind::GoblinArcher, b'o', 37),
        (MonsterKind::OrcArcher, b'o', 91),
        (MonsterKind::FrostTroll, b'T', 97),
        (MonsterKind::FireImp, b'i', 91),
        (MonsterKind::Zealot, b'@', 97),
        (MonsterKind::Wolf, b'd', 33),
        (MonsterKind::GiantSpider, b's', 95),
        (MonsterKind::Minotaur, b'H', 33),
        (MonsterKind::Lich, b'L', 33),
        (MonsterKind::DragonWhelp, b'D', 91),
        (MonsterKind::Sphinx, b'H', 93),
        (MonsterKind::Griffin, b'B', 33),
        (MonsterKind::Kitsune, b'd', 91),
        (MonsterKind::Jiangshi, b'V', 91),
        (MonsterKind::Rakshasa, b'&', 91),
        (MonsterKind::Oni, b'O', 33),
        (MonsterKind::Dullahan, b'W', 90),
        (MonsterKind::Banshee, b'W', 37),
        (MonsterKind::Wendigo, b'Y', 97),
        (MonsterKind::Draugr, b'W', 37),
        (MonsterKind::Ifrit, b'&', 91),
        (MonsterKind::Manticore, b'f', 91),
        (MonsterKind::FeatheredSerpent, b'A', 92),
        (MonsterKind::Taniwha, b';', 94),
        (MonsterKind::Bunyip, b';', 37),
        (MonsterKind::Rusalka, b'n', 94),
    ];
    for (kind, glyph, color) in expected {
        let def = kind.def();
        assert_eq!(def.glyph, glyph, "{} glyph", def.name);
        assert_eq!(def.color, color, "{} color", def.name);
    }
}

#[test]
fn selling_shows_the_players_inventory() {
    let mut state = open_room(CharacterClass::Warrior);
    state.monsters.clear();
    state.items.clear();
    state.inventory.clear();
    let mut sword = Gear::new(ItemKind::IronLongsword);
    sword.letter = b'a';
    state.inventory.push(sword);
    let shop = Shop {
        x: state.px + 1,
        y: state.py,
        kind: ShopKind::Armorer,
        stock: vec![Item {
            x: 0,
            y: 0,
            kind: ItemKind::WoodenShield,
            amount: 0,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            blessing: Blessing::Uncursed,
            bonus_known: true,
        }],
    };
    state.shops.clear();
    state.shops.push(shop);
    state.money = 100;
    state.open_shop();
    assert_eq!(state.item_prompt, Some(ItemPrompt::ShopMenu));
    let shop_view = screen(|ctx| state.render_side_panel(ctx));
    assert!(shop_view.contains("SHOP -"), "{shop_view}");
    assert!(shop_view.contains("wooden shield"), "{shop_view}");

    state.handle_item_prompt(GameKey::Char(b's'));
    assert_eq!(state.item_prompt, Some(ItemPrompt::ShopSell));
    let sell_view = screen(|ctx| state.render_side_panel(ctx));
    assert!(sell_view.contains("INVENTORY"), "{sell_view}");
    assert!(sell_view.contains("a - iron longsword"), "{sell_view}");
    assert!(sell_view.contains("Sell which item? [a-z]"), "{sell_view}");
    assert!(!sell_view.contains("SHOP -"), "{sell_view}");
}
