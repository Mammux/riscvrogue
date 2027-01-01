//! Light, line of sight, and explored squares.

use super::*;

pub(super) const FLAME_LIGHT_RADIUS: i32 = 2;
const CAMPFIRE_LIGHT_RADIUS: i32 = 3;

fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points: Vec<(i32, i32)> = Vec::new();

    let mut x = x0;
    let mut y = y0;

    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        points.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = err * 2;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }

    points
}

impl DungeonState {
    fn illuminate_around(
        &self,
        illuminated: &mut [bool],
        cx: i32,
        cy: i32,
        radius: i32,
    ) {
        if radius <= 0 {
            return;
        }
        let x0 = (cx - radius).max(0);
        let x1 = (cx + radius).min(W as i32 - 1);
        let y0 = (cy - radius).max(0);
        let y1 = (cy + radius).min(H as i32 - 1);
        let r2 = radius * radius;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                if self.has_line_of_sight(cx, cy, x, y) {
                    illuminated[(y as usize) * W + x as usize] = true;
                }
            }
        }
    }

    fn item_is_fire_light(item: &Item) -> bool {
        item.gear()
            .map(|gear| gear.kind.is_weapon() && gear.damage_type() == DamageType::Fire)
            .unwrap_or(false)
    }

    fn monster_is_fire_light(monster: &Monster) -> bool {
        monster.is_alive() && monster.kind.damage_type() == DamageType::Fire
    }

    pub(super) fn monster_is_visible_to_player(&self, x: usize, y: usize) -> bool {
        if x >= W || y >= H {
            return false;
        }
        self.compute_visibility()[y * W + x]
    }

    pub(super) fn compute_visibility(&self) -> Vec<bool> {
        let mut visible = vec![false; W * H];
        let px = self.px as i32;
        let py = self.py as i32;

        // Illumination map: player-held light plus independent flames.
        let mut illuminated = vec![false; W * H];
        let radius = self.light_radius();
        if radius > 0 {
            let r2 = radius * radius;
            let x0 = (px - radius).max(0);
            let x1 = (px + radius).min(W as i32 - 1);
            let y0 = (py - radius).max(0);
            let y1 = (py + radius).min(H as i32 - 1);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let dx = x - px;
                    let dy = y - py;
                    if dx * dx + dy * dy <= r2 {
                        illuminated[(y as usize) * W + x as usize] = true;
                    }
                }
            }
        }
        for y in 0..H {
            for x in 0..W {
                if self.tiles[y * W + x] == TILE_CAMPFIRE {
                    self.illuminate_around(
                        &mut illuminated,
                        x as i32,
                        y as i32,
                        CAMPFIRE_LIGHT_RADIUS,
                    );
                }
            }
        }
        for item in &self.items {
            if Self::item_is_fire_light(item) {
                self.illuminate_around(
                    &mut illuminated,
                    item.x as i32,
                    item.y as i32,
                    FLAME_LIGHT_RADIUS,
                );
            }
        }
        for monster in &self.monsters {
            if Self::monster_is_fire_light(monster) {
                self.illuminate_around(
                    &mut illuminated,
                    monster.x as i32,
                    monster.y as i32,
                    FLAME_LIGHT_RADIUS,
                );
            }
        }

        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                let tile = self.tiles[index];
                let target_visible =
                    !is_opaque(tile) || matches!(tile, TILE_STATUE | TILE_GRAVE);
                if !target_visible {
                    continue;
                }
                // Lit room squares need only line of sight; dark squares need
                // line of sight and illumination from a light source.
                if !(self.lit[index] || illuminated[index]) {
                    continue;
                }
                if self.has_line_of_sight(px, py, x as i32, y as i32) {
                    visible[index] = true;
                }
            }
        }

        if self.blinded_turns > 0 {
            for value in visible.iter_mut() {
                *value = false;
            }
            for yy in (py - 1)..=(py + 1) {
                for xx in (px - 1)..=(px + 1) {
                    if xx < 0 || yy < 0 || xx >= W as i32 || yy >= H as i32 {
                        continue;
                    }
                    let index = (yy as usize) * W + xx as usize;
                    if !is_opaque(self.tiles[index]) || (xx == px && yy == py) {
                        visible[index] = true;
                    }
                }
            }
        }

        visible[self.py * W + self.px] = true;

        // Reveal walls that border a visible open square (floor, corridor,
        // door, or stairs). Never expand from another wall: otherwise a wall
        // at the edge of sight can expose a whole panel of walls with no
        // visible floor or hallway next to it.
        let mut reveal = Vec::new();
        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                if !matches!(
                    self.tiles[index],
                    TILE_WALL | TILE_HIDDEN_DOOR | TILE_DOOR
                ) {
                    continue;
                }
                let mut borders_visible_open = false;
                let mut borders_visible_open_orthogonal = false;
                let mut next_to_hidden_door = false;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && nx < W as i32 && ny < H as i32 {
                            let neighbour = (ny as usize) * W + nx as usize;
                            if self.tiles[neighbour] == TILE_HIDDEN_DOOR {
                                next_to_hidden_door = true;
                            }
                            if visible[neighbour] && !is_opaque(self.tiles[neighbour]) {
                                borders_visible_open = true;
                                if dx == 0 || dy == 0 {
                                    borders_visible_open_orthogonal = true;
                                }
                            }
                        }
                    }
                }
                // Do not light up the wall tiles beside a still-hidden door
                // just because they are diagonally near a visible floor tile;
                // they only appear once the door is found and revealed.
                let should_reveal = if next_to_hidden_door {
                    borders_visible_open_orthogonal
                } else {
                    borders_visible_open
                };
                if should_reveal {
                    reveal.push(index);
                }
            }
        }
        for index in reveal {
            visible[index] = true;
        }
        visible
    }

    pub(super) fn update_explored(&mut self, visibility: &[bool]) {
        for (index, &is_visible) in visibility.iter().enumerate() {
            if is_visible {
                self.explored[index] = true;
            }
        }
    }

    pub(super) fn has_line_of_sight(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let points = bresenham_line(x0, y0, x1, y1);
        for (index, &(x, y)) in points.iter().enumerate() {
            if index == 0 {
                continue;
            }
            if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                return false;
            }

            let tile = self.tiles[(y as usize) * W + (x as usize)];
            if is_opaque(tile) {
                // Target opaque tile is still visible; beyond it is not.
                return x == x1 && y == y1;
            }
        }
        true
    }

    pub(super) fn light_radius(&self) -> i32 {
        let gear_light: i32 = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.light_radius())
            .sum();
        gear_light
            + if self.light_spell_turns > 0 { 5 } else { 0 }
            + if self.class_path == Some(ClassPath::Bishop) {
                2
            } else {
                0
            }
    }

    pub(super) fn monster_in_sight(&self) -> bool {
        let visibility = self.compute_visibility();
        self.monsters
            .iter()
            .any(|monster| {
                monster.is_alive()
                    && !monster.friendly
                    && visibility[monster.y * W + monster.x]
            })
    }
}
