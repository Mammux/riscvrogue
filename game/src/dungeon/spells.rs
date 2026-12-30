//! Spells and class-path abilities.

use super::*;

pub(super) const MAGIC_MISSILE_COST: i32 = 3;
pub(super) const IDENTIFY_SPELL_COST: i32 = 4;
pub(super) const HEAL_SPELL_COST: i32 = 4;
pub(super) const CURE_DISEASE_COST: i32 = 3;
pub(super) const CURE_POISON_COST: i32 = 3;
pub(super) const SMITE_SPELL_COST: i32 = 5;
pub(super) const FIREBOLT_COST: i32 = 2;
pub(super) const SHIELD_COST: i32 = 4;
pub(super) const SLEEP_COST: i32 = 5;
pub(super) const BLINK_COST: i32 = 5;
pub(super) const DRAIN_LIFE_COST: i32 = 6;
pub(super) const SACRED_FLAME_COST: i32 = 3;
pub(super) const LIGHT_SPELL_COST: i32 = 2;
pub(super) const TURN_UNDEAD_COST: i32 = 5;
pub(super) const BLESS_COST: i32 = 5;
pub(super) const DIVINE_WARD_COST: i32 = 4;
pub(super) const SHIELD_DURATION: u8 = 4;
pub(super) const BLESS_DURATION: u8 = 5;
pub(super) const DIVINE_WARD_DURATION: u8 = 5;
pub(super) const LIGHT_SPELL_DURATION: u8 = 30;
const BLINK_DISTANCE: i32 = 6;
const TURN_UNDEAD_RADIUS: i32 = 3;

impl DungeonState {
    pub(super) fn command_direction(ch: u8) -> Option<(i32, i32)> {
        match ch {
            b'h' => Some((-1, 0)),
            b'l' => Some((1, 0)),
            b'k' => Some((0, -1)),
            b'j' => Some((0, 1)),
            b'y' => Some((-1, -1)),
            b'u' => Some((1, -1)),
            b'b' => Some((-1, 1)),
            b'n' => Some((1, 1)),
            _ => None,
        }
    }

    pub(super) fn cast_identify_spell(&mut self) -> bool {
        if !matches!(self.class, CharacterClass::Wizard | CharacterClass::Bard) {
            self.set_message("Only wizards and bards can cast Identify.");
            return false;
        }
        if !self.has_unidentified_targets() {
            self.set_message("Nothing happens. You have no unidentified items.");
            return false;
        }
        if self.mana < IDENTIFY_SPELL_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= IDENTIFY_SPELL_COST;
        self.record_debug(alloc::format!(
            "Wizard cast Identify for {} mana ({} remaining).",
            IDENTIFY_SPELL_COST,
            self.mana
        ));
        self.options.inventory_open = true;
        self.item_prompt = Some(ItemPrompt::IdentifyTarget);
        self.replace_message("Identify which item? [a-z]");
        false
    }

