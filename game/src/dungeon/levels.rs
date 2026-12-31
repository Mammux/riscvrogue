//! Level generation: rooms, corridors, themed rooms, and decoration.

use super::*;

const GRID_W: usize = 3;
const GRID_H: usize = 3;
const MIN_ROOM_W: i32 = 4;
const MIN_ROOM_H: i32 = 3;
pub(super) const TILE_ROCK: u8 = b' ';
pub(super) const TILE_WALL: u8 = b'#';
pub(super) const TILE_ROOM: u8 = b'.';
pub(super) const TILE_CORRIDOR: u8 = b',';
pub(super) const TILE_DOOR: u8 = b'+';
pub(super) const TILE_DOOR_OPEN: u8 = b'\'';
pub(super) const TILE_HIDDEN_DOOR: u8 = 0x01;
pub(super) const TILE_CHEST: u8 = b'"';
pub(super) const TILE_STAIRS: u8 = b'>';
pub(super) const TILE_STATUE: u8 = b'&';
pub(super) const TILE_BONES: u8 = b'%';
pub(super) const TILE_GRAVE: u8 = b'|';
pub(super) const TILE_WEB: u8 = b'~';
pub(super) const TILE_CAMPFIRE: u8 = b'^';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RoomTheme {
    Ordinary,
    MedusaGallery,
    MinotaurMaze,
    LichCrypt,
    SpiderNest,
    GoblinBurrow,
    DragonRoost,
    WraithCrypt,
    SpiderQueenLair,
    OgrePit,
    FallenChapel,
    InfernalForge,
    FrostCavern,
    ManticoreAerie,
    SphinxSanctum,
    DeathlessTomb,
}

pub(super) const HIGH_LEVEL_ROOM_THEMES: [RoomTheme; 10] = [
    RoomTheme::DragonRoost,
    RoomTheme::WraithCrypt,
    RoomTheme::SpiderQueenLair,
    RoomTheme::OgrePit,
    RoomTheme::FallenChapel,
    RoomTheme::InfernalForge,
    RoomTheme::FrostCavern,
    RoomTheme::ManticoreAerie,
    RoomTheme::SphinxSanctum,
    RoomTheme::DeathlessTomb,
];

fn room_theme_min_depth(theme: RoomTheme) -> Option<u32> {
    match theme {
        RoomTheme::DragonRoost
        | RoomTheme::WraithCrypt
        | RoomTheme::SpiderQueenLair
        | RoomTheme::OgrePit => Some(8),
        RoomTheme::FallenChapel
        | RoomTheme::InfernalForge
        | RoomTheme::FrostCavern => Some(9),
        RoomTheme::ManticoreAerie
        | RoomTheme::SphinxSanctum
        | RoomTheme::DeathlessTomb => Some(10),
        _ => None,
    }
}

pub(super) fn room_theme_named_monster_id(theme: RoomTheme) -> Option<u8> {
    match theme {
        RoomTheme::DragonRoost => Some(5),
        RoomTheme::WraithCrypt => Some(6),
        RoomTheme::SpiderQueenLair => Some(7),
        RoomTheme::OgrePit => Some(8),
        RoomTheme::FallenChapel => Some(9),
        RoomTheme::InfernalForge => Some(10),
        RoomTheme::FrostCavern => Some(11),
        RoomTheme::ManticoreAerie => Some(12),
        RoomTheme::SphinxSanctum => Some(13),
        RoomTheme::DeathlessTomb => Some(14),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LevelKind {
    Normal,
    GoblinCamp,
    SpiderHollow,
}

#[derive(Clone, Copy)]
pub(super) struct Room {
    pub(super) x1: i32,
    pub(super) y1: i32,
    pub(super) x2: i32,
    pub(super) y2: i32,
    pub(super) theme: RoomTheme,
    pub(super) lit: bool,
    /// A hidden off-path 2x2 treasure vault reached through a secret tunnel.
    pub(super) treasure: bool,
}

#[derive(Clone, Copy)]
struct DoorEndpoint {
    wall_x: i32,
    wall_y: i32,
    out_dx: i32,
    out_dy: i32,
}

impl Room {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x1: x,
            y1: y,
            x2: x + w,
            y2: y + h,
            theme: RoomTheme::Ordinary,
            lit: false,
            treasure: false,
        }
    }

    pub(super) fn center(&self) -> (i32, i32) {
        ((self.x1 + self.x2) / 2, (self.y1 + self.y2) / 2)
    }

    fn intersects_with_gap(&self, other: &Room, gap: i32) -> bool {
        self.x1 <= (other.x2 + gap)
            && self.x2 >= (other.x1 - gap)
            && self.y1 <= (other.y2 + gap)
            && self.y2 >= (other.y1 - gap)
    }

    fn random_door_towards<R: RngCore>(&self, target: &Room, rng: &mut R) -> DoorEndpoint {
        let (sx, sy) = self.center();
        let (tx, ty) = target.center();
        let dx = tx - sx;
        let dy = ty - sy;

        if dx.abs() >= dy.abs() {
            let y = rand_range_i32(rng, self.y1 + 1, self.y2);
            if dx >= 0 {
                DoorEndpoint {
                    wall_x: self.x2,
                    wall_y: y,
                    out_dx: 1,
                    out_dy: 0,
                }
            } else {
                DoorEndpoint {
                    wall_x: self.x1,
                    wall_y: y,
                    out_dx: -1,
                    out_dy: 0,
                }
            }
        } else {
            let x = rand_range_i32(rng, self.x1 + 1, self.x2);
            if dy >= 0 {
                DoorEndpoint {
                    wall_x: x,
                    wall_y: self.y2,
                    out_dx: 0,
                    out_dy: 1,
                }
            } else {
                DoorEndpoint {
                    wall_x: x,
                    wall_y: self.y1,
                    out_dx: 0,
                    out_dy: -1,
                }
            }
        }
    }
}

