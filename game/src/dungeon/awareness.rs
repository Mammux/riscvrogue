//! Stealth, monster awareness, and noise propagation.

use super::*;

impl DungeonState {
    pub(crate) fn stealth_rating(&self) -> i32 {
        let mut rating = self.dexterity.max(0) / 2;
        rating += match self.class {
            CharacterClass::Rogue => 3,
            CharacterClass::Ranger => 1,
            CharacterClass::Bard => 1,
            _ => 0,
        };
        if self.class_path == Some(ClassPath::Shadowdancer) {
            rating += 3;
        }
        if self.class_path == Some(ClassPath::Assassin) {
            rating += 1;
        }
        rating += self.boon_bonus(BoonEffect::Stealth).max(0);
        let armor_penalty: i32 = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.kind.armor_weight() as i32 * 2)
            .sum();
        rating -= armor_penalty;
        rating -= self.encumbrance_speed_penalty();
        rating.max(0)
    }

    pub(crate) fn noise_radius(&self, base: i32) -> i32 {
        let stealth = self.stealth_rating();
        let modifier = if stealth >= 8 {
            -1
        } else if stealth <= 4 {
            1
        } else {
            0
        };
        (base + modifier).max(1)
    }

    /// Deterministic loud alert (combat, shouts). Every hostile in radius
    /// becomes aware and sleepers wake.
    pub(super) fn alert_around(&mut self, origin: (usize, usize), radius: i32) {
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - origin.0 as i32).abs().max(
                        (monster.y as i32 - origin.1 as i32).abs(),
                    ) <= radius
            })
            .map(|(index, _)| index)
            .collect();
        let noise = Some((origin.0 as u8, origin.1 as u8));
        for index in targets {
            let asleep = self.monsters[index].sleep_turns > 0;
            self.monsters[index].last_noise = noise;
            if asleep {
                self.wake_monster(index);
            } else {
                self.monsters[index].awareness = AWARENESS_AWARE;
            }
        }
    }

    /// A quiet noise event (footsteps, doors, butchering). Nearby monsters roll
    /// perception against the player's stealth to advance awareness.
    pub(super) fn make_noise(&mut self, origin: (usize, usize), radius: i32) {
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && monster.awareness != AWARENESS_AWARE
                    && (monster.x as i32 - origin.0 as i32).abs().max(
                        (monster.y as i32 - origin.1 as i32).abs(),
                    ) <= radius
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            return;
        }
        let dc = 8 + self.stealth_rating() / 2;
        let depth_bonus = (self.depth / 2) as i32;
        let noise = Some((origin.0 as u8, origin.1 as u8));
        for index in targets {
            let awareness = self.monsters[index].awareness;
            let asleep = self.monsters[index].sleep_turns > 0;
            let roll = (self.rng.next_u32() % 20 + 1) as i32 + depth_bonus;
            if roll >= dc {
                self.monsters[index].last_noise = noise;
                if asleep {
                    self.wake_monster(index);
                } else {
                    self.monsters[index].awareness = AWARENESS_AWARE;
                }
            } else if awareness == AWARENESS_UNAWARE && roll + 3 >= dc {
                self.monsters[index].awareness = AWARENESS_SUSPICIOUS;
                self.monsters[index].last_noise = noise;
            }
        }
    }

    pub(super) fn suspicious_monster_turn(&mut self, index: usize) {
        if index >= self.monsters.len() || !self.monsters[index].is_alive() {
            return;
        }
        let (mx, my) = (self.monsters[index].x, self.monsters[index].y);
        let px = self.px;
        let py = self.py;
        if (mx as i32 - px as i32).abs().max((my as i32 - py as i32).abs()) <= 1 {
            self.monsters[index].awareness = AWARENESS_AWARE;
            self.monsters[index].last_noise = Some((px as u8, py as u8));
            return;
        }
        let Some((tx, ty)) = self.monsters[index].last_noise else {
            return;
        };
        let (tx, ty) = (tx as i32, ty as i32);
        let mut best: Option<(i32, i32, i32)> = None;
        for dy in -1..=1i32 {
            for dx in -1..=1i32 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = mx as i32 + dx;
                let ny = my as i32 + dy;
                if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                    continue;
                }
                if nx == px as i32 && ny == py as i32 {
                    continue;
                }
                if self.find_monster_at(nx as usize, ny as usize).is_some() {
                    continue;
                }
                let distance = (nx - tx).abs().max((ny - ty).abs());
                let current = (mx as i32 - tx).abs().max((my as i32 - ty).abs());
                if distance > current {
                    continue;
                }
                if self.tiles[(ny as usize) * W + nx as usize] == TILE_DOOR {
                    // Suspicious monsters can push doors open quietly.
                    self.tiles[(ny as usize) * W + nx as usize] = TILE_DOOR_OPEN;
                    self.monsters[index].x = nx as usize;
                    self.monsters[index].y = ny as usize;
                    return;
                }
                if !self.is_walkable(nx, ny) {
                    continue;
                }
                if best.map(|(_, _, d)| distance < d).unwrap_or(true) {
                    best = Some((dx, dy, distance));
                }
            }
        }
        if let Some((dx, dy, _)) = best {
            let nx = (mx as i32 + dx) as usize;
            let ny = (my as i32 + dy) as usize;
            self.monsters[index].x = nx;
            self.monsters[index].y = ny;
            if nx.abs_diff(self.px).max(ny.abs_diff(self.py)) <= 1 {
                self.monsters[index].awareness = AWARENESS_AWARE;
            }
        }
    }
}
