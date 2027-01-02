//! Filling a level with monsters, items, hidden items, and chests.

use super::*;

const MYTHIC_MONSTERS: [(MonsterKind, u32); 16] = [
    (MonsterKind::Sphinx, 4),
    (MonsterKind::Griffin, 4),
    (MonsterKind::Kitsune, 4),
    (MonsterKind::Banshee, 4),
    (MonsterKind::Bunyip, 4),
    (MonsterKind::Rusalka, 4),
    (MonsterKind::Jiangshi, 6),
    (MonsterKind::Rakshasa, 6),
    (MonsterKind::Oni, 6),
    (MonsterKind::Dullahan, 6),
    (MonsterKind::Wendigo, 6),
    (MonsterKind::Draugr, 6),
    (MonsterKind::Manticore, 6),
    (MonsterKind::FeatheredSerpent, 8),
    (MonsterKind::Taniwha, 8),
    (MonsterKind::Ifrit, 8),
];

fn choose_mythic_monster<R: RngCore>(depth: u32, rng: &mut R) -> Option<MonsterKind> {
    let mut candidates = [MonsterKind::Rat; MYTHIC_MONSTERS.len()];
    let mut count = 0usize;
    for &(kind, min_depth) in MYTHIC_MONSTERS.iter() {
        if depth >= min_depth {
            candidates[count] = kind;
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    Some(candidates[(rng.next_u32() as usize) % count])
}

pub(super) fn choose_monster_kind<R: RngCore>(depth: u32, rng: &mut R) -> MonsterKind {
    if depth >= 4 && rng.next_u32() % 100 < (depth * 4).min(35) {
        if let Some(kind) = choose_mythic_monster(depth, rng) {
            return kind;
        }
    }
    let roll = rng.next_u32() % 100;
    match depth {
        1 => {
            if roll < 48 { MonsterKind::Rat }
            else if roll < 78 { MonsterKind::Goblin }
            else if roll < 90 { MonsterKind::GoblinArcher }
            else if roll < 96 { MonsterKind::Bat }
            else { MonsterKind::Wolf }
        }
        2 => {
            if roll < 18 { MonsterKind::Rat }
            else if roll < 42 { MonsterKind::Goblin }
            else if roll < 58 { MonsterKind::GoblinArcher }
            else if roll < 72 { MonsterKind::Hobgoblin }
            else if roll < 84 { MonsterKind::Orc }
            else if roll < 92 { MonsterKind::Bat }
            else if roll < 97 { MonsterKind::Snake }
            else { MonsterKind::Wolf }
        }
        3 => {
            if roll < 6 { MonsterKind::Rat }
            else if roll < 22 { MonsterKind::Goblin }
            else if roll < 36 { MonsterKind::GoblinArcher }
            else if roll < 51 { MonsterKind::Hobgoblin }
            else if roll < 66 { MonsterKind::Orc }
            else if roll < 76 { MonsterKind::OrcArcher }
            else if roll < 84 { MonsterKind::Bat }
            else if roll < 90 { MonsterKind::Snake }
            else if roll < 95 { MonsterKind::GiantSpider }
            else { MonsterKind::Skeleton }
        }
        4 => {
            if roll < 8 { MonsterKind::Goblin }
            else if roll < 18 { MonsterKind::GoblinArcher }
            else if roll < 30 { MonsterKind::Hobgoblin }
            else if roll < 43 { MonsterKind::Orc }
            else if roll < 54 { MonsterKind::OrcArcher }
            else if roll < 65 { MonsterKind::Bugbear }
            else if roll < 73 { MonsterKind::Snake }
            else if roll < 80 { MonsterKind::Skeleton }
            else if roll < 86 { MonsterKind::Ogre }
            else if roll < 91 { MonsterKind::Wolf }
            else if roll < 95 { MonsterKind::Minotaur }
            else { MonsterKind::Troll }
        }
        5..=6 => {
            if roll < 5 { MonsterKind::Goblin }
            else if roll < 10 { MonsterKind::GoblinArcher }
            else if roll < 16 { MonsterKind::Hobgoblin }
            else if roll < 24 { MonsterKind::Orc }
            else if roll < 31 { MonsterKind::OrcArcher }
            else if roll < 38 { MonsterKind::Bugbear }
            else if roll < 48 { MonsterKind::Ogre }
            else if roll < 57 { MonsterKind::Skeleton }
            else if roll < 65 { MonsterKind::Troll }
            else if roll < 72 { MonsterKind::Wraith }
            else if roll < 78 { MonsterKind::FrostTroll }
            else if roll < 83 { MonsterKind::FireImp }
            else if roll < 89 { MonsterKind::Zealot }
            else if roll < 95 { MonsterKind::Minotaur }
            else { MonsterKind::GiantSpider }
        }
        7..=8 => {
            if roll < 3 { MonsterKind::Goblin }
            else if roll < 6 { MonsterKind::GoblinArcher }
            else if roll < 10 { MonsterKind::Hobgoblin }
            else if roll < 15 { MonsterKind::Orc }
            else if roll < 19 { MonsterKind::OrcArcher }
            else if roll < 24 { MonsterKind::Bugbear }
            else if roll < 32 { MonsterKind::Ogre }
            else if roll < 40 { MonsterKind::Skeleton }
            else if roll < 48 { MonsterKind::Troll }
            else if roll < 57 { MonsterKind::Wraith }
            else if roll < 65 { MonsterKind::FrostTroll }
            else if roll < 70 { MonsterKind::FireImp }
            else if roll < 78 { MonsterKind::Zealot }
            else if roll < 84 { MonsterKind::Minotaur }
            else if roll < 90 { MonsterKind::DragonWhelp }
            else if roll < 95 { MonsterKind::Lich }
            else { MonsterKind::GiantSpider }
        }
        _ => {
            if roll < 1 { MonsterKind::Goblin }
            else if roll < 2 { MonsterKind::GoblinArcher }
            else if roll < 4 { MonsterKind::Hobgoblin }
            else if roll < 7 { MonsterKind::Orc }
            else if roll < 9 { MonsterKind::OrcArcher }
            else if roll < 12 { MonsterKind::Bugbear }
            else if roll < 20 { MonsterKind::Ogre }
            else if roll < 30 { MonsterKind::Skeleton }
            else if roll < 39 { MonsterKind::Troll }
            else if roll < 50 { MonsterKind::Wraith }
            else if roll < 60 { MonsterKind::FrostTroll }
            else if roll < 67 { MonsterKind::FireImp }
            else if roll < 77 { MonsterKind::Zealot }
            else if roll < 84 { MonsterKind::Minotaur }
            else if roll < 91 { MonsterKind::DragonWhelp }
            else if roll < 98 { MonsterKind::Lich }
            else { MonsterKind::GiantSpider }
        }
    }
}

fn room_open_cell(tiles: &[u8], x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && x < W as i32
        && y < H as i32
        && is_room_floor(tiles[(y as usize) * W + x as usize])
}

fn find_monster_spot<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    rng: &mut R,
    monsters: &[Monster],
    avoid: Option<(i32, i32)>,
) -> Option<(usize, usize)> {
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2);
        let y = rand_range_i32(rng, room.y1 + 1, room.y2);
        if !room_open_cell(tiles, x, y) {
            continue;
        }
        let (ux, uy) = (x as usize, y as usize);
        if avoid == Some((x, y)) || monsters.iter().any(|m| m.x == ux && m.y == uy) {
            continue;
        }
        return Some((ux, uy));
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            if !room_open_cell(tiles, x, y)
                || avoid == Some((x, y))
                || monsters.iter().any(|m| m.x == x as usize && m.y == y as usize)
            {
                continue;
            }
            return Some((x as usize, y as usize));
        }
    }
    None
}