/// Layouts to try before accepting an unfinishable one. Fewer than one layout
/// in a thousand is rejected, so this bound is never reached in practice.
const MAX_LEVEL_ATTEMPTS: u64 = 32;

/// The run seed is advanced before every descent, so the seed that generates
/// floor `depth` depends on all preceding floors.
fn level_seed_at_depth(mut seed: u64, depth: u32) -> u64 {
    for next_depth in 2..=depth {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(next_depth as u64);
    }
    seed
}

pub(super) fn level_kind_at_depth(seed: u64, depth: u32) -> LevelKind {
    level_kind_for(level_seed_at_depth(seed, depth), depth)
}

fn level_kind_for(seed: u64, depth: u32) -> LevelKind {
    let mut rng = GameRng::new(seed ^ ((depth as u64) << 32));
    let special_roll = rng.next_u32() % 100;
    if depth >= 2 && depth <= 8 && special_roll < 18 {
        LevelKind::GoblinCamp
    } else if depth >= 3 && depth <= 7 && special_roll < 30 {
        LevelKind::SpiderHollow
    } else {
        LevelKind::Normal
    }
}

/// Generate a level whose stairs can be reached from the first room. Layouts
/// that fail the check are replaced by another one derived from the same seed,
/// so the result is still fully determined by `seed` and `depth`.
pub(super) fn generate_level(
    seed: u64,
    depth: u32,
) -> (Vec<u8>, Vec<Room>, (usize, usize), LevelKind, Vec<bool>) {
    let mut level = generate_level_layout(seed, depth);
    for attempt in 1..MAX_LEVEL_ATTEMPTS {
        if stairs_reachable(&level.0, &level.1) {
            break;
        }
        let retry_seed = seed ^ attempt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        level = generate_level_layout(retry_seed, depth);
    }
    level
}