    pub(super) fn cast_magic_missile(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("Only wizards can cast spells.");
            return false;
        }
        if self.mana < MAGIC_MISSILE_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let target = self.visible_monster_in_direction(dx, dy, &visibility);
        let Some(monster_index) = target else {
            self.set_message("The magic missile finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let intelligence_bonus = self.intelligence.max(0) / 4;
        let roll = Dice::new(1, 4).roll(&mut self.rng);
        let mut damage = roll + level + intelligence_bonus;
        if self.class_path == Some(ClassPath::Arcanist) {
            damage += 2;
        }
        if self.monsters[monster_index].curse_turns > 0 {
            damage += 2;
        }
        self.mana -= MAGIC_MISSILE_COST;
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let text = if dead {
            alloc::format!("Your magic missile slays {}.", monster_ref)
        } else {
            alloc::format!(
                "Your magic missile hits {} for {} damage.",
                monster_ref,
                damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Wizard cast Magic Missile for {} mana ({} remaining): 1d4 rolled {} + level {} + INT/4 {} = {} damage to {} (hp {}).",
            MAGIC_MISSILE_COST,
            self.mana,
            roll,
            level,
            intelligence_bonus,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_heal_spell(&mut self) -> bool {
        if !matches!(self.class, CharacterClass::Paladin | CharacterClass::Cleric) {
            self.set_message("That spell is not available to your class.");
            return false;
        }
        let cost = self.spell_cost(b'h').unwrap_or(HEAL_SPELL_COST);
        if self.mana < cost {
            self.set_message("Not enough mana.");
            return false;
        }
        let bishop = self.class_path == Some(ClassPath::Bishop);
        if self.hit_points >= self.max_hp()
            && !(bishop && (self.poisoned_turns > 0 || self.diseased))
        {
            self.set_message("You are already at full health.");
            return false;
        }
        self.mana -= cost;
        let before = self.hit_points;
        let mut heal = 8 + self.wisdom.max(0) / 2;
        if self.class_path == Some(ClassPath::Warden) {
            heal += 4;
        }
        if bishop {
            heal += 4;
        }
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - before;
        let mut text = alloc::format!("Your healing spell restores {} hit points.", restored);
        if bishop {
            if self.poisoned_turns > 0 { self.poisoned_turns = 0; }
            if self.diseased { self.diseased = false; }
            text.push_str(" Your ailments are cleansed.");
        }
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "{} cast Heal for {} mana ({} remaining), restoring {} hit points ({}/{}).",
            self.class_title(),
            cost,
            self.mana,
            restored,
            self.hit_points,
            self.max_hp()
        ));
        true
    }

    pub(super) fn cast_cure_disease_spell(&mut self) -> bool {
        if self.class != CharacterClass::Cleric {
            self.set_message("That spell is not available to your class.");
            return false;
        }
        if self.mana < CURE_DISEASE_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        if !self.diseased {
            self.set_message("You are not diseased.");
            return false;
        }
        self.mana -= CURE_DISEASE_COST;
        self.diseased = false;
        self.set_message("Your disease is cured.");
        self.record_debug(alloc::format!(
            "Cleric cast Cure Disease for {} mana ({} remaining).",
            CURE_DISEASE_COST,
            self.mana
        ));
        true
    }

    pub(super) fn cast_cure_poison_spell(&mut self) -> bool {
        if self.class != CharacterClass::Cleric {
            self.set_message("That spell is not available to your class.");
            return false;
        }
        if self.mana < CURE_POISON_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        if self.poisoned_turns == 0 {
            self.set_message("You are not poisoned.");
            return false;
        }
        self.mana -= CURE_POISON_COST;
        self.poisoned_turns = 0;
        self.set_message("The poison leaves your body.");
        self.record_debug(alloc::format!(
            "Cleric cast Cure Poison for {} mana ({} remaining).",
            CURE_POISON_COST,
            self.mana
        ));
        true
    }

    fn smite_level_requirement(&self) -> Option<u32> {
        match self.class {
            CharacterClass::Cleric => Some(3),
            CharacterClass::Paladin => Some(5),
            _ => None,
        }
    }

    pub(super) fn has_smite(&self) -> bool {
        self.smite_level_requirement()
            .map(|required| self.level >= required)
            .unwrap_or(false)
    }

    pub(super) fn cast_smite(&mut self, dx: i32, dy: i32) -> bool {
        let Some(required_level) = self.smite_level_requirement() else {
            self.set_message("You do not know that spell.");
            return false;
        };
        if !self.has_smite() {
            self.set_message(&alloc::format!(
                "You have not learned Smite yet (level {}).",
                required_level
            ));
            return false;
        }
        let cost = self.spell_cost(b's').unwrap_or(SMITE_SPELL_COST);
        if self.mana < cost {
            self.set_message("Not enough mana.");
            return false;
        }
        let tx = self.px as i32 + dx;
        let ty = self.py as i32 + dy;
        if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let Some(monster_index) = self.find_monster_at(tx as usize, ty as usize) else {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let (dice, level_bonus) = match self.class {
            CharacterClass::Cleric => (Dice::new(2, 6), level),
            _ => (Dice::new(1, 6), level / 2),
        };
        let roll = dice.roll(&mut self.rng);
        let mut raw = roll + level_bonus;
        if self.class_path == Some(ClassPath::Crusader) {
            raw += 2;
        }
        if self.class_path == Some(ClassPath::Exorcist) {
            raw += 2;
            if monster_kind.is_undead() {
                raw += 2;
            }
        }
        if self.monsters[monster_index].curse_turns > 0 {
            raw += 2;
        }
        let multiplier = monster_kind.damage_multiplier(DamageType::Holy);
        let damage = if multiplier == 0 { 0 } else { raw * multiplier };
        self.mana -= cost;
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let mut text = if multiplier == 0 {
            alloc::format!(
                "Your smite strikes {} but it is immune to holy damage!",
                monster_ref
            )
        } else if dead {
            alloc::format!(
                "Your smite slays {} with {} holy damage.",
                monster_ref,
                damage
            )
        } else {
            let mut text = alloc::format!(
                "Your smite strikes {} for {} holy damage.",
                monster_ref,
                damage
            );
            if multiplier == 2 {
                text.push_str(" It is vulnerable to holy damage!");
            }
            text
        };
        let mut splash_death: Option<(usize, usize, MonsterKind, &'static str)> = None;
        if self.class_path == Some(ClassPath::Crusader) {
            let mut secondary: Option<usize> = None;
            for (other_index, other) in self.monsters.iter().enumerate() {
                if other_index == monster_index || !other.is_alive() || other.friendly {
                    continue;
                }
                let ox = other.x as i32 - tx;
                let oy = other.y as i32 - ty;
                if ox.abs() <= 1 && oy.abs() <= 1 {
                    secondary = Some(other_index);
                    break;
                }
            }
            if let Some(secondary_index) = secondary {
                let secondary_name = self.monsters[secondary_index].name();
                let secondary_kind = self.monsters[secondary_index].kind;
                let sx = self.monsters[secondary_index].x;
                let sy = self.monsters[secondary_index].y;
                let splash_raw = (raw / 2).max(1);
                let (splash_damage, _, splash_dead) =
                    self.apply_typed_spell_damage(secondary_index, DamageType::Holy, splash_raw);
                text.push_str(&alloc::format!(
                    " The smite splashes onto the {} for {} holy damage.",
                    secondary_name,
                    splash_damage
                ));
                if splash_dead {
                    splash_death = Some((sx, sy, secondary_kind, secondary_name));
                }
            }
        }
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "{} cast Smite for {} mana ({} remaining): {}d{} rolled {} + {} = {} raw x{} = {} holy damage to {} (hp {}).",
            self.class_title(),
            cost,
            self.mana,
            dice.count,
            dice.sides,
            roll,
            level_bonus,
            raw,
            multiplier,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        if let Some((sx, sy, skind, sname)) = splash_death {
            self.handle_monster_death(sx, sy, skind, sname);
        }
        true
    }

    fn path_spell_letters(&self) -> &'static [u8] {
        match self.class_path {
            Some(ClassPath::Berserker) => &[b'r'],
            Some(ClassPath::Bulwark) => &[b'b', b'v'],
            Some(ClassPath::Assassin) => &[b's', b'v'],
            Some(ClassPath::Shadowdancer) => &[b'x', b'm'],
            Some(ClassPath::Crusader) => &[b'e'],
            Some(ClassPath::Warden) => &[b'a', b'e'],
            Some(ClassPath::Arcanist) => &[b'q', b'l', b'g', b'h'],
            Some(ClassPath::Necromancer) => &[b'c', b'a', b'r'],
            Some(ClassPath::Bishop) => &[b'm', b'y'],
            Some(ClassPath::Exorcist) => &[b'q', b'x'],
            Some(ClassPath::Hunter) => &[b'm', b's'],
            Some(ClassPath::Beastmaster) => &[b'c', b'h'],
            Some(ClassPath::Minstrel) => &[b'h', b'y'],
            Some(ClassPath::Swordsinger) => &[b'f', b's'],
            Some(ClassPath::Shapeshifter) => &[b'w', b'r'],
            Some(ClassPath::GroveWarden) => &[b'b', b'q'],
            None => &[],
        }
    }

    pub(super) fn path_spell_uses_cooldown(&self, letter: u8) -> bool {
        match self.class_path {
            Some(
                ClassPath::Berserker
                | ClassPath::Bulwark
                | ClassPath::Assassin
                | ClassPath::Shadowdancer
                | ClassPath::Hunter
                | ClassPath::Beastmaster,
            ) => self.path_spell_letters().contains(&letter),
            _ => false,
        }
    }

    pub(super) fn spell_name_for_key(&self, letter: u8) -> &'static str {
        let base = match (self.class, letter) {
            (CharacterClass::Wizard, b'm') => Some("Magic Missile"),
            (CharacterClass::Wizard, b'i') => Some("Identify"),
            (CharacterClass::Wizard, b'f') => Some("Firebolt"),
            (CharacterClass::Wizard, b's') => Some("Shield"),
            (CharacterClass::Wizard, b'z') => Some("Sleep"),
            (CharacterClass::Wizard, b'b') => Some("Blink"),
            (CharacterClass::Wizard, b'd') => Some("Drain Life"),
            (CharacterClass::Cleric, b'h') => Some("Heal"),
            (CharacterClass::Cleric, b'd') => Some("Cure Disease"),
            (CharacterClass::Cleric, b'p') => Some("Cure Poison"),
            (CharacterClass::Cleric, b'f') => Some("Sacred Flame"),
            (CharacterClass::Cleric, b'l') => Some("Light"),
            (CharacterClass::Cleric, b's') => Some("Smite"),
            (CharacterClass::Cleric, b't') => Some("Turn Undead"),
            (CharacterClass::Cleric, b'b') => Some("Bless"),
            (CharacterClass::Paladin, b'h') => Some("Heal"),
            (CharacterClass::Paladin, b'w') => Some("Divine Ward"),
            (CharacterClass::Paladin, b'b') => Some("Bless"),
            (CharacterClass::Paladin, b's') => Some("Smite"),
            (CharacterClass::Bard, b'd') => Some("Dissonant Whisper"),
            (CharacterClass::Bard, b'i') => Some("Identify"),
            (CharacterClass::Bard, b'v') => Some("Inspire"),
            (CharacterClass::Druid, b'f') => Some("Thorn Bolt"),
            (CharacterClass::Druid, b'e') => Some("Entangle"),
            (CharacterClass::Wizard, b'x') => Some("Disintegrate"),
            (CharacterClass::Wizard, b'o') => Some("Meteor Swarm"),
            (CharacterClass::Cleric, b'g') => Some("Celestial Shield"),
            (CharacterClass::Cleric, b'w') => Some("Divine Word"),
            (CharacterClass::Druid, b'g') => Some("Regrowth"),
            (CharacterClass::Druid, b's') => Some("Sunbeam"),
            (CharacterClass::Bard, b't') => Some("Heroic Ballad"),
            (CharacterClass::Bard, b'o') => Some("Cacophony"),
            (CharacterClass::Paladin, b'j') => Some("Hammer of Justice"),
            (CharacterClass::Paladin, b'r') => Some("Divine Retribution"),
            _ => None,
        };
        if let Some(name) = base {
            return name;
        }
        match (self.class_path, letter) {
            (Some(ClassPath::Berserker), b'r') => "Rage",
            (Some(ClassPath::Bulwark), b'b') => "Shield Bash",
            (Some(ClassPath::Bulwark), b'v') => "Bulwark Stance",
            (Some(ClassPath::Assassin), b's') => "Shadow Strike",
            (Some(ClassPath::Assassin), b'v') => "Venom Cloud",
            (Some(ClassPath::Shadowdancer), b'x') => "Smoke Bomb",
            (Some(ClassPath::Shadowdancer), b'm') => "Mirror Image",
            (Some(ClassPath::Crusader), b'e') => "Consecrate",
            (Some(ClassPath::Warden), b'a') => "Aegis",
            (Some(ClassPath::Warden), b'e') => "Sanctuary",
            (Some(ClassPath::Arcanist), b'q') => "Fireball",
            (Some(ClassPath::Arcanist), b'l') => "Chain Lightning",
            (Some(ClassPath::Arcanist), b'g') => "Greater Shield",
            (Some(ClassPath::Arcanist), b'h') => "Haste",
            (Some(ClassPath::Necromancer), b'c') => "Curse",
            (Some(ClassPath::Necromancer), b'a') => "Bone Armor",
            (Some(ClassPath::Necromancer), b'r') => "Animate Dead",
            (Some(ClassPath::Bishop), b'm') => "Mass Heal",
            (Some(ClassPath::Bishop), b'y') => "Sanctuary",
            (Some(ClassPath::Exorcist), b'q') => "Holy Fire",
            (Some(ClassPath::Exorcist), b'x') => "Banish",
            (Some(ClassPath::Hunter), b'm') => "Hunter's Mark",
            (Some(ClassPath::Hunter), b's') => "Aimed Shot",
            (Some(ClassPath::Beastmaster), b'c') => "Call Companion",
            (Some(ClassPath::Beastmaster), b'h') => "Mend Beast",
            (Some(ClassPath::Minstrel), b'h') => "Soothing Song",
            (Some(ClassPath::Minstrel), b'y') => "Lullaby",
            (Some(ClassPath::Swordsinger), b'f') => "Blade Flourish",
            (Some(ClassPath::Swordsinger), b's') => "Sonic Slash",
            (Some(ClassPath::Shapeshifter), b'w') => "Wild Shape",
            (Some(ClassPath::Shapeshifter), b'r') => "Rend",
            (Some(ClassPath::GroveWarden), b'b') => "Barkskin",
            (Some(ClassPath::GroveWarden), b'q') => "Call Lightning",
            _ => "that spell",
        }
    }

    pub(super) fn required_spell_level(&self, letter: u8) -> Option<u32> {
        let base = match (self.class, letter) {
            (CharacterClass::Wizard, b'm' | b'i' | b'f') => Some(1),
            (CharacterClass::Wizard, b's') => Some(2),
            (CharacterClass::Wizard, b'z') => Some(3),
            (CharacterClass::Wizard, b'b') => Some(4),
            (CharacterClass::Wizard, b'd') => Some(5),
            (CharacterClass::Cleric, b'h' | b'd' | b'p' | b'f') => Some(1),
            (CharacterClass::Cleric, b'l') => Some(2),
            (CharacterClass::Cleric, b's' | b't') => Some(3),
            (CharacterClass::Cleric, b'b') => Some(4),
            (CharacterClass::Paladin, b'h') => Some(1),
            (CharacterClass::Paladin, b'w') => Some(2),
            (CharacterClass::Paladin, b'b') => Some(3),
            (CharacterClass::Paladin, b's') => Some(5),
            (CharacterClass::Bard, b'd' | b'i' | b'v') => Some(1),
            (CharacterClass::Bard, b't') => Some(7),
            (CharacterClass::Bard, b'o') => Some(8),
            (CharacterClass::Druid, b'f' | b'e') => Some(1),
            (CharacterClass::Druid, b'g') => Some(7),
            (CharacterClass::Druid, b's') => Some(8),
            (CharacterClass::Wizard, b'x') => Some(8),
            (CharacterClass::Wizard, b'o') => Some(9),
            (CharacterClass::Cleric, b'g') => Some(7),
            (CharacterClass::Cleric, b'w') => Some(8),
            (CharacterClass::Paladin, b'j') => Some(8),
            (CharacterClass::Paladin, b'r') => Some(9),
            _ => None,
        };
        if base.is_some() {
            return base;
        }
        if self.path_spell_letters().contains(&letter) {
            Some(10)
        } else {
            None
        }
    }

    pub(super) fn spell_cost(&self, letter: u8) -> Option<i32> {
        if self.class_path == Some(ClassPath::Bishop)
            && self.class == CharacterClass::Cleric
            && letter == b'h'
        {
            return Some(3);
        }
        if self.class_path == Some(ClassPath::Crusader)
            && self.class == CharacterClass::Paladin
            && letter == b's'
        {
            return Some(3);
        }
        let base = match (self.class, letter) {
            (CharacterClass::Wizard, b'm') => Some(MAGIC_MISSILE_COST),
            (CharacterClass::Wizard, b'i') => Some(IDENTIFY_SPELL_COST),
            (CharacterClass::Wizard, b'f') => Some(FIREBOLT_COST),
            (CharacterClass::Wizard, b's') => Some(SHIELD_COST),
            (CharacterClass::Wizard, b'z') => Some(SLEEP_COST),
            (CharacterClass::Wizard, b'b') => Some(BLINK_COST),
            (CharacterClass::Wizard, b'd') => Some(DRAIN_LIFE_COST),
            (CharacterClass::Cleric, b'h') => Some(HEAL_SPELL_COST),
            (CharacterClass::Cleric, b'd') => Some(CURE_DISEASE_COST),
            (CharacterClass::Cleric, b'p') => Some(CURE_POISON_COST),
            (CharacterClass::Cleric, b'f') => Some(SACRED_FLAME_COST),
            (CharacterClass::Cleric, b'l') => Some(LIGHT_SPELL_COST),
            (CharacterClass::Cleric, b's') => Some(SMITE_SPELL_COST),
            (CharacterClass::Cleric, b't') => Some(TURN_UNDEAD_COST),
            (CharacterClass::Cleric, b'b') => Some(BLESS_COST),
            (CharacterClass::Paladin, b'h') => Some(HEAL_SPELL_COST),
            (CharacterClass::Paladin, b'w') => Some(DIVINE_WARD_COST),
            (CharacterClass::Paladin, b'b') => Some(BLESS_COST),
            (CharacterClass::Paladin, b's') => Some(SMITE_SPELL_COST),
            (CharacterClass::Bard, b'd') => Some(3),
            (CharacterClass::Bard, b'i') => Some(IDENTIFY_SPELL_COST),
            (CharacterClass::Bard, b'v') => Some(4),
            (CharacterClass::Bard, b't') => Some(6),
            (CharacterClass::Bard, b'o') => Some(7),
            (CharacterClass::Druid, b'f') => Some(3),
            (CharacterClass::Druid, b'e') => Some(4),
            (CharacterClass::Druid, b'g') => Some(5),
            (CharacterClass::Druid, b's') => Some(7),
            (CharacterClass::Wizard, b'x') => Some(8),
            (CharacterClass::Wizard, b'o') => Some(10),
            (CharacterClass::Cleric, b'g') => Some(6),
            (CharacterClass::Cleric, b'w') => Some(9),
            (CharacterClass::Paladin, b'j') => Some(7),
            (CharacterClass::Paladin, b'r') => Some(8),
            _ => None,
        };
        if base.is_some() {
            return base;
        }
        match (self.class_path, letter) {
            (Some(ClassPath::Berserker), b'r')
            | (Some(ClassPath::Bulwark), b'b' | b'v')
            | (Some(ClassPath::Assassin), b's' | b'v')
            | (Some(ClassPath::Shadowdancer), b'x' | b'm') => Some(0),
            (Some(ClassPath::Crusader), b'e') => Some(5),
            (Some(ClassPath::Warden), b'a') => Some(5),
            (Some(ClassPath::Warden), b'e') => Some(4),
            (Some(ClassPath::Arcanist), b'q') => Some(6),
            (Some(ClassPath::Arcanist), b'l') => Some(5),
            (Some(ClassPath::Arcanist), b'g') => Some(5),
            (Some(ClassPath::Arcanist), b'h') => Some(5),
            (Some(ClassPath::Necromancer), b'c') => Some(4),
            (Some(ClassPath::Necromancer), b'a') => Some(4),
            (Some(ClassPath::Necromancer), b'r') => Some(6),
            (Some(ClassPath::Bishop), b'm') => Some(7),
            (Some(ClassPath::Bishop), b'y') => Some(4),
            (Some(ClassPath::Exorcist), b'q') => Some(5),
            (Some(ClassPath::Exorcist), b'x') => Some(6),
            (Some(ClassPath::Hunter), b'm' | b's')
            | (Some(ClassPath::Beastmaster), b'c' | b'h') => Some(0),
            (Some(ClassPath::Minstrel), b'h') => Some(4),
            (Some(ClassPath::Minstrel), b'y') => Some(5),
            (Some(ClassPath::Swordsinger), b'f') => Some(3),
            (Some(ClassPath::Swordsinger), b's') => Some(4),
            (Some(ClassPath::Shapeshifter), b'w') => Some(4),
            (Some(ClassPath::Shapeshifter), b'r') => Some(3),
            (Some(ClassPath::GroveWarden), b'b') => Some(4),
            (Some(ClassPath::GroveWarden), b'q') => Some(5),
            _ => None,
        }
    }

    pub(super) fn cast_prompt_text(&self) -> alloc::string::String {
        let base_letters: &[u8] = match self.class {
            CharacterClass::Wizard => &[b'm', b'i', b'f', b's', b'z', b'b', b'd', b'x', b'o'],
            CharacterClass::Cleric => &[b'h', b'd', b'p', b'f', b'l', b's', b't', b'b', b'g', b'w'],
            CharacterClass::Paladin => &[b'h', b'w', b'b', b's', b'j', b'r'],
            CharacterClass::Bard => &[b'd', b'i', b'v', b't', b'o'],
            CharacterClass::Druid => &[b'f', b'e', b'g', b's'],
            _ => &[],
        };
        let mut entries: Vec<alloc::string::String> = Vec::new();
        let mut add_entry = |letter: u8| {
            if let Some(required) = self.required_spell_level(letter) {
                if self.level >= required {
                    entries.push(alloc::format!(
                        "{} {} {}",
                        letter as char,
                        self.spell_name_for_key(letter),
                        self.spell_cost(letter).unwrap_or(0)
                    ));
                }
            }
        };
        for &letter in base_letters {
            add_entry(letter);
        }
        for &letter in self.path_spell_letters() {
            add_entry(letter);
        }
        let mut text = alloc::string::String::from("Cast which spell? [");
        text.push_str(&entries.join(", "));
        text.push_str(", Esc cancels]");
        text
    }

    fn visible_monster_in_direction(&self, dx: i32, dy: i32, visibility: &[bool]) -> Option<usize> {
        let max_steps = W.max(H) as i32;
        for step in 1..=max_steps {
            let tx = self.px as i32 + dx * step;
            let ty = self.py as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if is_opaque(self.tiles[uy * W + ux]) {
                break;
            }
            if let Some(index) = self.find_monster_at(ux, uy) {
                if self.monsters[index].friendly {
                    continue;
                }
                return if visibility[uy * W + ux] {
                    Some(index)
                } else {
                    None
                };
            }
        }
        None
    }

    pub(super) fn apply_typed_spell_damage(
        &mut self,
        monster_index: usize,
        damage_type: DamageType,
        raw: i32,
    ) -> (i32, i32, bool) {
        let mut raw = raw;
        if self.monsters[monster_index].curse_turns > 0 {
            raw += 2;
        }
        let multiplier = self.monsters[monster_index].kind.damage_multiplier(damage_type);
        let damage = if multiplier == 0 { 0 } else { raw * multiplier };
        if damage > 0 {
            self.monsters[monster_index].hp -= damage;
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        (damage, multiplier, dead)
    }

    fn typed_spell_message(
        spell: &str,
        monster_ref: &str,
        damage_type: DamageType,
        damage: i32,
        multiplier: i32,
        dead: bool,
    ) -> alloc::string::String {
        let label = damage_type.label();
        if multiplier == 0 {
            alloc::format!(
                "Your {} strikes {} but it is immune to {} damage!",
                spell, monster_ref, label
            )
        } else if dead {
            alloc::format!(
                "Your {} slays {} with {} {} damage.",
                spell, monster_ref, damage, label
            )
        } else {
            let mut text = alloc::format!(
                "Your {} hits {} for {} {} damage.",
                spell, monster_ref, damage, label
            );
            if multiplier == 2 {
                text.push_str(&alloc::format!(
                    " It is vulnerable to {} damage!",
                    label
                ));
            }
            text
        }
    }

    pub(super) fn cast_firebolt(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < FIREBOLT_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Firebolt finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let intelligence_bonus = self.intelligence.max(0) / 3;
        let roll = Dice::new(1, 6).roll(&mut self.rng);
        let mut raw = roll + intelligence_bonus;
        if self.class_path == Some(ClassPath::Arcanist) {
            raw += 2;
        }
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Fire, raw);
        self.mana -= FIREBOLT_COST;
        let text = Self::typed_spell_message(
            "firebolt",
            &monster_ref,
            DamageType::Fire,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Wizard cast Firebolt for {} mana ({} remaining): 1d6 rolled {} + INT/3 {} = {} raw x{} = {} fire damage to {} (hp {}).",
            FIREBOLT_COST,
            self.mana,
            roll,
            intelligence_bonus,
            raw,
            multiplier,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_sacred_flame(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Cleric {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < SACRED_FLAME_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Sacred Flame finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let roll = Dice::new(1, 6).roll(&mut self.rng);
        let mut raw = roll + self.wisdom.max(0) / 2;
        if self.class_path == Some(ClassPath::Exorcist) {
            raw += 2;
            if monster_kind.is_undead() {
                raw += 2;
            }
        }
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Radiant, raw);
        self.mana -= SACRED_FLAME_COST;
        let text = Self::typed_spell_message(
            "sacred flame",
            &monster_ref,
            DamageType::Radiant,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Cleric cast Sacred Flame for {} mana ({} remaining): 1d6 rolled {} + WIS/2 {} = {} raw x{} = {} radiant damage to {} (hp {}).",
            SACRED_FLAME_COST,
            self.mana,
            roll,
            self.wisdom.max(0) / 2,
            raw,
            multiplier,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_sleep(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < SLEEP_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Sleep finds no visible target in that direction.");
            return false;
        };
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let subject = Self::monster_subject(monster_name, monster_proper);
        let duration = (3 + self.level / 2).min(255) as u8;
        self.mana -= SLEEP_COST;
        self.monsters[monster_index].sleep_turns =
            self.monsters[monster_index].sleep_turns.max(duration);
        self.set_message(&alloc::format!("{} falls asleep.", subject));
        self.record_debug(alloc::format!(
            "Wizard cast Sleep for {} mana ({} remaining) on {} for {} turn(s).",
            SLEEP_COST,
            self.mana,
            monster_name,
            duration
        ));
        true
    }

    pub(super) fn cast_blink(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < BLINK_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let origin_x = self.px;
        let origin_y = self.py;
        let mut dest = (origin_x, origin_y);
        for step in 1..=BLINK_DISTANCE {
            let tx = origin_x as i32 + dx * step;
            let ty = origin_y as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if self.find_monster_at(ux, uy).is_some() || !self.is_walkable(tx, ty) {
                break;
            }
            dest = (ux, uy);
        }
        if dest == (origin_x, origin_y) {
            self.set_message("The blink fizzles; there is nowhere to go.");
            return false;
        }
        self.mana -= BLINK_COST;
        self.px = dest.0;
        self.py = dest.1;
        let _ = self.auto_pickup_at_player();
        self.set_message("You blink through space.");
        self.record_debug(alloc::format!(
            "Wizard cast Blink for {} mana ({} remaining): ({}, {}) -> ({}, {}).",
            BLINK_COST,
            self.mana,
            origin_x,
            origin_y,
            dest.0,
            dest.1
        ));
        true
    }

    pub(super) fn cast_drain_life(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < DRAIN_LIFE_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let tx = self.px as i32 + dx;
        let ty = self.py as i32 + dy;
        if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let Some(monster_index) = self.find_monster_at(tx as usize, ty as usize) else {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let hp_before = self.monsters[monster_index].hp.max(0);
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let roll = Dice::new(2, 6).roll(&mut self.rng);
        let raw = roll + level;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Necrotic, raw);
        self.mana -= DRAIN_LIFE_COST;
        let actual_dealt = (hp_before - self.monsters[monster_index].hp.max(0)).max(0);
        let heal = if actual_dealt > 0 {
            (actual_dealt / 2).max(1)
        } else {
            0
        };
        let player_hp_before = self.hit_points;
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - player_hp_before;
        let text = if multiplier == 0 {
            alloc::format!(
                "Your drain life strikes {} but it is immune to necrotic damage!",
                monster_ref
            )
        } else if dead {
            alloc::format!(
                "Your drain life slays {} with {} necrotic damage, restoring {} hit points.",
                monster_ref,
                damage,
                restored
            )
        } else {
            let mut text = alloc::format!(
                "Your drain life hits {} for {} necrotic damage, restoring {} hit points.",
                monster_ref,
                damage,
                restored
            );
            if multiplier == 2 {
                text.push_str(" It is vulnerable to necrotic damage!");
            }
            text
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Wizard cast Drain Life for {} mana ({} remaining): 2d6 rolled {} + level {} = {} raw x{} = {} necrotic damage ({} actual) to {} (hp {}), healing {} ({}/{}).",
            DRAIN_LIFE_COST,
            self.mana,
            roll,
            level,
            raw,
            multiplier,
            damage,
            actual_dealt,
            monster_name,
            self.monsters[monster_index].hp.max(0),
            restored,
            self.hit_points,
            self.max_hp()
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_shield_spell(&mut self) -> bool {
        if self.class != CharacterClass::Wizard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < SHIELD_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= SHIELD_COST;
        self.shield_turns = SHIELD_DURATION;
        self.set_message("A magical shield surrounds you.");
        self.record_debug(alloc::format!(
            "Wizard cast Shield for {} mana ({} remaining): +4 AC for {} turns.",
            SHIELD_COST,
            self.mana,
            SHIELD_DURATION
        ));
        true
    }

    pub(super) fn cast_light_spell(&mut self) -> bool {
        if self.class != CharacterClass::Cleric {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < LIGHT_SPELL_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= LIGHT_SPELL_COST;
        self.light_spell_turns = LIGHT_SPELL_DURATION;
        self.set_message("A bright light surrounds you.");
        self.record_debug(alloc::format!(
            "Cleric cast Light for {} mana ({} remaining): +5 light radius for {} turns.",
            LIGHT_SPELL_COST,
            self.mana,
            LIGHT_SPELL_DURATION
        ));
        true
    }

    pub(super) fn cast_bless_spell(&mut self) -> bool {
        if !matches!(self.class, CharacterClass::Cleric | CharacterClass::Paladin) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < BLESS_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= BLESS_COST;
        self.bless_turns = BLESS_DURATION;
        self.set_message("You feel blessed.");
        self.record_debug(alloc::format!(
            "{} cast Bless for {} mana ({} remaining): +2 attack and damage for {} turns.",
            self.class_title(),
            BLESS_COST,
            self.mana,
            BLESS_DURATION
        ));
        true
    }

    pub(super) fn cast_divine_ward(&mut self) -> bool {
        if self.class != CharacterClass::Paladin {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < DIVINE_WARD_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= DIVINE_WARD_COST;
        let duration = if self.class_path == Some(ClassPath::Warden) {
            DIVINE_WARD_DURATION + 2
        } else {
            DIVINE_WARD_DURATION
        };
        self.divine_ward_turns = duration;
        let bonus = if self.class_path == Some(ClassPath::Warden) {
            5
        } else {
            3
        };
        self.set_message("A divine ward protects you.");
        self.record_debug(alloc::format!(
            "Paladin cast Divine Ward for {} mana ({} remaining): +{} AC for {} turns.",
            DIVINE_WARD_COST,
            self.mana,
            bonus,
            duration
        ));
        true
    }

    pub(super) fn cast_turn_undead(&mut self) -> bool {
        if self.class != CharacterClass::Cleric {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < TURN_UNDEAD_COST {
            self.set_message("Not enough mana.");
            return false;
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && monster.kind.is_undead()
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs())
                        <= TURN_UNDEAD_RADIUS
                    && self.has_line_of_sight(px, py, monster.x as i32, monster.y as i32)
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            self.set_message("There are no undead within 3 squares.");
            return false;
        }
        self.mana -= TURN_UNDEAD_COST;
        let mut roll = Dice::new(2, 6).roll(&mut self.rng);
        if self.class_path == Some(ClassPath::Exorcist) {
            roll += 2;
        }
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut affected = 0usize;
        let mut first_damage = 0i32;
        let mut first_multiplier = 1i32;
        for monster_index in targets {
            let monster_kind = self.monsters[monster_index].kind;
            let monster_name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Holy, roll);
            if affected == 0 {
                first_damage = damage;
                first_multiplier = multiplier;
            }
            affected += 1;
            if !dead {
                let skip = if self.class_path == Some(ClassPath::Exorcist) {
                    2
                } else {
                    1
                };
                self.monsters[monster_index].sleep_turns =
                    self.monsters[monster_index].sleep_turns.max(skip);
            }
            self.record_debug(alloc::format!(
                "Cleric Turn Undead: 2d6 rolled {} x{} = {} holy damage to {} (hp {}), loses next action.",
                roll,
                multiplier,
                damage,
                monster_name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, monster_kind, monster_name));
            }
        }
        let text = if first_multiplier == 0 {
            alloc::format!(
                "Your turn undead washes over {} undead, but they are immune to holy damage!",
                affected
            )
        } else {
            alloc::format!(
                "Your turn undead sears {} undead for {} holy damage!",
                affected, first_damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Cleric cast Turn Undead for {} mana ({} remaining): affected {} undead.",
            TURN_UNDEAD_COST,
            self.mana,
            affected
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_rage(&mut self) -> bool {
        if !self.has_path(ClassPath::Berserker) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        self.path_buff_turns = 5;
        self.path_cooldown = 6;
        self.set_message("You fly into a berserk rage!");
        self.record_debug(alloc::string::String::from(
            "Berserker used Rage: +2 attack/damage and +0.2 speed for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_bulwark_stance(&mut self) -> bool {
        if !self.has_path(ClassPath::Bulwark) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        self.path_buff_turns = 5;
        self.path_cooldown = 6;
        self.set_message("You brace behind your shield.");
        self.record_debug(alloc::string::String::from(
            "Bulwark used Bulwark Stance: +3 AC for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_shield_bash(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Bulwark) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        let tx = self.px as i32 + dx;
        let ty = self.py as i32 + dy;
        if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let Some(monster_index) = self.find_monster_at(tx as usize, ty as usize) else {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        };
        if self.monsters[monster_index].friendly {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let roll = Dice::new(1, 4).roll(&mut self.rng) + self.strength.max(0) / 2;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Bludgeoning, roll);
        self.path_cooldown = 4;
        if !dead {
            self.monsters[monster_index].sleep_turns =
                self.monsters[monster_index].sleep_turns.max(1);
        }
        let text = if multiplier == 0 {
            alloc::format!(
                "Your shield bash strikes {} but it is immune to bludgeoning damage!",
                monster_ref
            )
        } else if dead {
            alloc::format!(
                "Your shield bash slays {} for {} damage.",
                monster_ref,
                damage
            )
        } else {
            alloc::format!(
                "Your shield bash hits {} for {} damage and stuns it.",
                monster_ref,
                damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Bulwark Shield Bash dealt {} bludgeoning damage (x{}) to {} (hp {}); stunned={}.",
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0),
            !dead
        ));
        if dead {
            self.handle_monster_death(tx as usize, ty as usize, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_shadow_strike(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Assassin) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        let visibility = self.compute_visibility();
        let mut target: Option<(usize, i32)> = None;
        for step in 1..=4 {
            let tx = self.px as i32 + dx * step;
            let ty = self.py as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if is_opaque(self.tiles[uy * W + ux]) {
                break;
            }
            if let Some(index) = self.find_monster_at(ux, uy) {
                if !self.monsters[index].friendly && visibility[uy * W + ux] {
                    target = Some((index, step));
                }
                break;
            }
        }
        let Some((monster_index, step)) = target else {
            self.set_message("Shadow Strike finds no visible target in that direction.");
            return false;
        };
        if step > 1 {
            let landing_x = (self.px as i32 + dx * (step - 1)) as usize;
            let landing_y = (self.py as i32 + dy * (step - 1)) as usize;
            if self.find_monster_at(landing_x, landing_y).is_some()
                || !self.is_walkable(landing_x as i32, landing_y as i32)
            {
                self.set_message("Shadow Strike finds no room to strike from.");
                return false;
            }
            self.px = landing_x;
            self.py = landing_y;
        }
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let weapon = self.wielded_weapon();
        let parts = self.weapon_damage_parts(weapon, false);
        let weapon_roll = parts.dice.count as i32;
        let _ = weapon_roll;
        let roll = parts.dice.roll(&mut self.rng);
        let mut raw = parts.total_for(roll) * 2;
        raw += 3 + (self.level / 5) as i32;
        let damage_type = weapon
            .map(|gear| gear.damage_type())
            .unwrap_or(DamageType::Bludgeoning);
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, damage_type, raw);
        self.path_cooldown = 4;
        let text = if multiplier == 0 {
            alloc::format!(
                "Your shadow strike hits {} but it is immune to {} damage!",
                monster_ref,
                damage_type.label()
            )
        } else if dead {
            alloc::format!(
                "Your shadow strike slays {} for {} damage.",
                monster_ref,
                damage
            )
        } else {
            alloc::format!(
                "Your shadow strike hits {} for {} damage.",
                monster_ref,
                damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Assassin Shadow Strike dealt {} {} damage (x{}) to {} (hp {}).",
            damage,
            damage_type.label(),
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_venom_cloud(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Assassin) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(center_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Venom Cloud finds no visible target in that direction.");
            return false;
        };
        let cx = self.monsters[center_index].x;
        let cy = self.monsters[center_index].y;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - cx as i32).abs().max((monster.y as i32 - cy as i32).abs())
                        <= 1
            })
            .map(|(index, _)| index)
            .collect();
        let roll = Dice::new(2, 4).roll(&mut self.rng);
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut total = 0usize;
        let mut first_damage = 0i32;
        for monster_index in targets {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Poison, roll);
            if total == 0 {
                first_damage = damage;
            }
            total += 1;
            self.record_debug(alloc::format!(
                "Assassin Venom Cloud: 2d4 rolled {} x{} = {} poison damage to {} (hp {}).",
                roll,
                multiplier,
                damage,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        self.path_cooldown = 4;
        self.set_message(&alloc::format!(
            "Your venom cloud poisons {} enemies for {} poison damage!",
            total, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_smoke_bomb(&mut self) -> bool {
        if !self.has_path(ClassPath::Shadowdancer) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs()) <= 2
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for a smoke bomb.");
            return false;
        }
        for &monster_index in &targets {
            self.monsters[monster_index].sleep_turns =
                self.monsters[monster_index].sleep_turns.max(1);
        }
        self.path_cooldown = 4;
        self.set_message(&alloc::format!(
            "A cloud of smoke blinds {} enemies!",
            targets.len()
        ));
        self.record_debug(alloc::format!(
            "Shadowdancer Smoke Bomb blinded {} enemies for 1 action.",
            targets.len()
        ));
        true
    }

    pub(super) fn cast_mirror_image(&mut self) -> bool {
        if !self.has_path(ClassPath::Shadowdancer) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        self.path_buff_turns = 5;
        self.path_cooldown = 6;
        self.set_message("Mirror images swirl around you.");
        self.record_debug(alloc::string::String::from(
            "Shadowdancer Mirror Image: +4 AC for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_consecrate(&mut self) -> bool {
        if !self.has_path(ClassPath::Crusader) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 5;
        self.path_buff_turns = 5;
        self.set_message("The ground glows with holy fire.");
        self.record_debug(alloc::string::String::from(
            "Crusader cast Consecrate: nearby enemies take 2 holy damage each turn for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_warden_aegis(&mut self) -> bool {
        if !self.has_path(ClassPath::Warden) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 5;
        self.shield_turns = 5;
        self.set_message("A divine aegis surrounds you.");
        self.record_debug(alloc::string::String::from(
            "Warden cast Aegis: +4 AC for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_warden_sanctuary(&mut self) -> bool {
        if !self.has_path(ClassPath::Warden) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        self.path_buff_turns = 5;
        self.set_message("A sanctuary shields you from harm.");
        self.record_debug(alloc::string::String::from(
            "Warden cast Sanctuary: +2 AC and enemy attack penalty for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_fireball(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Arcanist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 6 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(center_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Fireball finds no visible target in that direction.");
            return false;
        };
        let cx = self.monsters[center_index].x;
        let cy = self.monsters[center_index].y;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - cx as i32).abs().max((monster.y as i32 - cy as i32).abs())
                        <= 1
            })
            .map(|(index, _)| index)
            .collect();
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let roll = Dice::new(3, 6).roll(&mut self.rng);
        let raw = roll + level / 2;
        self.mana -= 6;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut total = 0usize;
        let mut first_damage = 0i32;
        for monster_index in targets {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Fire, raw);
            if total == 0 {
                first_damage = damage;
            }
            total += 1;
            self.record_debug(alloc::format!(
                "Arcanist Fireball: 3d6 rolled {} + level/2 {} = {} raw x{} = {} fire damage to {} (hp {}).",
                roll,
                level / 2,
                raw,
                multiplier,
                damage,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        self.set_message(&alloc::format!(
            "Your fireball explodes, hitting {} enemies for {} fire damage!",
            total, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_chain_lightning(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Arcanist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(primary_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Chain Lightning finds no visible target in that direction.");
            return false;
        };
        let px = self.monsters[primary_index].x;
        let py = self.monsters[primary_index].y;
        let mut targets = vec![primary_index];
        for (index, monster) in self.monsters.iter().enumerate() {
            if targets.len() >= 3 || index == primary_index || !monster.is_alive() || monster.friendly {
                continue;
            }
            if (monster.x as i32 - px as i32).abs().max((monster.y as i32 - py as i32).abs()) <= 2 {
                targets.push(index);
            }
        }
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let roll = Dice::new(2, 8).roll(&mut self.rng);
        let raw = roll + level / 2;
        self.mana -= 5;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let target_raw = if position == 0 { raw } else { (raw / 2).max(1) };
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Lightning, target_raw);
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Arcanist Chain Lightning: 2d8 rolled {} + level/2 {} = {} raw x{} = {} lightning damage to {} (hp {}).",
                roll,
                level / 2,
                target_raw,
                multiplier,
                damage,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Your chain lightning arcs through {} enemies for {} lightning damage!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_greater_shield(&mut self) -> bool {
        if !self.has_path(ClassPath::Arcanist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 5;
        self.shield_turns = 6;
        self.divine_ward_turns = 6;
        self.set_message("A greater shield surrounds you.");
        self.record_debug(alloc::string::String::from(
            "Arcanist cast Greater Shield: +7 AC for 6 turns.",
        ));
        true
    }

    pub(super) fn cast_haste(&mut self) -> bool {
        if !self.has_path(ClassPath::Arcanist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 5;
        self.path_buff_turns = 5;
        self.set_message("Your movements speed up.");
        self.record_debug(alloc::string::String::from(
            "Arcanist cast Haste: +0.2 speed for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_curse(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Necromancer) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Curse finds no visible target in that direction.");
            return false;
        };
        self.mana -= 4;
        let duration = (4 + self.level / 5).min(255) as u8;
        self.monsters[monster_index].curse_turns =
            self.monsters[monster_index].curse_turns.max(duration);
        let name = self.monsters[monster_index].name();
        self.set_message(&alloc::format!("The {} is cursed.", name));
        self.record_debug(alloc::format!(
            "Necromancer cast Curse on {} for {} turns.",
            name,
            duration
        ));
        true
    }

    pub(super) fn cast_bone_armor(&mut self) -> bool {
        if !self.has_path(ClassPath::Necromancer) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        self.path_buff_turns = 6;
        self.set_message("Bone armor knits around you.");
        self.record_debug(alloc::string::String::from(
            "Necromancer cast Bone Armor: +3 AC for 6 turns.",
        ));
        true
    }

    pub(super) fn cast_animate_dead(&mut self) -> bool {
        if !self.has_path(ClassPath::Necromancer) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 6 {
            self.set_message("Not enough mana.");
            return false;
        }
        let mut target: Option<(usize, i32)> = None;
        for (index, monster) in self.monsters.iter().enumerate() {
            if monster.is_alive() || monster.friendly {
                continue;
            }
            // Something is standing on this corpse, so it cannot rise.
            if (monster.x, monster.y) == (self.px, self.py)
                || self.find_monster_at(monster.x, monster.y).is_some()
            {
                continue;
            }
            let distance = (monster.x as i32 - self.px as i32)
                .abs()
                .max((monster.y as i32 - self.py as i32).abs());
            if distance <= 5 && target.map(|(_, best)| distance < best).unwrap_or(true) {
                target = Some((index, distance));
            }
        }
        let Some((monster_index, _)) = target else {
            self.set_message("There are no corpses nearby to animate.");
            return false;
        };
        self.mana -= 6;
        let name = self.monsters[monster_index].name();
        let max_hp = self.monsters[monster_index].max_hp.max(1);
        let monster = &mut self.monsters[monster_index];
        monster.hp = (max_hp / 2).max(1);
        monster.sleep_turns = 0;
        monster.curse_turns = 0;
        monster.energy = 0;
        monster.friendly = true;
        self.set_message(&alloc::format!("The {} rises to serve you!", name));
        self.record_debug(alloc::format!(
            "Necromancer cast Animate Dead, raising {} with {}/{} HP.",
            name,
            self.monsters[monster_index].hp,
            self.monsters[monster_index].max_hp
        ));
        true
    }

    pub(super) fn cast_mass_heal(&mut self) -> bool {
        if !self.has_path(ClassPath::Bishop) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 7 {
            self.set_message("Not enough mana.");
            return false;
        }
        if self.hit_points >= self.max_hp() && self.poisoned_turns == 0 && !self.diseased {
            self.set_message("You are already at full health.");
            return false;
        }
        self.mana -= 7;
        let before = self.hit_points;
        let heal = 20 + self.wisdom.max(0) / 2;
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - before;
        self.poisoned_turns = 0;
        self.diseased = false;
        self.set_message(&alloc::format!(
            "Your mass heal restores {} hit points and cleanses your ailments.",
            restored
        ));
        self.record_debug(alloc::format!(
            "Bishop cast Mass Heal for 7 mana ({} remaining), restoring {} hit points ({}/{}).",
            self.mana,
            restored,
            self.hit_points,
            self.max_hp()
        ));
        true
    }

    pub(super) fn cast_bishop_sanctuary(&mut self) -> bool {
        if !self.has_path(ClassPath::Bishop) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        self.path_buff_turns = 5;
        self.set_message("A sanctuary surrounds you.");
        self.record_debug(alloc::string::String::from(
            "Bishop cast Sanctuary: +2 AC and enemy attack penalty for 5 turns.",
        ));
        true
    }

    pub(super) fn cast_holy_fire(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Exorcist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        let mut targets: Vec<usize> = Vec::new();
        for step in 1..=5 {
            let tx = self.px as i32 + dx * step;
            let ty = self.py as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if is_opaque(self.tiles[uy * W + ux]) {
                break;
            }
            if let Some(index) = self.find_monster_at(ux, uy) {
                if !self.monsters[index].friendly {
                    targets.push(index);
                }
            }
        }
        if targets.is_empty() {
            self.set_message("Holy Fire finds no target in that direction.");
            return false;
        }
        self.mana -= 5;
        let roll = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Holy, roll);
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Exorcist Holy Fire: 2d6 + WIS/2 = {} raw x{} = {} holy damage to {} (hp {}).",
                roll,
                multiplier,
                damage,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Your holy fire scorches {} enemies for {} holy damage!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_banish(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Exorcist) {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 6 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Banish finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let roll = if monster_kind.is_undead() {
            Dice::new(4, 6).roll(&mut self.rng) + self.wisdom.max(0)
        } else {
            Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2
        };
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Holy, roll);
        self.mana -= 6;
        let text = Self::typed_spell_message(
            "banishment",
            &monster_ref,
            DamageType::Holy,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Exorcist Banish dealt {} holy damage (x{}) to {} (hp {}).",
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    fn path_ability_ready(&mut self) -> bool {
        if self.path_cooldown > 0 {
            self.set_message(&alloc::format!(
                "That ability is not ready yet ({} turns).",
                self.path_cooldown
            ));
            return false;
        }
        true
    }

    pub(super) fn cast_dissonant_whisper(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Bard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 3 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Dissonant Whisper finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let mut damage = Dice::new(1, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        if self.monsters[monster_index].curse_turns > 0 {
            damage += 2;
        }
        self.mana -= 3;
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let text = if dead {
            alloc::format!("Your dissonant whisper slays {} for {} damage.", monster_ref, damage)
        } else {
            alloc::format!(
                "Your dissonant whisper strikes {} for {} damage.",
                monster_ref, damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Bard cast Dissonant Whisper for 3 mana ({} remaining), dealt {} damage to {} (hp {}).",
            self.mana,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_inspire(&mut self) -> bool {
        if self.class != CharacterClass::Bard {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        let duration = if self.class_path == Some(ClassPath::Minstrel) {
            BLESS_DURATION + 2
        } else {
            BLESS_DURATION
        };
        self.bless_turns = duration;
        self.set_message("Your song lifts your spirits.");
        self.record_debug(alloc::format!(
            "Bard cast Inspire for 4 mana ({} remaining): +2 attack/damage for {} turns.",
            self.mana,
            duration
        ));
        true
    }

    pub(super) fn cast_thorn_bolt(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Druid {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 3 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Thorn Bolt finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let raw = Dice::new(1, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Piercing, raw);
        self.mana -= 3;
        let text = Self::typed_spell_message(
            "thorn bolt",
            &monster_ref,
            DamageType::Piercing,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Druid cast Thorn Bolt for 3 mana ({} remaining): {} piercing damage (x{}) to {} (hp {}).",
            self.mana,
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_entangle(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Druid {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Entangle finds no visible target in that direction.");
            return false;
        };
        self.mana -= 4;
        let duration = (2 + self.level / 5).min(255) as u8;
        self.monsters[monster_index].sleep_turns =
            self.monsters[monster_index].sleep_turns.max(duration);
        let name = self.monsters[monster_index].name();
        self.set_message(&alloc::format!("Thorny vines entangle the {}.", name));
        self.record_debug(alloc::format!(
            "Druid cast Entangle for 4 mana ({} remaining) on {} for {} turns.",
            self.mana,
            name,
            duration
        ));
        true
    }

    pub(super) fn cast_hunters_mark(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Hunter) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if !self.path_ability_ready() {
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Hunter's Mark finds no visible target in that direction.");
            return false;
        };
        let duration = (5 + self.level / 5).min(255) as u8;
        self.monsters[monster_index].curse_turns =
            self.monsters[monster_index].curse_turns.max(duration);
        self.path_cooldown = 4;
        let name = self.monsters[monster_index].name();
        self.set_message(&alloc::format!("You mark the {} as your quarry.", name));
        self.record_debug(alloc::format!(
            "Hunter used Hunter's Mark on {} for {} turns.",
            name,
            duration
        ));
        true
    }

    pub(super) fn cast_aimed_shot(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Hunter) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if !self.path_ability_ready() {
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Aimed Shot finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let level = self.level.max(1).min(i32::MAX as u32) as i32;
        let raw = Dice::new(1, 10).roll(&mut self.rng)
            + self.dexterity.max(0) / 2
            + level / 2;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Piercing, raw);
        self.path_cooldown = 4;
        let text = Self::typed_spell_message(
            "aimed shot",
            &monster_ref,
            DamageType::Piercing,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Hunter used Aimed Shot for {} piercing damage (x{}) to {} (hp {}).",
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_call_companion(&mut self) -> bool {
        if !self.has_path(ClassPath::Beastmaster) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if !self.path_ability_ready() {
            return false;
        }
        if self.monsters.iter().any(|monster| monster.is_alive() && monster.friendly) {
            self.set_message("Your companion is already here.");
            return false;
        }
        let mut spot: Option<(usize, usize)> = None;
        for (dx, dy) in [
            (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1),
        ] {
            let nx = self.px as i32 + dx;
            let ny = self.py as i32 + dy;
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                continue;
            }
            let ux = nx as usize;
            let uy = ny as usize;
            if self.find_monster_at(ux, uy).is_none() && self.is_walkable(nx, ny) {
                spot = Some((ux, uy));
                break;
            }
        }
        let Some((sx, sy)) = spot else {
            self.set_message("There is no room for your companion.");
            return false;
        };
        let mut companion = Monster::new(MonsterKind::Wolf, sx, sy, self.depth);
        let bonus_hp = (self.level as i32) * 2;
        companion.max_hp += bonus_hp;
        companion.hp = companion.max_hp;
        companion.attack += (self.level as i32) / 2;
        companion.friendly = true;
        self.monsters.push(companion);
        self.path_cooldown = 10;
        self.set_message("A wolf answers your call!");
        self.record_debug(alloc::format!(
            "Beastmaster called a wolf companion at ({}, {}) with {}/{} HP.",
            sx,
            sy,
            self.monsters.last().unwrap().hp,
            self.monsters.last().unwrap().max_hp
        ));
        true
    }

    pub(super) fn cast_mend_beast(&mut self) -> bool {
        if !self.has_path(ClassPath::Beastmaster) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if !self.path_ability_ready() {
            return false;
        }
        let Some(index) = self
            .monsters
            .iter()
            .position(|monster| monster.is_alive() && monster.friendly)
        else {
            self.set_message("You have no companion to mend.");
            return false;
        };
        if self.monsters[index].hp >= self.monsters[index].max_hp {
            self.set_message("Your companion is already at full health.");
            return false;
        }
        let heal = 10 + self.wisdom.max(0) / 2;
        let before = self.monsters[index].hp;
        self.monsters[index].hp =
            (self.monsters[index].hp + heal).min(self.monsters[index].max_hp);
        let restored = self.monsters[index].hp - before;
        self.path_cooldown = 5;
        self.set_message(&alloc::format!(
            "Your companion recovers {} hit points.",
            restored
        ));
        self.record_debug(alloc::format!(
            "Beastmaster used Mend Beast, restoring {} HP to companion ({}/{}).",
            restored,
            self.monsters[index].hp,
            self.monsters[index].max_hp
        ));
        true
    }

    pub(super) fn cast_soothing_song(&mut self) -> bool {
        if !self.has_path(ClassPath::Minstrel) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        if self.hit_points >= self.max_hp() {
            self.set_message("You are already at full health.");
            return false;
        }
        self.mana -= 4;
        let before = self.hit_points;
        let heal = 8 + self.charisma.max(0) / 2;
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - before;
        self.set_message(&alloc::format!(
            "Your soothing song restores {} hit points.",
            restored
        ));
        self.record_debug(alloc::format!(
            "Minstrel cast Soothing Song for 4 mana ({} remaining), restoring {} HP ({}/{}).",
            self.mana,
            restored,
            self.hit_points,
            self.max_hp()
        ));
        true
    }

    pub(super) fn cast_lullaby(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Minstrel) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Lullaby finds no visible target in that direction.");
            return false;
        };
        self.mana -= 5;
        let duration = (3 + self.level / 5).min(255) as u8;
        self.monsters[monster_index].sleep_turns =
            self.monsters[monster_index].sleep_turns.max(duration);
        let name = self.monsters[monster_index].name();
        self.set_message(&alloc::format!("Your lullaby puts the {} to sleep.", name));
        self.record_debug(alloc::format!(
            "Minstrel cast Lullaby for 5 mana ({} remaining) on {} for {} turns.",
            self.mana,
            name,
            duration
        ));
        true
    }

    pub(super) fn cast_blade_flourish(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Swordsinger) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 3 {
            self.set_message("Not enough mana.");
            return false;
        }
        let tx = self.px as i32 + dx;
        let ty = self.py as i32 + dy;
        if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let Some(monster_index) = self.find_monster_at(tx as usize, ty as usize) else {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        };
        if self.monsters[monster_index].friendly {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let weapon = self.wielded_weapon();
        let parts = self.weapon_damage_parts(weapon, false);
        let roll = parts.dice.roll(&mut self.rng);
        let raw = parts.total_for(roll) + self.charisma.max(0) / 2;
        let damage_type = weapon
            .map(|gear| gear.damage_type())
            .unwrap_or(DamageType::Slashing);
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, damage_type, raw);
        self.mana -= 3;
        let text = Self::typed_spell_message(
            "blade flourish",
            &monster_ref,
            damage_type,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Swordsinger Blade Flourish for 3 mana ({} remaining): {} {} damage (x{}) to {} (hp {}).",
            self.mana,
            damage,
            damage_type.label(),
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_sonic_slash(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Swordsinger) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Sonic Slash finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let mut damage = Dice::new(2, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        if self.monsters[monster_index].curse_turns > 0 {
            damage += 2;
        }
        self.mana -= 4;
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let text = if dead {
            alloc::format!("Your sonic slash slays {} for {} damage.", monster_ref, damage)
        } else {
            alloc::format!(
                "Your sonic slash strikes {} for {} damage.",
                monster_ref, damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Swordsinger Sonic Slash for 4 mana ({} remaining): {} damage to {} (hp {}).",
            self.mana,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_wild_shape(&mut self) -> bool {
        if !self.has_path(ClassPath::Shapeshifter) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        self.path_buff_turns = 8;
        self.set_message("You assume a feral beast form.");
        self.record_debug(alloc::string::String::from(
            "Shapeshifter Wild Shape: +2 AC and +2 attack/damage for 8 turns.",
        ));
        true
    }

    pub(super) fn cast_rend(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::Shapeshifter) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 3 {
            self.set_message("Not enough mana.");
            return false;
        }
        let tx = self.px as i32 + dx;
        let ty = self.py as i32 + dy;
        if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let Some(monster_index) = self.find_monster_at(tx as usize, ty as usize) else {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        };
        if self.monsters[monster_index].friendly {
            self.set_message("There is no adjacent enemy in that direction.");
            return false;
        }
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Slashing, raw);
        self.mana -= 3;
        let text = Self::typed_spell_message(
            "rend",
            &monster_ref,
            DamageType::Slashing,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Shapeshifter Rend for 3 mana ({} remaining): {} slashing damage (x{}) to {} (hp {}).",
            self.mana,
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_barkskin(&mut self) -> bool {
        if !self.has_path(ClassPath::GroveWarden) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 4 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 4;
        self.path_buff_turns = 6;
        self.set_message("Your skin hardens like bark.");
        self.record_debug(alloc::string::String::from(
            "Grove Warden Barkskin: +4 AC for 6 turns.",
        ));
        true
    }

    pub(super) fn cast_call_lightning(&mut self, dx: i32, dy: i32) -> bool {
        if !self.has_path(ClassPath::GroveWarden) {
            self.set_message("You do not know that ability.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(primary_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Call Lightning finds no visible target in that direction.");
            return false;
        };
        let px = self.monsters[primary_index].x;
        let py = self.monsters[primary_index].y;
        let mut targets = vec![primary_index];
        for (index, monster) in self.monsters.iter().enumerate() {
            if targets.len() >= 2 || index == primary_index || !monster.is_alive() || monster.friendly {
                continue;
            }
            if (monster.x as i32 - px as i32).abs().max((monster.y as i32 - py as i32).abs()) <= 1 {
                targets.push(index);
            }
        }
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        self.mana -= 5;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let target_raw = if position == 0 { raw } else { (raw / 2).max(1) };
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Lightning, target_raw);
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Grove Warden Call Lightning: {} lightning damage (x{}) to {} (hp {}).",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Call Lightning strikes {} enemies for {} lightning damage!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_disintegrate(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard
            || self.level < 8
        {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 8 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Disintegrate finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let mut damage = Dice::new(4, 6).roll(&mut self.rng) + self.intelligence.max(0) / 2;
        if self.monsters[monster_index].curse_turns > 0 {
            damage += 2;
        }
        self.mana -= 8;
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let text = if dead {
            alloc::format!("Your disintegrate ray slays {} for {} damage.", monster_ref, damage)
        } else {
            alloc::format!(
                "Your disintegrate ray strikes {} for {} damage.",
                monster_ref, damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Wizard cast Disintegrate for 8 mana ({} remaining), dealt {} damage to {} (hp {}).",
            self.mana,
            damage,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_meteor_swarm(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Wizard || self.level < 9 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 10 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(center_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Meteor Swarm finds no visible target in that direction.");
            return false;
        };
        let cx = self.monsters[center_index].x;
        let cy = self.monsters[center_index].y;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - cx as i32).abs().max((monster.y as i32 - cy as i32).abs())
                        <= 2
            })
            .map(|(index, _)| index)
            .collect();
        let raw = Dice::new(3, 6).roll(&mut self.rng) + self.intelligence.max(0) / 2;
        self.mana -= 10;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Fire, raw);
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Wizard Meteor Swarm: {} fire damage (x{}) to {} (hp {}).",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Your meteor swarm slams {} enemies for {} fire damage!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_celestial_shield(&mut self) -> bool {
        if self.class != CharacterClass::Cleric || self.level < 7 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 6 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 6;
        self.shield_turns = 8;
        self.divine_ward_turns = 8;
        self.set_message("A celestial shield descends around you.");
        self.record_debug(alloc::string::String::from(
            "Cleric cast Celestial Shield: +7 AC for 8 turns.",
        ));
        true
    }

    pub(super) fn cast_divine_word(&mut self) -> bool {
        if self.class != CharacterClass::Cleric || self.level < 8 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 9 {
            self.set_message("Not enough mana.");
            return false;
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs()) <= 3
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            self.set_message("There are no enemies within 3 squares.");
            return false;
        }
        self.mana -= 9;
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Holy, raw);
            if position == 0 {
                first_damage = damage;
            }
            if !dead {
                self.monsters[monster_index].sleep_turns =
                    self.monsters[monster_index].sleep_turns.max(1);
            }
            self.record_debug(alloc::format!(
                "Cleric Divine Word: {} holy damage (x{}) to {} (hp {}), stunned.",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Your divine word sears {} enemies for {} holy damage and stuns them!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_sunbeam(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Druid || self.level < 8 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 7 {
            self.set_message("Not enough mana.");
            return false;
        }
        let mut targets: Vec<usize> = Vec::new();
        for step in 1..=6 {
            let tx = self.px as i32 + dx * step;
            let ty = self.py as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if is_opaque(self.tiles[uy * W + ux]) {
                break;
            }
            if let Some(index) = self.find_monster_at(ux, uy) {
                if !self.monsters[index].friendly {
                    targets.push(index);
                }
            }
        }
        if targets.is_empty() {
            self.set_message("Sunbeam finds no target in that direction.");
            return false;
        }
        self.mana -= 7;
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Radiant, raw);
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Druid Sunbeam: {} radiant damage (x{}) to {} (hp {}).",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Your sunbeam scorches {} enemies for {} radiant damage!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_regrowth(&mut self) -> bool {
        if self.class != CharacterClass::Druid || self.level < 7 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 5 {
            self.set_message("Not enough mana.");
            return false;
        }
        if self.hit_points >= self.max_hp() && self.poisoned_turns == 0 {
            self.set_message("You are already at full health.");
            return false;
        }
        self.mana -= 5;
        let before = self.hit_points;
        let heal = 15 + self.wisdom.max(0) / 2;
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - before;
        self.poisoned_turns = 0;
        self.set_message(&alloc::format!(
            "Regrowth restores {} hit points and purges poison.",
            restored
        ));
        self.record_debug(alloc::format!(
            "Druid cast Regrowth for 5 mana ({} remaining), restoring {} HP ({}/{}).",
            self.mana,
            restored,
            self.hit_points,
            self.max_hp()
        ));
        true
    }

    pub(super) fn cast_heroic_ballad(&mut self) -> bool {
        if self.class != CharacterClass::Bard || self.level < 7 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 6 {
            self.set_message("Not enough mana.");
            return false;
        }
        self.mana -= 6;
        self.bless_turns = self.bless_turns.max(8);
        self.shield_turns = self.shield_turns.max(6);
        self.set_message("A heroic ballad lifts your heart and wards you from harm.");
        self.record_debug(alloc::string::String::from(
            "Bard cast Heroic Ballad: Bless for 8 turns and Shield for 6 turns.",
        ));
        true
    }

    pub(super) fn cast_cacophony(&mut self) -> bool {
        if self.class != CharacterClass::Bard || self.level < 8 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 7 {
            self.set_message("Not enough mana.");
            return false;
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs()) <= 2
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for a cacophony.");
            return false;
        }
        self.mana -= 7;
        let roll = Dice::new(2, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let damage = roll + if self.monsters[monster_index].curse_turns > 0 { 2 } else { 0 };
            if position == 0 {
                first_damage = damage;
            }
            self.monsters[monster_index].hp -= damage;
            if damage > 0 {
                self.monsters[monster_index].sleep_turns = 0;
            }
            let dead = self.monsters[monster_index].hp <= 0;
            if !dead {
                self.monsters[monster_index].sleep_turns =
                    self.monsters[monster_index].sleep_turns.max(1);
            }
            self.record_debug(alloc::format!(
                "Bard Cacophony: {} damage to {} (hp {}).",
                damage,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let count = targets.len();
        self.set_message(&alloc::format!(
            "A cacophony blasts {} enemies for {} damage and staggers them!",
            count, first_damage
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }

    pub(super) fn cast_hammer_of_justice(&mut self, dx: i32, dy: i32) -> bool {
        if self.class != CharacterClass::Paladin || self.level < 8 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 7 {
            self.set_message("Not enough mana.");
            return false;
        }
        let visibility = self.compute_visibility();
        let Some(monster_index) = self.visible_monster_in_direction(dx, dy, &visibility) else {
            self.set_message("Hammer of Justice finds no visible target in that direction.");
            return false;
        };
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let raw = Dice::new(3, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let (damage, multiplier, dead) =
            self.apply_typed_spell_damage(monster_index, DamageType::Holy, raw);
        self.mana -= 7;
        let text = Self::typed_spell_message(
            "hammer of justice",
            &monster_ref,
            DamageType::Holy,
            damage,
            multiplier,
            dead,
        );
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Paladin cast Hammer of Justice for 7 mana ({} remaining): {} holy damage (x{}) to {} (hp {}).",
            self.mana,
            damage,
            multiplier,
            monster_name,
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        true
    }

    pub(super) fn cast_divine_retribution(&mut self) -> bool {
        if self.class != CharacterClass::Paladin || self.level < 9 {
            self.set_message("You do not know that spell.");
            return false;
        }
        if self.mana < 8 {
            self.set_message("Not enough mana.");
            return false;
        }
        let px = self.px as i32;
        let py = self.py as i32;
        let targets: Vec<usize> = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs()) <= 2
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for divine retribution.");
            return false;
        }
        self.mana -= 8;
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut total_dealt = 0i32;
        let mut first_damage = 0i32;
        for (position, monster_index) in targets.iter().copied().enumerate() {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let hp_before = self.monsters[monster_index].hp.max(0);
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Holy, raw);
            let actual = (hp_before - self.monsters[monster_index].hp.max(0)).max(0);
            total_dealt += actual;
            if position == 0 {
                first_damage = damage;
            }
            self.record_debug(alloc::format!(
                "Paladin Divine Retribution: {} holy damage (x{}) to {} (hp {}).",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        let heal = if total_dealt > 0 {
            (total_dealt / 2).max(1)
        } else {
            0
        };
        let hp_before = self.hit_points;
        self.hit_points = (self.hit_points + heal).min(self.max_hp());
        let restored = self.hit_points - hp_before;
        let count = targets.len();
        self.set_message(&alloc::format!(
            "Divine retribution sears {} enemies for {} holy damage and restores {} hit points!",
            count, first_damage, restored
        ));
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        true
    }
}