fn place_monster_in_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    mut monster: Monster,
) -> bool {
    if let Some((x, y)) = find_monster_spot(tiles, room, rng, monsters, avoid) {
        monster.x = x;
        monster.y = y;
        monsters.push(monster);
        true
    } else {
        false
    }
}

fn spawn_named_monster_in_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    named_mask: &mut u16,
    id: u8,
) -> bool {
    let bit = 1u16 << (id - 1);
    if *named_mask & bit != 0 {
        return false;
    }
    if let Some(def) = named_def(id) {
        let mut monster = Monster::new(def.kind, 0, 0, depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.id;
        if place_monster_in_room(tiles, room, rng, monsters, avoid, monster) {
            *named_mask |= bit;
            return true;
        }
    }
    false
}

fn spawn_themed_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    named_mask: &mut u16,
) -> bool {
    match room.theme {
        RoomTheme::MedusaGallery => {
            if let Some(monster) = legendary_id_by_name("Medusa")
                .and_then(|id| Monster::new_legend(id, 0, 0, depth))
            {
                place_monster_in_room(tiles, room, rng, monsters, avoid, monster);
            }
            false
        }
        RoomTheme::MinotaurMaze => {
            place_monster_in_room(
                tiles,
                room,
                rng,
                monsters,
                avoid,
                Monster::new(MonsterKind::Minotaur, 0, 0, depth),
            );
            false
        }
        RoomTheme::LichCrypt => {
            place_monster_in_room(
                tiles,
                room,
                rng,
                monsters,
                avoid,
                Monster::new(MonsterKind::Lich, 0, 0, depth),
            );
            false
        }
        RoomTheme::SpiderNest => {
            let count = if depth >= 6 { 3 } else { 2 };
            for _ in 0..count {
                place_monster_in_room(
                    tiles,
                    room,
                    rng,
                    monsters,
                    avoid,
                    Monster::new(MonsterKind::GiantSpider, 0, 0, depth),
                );
            }
            false
        }
        RoomTheme::GoblinBurrow => {
            let choices: &[MonsterKind] = if depth >= 4 {
                &[
                    MonsterKind::Goblin,
                    MonsterKind::GoblinArcher,
                    MonsterKind::Hobgoblin,
                    MonsterKind::Orc,
                    MonsterKind::Bugbear,
                ]
            } else {
                &[
                    MonsterKind::Goblin,
                    MonsterKind::Goblin,
                    MonsterKind::GoblinArcher,
                    MonsterKind::Hobgoblin,
                ]
            };
            let count = (3 + depth / 2).min(5) as usize;
            for _ in 0..count {
                let kind = choices[(rng.next_u32() as usize) % choices.len()];
                place_monster_in_room(
                    tiles,
                    room,
                    rng,
                    monsters,
                    avoid,
                    Monster::new(kind, 0, 0, depth),
                );
            }
            false
        }
        RoomTheme::DragonRoost
        | RoomTheme::WraithCrypt
        | RoomTheme::SpiderQueenLair
        | RoomTheme::OgrePit
        | RoomTheme::FallenChapel
        | RoomTheme::InfernalForge
        | RoomTheme::FrostCavern
        | RoomTheme::ManticoreAerie
        | RoomTheme::SphinxSanctum
        | RoomTheme::DeathlessTomb => {
            let spawned_boss = if let Some(id) = room_theme_named_monster_id(room.theme) {
                spawn_named_monster_in_room(
                    tiles, room, depth, rng, monsters, avoid, named_mask, id
                )
            } else {
                false
            };
            if !spawned_boss {
                // The boss has already been defeated this run; keep the theme
                // threatening with a pair of elite guards instead of an empty room.
                if let Some(def) =
                    room_theme_named_monster_id(room.theme).and_then(named_def)
                {
                    for _ in 0..2 {
                        place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            monsters,
                            avoid,
                            Monster::new(def.kind, 0, 0, depth),
                        );
                    }
                }
            }
            spawned_boss
        }
        RoomTheme::MonsterHouse => {
            let count = (12 + depth as usize).min(24);
            for _ in 0..count {
                let kind = choose_monster_kind(depth, rng);
                let mut monster = Monster::new(kind, 0, 0, depth);
                monster.sleep_turns = 8 + (rng.next_u32() % 13) as u8;
                if !place_monster_in_room(tiles, room, rng, monsters, avoid, monster) {
                    break;
                }
            }
            false
        }
        RoomTheme::Ordinary => false,
    }
}