/// Whether the player can walk from the first room to the stairs, opening
/// doors and finding hidden ones along the way.
pub(super) fn stairs_reachable(tiles: &[u8], rooms: &[Room]) -> bool {
    let Some((x, y)) = rooms.first().map(Room::center) else {
        return false;
    };
    let mut visited = vec![false; W * H];
    let start = y as usize * W + x as usize;
    visited[start] = true;
    let mut stack = vec![start];
    while let Some(index) = stack.pop() {
        if tiles[index] == TILE_STAIRS {
            return true;
        }
        let (x, y) = (index % W, index / W);
        for ny in y.saturating_sub(1)..=(y + 1).min(H - 1) {
            for nx in x.saturating_sub(1)..=(x + 1).min(W - 1) {
                let next = ny * W + nx;
                let passable = is_walkable_tile(tiles[next])
                    || matches!(tiles[next], TILE_DOOR | TILE_HIDDEN_DOOR);
                if passable && !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }
    }
    false
}

pub(super) fn generate_level_layout(
    seed: u64,
    depth: u32,
) -> (Vec<u8>, Vec<Room>, (usize, usize), LevelKind, Vec<bool>) {
    let mut tiles = vec![TILE_ROCK; W * H];
    let mut rng = GameRng::new(seed ^ ((depth as u64) << 32));
    let _ = rng.next_u32();
    let level_kind = level_kind_for(seed, depth);
    let mut rooms = match level_kind {
        LevelKind::Normal => generate_nethackish_rooms(&mut tiles, depth, &mut rng),
        LevelKind::GoblinCamp => generate_goblin_camp(&mut tiles, &mut rng),
        LevelKind::SpiderHollow => generate_spider_hollow(&mut tiles, &mut rng),
    };
    add_walls_around_open_tiles(&mut tiles);
    let (sx, sy) = stairs_location(&rooms, &tiles);
    if rooms.len() > 1 {
        tiles[sy * W + sx] = TILE_STAIRS;
    }
    if depth >= 2 && rng.next_u32() % 100 < 30 {
        if let Some(treasure) = generate_treasure_room(&mut tiles, &rooms, &mut rng) {
            rooms.push(treasure);
        }
    }
    let lit = build_lit_map(&tiles, &rooms);
    (tiles, rooms, (sx, sy), level_kind, lit)
}

/// Carve a tiny off-path treasure room reached by a hidden-door tunnel. Returns
/// `None` when no clear rock footprint and straight tunnel fit on this level.
fn generate_treasure_room<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    rng: &mut R,
) -> Option<Room> {
    if rooms.is_empty() {
        return None;
    }
    for _ in 0..300 {
        let source = &rooms[(rng.next_u32() as usize) % rooms.len()];
        let side = rng.next_u32() % 4;
        let (wall_x, wall_y, dx, dy) = match side {
            0 => (
                source.x2,
                rand_range_i32(rng, source.y1 + 1, source.y2),
                1,
                0,
            ),
            1 => (
                source.x1,
                rand_range_i32(rng, source.y1 + 1, source.y2),
                -1,
                0,
            ),
            2 => (
                rand_range_i32(rng, source.x1 + 1, source.x2),
                source.y2,
                0,
                1,
            ),
            _ => (
                rand_range_i32(rng, source.x1 + 1, source.x2),
                source.y1,
                0,
                -1,
            ),
        };
        if wall_x <= 0
            || wall_y <= 0
            || wall_x >= W as i32 - 1
            || wall_y >= H as i32 - 1
        {
            continue;
        }
        let wall_index = wall_y as usize * W + wall_x as usize;
        if tiles[wall_index] != TILE_WALL {
            continue;
        }
        let inner_x = wall_x - dx;
        let inner_y = wall_y - dy;
        if inner_x <= 0
            || inner_y <= 0
            || inner_x >= W as i32 - 1
            || inner_y >= H as i32 - 1
            || !is_room_floor(tiles[inner_y as usize * W + inner_x as usize])
        {
            continue;
        }
        let tunnel_len = rand_range_i32(rng, 4, 13);
        let mut tunnel_ok = true;
        for step in 1..=tunnel_len {
            let x = wall_x + dx * step;
            let y = wall_y + dy * step;
            if x <= 0 || y <= 0 || x >= W as i32 - 1 || y >= H as i32 - 1 {
                tunnel_ok = false;
                break;
            }
            if tiles[y as usize * W + x as usize] != TILE_ROCK {
                tunnel_ok = false;
                break;
            }
        }
        if tunnel_ok {
            let is_open = |tile: u8| {
                is_walkable_tile(tile)
                    || matches!(tile, TILE_DOOR | TILE_DOOR_OPEN | TILE_HIDDEN_DOOR)
            };
            'tunnel_isolation: for step in 1..=tunnel_len {
                let x = wall_x + dx * step;
                let y = wall_y + dy * step;
                for ny in (y - 1)..=(y + 1) {
                    for nx in (x - 1)..=(x + 1) {
                        if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                            continue;
                        }
                        if is_open(tiles[ny as usize * W + nx as usize]) {
                            tunnel_ok = false;
                            break 'tunnel_isolation;
                        }
                    }
                }
            }
        }
        if !tunnel_ok {
            continue;
        }
        let end_x = wall_x + dx * tunnel_len;
        let end_y = wall_y + dy * tunnel_len;
        let candidates = if dx != 0 {
            [(end_x + if dx > 0 { 1 } else { -4 }, end_y - 1),
             (end_x + if dx > 0 { 1 } else { -4 }, end_y - 2)]
        } else {
            [(end_x - 1, end_y + if dy > 0 { 1 } else { -4 }),
             (end_x - 2, end_y + if dy > 0 { 1 } else { -4 })]
        };
        for (fx0, fy0) in candidates {
            if fx0 <= 0
                || fy0 <= 0
                || fx0 + 3 >= W as i32 - 1
                || fy0 + 3 >= H as i32 - 1
            {
                continue;
            }
            let mut footprint_ok = true;
            for y in fy0..=fy0 + 3 {
                for x in fx0..=fx0 + 3 {
                    if tiles[y as usize * W + x as usize] != TILE_ROCK {
                        footprint_ok = false;
                    }
                }
            }
            let is_open = |tile: u8| {
                is_walkable_tile(tile)
                    || matches!(tile, TILE_DOOR | TILE_DOOR_OPEN | TILE_HIDDEN_DOOR)
            };
            if footprint_ok {
                'footprint_isolation: for y in (fy0 - 1)..=(fy0 + 4) {
                    for x in (fx0 - 1)..=(fx0 + 4) {
                        if x >= fx0 && x <= fx0 + 3 && y >= fy0 && y <= fy0 + 3 {
                            continue;
                        }
                        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                            continue;
                        }
                        if is_open(tiles[y as usize * W + x as usize]) {
                            footprint_ok = false;
                            break 'footprint_isolation;
                        }
                    }
                }
            }
            if !footprint_ok {
                continue;
            }
            for y in fy0..=fy0 + 3 {
                for x in fx0..=fx0 + 3 {
                    let interior = x > fx0 && x < fx0 + 3 && y > fy0 && y < fy0 + 3;
                    tiles[y as usize * W + x as usize] = if interior {
                        TILE_ROOM
                    } else {
                        TILE_WALL
                    };
                }
            }
            for step in 1..=tunnel_len {
                let x = wall_x + dx * step;
                let y = wall_y + dy * step;
                tiles[y as usize * W + x as usize] = TILE_CORRIDOR;
            }
            tiles[wall_index] = TILE_HIDDEN_DOOR;
            let near_x = wall_x + dx * (tunnel_len + 1);
            let near_y = wall_y + dy * (tunnel_len + 1);
            tiles[near_y as usize * W + near_x as usize] = TILE_CORRIDOR;
            let mut room = Room::new(fx0, fy0, 3, 3);
            room.treasure = true;
            room.lit = true;
            return Some(room);
        }
    }
    None
}

fn build_lit_map(tiles: &[u8], rooms: &[Room]) -> Vec<bool> {
    let mut lit = vec![false; W * H];
    for room in rooms {
        if !room.lit || room.x2 <= room.x1 + 1 || room.y2 <= room.y1 + 1 {
            continue;
        }
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                let index = (y as usize) * W + x as usize;
                if !matches!(tiles[index], TILE_WALL | TILE_ROCK) {
                    lit[index] = true;
                }
            }
        }
    }
    lit
}

