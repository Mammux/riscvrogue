//! What monsters and companions do on their turn.

use super::*;

impl DungeonState {
    fn try_faction_skirmish(
        &mut self,
        index: usize,
        mx: i32,
        my: i32,
        kind: MonsterKind,
        attack: i32,
        name: &'static str,
        proper: bool,
    ) -> bool {
        let player_distance = (self.px as i32 - mx)
            .abs()
            .max((self.py as i32 - my).abs());
        if player_distance > 8 {
            return false;
        }
        let attacker_faction = kind.faction();
        let mut target: Option<(usize, i32)> = None;
        for (other_index, other) in self.monsters.iter().enumerate() {
            if other_index == index || !other.is_alive() {
                continue;
            }
            let hostile_to_player = other.friendly;
            let rival_faction = !other.friendly && other.kind.faction() != attacker_faction;
            if !hostile_to_player && !rival_faction {
                continue;
            }
            let distance = (other.x as i32 - mx)
                .abs()
                .max((other.y as i32 - my).abs());
            if distance <= 1 && target.map(|(_, best)| distance < best).unwrap_or(true) {
                target = Some((other_index, distance));
            }
        }
        let Some((target_index, _)) = target else {
            return false;
        };
        let target_kind = self.monsters[target_index].kind;
        let target_name = self.monsters[target_index].name();
        let target_friendly = self.monsters[target_index].friendly;
        let target_x = self.monsters[target_index].x;
        let target_y = self.monsters[target_index].y;
        let mut damage = Dice::new(1, 6).roll(&mut self.rng) + (attack / 2).max(1);
        damage = (damage - target_kind.damage_soak()).max(0);
        self.monsters[target_index].hp -= damage;
        if damage > 0 {
            self.monsters[target_index].sleep_turns = 0;
        }
        let dead = self.monsters[target_index].hp <= 0;
        let subject = Self::monster_subject(name, proper);
        let target_ref = if target_friendly {
            alloc::format!("your {}", target_name)
        } else {
            alloc::format!("the {}", target_name)
        };
        self.set_message(&alloc::format!(
            "{} attacks {} for {} damage!",
            subject, target_ref, damage
        ));
        self.record_debug(alloc::format!(
            "{} attacked {} (different faction) for {} damage (hp {}).",
            capitalize(name),
            target_name,
            damage,
            self.monsters[target_index].hp.max(0)
        ));
        if dead {
            self.handle_monster_death(target_x, target_y, target_kind, target_name);
        }
        true
    }

    fn try_monster_spell(
        &mut self,
        index: usize,
        mx: i32,
        my: i32,
        px: i32,
        py: i32,
        kind: MonsterKind,
        name: &'static str,
        proper: bool,
    ) -> bool {
        let Some(spell) = kind.special_ability() else {
            return false;
        };
        let distance = (px - mx).abs().max((py - my).abs());
        let valid_target = distance >= 2
            && distance <= spell.range()
            && self.has_line_of_sight(mx, my, px, py);
        if self.monsters[index].windup > 0 {
            if !valid_target {
                return false;
            }
            if self.monsters[index].windup > 1 {
                self.monsters[index].windup -= 1;
                self.record_debug(alloc::format!(
                    "{} continues winding up {} ({} turn(s) left).",
                    capitalize(name),
                    spell.name(),
                    self.monsters[index].windup
                ));
                return true;
            }
            self.monsters[index].windup = 0;
            self.monsters[index].intent = 0;
            self.monsters[index].ability_cooldown = spell.cooldown();
            self.resolve_monster_spell(spell, mx, my, kind, name, proper);
            return true;
        }
        if self.monsters[index].ability_cooldown == 0 {
            self.monsters[index].intent = spell.id() + 1;
            self.monsters[index].windup = 2;
            if self.monster_is_visible_to_player(mx as usize, my as usize) {
                let subject = Self::monster_subject(name, proper);
                self.set_message(&alloc::format!(
                    "{} begins gathering power for {}!",
                    subject,
                    spell.name()
                ));
            }
            self.record_debug(alloc::format!(
                "{} began winding up {} (2 turns).",
                capitalize(name),
                spell.name()
            ));
            return true;
        }
        false
    }