fn spawn_spider_hollow<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
) {
    let Some(hollow) = rooms.last() else { return; };
    let count = (4 + depth).min(12) as usize;
    for _ in 0..count {
        if !place_monster_in_room(
            tiles,
            hollow,
            rng,
            monsters,
            None,
            Monster::new(MonsterKind::GiantSpider, 0, 0, depth),
        ) {
            break;
        }
    }
}

fn spawn_goblin_camp<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    named_mask: &mut u16,
    monsters: &mut Vec<Monster>,
) {
    let Some(camp) = rooms.last() else { return; };
    let choices: &[MonsterKind] = if depth >= 4 {
        &[
            MonsterKind::Goblin,
            MonsterKind::Goblin,
            MonsterKind::GoblinArcher,
            MonsterKind::Hobgoblin,
            MonsterKind::Orc,
            MonsterKind::OrcArcher,
            MonsterKind::Bugbear,
        ]
    } else {
        &[
            MonsterKind::Goblin,
            MonsterKind::Goblin,
            MonsterKind::GoblinArcher,
            MonsterKind::Hobgoblin,
        ]
    };
    let count = (8 + depth * 2).min(18) as usize;
    for _ in 0..count {
        let kind = choices[(rng.next_u32() as usize) % choices.len()];
        if !place_monster_in_room(
            tiles,
            camp,
            rng,
            monsters,
            None,
            Monster::new(kind, 0, 0, depth),
        ) {
            break;
        }
    }
    // Camps at depth 3+ have their bugbear leader if Gorgor is still available.
    if depth >= 3 && (*named_mask & (1 << 1)) == 0 {
        if let Some(def) = named_def(2) {
            let mut leader = Monster::new(def.kind, 0, 0, depth);
            leader.hp += def.hp_bonus;
            leader.max_hp += def.hp_bonus;
            leader.attack += def.attack_bonus;
            leader.name_id = def.id;
            if place_monster_in_room(tiles, camp, rng, monsters, None, leader) {
                *named_mask |= 1 << 1;
            }
        }
    }
}