fn stairs_location(rooms: &[Room], tiles: &[u8]) -> (usize, usize) {
    let last_room = rooms.iter().rev().find(|room| !room.treasure);
    let preferred = last_room.map(Room::center).unwrap_or((2, 2));
    let px = preferred.0.clamp(1, W as i32 - 2) as usize;
    let py = preferred.1.clamp(1, H as i32 - 2) as usize;
    if last_room.is_none() || is_room_floor(tiles[py * W + px]) {
        return (px, py);
    }
    if let Some(room) = last_room {
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                if is_room_floor(tiles[(y as usize) * W + x as usize]) {
                    return (x as usize, y as usize);
                }
            }
        }
    }
    (px, py)
}

fn carve_ellipse(
    tiles: &mut [u8],
    bounds: &Room,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
) {
    if rx <= 0 || ry <= 0 {
        return;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    for y in (bounds.y1 + 1)..bounds.y2 {
        for x in (bounds.x1 + 1)..bounds.x2 {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                tiles[(y as usize) * W + x as usize] = TILE_ROOM;
            }
        }
    }
}

fn carve_circle(tiles: &mut [u8], bounds: &Room, cx: i32, cy: i32, radius: i32) {
    if radius <= 0 {
        return;
    }
    let r2 = radius * radius;
    for y in (bounds.y1 + 1)..bounds.y2 {
        for x in (bounds.x1 + 1)..bounds.x2 {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r2 {
                tiles[(y as usize) * W + x as usize] = TILE_ROOM;
            }
        }
    }
}

fn generate_cavern_base<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let mut entrance = Room::new(4, 11, 10, 8);
    let mut camp = Room::new(18, 4, 38, 23);
    entrance.lit = true;
    camp.lit = false;
    carve_room(tiles, &entrance);

    // Carve a large irregular cavern rather than a rectangular room.
    carve_ellipse(tiles, &camp, 37, 15, 14, 8);
    carve_circle(tiles, &camp, 29, 11, 4);
    carve_circle(tiles, &camp, 45, 11, 5);
    carve_circle(tiles, &camp, 31, 20, 4);
    carve_circle(tiles, &camp, 45, 20, 4);

    // A few natural stone pillars break up the cavern floor.
    for &(px, py) in &[(30, 14), (44, 14), (36, 21), (41, 8)] {
        let index = (py as usize) * W + px as usize;
        if tiles[index] == TILE_ROOM {
            tiles[index] = TILE_ROCK;
        }
    }

    // Connect the entrance chamber to the cavern with a doorway and tunnel.
    set_door_tile(tiles, 14, 15, rng);
    carve_h_tunnel(tiles, 15, 23, 15);
    vec![entrance, camp]
}

fn generate_goblin_camp<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let rooms = generate_cavern_base(tiles, rng);
    let camp = rooms[1];
    for &(fx, fy) in &[(30, 11), (44, 19), (36, 22)] {
        let index = (fy as usize) * W + fx as usize;
        if tiles[index] == TILE_ROOM {
            tiles[index] = TILE_CAMPFIRE;
        }
    }
    for y in (camp.y1 + 1)..camp.y2 {
        for x in (camp.x1 + 1)..camp.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 22 {
                tiles[index] = TILE_BONES;
            }
        }
    }
    rooms
}

fn generate_spider_hollow<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let rooms = generate_cavern_base(tiles, rng);
    let camp = rooms[1];
    for y in (camp.y1 + 1)..camp.y2 {
        for x in (camp.x1 + 1)..camp.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM {
                let roll = rng.next_u32() % 100;
                if roll < 14 {
                    tiles[index] = TILE_BONES;
                } else if roll < 68 {
                    tiles[index] = TILE_WEB;
                }
            }
        }
    }
    rooms
}

fn generate_nethackish_rooms<R: RngCore>(
    tiles: &mut [u8],
    depth: u32,
    rng: &mut R,
) -> Vec<Room> {
    let mut rooms: Vec<Room> = Vec::new();
    let mut grid_slots: [Option<usize>; GRID_W * GRID_H] = [None; GRID_W * GRID_H];

    let cell_w = W as i32 / GRID_W as i32;
    let cell_h = H as i32 / GRID_H as i32;

    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            // NetHack-like: some rooms missing.
            if (rng.next_u32() % 100) < 28 {
                continue;
            }

            let region_x0 = gx as i32 * cell_w + 1;
            let region_y0 = gy as i32 * cell_h + 1;
            let region_x1 = if gx == GRID_W - 1 {
                W as i32 - 2
            } else {
                (gx as i32 + 1) * cell_w - 2
            };
            let region_y1 = if gy == GRID_H - 1 {
                H as i32 - 2
            } else {
                (gy as i32 + 1) * cell_h - 2
            };

            let max_w = (region_x1 - region_x0 - 1).max(MIN_ROOM_W);
            let max_h = (region_y1 - region_y0 - 1).max(MIN_ROOM_H);
            if max_w < MIN_ROOM_W || max_h < MIN_ROOM_H {
                continue;
            }

            let room_w = rand_range_i32(rng, MIN_ROOM_W, max_w + 1);
            let room_h = rand_range_i32(rng, MIN_ROOM_H, max_h + 1);
            let room_x = rand_range_i32(rng, region_x0, region_x1 - room_w + 2);
            let room_y = rand_range_i32(rng, region_y0, region_y1 - room_h + 2);

            let mut room = Room::new(room_x, room_y, room_w, room_h);
            // The starting room is always lit; other rooms are a mix of lit
            // and dark so both light sources and darkvision matter.
            room.lit = rooms.is_empty() || rng.next_u32() % 2 == 0;

            // Hard guarantee: rooms are never adjacent (at least one tile gap).
            if rooms.iter().any(|other| room.intersects_with_gap(other, 1)) {
                continue;
            }

            carve_room(tiles, &room);
            let room_index = rooms.len();
            rooms.push(room);
            grid_slots[gy * GRID_W + gx] = Some(room_index);
        }
    }

    // Ensure at least one room exists.
    if rooms.is_empty() {
        let mut fallback = Room::new((W as i32 / 2) - 4, (H as i32 / 2) - 3, 8, 6);
        fallback.lit = true;
        carve_room(tiles, &fallback);
        rooms.push(fallback);
        return rooms;
    }

    connect_room_grid(tiles, &rooms, &grid_slots, rng);
    assign_special_rooms(tiles, &mut rooms, depth, rng);
    rooms
}