    fn resolve_monster_spell(
        &mut self,
        spell: MonsterSpell,
        mx: i32,
        my: i32,
        kind: MonsterKind,
        name: &'static str,
        proper: bool,
    ) {
        let _ = (mx, my, kind);
        let depth = self.depth as i32;
        let subject = Self::monster_subject(name, proper);
        let msg;
        let debug;
        match spell {
            MonsterSpell::FireBolt
            | MonsterSpell::FireBreath
            | MonsterSpell::NecroticBolt
            | MonsterSpell::HolyBolt => {
                let (raw, damage_type) = match spell {
                    MonsterSpell::FireBolt => (
                        Dice::new(1, 6).roll(&mut self.rng) + depth / 3,
                        DamageType::Fire,
                    ),
                    MonsterSpell::FireBreath => (
                        Dice::new(2, 6).roll(&mut self.rng) + depth / 4,
                        DamageType::Fire,
                    ),
                    MonsterSpell::NecroticBolt => (
                        Dice::new(2, 6).roll(&mut self.rng) + depth / 2,
                        DamageType::Necrotic,
                    ),
                    MonsterSpell::HolyBolt => (
                        Dice::new(1, 8).roll(&mut self.rng) + depth / 3,
                        DamageType::Holy,
                    ),
                    _ => unreachable!(),
                };
                let (dealt, soak, halved) = self.mitigate_incoming(raw, damage_type);
                self.apply_damage(dealt);
                let verb = match spell {
                    MonsterSpell::FireBreath => "breathes fire at you",
                    MonsterSpell::NecroticBolt => "hurls a bolt of necrotic energy at you",
                    MonsterSpell::HolyBolt => "calls down a bolt of holy light",
                    _ => "hurls a bolt of fire at you",
                };
                let mut text = alloc::format!("{} {} for {} damage!", subject, verb, dealt);
                if dealt == 0 && soak > 0 {
                    text.push_str(" Your gear absorbs it.");
                } else if halved {
                    text.push_str(" Your resistance halves the damage.");
                }
                debug = alloc::format!(
                    "{} cast {} for {} raw {} damage; player took {} (soak {}, halved {}).",
                    capitalize(name),
                    spell.name(),
                    raw,
                    damage_type.label(),
                    dealt,
                    soak,
                    halved
                );
                msg = text;
            }
            MonsterSpell::Riddle => {
                if self.resistance_mask() & RESIST_MAGIC != 0 {
                    msg = alloc::format!(
                        "{} poses a confounding riddle, but your mind wards it off.",
                        subject
                    );
                    debug = alloc::format!(
                        "{} cast {} but magic resistance protected the player.",
                        capitalize(name),
                        spell.name()
                    );
                } else {
                    self.blinded_turns = self.blinded_turns.max(4);
                    msg = alloc::format!(
                        "{} poses a confounding riddle! You are blinded.",
                        subject
                    );
                    debug = alloc::format!(
                        "{} cast {}, blinding the player for 4 turns.",
                        capitalize(name),
                        spell.name()
                    );
                }
            }
            MonsterSpell::Wail => {
                let raw = Dice::new(1, 4).roll(&mut self.rng) + depth / 4;
                let (dealt, soak, halved) = self.mitigate_incoming(raw, DamageType::Necrotic);
                self.apply_damage(dealt);
                if self.resistance_mask() & RESIST_MAGIC == 0 {
                    self.confused_turns = self.confused_turns.max(3);
                    msg = alloc::format!(
                        "{} lets out a wailing cry for {} damage! You are confused.",
                        subject,
                        dealt
                    );
                } else {
                    msg = alloc::format!(
                        "{} lets out a wailing cry for {} damage, but your mind holds firm.",
                        subject,
                        dealt
                    );
                }
                debug = alloc::format!(
                    "{} cast {} for {} raw necrotic damage; player took {} (soak {}, halved {}).",
                    capitalize(name),
                    spell.name(),
                    raw,
                    dealt,
                    soak,
                    halved
                );
            }
        }
        self.set_message(&msg);
        self.record_debug(debug);
    }