pub(super) fn spawn_monsters<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    level_kind: LevelKind,
    depth: u32,
    rng: &mut R,
    named_mask: &mut u16,
) -> Vec<Monster> {
    let mut monsters: Vec<Monster> = Vec::new();
    if level_kind == LevelKind::GoblinCamp {
        spawn_goblin_camp(tiles, rooms, depth, rng, named_mask, &mut monsters);
        return monsters;
    }
    if level_kind == LevelKind::SpiderHollow {
        spawn_spider_hollow(tiles, rooms, depth, rng, &mut monsters);
        return monsters;
    }
    let spawn = rooms.first().map(Room::center).unwrap_or((2, 2));
    let mut named_spawned = false;
    for (room_index, room) in rooms.iter().enumerate() {
        if room_index == 0 {
            continue;
        }
        if room.theme != RoomTheme::Ordinary {
            if spawn_themed_room(
                tiles,
                room,
                depth,
                rng,
                &mut monsters,
                Some(spawn),
                named_mask,
            ) {
                named_spawned = true;
            }
            continue;
        }
        let room_monster_chance = (55 + depth * 3).min(85);
        if rng.next_u32() % 100 >= room_monster_chance {
            continue;
        }
        let kind = choose_monster_kind(depth, rng);
        let mut count = 1usize;
        if kind.is_goblinoid() {
            // Goblinoid warbands grow more common and larger deeper down.
            let group_chance = (35 + depth * 5).min(85);
            if rng.next_u32() % 100 < group_chance {
                let max_extra = (1 + (depth / 2).min(3)) as usize;
                count = 2 + (rng.next_u32() as usize % max_extra);
            }
        } else if kind == MonsterKind::Bat && rng.next_u32() % 100 < 40 {
            count = 2 + (rng.next_u32() as usize % 2);
        }

        for _ in 0..count {
            place_monster_in_room(
                tiles,
                room,
                rng,
                &mut monsters,
                Some(spawn),
                Monster::new(kind, 0, 0, depth),
            );
        }
    }
    if rooms.len() > 1 && depth >= 2 && !named_spawned {
        let named_chance = (25 + depth * 4).min(60);
        if rng.next_u32() % 100 < named_chance {
            let mut candidates = [0u8; NAMED_MONSTERS.len()];
            let mut count = 0usize;
            for def in NAMED_MONSTERS {
                let bit = 1u16 << (def.id - 1);
                if def.min_depth <= depth && *named_mask & bit == 0 {
                    candidates[count] = def.id;
                    count += 1;
                }
            }
            if count > 0 {
                let id = candidates[(rng.next_u32() as usize) % count];
                *named_mask |= 1u16 << (id - 1);
                if let Some(def) = named_def(id) {
                    let room_count = rooms.len() - 1;
                    let start = (rng.next_u32() as usize) % room_count;
                    'place: for offset in 0..room_count {
                        let room = &rooms[1 + (start + offset) % room_count];
                        let mut monster = Monster::new(def.kind, 0, 0, depth);
                        monster.hp += def.hp_bonus;
                        monster.max_hp += def.hp_bonus;
                        monster.attack += def.attack_bonus;
                        monster.name_id = def.id;
                        if place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            &mut monsters,
                            Some(spawn),
                            monster,
                        ) {
                            break 'place;
                        }
                    }
                }
            }
        }
    }
    if rooms.len() > 1 && depth >= 3 {
        let legend_chance = (10 + depth * 3).min(35);
        if rng.next_u32() % 100 < legend_chance {
            let mut candidates: Vec<u16> = Vec::new();
            for (index, def) in LEGENDS.iter().enumerate() {
                if def.min_depth <= depth {
                    let id = index as u16 + 1;
                    if !monsters.iter().any(|m| m.legend_id == id) {
                        candidates.push(id);
                    }
                }
            }
            if !candidates.is_empty() {
                let id = candidates[(rng.next_u32() as usize) % candidates.len()];
                if let Some(monster) = Monster::new_legend(id, 0, 0, depth) {
                    let room_count = rooms.len() - 1;
                    let start = (rng.next_u32() as usize) % room_count;
                    'legend_place: for offset in 0..room_count {
                        let room = &rooms[1 + (start + offset) % room_count];
                        if place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            &mut monsters,
                            Some(spawn),
                            monster,
                        ) {
                            break 'legend_place;
                        }
                    }
                }
            }
        }
    }
    monsters
}

fn place_item<R: RngCore>(
    tiles: &[u8],
    items: &mut Vec<Item>,
    room: &Room,
    rng: &mut R,
    kind: ItemKind,
    bonus: u8,
    unique: u8,
    amount: u16,
    myth_id: u16,
    blessing: Blessing,
) -> bool {
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2) as usize;
        let y = rand_range_i32(rng, room.y1 + 1, room.y2) as usize;
        if !is_room_floor(tiles[y * W + x]) {
            continue;
        }
        if !items.iter().any(|i| i.x == x && i.y == y) {
            items.push(Item {
                x,
                y,
                kind,
                amount,
                bonus,
                unique,
                myth_id,
                blessing,
                bonus_known: false,
            });
            return true;
        }
    }
    // Fallback scan for a free floor tile (maze rooms can have many walls).
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            if is_room_floor(tiles[(y as usize) * W + x as usize])
                && !items.iter().any(|i| i.x == x as usize && i.y == y as usize)
            {
                items.push(Item {
                    x: x as usize,
                    y: y as usize,
                    kind,
                    amount,
                    bonus,
                    unique,
                    myth_id,
                    blessing,
                    bonus_known: false,
                });
                return true;
            }
        }
    }
    false
}

pub(super) fn find_free_floor_spot<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    occupied: &[(usize, usize)],
    rng: &mut R,
) -> Option<(usize, usize)> {
    let blocked = |x: usize, y: usize| occupied.iter().any(|&(ox, oy)| ox == x && oy == y);
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2);
        let y = rand_range_i32(rng, room.y1 + 1, room.y2);
        if x < 0 || y < 0 {
            continue;
        }
        let (x, y) = (x as usize, y as usize);
        if is_room_floor(tiles[y * W + x]) && !blocked(x, y) {
            return Some((x, y));
        }
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let (x, y) = (x as usize, y as usize);
            if is_room_floor(tiles[y * W + x]) && !blocked(x, y) {
                return Some((x, y));
            }
        }
    }
    None
}