fn assign_special_rooms<R: RngCore>(
    tiles: &mut [u8],
    rooms: &mut [Room],
    depth: u32,
    rng: &mut R,
) {
    if rooms.len() < 3 {
        return;
    }
    let high_level = depth >= 8;
    let chance = if high_level {
        100
    } else {
        (20 + depth * 3).min(55)
    };
    if rng.next_u32() % 100 >= chance {
        return;
    }

    let mut themes: Vec<RoomTheme> = Vec::new();
    if high_level {
        for theme in HIGH_LEVEL_ROOM_THEMES {
            if room_theme_min_depth(theme).map(|min| depth >= min).unwrap_or(false) {
                themes.push(theme);
            }
        }
    } else {
        if depth >= 2 {
            themes.push(RoomTheme::GoblinBurrow);
        }
        if depth >= 3 {
            themes.push(RoomTheme::SpiderNest);
        }
        if depth >= 4 {
            if legendary_id_by_name("Medusa").is_some() {
                themes.push(RoomTheme::MedusaGallery);
            }
            themes.push(RoomTheme::MinotaurMaze);
        }
        if depth >= 6 {
            themes.push(RoomTheme::LichCrypt);
        }
    }
    if themes.is_empty() {
        return;
    }

    let start_theme = (rng.next_u32() as usize) % themes.len();
    for offset in 0..themes.len() {
        let theme = themes[(start_theme + offset) % themes.len()];
        let (min_width, min_height) = match theme {
            RoomTheme::MedusaGallery => (7, 5),
            RoomTheme::MinotaurMaze => (8, 5),
            RoomTheme::LichCrypt => (7, 5),
            RoomTheme::SpiderNest => (6, 4),
            RoomTheme::GoblinBurrow => (7, 5),
            RoomTheme::DragonRoost => (8, 6),
            RoomTheme::WraithCrypt => (7, 5),
            RoomTheme::SpiderQueenLair => (7, 5),
            RoomTheme::OgrePit => (7, 5),
            RoomTheme::FallenChapel => (7, 5),
            RoomTheme::InfernalForge => (7, 5),
            RoomTheme::FrostCavern => (8, 5),
            RoomTheme::ManticoreAerie => (7, 5),
            RoomTheme::SphinxSanctum => (7, 5),
            RoomTheme::DeathlessTomb => (7, 5),
            RoomTheme::Ordinary => (0, 0),
        };
        let mut candidates: Vec<usize> = Vec::new();
        for index in 1..rooms.len().saturating_sub(1) {
            let room = &rooms[index];
            if room.x2 - room.x1 >= min_width
                && room.y2 - room.y1 >= min_height
                && room.theme == RoomTheme::Ordinary
            {
                candidates.push(index);
            }
        }
        if candidates.is_empty() {
            continue;
        }
        let index = candidates[(rng.next_u32() as usize) % candidates.len()];
        rooms[index].theme = theme;
        match theme {
            RoomTheme::MedusaGallery => decorate_medusa_gallery(tiles, &rooms[index]),
            RoomTheme::MinotaurMaze => decorate_minotaur_maze(tiles, &rooms[index], rng),
            RoomTheme::LichCrypt => decorate_lich_crypt(tiles, &rooms[index], rng),
            RoomTheme::SpiderNest => decorate_spider_nest(tiles, &rooms[index], rng),
            RoomTheme::GoblinBurrow => decorate_goblin_burrow(tiles, &rooms[index], rng),
            RoomTheme::DragonRoost => decorate_dragon_roost(tiles, &rooms[index], rng),
            RoomTheme::WraithCrypt | RoomTheme::DeathlessTomb => {
                decorate_lich_crypt(tiles, &rooms[index], rng)
            }
            RoomTheme::SpiderQueenLair => decorate_spider_nest(tiles, &rooms[index], rng),
            RoomTheme::OgrePit => decorate_scatter(tiles, &rooms[index], rng, 35, TILE_BONES),
            RoomTheme::FallenChapel | RoomTheme::SphinxSanctum => {
                decorate_medusa_gallery(tiles, &rooms[index]);
                decorate_scatter(tiles, &rooms[index], rng, 15, TILE_BONES);
            }
            RoomTheme::InfernalForge => decorate_infernal_forge(tiles, &rooms[index], rng),
            RoomTheme::FrostCavern => {
                decorate_scatter(tiles, &rooms[index], rng, 35, TILE_WEB);
                decorate_scatter(tiles, &rooms[index], rng, 15, TILE_BONES);
            }
            RoomTheme::ManticoreAerie => {
                decorate_scatter(tiles, &rooms[index], rng, 30, TILE_BONES);
                decorate_scatter(tiles, &rooms[index], rng, 20, TILE_WEB);
            }
            RoomTheme::Ordinary => {}
        }
        return;
    }
}