    pub(super) fn monster_turn(&mut self, index: usize) {
        if index >= self.monsters.len() || !self.monsters[index].is_alive() {
            return;
        }
        if self.monsters[index].friendly {
            self.friendly_monster_turn(index);
            return;
        }
        if self.monsters[index].sleep_turns > 0 {
            self.monsters[index].sleep_turns -= 1;
            if self.monsters[index].intent != 0 || self.monsters[index].windup != 0 {
                self.monsters[index].intent = 0;
                self.monsters[index].windup = 0;
                self.record_debug(alloc::format!(
                    "{} fell asleep and lost its windup.",
                    capitalize(self.monsters[index].name())
                ));
            }
            return;
        }
        if self.monsters[index].awareness == AWARENESS_UNAWARE {
            return;
        }
        if self.monsters[index].awareness == AWARENESS_SUSPICIOUS {
            self.suspicious_monster_turn(index);
            return;
        }
        if self.monsters[index].windup == 0 && self.monsters[index].ability_cooldown > 0 {
            self.monsters[index].ability_cooldown -= 1;
        }
        let curse_penalty = if self.monsters[index].curse_turns > 0 {
            self.monsters[index].curse_turns -= 1;
            2
        } else {
            0
        };
        let (mx, my, kind, mut attack, name, proper) = {
            let m = &self.monsters[index];
            (
                m.x as i32,
                m.y as i32,
                m.kind,
                m.attack,
                m.name(),
                m.has_proper_name(),
            )
        };
        attack = (attack - curse_penalty).max(0);
        if self.class_path == Some(ClassPath::Bishop) && kind.is_undead() {
            attack = (attack - 2).max(0);
        }
        if self.path_buff_turns > 0
            && matches!(
                self.class_path,
                Some(ClassPath::Bishop) | Some(ClassPath::Warden)
            )
        {
            attack = (attack - 2).max(0);
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let dx = px - mx;
        let dy = py - my;
        if dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0) {
            let attack_type = kind.damage_type();
            let raw_roll = (self.rng.next_u32() % 20 + 1) as i32;
            let total_roll = raw_roll + attack;
            let ac = self.armor_class_vs(attack_type);
            let hit = if raw_roll == 20 {
                true
            } else if raw_roll == 1 {
                false
            } else {
                total_roll >= ac
            };
            if hit {
                let venom = kind.venom_damage();
                let total_damage = attack + venom;
                let (dealt, soak, halved) = self.mitigate_incoming(total_damage, attack_type);
                self.apply_damage(dealt);
                let mut msg = Self::monster_subject(name, proper);
                msg.push(' ');
                msg.push_str(kind.melee_attack_verb());
                msg.push_str(" you.");
                if dealt == 0 && soak > 0 {
                    msg.push_str(" Your gear absorbs it.");
                }
                if halved {
                    if self.class == CharacterClass::Paladin {
                        msg.push_str(" Your faith halved the holy damage.");
                    } else {
                        msg.push_str(" Your grave resilience halved the damage.");
                    }
                }
                if venom > 0 {
                    self.poisoned_turns = self.poisoned_turns.max(6);
                    msg.push_str(" You are poisoned.");
                    self.record_debug(alloc::string::String::from(
                        "Player is poisoned for 6 turns.",
                    ));
                }
                let mask = self.resistance_mask();
                if kind == MonsterKind::Bat
                    && !self.diseased
                    && mask & RESIST_DISEASE == 0
                    && self.rng.next_u32() % 100 < 40
                {
                    self.diseased = true;
                    self.hit_points = self.hit_points.min(self.max_hp());
                    msg.push_str(" You feel diseased.");
                    self.record_debug(alloc::string::String::from(
                        "Player contracted a disease (-2 CON while diseased).",
                    ));
                }
                if mask & RESIST_MAGIC == 0 {
                    match kind {
                        MonsterKind::Banshee => {
                            self.confused_turns = self.confused_turns.max(3);
                            msg.push_str(" The wail leaves you confused.");
                        }
                        MonsterKind::Sphinx => {
                            self.blinded_turns = self.blinded_turns.max(4);
                            msg.push_str(" The riddle sears your eyes.");
                        }
                        MonsterKind::Oni => {
                            self.stunned_turns = self.stunned_turns.max(1);
                            msg.push_str(" The blow leaves you stunned.");
                        }
                        _ => {}
                    }
                }
                self.set_message(&msg);
                let venom_note = if venom > 0 {
                    alloc::format!(" (including {} venom)", venom)
                } else {
                    alloc::string::String::new()
                };
                let defense_note = alloc::format!(
                    "{} soak {}, {}{}",
                    attack_type.label(),
                    soak,
                    if halved { "Paladin halves holy; " } else { "" },
                    if venom > 0 { "venom included" } else { "no special defense" }
                );
                self.record_debug(alloc::format!(
                    "{} attacked player, rolled {} to hit plus {} attack = {} against AC {} ({}); hit for {} {} damage{} [{}]. Player has {}/{} hit points.",
                    capitalize(name),
                    raw_roll,
                    attack,
                    total_roll,
                    ac,
                    attack_type.label(),
                    dealt,
                    attack_type.label(),
                    venom_note,
                    defense_note,
                    self.hit_points,
                    self.max_hp()
                ));
                if kind.life_drain() {
                    let monster = &mut self.monsters[index];
                    if monster.hp < monster.max_hp {
                        let drained = (monster.max_hp - monster.hp).min(dealt);
                        monster.hp += drained;
                        let hp = monster.hp;
                        let max_hp = monster.max_hp;
                        self.record_debug(alloc::format!(
                            "{} drained {} hit points and healed to {} / {}.",
                            capitalize(name),
                            drained,
                            hp,
                            max_hp
                        ));
                    }
                }
            } else {
                let mut msg = Self::monster_subject(name, proper);
                msg.push_str(" misses you.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "{} attacked player, rolled {} to hit plus {} attack = {} against AC {} ({}); missed. Player has {}/{} hit points.",
                    capitalize(name),
                    raw_roll,
                    attack,
                    total_roll,
                    ac,
                    attack_type.label(),
                    self.hit_points,
                    self.max_hp()
                ));
            }
            return;
        }
        let distance = dx.abs().max(dy.abs());
        if self.try_faction_skirmish(index, mx, my, kind, attack, name, proper) {
            return;
        }
        if self.try_monster_spell(index, mx, my, px, py, kind, name, proper) {
            return;
        }
        let profile = kind.ranged_profile();
        if let Some(profile) = profile {
            if profile.band(distance) != RangeBand::Impossible
                && self.has_line_of_sight(mx, my, px, py)
            {
                self.monster_ranged_attack(name, proper, kind, attack, profile, distance);
                return;
            }
        }
        let range = kind.ranged_range();
        // Ranged attackers that lose line of sight still try to advance
        // toward the player. Other monsters need sight before chasing.
        if dx.abs().max(dy.abs()) > 8
            || (range == 0 && !self.has_line_of_sight(mx, my, px, py))
        {
            return;
        }
        // Try all nearby steps that do not increase our Chebyshev distance
        // to the player, preferring steps that close the most distance and
        // keeping cardinal moves ahead of equal-progress diagonals. This lets
        // a monster blocked by an ally sidestep or step diagonally around it.
        let current_distance = dx.abs().max(dy.abs());
        let mut candidates = [(0i32, 0i32, i32::MAX, i32::MAX); 8];
        let mut candidate_count = 0usize;
        const DIRECTIONS: [(i32, i32); 8] = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ];
        for (sx, sy) in DIRECTIONS {
            let tx = mx + sx;
            let ty = my + sy;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                continue;
            }
            let ndx = px - tx;
            let ndy = py - ty;
            let chebyshev = ndx.abs().max(ndy.abs());
            if chebyshev > current_distance {
                continue;
            }
            let manhattan = ndx.abs() + ndy.abs();
            let mut insert = candidate_count;
            while insert > 0 {
                let previous = candidates[insert - 1];
                if (previous.2, previous.3) <= (chebyshev, manhattan) {
                    break;
                }
                candidates[insert] = previous;
                insert -= 1;
            }
            candidates[insert] = (sx, sy, chebyshev, manhattan);
            candidate_count += 1;
        }
        for &(sx, sy, _, _) in candidates.iter().take(candidate_count) {
            let nx = mx + sx;
            let ny = my + sy;
            if nx == px && ny == py {
                continue;
            }
            if self.find_monster_at(nx as usize, ny as usize).is_none() {
                let tile_index = (ny as usize) * W + nx as usize;
                if self.tiles[tile_index] == TILE_DOOR {
                    self.tiles[tile_index] = TILE_DOOR_OPEN;
                    self.monsters[index].x = nx as usize;
                    self.monsters[index].y = ny as usize;
                    return;
                }
                if self.is_walkable(nx, ny) {
                    self.monsters[index].x = nx as usize;
                    self.monsters[index].y = ny as usize;
                    return;
                }
            }
        }
    }

    fn friendly_monster_turn(&mut self, index: usize) {
        if index >= self.monsters.len() || !self.monsters[index].is_alive() {
            return;
        }
        let (fx, fy, attack, kind) = {
            let m = &self.monsters[index];
            (m.x, m.y, m.attack, m.kind)
        };
        let mut target: Option<(usize, usize, usize)> = None;
        let mut best = i32::MAX;
        for (other_index, other) in self.monsters.iter().enumerate() {
            if other_index == index || !other.is_alive() || other.friendly {
                continue;
            }
            let distance = (other.x as i32 - fx as i32)
                .abs()
                .max((other.y as i32 - fy as i32).abs());
            if distance < best {
                best = distance;
                target = Some((other_index, other.x, other.y));
            }
        }
        let Some((target_index, tx, ty)) = target else {
            return;
        };
        let target_kind = self.monsters[target_index].kind;
        let target_name = self.monsters[target_index].name();
        let target_ref = Self::monster_reference(
            target_name,
            self.monsters[target_index].has_proper_name(),
        );
        if best <= 1 {
            let mut roll = Dice::new(1, 6).roll(&mut self.rng) + (attack / 2).max(1);
            if self.class_path == Some(ClassPath::Beastmaster) {
                roll += 2;
            }
            let multiplier = target_kind.damage_multiplier(kind.damage_type());
            let damage = if multiplier == 0 { 0 } else { roll * multiplier };
            self.monsters[target_index].hp -= damage;
            if damage > 0 {
                self.monsters[target_index].sleep_turns = 0;
            }
            let dead = self.monsters[target_index].hp <= 0;
            // Beastmasters call a living companion; every other ally was
            // raised by a Necromancer unless it was recruited.
            let ally = if self.class_path == Some(ClassPath::Beastmaster)
                || (self.class_path != Some(ClassPath::Necromancer)
                    && kind.faction() != Faction::Undead)
            {
                self.monsters[index].name()
            } else {
                "undead ally"
            };
            self.set_message(&alloc::format!(
                "Your {} strikes {} for {} damage.",
                ally,
                target_ref,
                damage
            ));
            self.record_debug(alloc::format!(
                "{} attacked {}, dealt {} damage (hp {}).",
                capitalize(ally),
                target_ref,
                damage,
                self.monsters[target_index].hp.max(0)
            ));
            if dead {
                self.handle_monster_death(tx, ty, target_kind, target_name);
            }
            return;
        }
        const DIRECTIONS: [(i32, i32); 8] = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ];
        let mut candidates: [(i32, i32, i32, i32); 8] = [(0, 0, i32::MAX, i32::MAX); 8];
        let mut count = 0usize;
        for (sx, sy) in DIRECTIONS {
            let nx = fx as i32 + sx;
            let ny = fy as i32 + sy;
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                continue;
            }
            if nx == self.px as i32 && ny == self.py as i32 {
                continue;
            }
            if self.find_monster_at(nx as usize, ny as usize).is_some() {
                continue;
            }
            if !self.is_walkable(nx, ny) {
                continue;
            }
            let ndx = tx as i32 - nx;
            let ndy = ty as i32 - ny;
            let chebyshev = ndx.abs().max(ndy.abs());
            if chebyshev > best {
                continue;
            }
            let manhattan = ndx.abs() + ndy.abs();
            let mut insert = count;
            while insert > 0 {
                let previous = candidates[insert - 1];
                if (previous.2, previous.3) <= (chebyshev, manhattan) {
                    break;
                }
                candidates[insert] = previous;
                insert -= 1;
            }
            candidates[insert] = (sx, sy, chebyshev, manhattan);
            count += 1;
        }
        if count > 0 {
            let (sx, sy, _, _) = candidates[0];
            self.monsters[index].x = (fx as i32 + sx) as usize;
            self.monsters[index].y = (fy as i32 + sy) as usize;
        }
    }

    fn monster_ranged_attack(
        &mut self,
        name: &str,
        proper: bool,
        kind: MonsterKind,
        attack: i32,
        profile: RangedProfile,
        distance: i32,
    ) {
        let attack_type = DamageType::Piercing;
        let band = profile.band(distance);
        let range_penalty = profile.hit_penalty(distance);
        let raw_roll = (self.rng.next_u32() % 20 + 1) as i32;
        let total_roll = raw_roll + attack + range_penalty;
        let ac = self.armor_class_vs(attack_type);
        let hit = if raw_roll == 20 {
            true
        } else if raw_roll == 1 {
            false
        } else {
            total_roll >= ac
        };
        if hit {
            let dice = kind.ranged_dice();
            let raw_damage = dice.roll(&mut self.rng);
            let ranged_damage = profile.damage_after_range(raw_damage, distance);
            let (dealt, soak, halved) = self.mitigate_incoming(ranged_damage, attack_type);
            self.apply_damage(dealt);
            let mut msg = Self::monster_subject(name, proper);
            msg.push_str(" shoots you.");
            if band == RangeBand::Poor {
                msg.push_str(" The shot is poorly ranged.");
            }
            if dealt == 0 && soak > 0 {
                msg.push_str(" Your gear absorbs it.");
            }
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "{} shot player at range {} ({:?}; hit {:?}), rolled {} to hit plus {} attack = {} against AC {} (piercing); hit with {}d{} (rolled {}, poor-range {} ) for {} piercing damage [soak {},{}]. Player has {}/{} hit points.",
                capitalize(name),
                distance,
                band,
                range_penalty,
                raw_roll,
                attack,
                total_roll,
                ac,
                dice.count,
                dice.sides,
                raw_damage,
                ranged_damage,
                dealt,
                soak,
                if halved { "halved" } else { "not halved" },
                self.hit_points,
                self.max_hp()
            ));
        } else {
            let mut msg = Self::monster_subject(name, proper);
            msg.push_str(" shoots at you and misses.");
            if band == RangeBand::Poor {
                msg.push_str(" The shot is poorly ranged.");
            }
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "{} shot player at range {} ({:?}; hit {:?}), rolled {} to hit plus {} attack = {} against AC {} (piercing); missed. Player has {}/{} hit points.",
                capitalize(name),
                distance,
                band,
                range_penalty,
                raw_roll,
                attack,
                total_roll,
                ac,
                self.hit_points,
                self.max_hp()
            ));
        }
    }
}