fn place_blocked_item<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    occupied: &[(usize, usize)],
    rng: &mut R,
    mut item: Item,
) -> Option<Item> {
    let (x, y) = find_free_floor_spot(tiles, room, occupied, rng)?;
    item.x = x;
    item.y = y;
    Some(item)
}

fn random_loot_item<R: RngCore>(depth: u32, rng: &mut R) -> Item {
    let roll = rng.next_u32() % 100;
    let (kind, amount, bonus, blessing, bonus_known) = if roll < 40 {
        let gear = random_magic_gear(depth, rng);
        (
            gear.kind,
            0,
            gear.bonus,
            gear.blessing,
            gear.bonus_known,
        )
    } else if roll < 65 {
        let amount = (3 + rng.next_u32() % (15 + depth * 5)) as u16;
        (ItemKind::Gold, amount, 0, Blessing::Uncursed, false)
    } else if roll < 80 {
        (
            random_potion_kind(depth, rng),
            0,
            0,
            Blessing::Uncursed,
            false,
        )
    } else if roll < 92 {
        (
            random_food_kind(rng),
            0,
            0,
            Blessing::Uncursed,
            false,
        )
    } else if roll < 96 {
        let jar_kind = rng.next_u32() % 3;
        (ItemKind::Jar, jar_kind as u16, 0, Blessing::Uncursed, false)
    } else {
        let kind = scroll_kind_for_roll(rng.next_u32() % 100).unwrap_or(ItemKind::Potion);
        (kind, 0, 0, Blessing::Uncursed, false)
    };
    Item {
        x: 0,
        y: 0,
        kind,
        amount,
        bonus,
        unique: 0,
        myth_id: 0,
        blessing,
        bonus_known,
    }
}

pub(super) fn spawn_hidden_items<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) -> Vec<Item> {
    let mut hidden = Vec::new();
    if rooms.len() <= 1 {
        return hidden;
    }
    let count = 1 + (rng.next_u32() % 2) as usize;
    for _ in 0..count {
        let room = &rooms[1 + (rng.next_u32() as usize) % (rooms.len() - 1)];
        let item = random_loot_item(depth, rng);
        if let Some(placed) = place_blocked_item(tiles, room, occupied, rng, item) {
            hidden.push(placed);
        }
    }
    hidden
}

pub(super) fn spawn_traps<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) {
    if rooms.len() <= 1 {
        return;
    }
    let count = ((1 + depth / 2) as usize).min(6);
    for _ in 0..count {
        let room = &rooms[1 + (rng.next_u32() as usize) % (rooms.len() - 1)];
        let Some((x, y)) = find_free_floor_spot(tiles, room, occupied, rng) else {
            continue;
        };
        if tiles[y * W + x] != TILE_ROOM {
            continue;
        }
        let kind = TrapKind::from_u8((rng.next_u32() % 6) as u8).unwrap();
        tiles[y * W + x] = trap_tile(kind, true);
    }
}

pub(super) fn spawn_shops<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) -> Vec<Shop> {
    if rooms.is_empty() || rng.next_u32() % 100 >= 40 {
        return Vec::new();
    }
    let room = if rooms.len() > 1 {
        &rooms[1 + (rng.next_u32() as usize) % (rooms.len() - 1)]
    } else {
        &rooms[0]
    };
    let Some((x, y)) = find_free_floor_spot(tiles, room, occupied, rng) else {
        return Vec::new();
    };
    if tiles[y * W + x] != TILE_ROOM {
        return Vec::new();
    }
    tiles[y * W + x] = TILE_SHOPKEEPER;
    let kind = match rng.next_u32() % 3 {
        0 => ShopKind::Merchant,
        1 => ShopKind::Alchemist,
        _ => ShopKind::Armorer,
    };
    let mut stock = Vec::new();
    let mut attempts = 0;
    while stock.len() < 4 && attempts < 24 {
        attempts += 1;
        let mut item = random_loot_item(depth, rng);
        if item.kind == ItemKind::Gold {
            continue;
        }
        item.x = 0;
        item.y = 0;
        stock.push(item);
    }
    vec![Shop { x, y, kind, stock }]
}

pub(super) fn spawn_chests<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) -> Vec<Chest> {
    let mut chests = Vec::new();
    if rooms.len() <= 1 {
        return chests;
    }
    if let Some(room) = rooms.iter().find(|room| room.theme == RoomTheme::MonsterHouse) {
        if let Some((x, y)) = find_free_floor_spot(tiles, room, occupied, rng) {
            let mut contents = Vec::with_capacity(3);
            for _ in 0..3 {
                contents.push(random_loot_item(depth, rng));
            }
            tiles[y * W + x] = TILE_CHEST;
            chests.push(Chest { x, y, contents });
            return chests;
        }
    }
    let room_count = rooms.len() - 1;
    let start = (rng.next_u32() as usize) % room_count;
    for offset in 0..room_count {
        let room = &rooms[1 + (start + offset) % room_count];
        let Some((x, y)) = find_free_floor_spot(tiles, room, occupied, rng) else {
            continue;
        };
        let count = 1 + (rng.next_u32() % 3) as usize;
        let mut contents = Vec::with_capacity(count);
        for _ in 0..count {
            contents.push(random_loot_item(depth, rng));
        }
        tiles[y * W + x] = TILE_CHEST;
        chests.push(Chest { x, y, contents });
        break;
    }
    chests
}