fn decorate_medusa_gallery(tiles: &mut [u8], room: &Room) {
    // Keep the outer interior ring clear so every door remains reachable,
    // then arrange statues in a spaced grid through the middle of the room.
    let x_start = room.x1 + 2;
    let x_end = room.x2 - 1;
    let y_start = room.y1 + 2;
    let y_end = room.y2 - 1;
    for y in y_start..y_end {
        for x in x_start..x_end {
            if (x - x_start) % 2 == 0 && (y - y_start) % 2 == 0 {
                let index = (y as usize) * W + x as usize;
                if tiles[index] == TILE_ROOM {
                    tiles[index] = TILE_STATUE;
                }
            }
        }
    }
}

fn decorate_lich_crypt<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    // A bone-strewn floor with a grid of gravestones in the inner chamber.
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 32 {
                tiles[index] = TILE_BONES;
            }
        }
    }
    let x_start = room.x1 + 2;
    let x_end = room.x2 - 1;
    let y_start = room.y1 + 2;
    let y_end = room.y2 - 1;
    for y in y_start..y_end {
        for x in x_start..x_end {
            if (x - x_start) % 2 == 0 && (y - y_start) % 2 == 0 {
                let index = (y as usize) * W + x as usize;
                if is_room_floor(tiles[index]) {
                    tiles[index] = TILE_GRAVE;
                }
            }
        }
    }
}

fn decorate_spider_nest<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 62 {
                tiles[index] = TILE_WEB;
            }
        }
    }
}

fn decorate_goblin_burrow<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    let (cx, cy) = room.center();
    let fire_index = (cy as usize) * W + cx as usize;
    if cx > room.x1 && cx < room.x2 && cy > room.y1 && cy < room.y2 {
        tiles[fire_index] = TILE_CAMPFIRE;
        if cx + 2 < room.x2 {
            let second = (cy as usize) * W + (cx + 2) as usize;
            if tiles[second] == TILE_ROOM {
                tiles[second] = TILE_CAMPFIRE;
            }
        }
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 28 {
                tiles[index] = TILE_BONES;
            }
        }
    }
}

fn decorate_scatter<R: RngCore>(
    tiles: &mut [u8],
    room: &Room,
    rng: &mut R,
    chance: u32,
    tile_kind: u8,
) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < chance {
                tiles[index] = tile_kind;
            }
        }
    }
}

fn decorate_dragon_roost<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    decorate_goblin_burrow(tiles, room, rng);
    decorate_scatter(tiles, room, rng, 25, TILE_BONES);
}

fn decorate_infernal_forge<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    decorate_goblin_burrow(tiles, room, rng);
    let (cx, cy) = room.center();
    for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        let x = cx + dx;
        let y = cy + dy;
        if x > room.x1 && x < room.x2 && y > room.y1 && y < room.y2 {
            let index = (y as usize) * W + x as usize;
            if is_room_floor(tiles[index]) {
                tiles[index] = TILE_CAMPFIRE;
            }
        }
    }
}

fn decorate_minotaur_maze<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    // Fill the interior with wall, then carve a randomized depth-first maze
    // on an odd-spaced grid. The room boundary remains intact (and doors are
    // preserved) so the maze reads as a distinct room.
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            tiles[(y as usize) * W + x as usize] = TILE_WALL;
        }
    }

    let interior_w = (room.x2 - room.x1 - 1) as usize;
    let interior_h = (room.y2 - room.y1 - 1) as usize;
    let cols = (interior_w + 1) / 2;
    let rows = (interior_h + 1) / 2;
    let mut visited = vec![false; cols * rows];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let start = (
        (rng.next_u32() as usize) % cols,
        (rng.next_u32() as usize) % rows,
    );
    let cell_x = |cx: usize| room.x1 + 1 + 2 * cx as i32;
    let cell_y = |cy: usize| room.y1 + 1 + 2 * cy as i32;
    let carve = |tiles: &mut [u8], x: i32, y: i32| {
        tiles[(y as usize) * W + x as usize] = TILE_ROOM;
    };
    visited[start.1 * cols + start.0] = true;
    carve(tiles, cell_x(start.0), cell_y(start.1));
    stack.push(start);

    let mut dirs = [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)];
    while let Some(&(cx, cy)) = stack.last() {
        for i in (1..dirs.len()).rev() {
            let j = (rng.next_u32() as usize) % (i + 1);
            dirs.swap(i, j);
        }
        let mut advanced = false;
        for (dx, dy) in dirs {
            let nx = cx as i32 + dx;
            let ny = cy as i32 + dy;
            if nx < 0 || ny < 0 || nx >= cols as i32 || ny >= rows as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if visited[ny * cols + nx] {
                continue;
            }
            let x = cell_x(cx);
            let y = cell_y(cy);
            carve(tiles, x + dx, y + dy);
            carve(tiles, cell_x(nx), cell_y(ny));
            visited[ny * cols + nx] = true;
            stack.push((nx, ny));
            advanced = true;
            break;
        }
        if !advanced {
            stack.pop();
        }
    }

    // Make sure the room's boundary is solid wall except for its doors. This
    // also covers boundary tiles that were not adjacent to a carved cell.
    for x in room.x1..=room.x2 {
        for y in [room.y1, room.y2] {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROCK {
                tiles[index] = TILE_WALL;
            }
        }
    }
    for y in room.y1..=room.y2 {
        for x in [room.x1, room.x2] {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROCK {
                tiles[index] = TILE_WALL;
            }
        }
    }

    // Every door needs a route into the maze; carve the shortest path from the
    // door's inner neighbour to the nearest existing maze corridor.
    for y in room.y1..=room.y2 {
        for x in room.x1..=room.x2 {
            if x != room.x1 && x != room.x2 && y != room.y1 && y != room.y2 {
                continue;
            }
            let index = (y as usize) * W + x as usize;
            if !matches!(tiles[index], TILE_DOOR | TILE_DOOR_OPEN | TILE_HIDDEN_DOOR) {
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
            connect_maze_entrance(tiles, room, ix, iy);
        }
    }
}

fn connect_maze_entrance(tiles: &mut [u8], room: &Room, ix: i32, iy: i32) {
    let interior_x0 = room.x1 + 1;
    let interior_y0 = room.y1 + 1;
    let interior_w = (room.x2 - room.x1 - 1) as usize;
    let interior_h = (room.y2 - room.y1 - 1) as usize;
    if interior_w == 0 || interior_h == 0 {
        return;
    }
    let local = |x: i32, y: i32| {
        ((y - interior_y0) as usize) * interior_w + (x - interior_x0) as usize
    };
    if tiles[(iy as usize) * W + ix as usize] == TILE_ROOM {
        return;
    }
    let mut previous: Vec<Option<(i32, i32)>> = vec![None; interior_w * interior_h];
    let mut queue: Vec<(i32, i32)> = Vec::new();
    queue.push((ix, iy));
    previous[local(ix, iy)] = Some((ix, iy));
    let mut head = 0usize;
    let mut target: Option<(i32, i32)> = None;
    while head < queue.len() {
        let (cx, cy) = queue[head];
        head += 1;
        if (cx, cy) != (ix, iy)
            && tiles[(cy as usize) * W + cx as usize] == TILE_ROOM
        {
            target = Some((cx, cy));
            break;
        }
        for (dx, dy) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
            let nx = cx + dx;
            let ny = cy + dy;
            if nx < interior_x0
                || ny < interior_y0
                || nx >= interior_x0 + interior_w as i32
                || ny >= interior_y0 + interior_h as i32
            {
                continue;
            }
            let slot = &mut previous[local(nx, ny)];
            if slot.is_none() {
                *slot = Some((cx, cy));
                queue.push((nx, ny));
            }
        }
    }
    if let Some((mut tx, mut ty)) = target {
        loop {
            tiles[(ty as usize) * W + tx as usize] = TILE_ROOM;
            if (tx, ty) == (ix, iy) {
                break;
            }
            match previous[local(tx, ty)] {
                Some((px, py)) => {
                    tx = px;
                    ty = py;
                }
                None => break,
            }
        }
    } else {
        // Defensive fallback: at least connect the door to the room center.
        let (cx, cy) = room.center();
        tiles[(iy as usize) * W + ix as usize] = TILE_ROOM;
        tiles[(cy as usize) * W + cx as usize] = TILE_ROOM;
    }
}

fn connect_room_grid<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    grid_slots: &[Option<usize>; GRID_W * GRID_H],
    rng: &mut R,
) {
    let mut edges: Vec<(usize, usize)> = Vec::new();

    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let idx = gy * GRID_W + gx;
            let Some(a) = grid_slots[idx] else { continue };

            if gx + 1 < GRID_W {
                if let Some(b) = grid_slots[gy * GRID_W + (gx + 1)] {
                    edges.push((a, b));
                }
            }
            if gy + 1 < GRID_H {
                if let Some(b) = grid_slots[(gy + 1) * GRID_W + gx] {
                    edges.push((a, b));
                }
            }
        }
    }

    shuffle_edges(&mut edges, rng);

    // Spanning connectivity first.
    let mut uf = UnionFind::new(rooms.len());
    let mut used: Vec<(usize, usize)> = Vec::new();
    for &(a, b) in &edges {
        if uf.union(a, b) {
            used.push((a, b));
        }
    }

    // Hard guarantee: if the grid graph ended up split, bridge the
    // remaining components by linking nearest room pairs.
    while !all_rooms_connected(&mut uf, rooms.len()) {
        let mut best_pair: Option<(usize, usize, i32)> = None;

        for a in 0..rooms.len() {
            for b in (a + 1)..rooms.len() {
                if uf.find(a) == uf.find(b) {
                    continue;
                }
                let distance = room_center_distance(&rooms[a], &rooms[b]);
                match best_pair {
                    Some((_, _, best_distance)) if distance >= best_distance => {}
                    _ => best_pair = Some((a, b, distance)),
                }
            }
        }

        let Some((a, b, _)) = best_pair else { break };
        if uf.union(a, b) {
            used.push((a, b));
        }
    }

    // Add a few extra links for loops (NetHack-ish feel).
    for &(a, b) in &edges {
        if used.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a)) {
            continue;
        }
        if (rng.next_u32() % 100) < 30 {
            used.push((a, b));
        }
    }

    for (a, b) in used {
        carve_room_link(tiles, &rooms[a], &rooms[b], rng);
    }
}

fn all_rooms_connected(uf: &mut UnionFind, room_count: usize) -> bool {
    if room_count <= 1 {
        return true;
    }
    let root0 = uf.find(0);
    for index in 1..room_count {
        if uf.find(index) != root0 {
            return false;
        }
    }
    true
}

fn room_center_distance(a: &Room, b: &Room) -> i32 {
    let (ax, ay) = a.center();
    let (bx, by) = b.center();
    (ax - bx).abs() + (ay - by).abs()
}