pub(super) const GEAR_LOOT: [ItemKind; 71] = [
    ItemKind::RustyDagger,
    ItemKind::Rapier,
    ItemKind::ShortSword,
    ItemKind::IronLongsword,
    ItemKind::SteelLongsword,
    ItemKind::SilveredSword,
    ItemKind::RunedSword,
    ItemKind::FlamingLongsword,
    ItemKind::FrostLongsword,
    ItemKind::Warhammer,
    ItemKind::RadiantMace,
    ItemKind::HolyBlade,
    ItemKind::UnholyBlade,
    ItemKind::NecroticScythe,
    ItemKind::Battleaxe,
    ItemKind::Flail,
    ItemKind::ScaleMail,
    ItemKind::TowerShield,
    ItemKind::GreatHelm,
    ItemKind::Spear,
    ItemKind::Trident,
    ItemKind::Claymore,
    ItemKind::Robes,
    ItemKind::Scythe,
    ItemKind::WoodenShield,
    ItemKind::SteelShield,
    ItemKind::LeatherCap,
    ItemKind::IronHelmet,
    ItemKind::HelmOfInsight,
    ItemKind::CopperEarring,
    ItemKind::SilverEarring,
    ItemKind::RubyEarring,
    ItemKind::PaddedArmor,
    ItemKind::LeatherArmor,
    ItemKind::ChainMail,
    ItemKind::PlateArmor,
    ItemKind::RunicArmor,
    ItemKind::CopperRing,
    ItemKind::SilverRing,
    ItemKind::GoldRing,
    ItemKind::RubyRing,
    ItemKind::RingOfPower,
    ItemKind::ClothGloves,
    ItemKind::LeatherGloves,
    ItemKind::GauntletsOfStrength,
    ItemKind::ClothTrousers,
    ItemKind::LeatherTrousers,
    ItemKind::StuddedTrousers,
    ItemKind::SoftBoots,
    ItemKind::LeatherBoots,
    ItemKind::IronBoots,
    ItemKind::ElvenBoots,
    ItemKind::EarringOfLight,
    ItemKind::RingOfWisdom,
    ItemKind::RingOfPresence,
    ItemKind::RingOfLight,
    ItemKind::EarringOfFortitude,
    ItemKind::EarringOfInsight,
    ItemKind::EarringOfWisdom,
    ItemKind::EarringOfStrength,
    ItemKind::EarringOfWarding,
    ItemKind::RingOfFocus,
    ItemKind::RingOfWarding,
    ItemKind::RingOfTheSage,
    ItemKind::RingOfVigor,
    ItemKind::RingOfSeeking,
    ItemKind::ShortBow,
    ItemKind::Bow,
    ItemKind::Longbow,
    ItemKind::Crossbow,
    ItemKind::SiegeBallista,
];

/// Pick level-appropriate loot. Deeper levels unlock stronger base items and
/// weight jewelry and magic items much more heavily than ordinary gear.
pub(crate) fn random_gear_loot<R: RngCore>(depth: u32, rng: &mut R) -> ItemKind {
    if depth >= 6 && rng.next_u32() % 100 < 4 {
        if depth >= 7 && rng.next_u32() % 2 == 0 {
            return ItemKind::RingOfHaste;
        }
        return ItemKind::BootsOfSwiftness;
    }
    loop {
        let kind = GEAR_LOOT[(rng.next_u64() as usize) % GEAR_LOOT.len()];
        if kind.min_depth() > depth + 1 {
            continue;
        }
        let weight = if kind.min_depth() > depth {
            1
        } else if kind.is_magic() || kind.is_jewelry() {
            5 + depth / 2
        } else {
            4
        };
        if (rng.next_u32() % 12) < weight.min(11) {
            return kind;
        }
    }
}

/// Give a piece of gear a level-appropriate magical enhancement (+1..+5).
/// Deeper levels make magic more likely and allow larger bonuses.
pub(crate) fn roll_magic_bonus<R: RngCore>(kind: ItemKind, depth: u32, rng: &mut R) -> Gear {
    let chance = (5 + depth * 4).min(55);
    let mut gear = if kind.is_gear() && !kind.is_jewelry() {
        let roll = rng.next_u32();
        let mut gear = if roll % 100 < chance {
            let max_bonus = (1 + depth / 2).clamp(1, 5) as u32;
            let bonus = 1 + (rng.next_u32() % max_bonus) as u8;
            Gear::with_bonus(kind, bonus)
        } else {
            Gear::new(kind)
        };
        if kind.is_weapon()
            && !kind.is_ranged_weapon()
            && (roll >> 16) % 100 < WEAPON_BLESSING_CHANCE
        {
            let god = God::ALL[((roll >> 8) as usize) % God::ALL.len()];
            gear.blessing = Blessing::Blessed(god);
        }
        gear
    } else {
        Gear::new(kind)
    };
    gear.bonus_known = false;
    gear
}