fn carve_room_link<R: RngCore>(tiles: &mut [u8], a: &Room, b: &Room, rng: &mut R) {
    let a_door = a.random_door_towards(b, rng);
    let b_door = b.random_door_towards(a, rng);

    set_door_tile(tiles, a_door.wall_x, a_door.wall_y, rng);
    set_door_tile(tiles, b_door.wall_x, b_door.wall_y, rng);

    // Corridor starts just outside each room wall (single contact with room),
    // then moves outward before turning to avoid wall-hugging runs.
    let mut x1 = a_door.wall_x + a_door.out_dx;
    let mut y1 = a_door.wall_y + a_door.out_dy;
    let mut x2 = b_door.wall_x + b_door.out_dx;
    let mut y2 = b_door.wall_y + b_door.out_dy;

    set_corridor_floor(tiles, x1, y1);
    set_corridor_floor(tiles, x2, y2);

    // One extra step away from each wall before the long run. A door can face
    // the map edge, so stay inside it: squares outside are silently skipped,
    // which would leave a gap in the corridor.
    x1 = (x1 + a_door.out_dx).clamp(1, W as i32 - 2);
    y1 = (y1 + a_door.out_dy).clamp(1, H as i32 - 2);
    x2 = (x2 + b_door.out_dx).clamp(1, W as i32 - 2);
    y2 = (y2 + b_door.out_dy).clamp(1, H as i32 - 2);

    set_corridor_floor(tiles, x1, y1);
    set_corridor_floor(tiles, x2, y2);

    if (rng.next_u32() & 1) == 0 {
        carve_h_tunnel(tiles, x1, x2, y1);
        carve_v_tunnel(tiles, y1, y2, x2);
    } else {
        carve_v_tunnel(tiles, y1, y2, x1);
        carve_h_tunnel(tiles, x1, x2, y2);
    }
}

fn shuffle_edges<R: RngCore>(edges: &mut [(usize, usize)], rng: &mut R) {
    let len = edges.len();
    for i in (1..len).rev() {
        let j = (rng.next_u32() as usize) % (i + 1);
        edges.swap(i, j);
    }
}

struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        let mut parent = Vec::with_capacity(size);
        for index in 0..size {
            parent.push(index);
        }
        Self {
            parent,
            rank: vec![0; size],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let p = self.parent[x];
        if p != x {
            let root = self.find(p);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }

        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else if self.rank[ra] > self.rank[rb] {
            self.parent[rb] = ra;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] = self.rank[ra].saturating_add(1);
        }
        true
    }
}

fn carve_room(tiles: &mut [u8], room: &Room) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            set_room_floor(tiles, x, y);
        }
    }
}

fn carve_h_tunnel(tiles: &mut [u8], x1: i32, x2: i32, y: i32) {
    let min_x = x1.min(x2);
    let max_x = x1.max(x2);
    for x in min_x..=max_x {
        set_corridor_floor(tiles, x, y);
    }
}

fn carve_v_tunnel(tiles: &mut [u8], y1: i32, y2: i32, x: i32) {
    let min_y = y1.min(y2);
    let max_y = y1.max(y2);
    for y in min_y..=max_y {
        set_corridor_floor(tiles, x, y);
    }
}

fn set_room_floor(tiles: &mut [u8], x: i32, y: i32) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    tiles[(y as usize) * W + (x as usize)] = TILE_ROOM;
}

fn set_corridor_floor(tiles: &mut [u8], x: i32, y: i32) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    let index = (y as usize) * W + (x as usize);
    if tiles[index] == TILE_ROCK {
        tiles[index] = TILE_CORRIDOR;
    }
}

fn set_door_tile<R: RngCore>(tiles: &mut [u8], x: i32, y: i32, rng: &mut R) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    let index = (y as usize) * W + (x as usize);
    if tiles[index] == TILE_ROCK || tiles[index] == TILE_WALL {
        let hidden = rng.next_u32() % 10 == 0;
        let open = rng.next_u32() % 2 == 0;
        tiles[index] = if hidden {
            TILE_HIDDEN_DOOR
        } else if open {
            TILE_DOOR_OPEN
        } else {
            TILE_DOOR
        };
    }
}

pub(super) fn is_opaque(tile: u8) -> bool {
    matches!(
        tile,
        TILE_WALL | TILE_HIDDEN_DOOR | TILE_ROCK | TILE_DOOR | TILE_STATUE | TILE_GRAVE
    )
}

pub(super) fn is_walkable_tile(tile: u8) -> bool {
    is_room_floor(tile) || matches!(tile, TILE_CORRIDOR | TILE_DOOR_OPEN | TILE_STAIRS)
}

pub(super) fn is_room_floor(tile: u8) -> bool {
    matches!(tile, TILE_ROOM | TILE_BONES | TILE_WEB)
}

fn add_walls_around_open_tiles(tiles: &mut [u8]) {
    let mut to_wall: Vec<usize> = Vec::new();

    for y in 1..(H - 1) {
        for x in 1..(W - 1) {
            let index = y * W + x;
            if !is_room_floor(tiles[index]) {
                continue;
            }

            for ny in (y - 1)..=(y + 1) {
                for nx in (x - 1)..=(x + 1) {
                    let nindex = ny * W + nx;
                    if tiles[nindex] == TILE_ROCK {
                        to_wall.push(nindex);
                    }
                }
            }
        }
    }

    for index in to_wall {
        tiles[index] = TILE_WALL;
    }
}

pub(super) fn rand_range_i32<R: RngCore>(rng: &mut R, min: i32, max: i32) -> i32 {
    let span = (max - min) as u32;
    min + (rng.next_u32() % span) as i32
}