pub(super) fn random_magic_gear<R: RngCore>(depth: u32, rng: &mut R) -> Gear {
    let kind = random_gear_loot(depth, rng);
    let mut gear = roll_magic_bonus(kind, depth, rng);
    if gear.blessing == Blessing::Uncursed {
        let roll = rng.next_u32() % 100;
        if roll < 24 {
            let god = God::ALL[(rng.next_u32() as usize) % God::ALL.len()];
            gear.blessing = if roll < 12 {
                Blessing::Cursed(god)
            } else {
                Blessing::Blessed(god)
            };
        }
    }
    gear
}

fn random_potion_kind<R: RngCore>(depth: u32, rng: &mut R) -> ItemKind {
    let roll = rng.next_u32() % 100;
    if depth >= 3 && roll < 25 {
        ItemKind::CureDiseasePotion
    } else if depth >= 2 && roll < 50 {
        ItemKind::CurePoisonPotion
    } else {
        ItemKind::Potion
    }
}

pub(super) fn take_random_unique<R: RngCore>(depth: u32, rng: &mut R, mask: &mut u32) -> Option<Gear> {
    let mut candidates = [0u8; UNIQUE_ITEMS.len()];
    let mut count = 0usize;
    for def in UNIQUE_ITEMS {
        let bit = 1u32 << (def.id - 1);
        if def.min_depth <= depth && *mask & bit == 0 {
            candidates[count] = def.id;
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    let id = candidates[(rng.next_u32() as usize) % count];
    *mask |= 1u32 << (id - 1);
    Gear::unique_gear(id)
}

pub(super) const UNIQUE_MIN_DEPTH: u32 = 3;
pub(super) const UNIQUE_ROLL_SCALE: u32 = 1000;

/// Per-level floor-loot chance for a unique artifact, in thousandths.
pub(super) fn unique_ground_chance_per_mille(depth: u32) -> u32 {
    if depth < UNIQUE_MIN_DEPTH {
        0
    } else {
        40
    }
}

/// Chance for a unique artifact to drop from a slain monster, in thousandths.
/// Ordinary monsters have a very small flat chance; named and legendary foes
/// scale with depth up to 5%.
pub(super) fn unique_monster_chance_per_mille(depth: u32, special: bool) -> u32 {
    if depth < UNIQUE_MIN_DEPTH {
        0
    } else if special {
        (1 + depth / 10).min(5) * 10
    } else {
        5
    }
}

fn roll_unique_for_level<R: RngCore>(depth: u32, rng: &mut R, mask: &mut u32) -> Option<Gear> {
    let chance = unique_ground_chance_per_mille(depth);
    if chance > 0 && rng.next_u32() % UNIQUE_ROLL_SCALE < chance {
        take_random_unique(depth, rng, mask)
    } else {
        None
    }
}

fn myth_name_conflicts_with_unique(def: &MythItemDef) -> bool {
    UNIQUE_ITEMS
        .iter()
        .any(|unique| unique.name.eq_ignore_ascii_case(def.name))
}

pub(super) fn take_random_myth<R: RngCore>(depth: u32, rng: &mut R, mask: &mut [u64]) -> Option<Gear> {
    let mut candidates: Vec<u16> = Vec::new();
    for (index, def) in MYTH_ITEMS.iter().enumerate() {
        let word = index / 64;
        let bit = 1u64 << (index % 64);
        if def.min_depth <= depth
            && word < mask.len()
            && mask[word] & bit == 0
            && !myth_name_conflicts_with_unique(def)
        {
            candidates.push(index as u16 + 1);
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let id = candidates[(rng.next_u32() as usize) % candidates.len()];
    let index = id as usize - 1;
    mask[index / 64] |= 1u64 << (index % 64);
    Gear::myth_gear(id)
}

fn roll_myth_for_level<R: RngCore>(depth: u32, rng: &mut R, mask: &mut [u64]) -> Option<Gear> {
    if depth >= 2 && rng.next_u32() % 100 < (10 + depth * 2).min(30) {
        take_random_myth(depth, rng, mask)
    } else {
        None
    }
}

pub(super) fn randomize_scroll_labels<R: RngCore>(rng: &mut R) -> [u8; 6] {
    let count = SCROLL_LABELS.len();
    let mut labels = [0u8; 6];
    let mut selected = 0usize;
    while selected < labels.len() {
        let candidate = (rng.next_u32() as usize % count) as u8;
        if labels[..selected].contains(&candidate) {
            continue;
        }
        labels[selected] = candidate;
        selected += 1;
    }
    labels
}

fn random_food_kind<R: RngCore>(rng: &mut R) -> ItemKind {
    match rng.next_u32() % 5 {
        0 => ItemKind::FoodRation,
        1 => ItemKind::FoodBread,
        2 => ItemKind::FoodCheese,
        3 => ItemKind::FoodApple,
        _ => ItemKind::FoodJerky,
    }
}

pub(super) fn random_meal_kind<R: RngCore>(rng: &mut R) -> ItemKind {
    match rng.next_u32() % 4 {
        0 => ItemKind::FoodRation,
        1 => ItemKind::FoodBread,
        2 => ItemKind::FoodCheese,
        _ => ItemKind::FoodJerky,
    }
}

pub(super) fn monster_drop_is_identified(kind: ItemKind) -> bool {
    kind.is_weapon() || kind.can_be_enchanted_armor()
}

pub(super) fn scroll_kind_for_roll(roll: u32) -> Option<ItemKind> {
    if roll < 8 {
        Some(ItemKind::ScrollIdentify)
    } else if roll < 13 {
        Some(ItemKind::ScrollEnchantArmor)
    } else if roll < 15 {
        Some(ItemKind::ScrollDestroyArmor)
    } else if roll < 20 {
        Some(ItemKind::ScrollEnchantWeapon)
    } else if roll < 22 {
        Some(ItemKind::ScrollDestroyWeapon)
    } else {
        None
    }
}

pub(super) fn monster_scroll_kind_for_roll(roll: u32) -> ItemKind {
    if roll < 35 {
        ItemKind::ScrollIdentify
    } else if roll < 58 {
        ItemKind::ScrollEnchantArmor
    } else if roll < 65 {
        ItemKind::ScrollDestroyArmor
    } else if roll < 93 {
        ItemKind::ScrollEnchantWeapon
    } else {
        ItemKind::ScrollDestroyWeapon
    }
}

pub(super) fn spawn_items<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    unique_mask: &mut u32,
    mythic_mask: &mut [u64],
) -> Vec<Item> {
    let mut items = Vec::new();
    for (index, room) in rooms.iter().enumerate() {
        if index == 0 {
            continue;
        }
        if room.theme == RoomTheme::MonsterHouse {
            let gear = random_magic_gear(depth + 2, rng);
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                gear.kind,
                gear.bonus,
                0,
                0,
                0,
                gear.blessing,
            );
        }
        if depth >= 3 && rng.next_u32() % 100 < 10 {
            let jar_kind = rng.next_u32() % 3;
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                ItemKind::Jar,
                0,
                0,
                jar_kind as u16,
                0,
                Blessing::Uncursed,
            );
        }
        if depth >= 3 && rng.next_u32() % 100 < 8 {
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                ItemKind::ScrollRecall,
                0,
                0,
                0,
                0,
                Blessing::Uncursed,
            );
        }
        if rng.next_u32() % 100 < 35 {
            let kind = random_potion_kind(depth, rng);
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                kind,
                0,
                0,
                0,
                0,
                Blessing::Uncursed,
            );
        }
        if rng.next_u32() % 100 < 40 {
            let amount = (3 + rng.next_u32() % (20 + depth * 5)) as u16;
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                ItemKind::Gold,
                0,
                0,
                amount,
                0,
                Blessing::Uncursed,
            );
        }
        if rng.next_u32() % 100 < 25 {
            let food = random_food_kind(rng);
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                food,
                0,
                0,
                0,
                0,
                Blessing::Uncursed,
            );
        }
        if rng.next_u32() % 100 < 45 {
            let gear = random_magic_gear(depth, rng);
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                gear.kind,
                gear.bonus,
                0,
                0,
                0,
                gear.blessing,
            );
        }
    }
    if rooms.len() > 1 {
        // Guarantee at least one piece of gear on every level.
        let room = &rooms[1];
        let gear = random_magic_gear(depth, rng);
        place_item(
            tiles,
            &mut items,
            room,
            rng,
            gear.kind,
            gear.bonus,
            0,
            0,
            0,
            gear.blessing,
        );
    }
    if rooms.len() > 1 {
        if let Some(kind) = scroll_kind_for_roll(rng.next_u32() % 100) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(
                    tiles,
                    &mut items,
                    room,
                    rng,
                    kind,
                    0,
                    0,
                    0,
                    0,
                    Blessing::Uncursed,
                ) {
                    break;
                }
            }
        }
    }
    if rooms.len() > 1 {
        if let Some(unique) = roll_unique_for_level(depth, rng, unique_mask) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(
                    tiles,
                    &mut items,
                    room,
                    rng,
                    unique.kind,
                    unique.bonus,
                    unique.unique,
                    0,
                    0,
                    unique.blessing,
                ) {
                    break;
                }
            }
        }
    }
    if rooms.len() > 1 {
        if let Some(myth) = roll_myth_for_level(depth, rng, mythic_mask) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(
                    tiles,
                    &mut items,
                    room,
                    rng,
                    myth.kind,
                    myth.bonus,
                    0,
                    0,
                    myth.myth_id,
                    myth.blessing,
                ) {
                    break;
                }
            }
        }
    }
    items
}

pub(super) fn legendary_id_by_name(name: &str) -> Option<u16> {
    LEGENDS
        .iter()
        .position(|def| def.name.eq_ignore_ascii_case(name))
        .map(|index| index as u16 + 1)
}
