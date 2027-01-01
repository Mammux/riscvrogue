//! Spells and class-path abilities.
//!
//! `SPELLS` is the only place that lists a spell's key, name, level and cost.
//! To add one, write its effect and add an entry: the prompt, the checks and
//! the dispatch all read the table.

use super::*;

pub(super) const SHIELD_DURATION: u8 = 4;
pub(super) const BLESS_DURATION: u8 = 5;
pub(super) const DIVINE_WARD_DURATION: u8 = 5;
pub(super) const LIGHT_SPELL_DURATION: u8 = 30;
const BLINK_DISTANCE: i32 = 6;
const TURN_UNDEAD_RADIUS: i32 = 3;
/// Abilities of a class path are learned with the path itself.
const PATH_LEVEL: u32 = 10;

#[derive(Clone, Copy)]
pub(super) enum Owner {
    Class(CharacterClass),
    Path(ClassPath),
}

#[derive(Clone, Copy)]
pub(super) enum Cost {
    Mana(i32),
    /// Free, but no ability of the path can be used again for this many turns.
    Cooldown(u8),
}

/// What casting does. Effects run after the class, level and cost have been
/// checked. They call `pay` once nothing else can go wrong, and return whether
/// a turn has passed.
#[derive(Clone, Copy)]
pub(super) enum Effect {
    Now(fn(&mut DungeonState, &Spell) -> bool),
    /// Ask for a direction first. The text goes between the spell's name and
    /// "which direction?".
    Aim(&'static str, fn(&mut DungeonState, &Spell, i32, i32) -> bool),
}

pub(super) struct Spell {
    owner: Owner,
    pub(super) key: u8,
    pub(super) name: &'static str,
    pub(super) level: u32,
    pub(super) cost: Cost,
    effect: Effect,
    pub(super) description: &'static str,
}

impl Spell {
    pub(super) fn belongs_to(&self, state: &DungeonState) -> bool {
        match self.owner {
            Owner::Class(class) => class == state.class,
            Owner::Path(path) => Some(path) == state.class_path,
        }
    }
}

const fn class(
    class: CharacterClass,
    key: u8,
    name: &'static str,
    level: u32,
    mana: i32,
    effect: Effect,
    description: &'static str,
) -> Spell {
    Spell {
        owner: Owner::Class(class),
        key,
        name,
        level,
        cost: Cost::Mana(mana),
        effect,
        description,
    }
}

const fn path(
    path: ClassPath,
    key: u8,
    name: &'static str,
    cost: Cost,
    effect: Effect,
    description: &'static str,
) -> Spell {
    Spell {
        owner: Owner::Path(path),
        key,
        name,
        level: PATH_LEVEL,
        cost,
        effect,
        description,
    }
}

use CharacterClass::{Bard, Cleric, Druid, Paladin, Wizard};
use ClassPath::*;
use Cost::{Cooldown, Mana};
use DungeonState as S;
use Effect::{Aim, Now};

/// Every spell and ability, in the order the prompt lists them.
#[rustfmt::skip]
pub(super) static SPELLS: &[Spell] = &[
    class(Wizard, b'm', "Magic Missile", 1, 3, Aim(" at", S::magic_missile), "1d4 + level + INT/4 force; first visible target, ignores soak."),
    class(Wizard, b'i', "Identify", 1, 4, Now(S::identify_spell), "Reveal one unidentified scroll or item in the inventory."),
    class(Wizard, b'f', "Firebolt", 1, 2, Aim(" at", S::firebolt), "1d6 + INT/3 fire to first visible target in a direction."),
    class(Wizard, b's', "Shield", 2, 4, Now(S::shield_spell), "Grants +4 AC for 4 turns."),
    class(Wizard, b'z', "Sleep", 3, 5, Aim(" at", S::sleep_spell), "Puts first visible target to sleep for 3 + level/2 turns."),
    class(Wizard, b'b', "Blink", 4, 5, Aim(" in", S::blink), "Teleports up to 6 squares, stopping before walls or monsters."),
    class(Wizard, b'd', "Drain Life", 5, 6, Aim(" at", S::drain_life), "2d6 + level necrotic to adjacent foe; heals half damage dealt."),
    class(Wizard, b'x', "Disintegrate", 8, 8, Aim(" in", S::disintegrate), "4d6 + INT/2 direct damage to a visible target."),
    class(Wizard, b'o', "Meteor Swarm", 9, 10, Aim(" in", S::meteor_swarm), "3d6 + INT/2 fire to all enemies within 2 of a visible target."),

    class(Cleric, b'h', "Heal", 1, 4, Now(S::heal_spell), "Restores 8 + WIS/2 HP; refuses if already at full health."),
    class(Cleric, b'd', "Cure Disease", 1, 3, Now(S::cure_disease), "Cures disease; refuses if you are healthy."),
    class(Cleric, b'p', "Cure Poison", 1, 3, Now(S::cure_poison), "Cures poison; refuses if you are not poisoned."),
    class(Cleric, b'f', "Sacred Flame", 1, 3, Aim(" at", S::sacred_flame), "1d6 + WIS/2 radiant to first visible target in a direction."),
    class(Cleric, b'l', "Light", 2, 2, Now(S::light_spell), "Grants +5 light radius for 30 turns."),
    class(Cleric, b's', "Smite", 3, 5, Aim("", S::smite), "2d6 + level holy to an adjacent enemy in a direction."),
    class(Cleric, b't', "Turn Undead", 3, 5, Now(S::turn_undead), "2d6 holy to undead within 3 squares; they lose a turn."),
    class(Cleric, b'b', "Bless", 4, 5, Now(S::bless_spell), "Grants +2 attack and damage for 5 turns."),
    class(Cleric, b'g', "Celestial Shield", 7, 6, Now(S::celestial_shield), "Grants +7 AC for 8 turns."),
    class(Cleric, b'w', "Divine Word", 8, 9, Now(S::divine_word), "2d8 + WIS/2 holy to foes within 3 squares; stuns."),

    class(Paladin, b'h', "Heal", 1, 4, Now(S::heal_spell), "Restores 8 + WIS/2 HP; refuses if already at full health."),
    class(Paladin, b'w', "Divine Ward", 2, 4, Now(S::divine_ward), "Grants +3 AC for 5 turns."),
    class(Paladin, b'b', "Bless", 3, 5, Now(S::bless_spell), "Grants +2 attack and damage for 5 turns."),
    class(Paladin, b's', "Smite", 5, 5, Aim("", S::smite), "1d6 + level/2 holy to an adjacent enemy in a direction."),
    class(Paladin, b'j', "Hammer of Justice", 8, 7, Aim(" in", S::hammer_of_justice), "3d6 + WIS/2 holy to first visible target in a direction."),
    class(Paladin, b'r', "Divine Retribution", 9, 8, Now(S::divine_retribution), "2d6 + WIS/2 holy to foes within 2 squares; heals half dealt."),

    class(Bard, b'd', "Dissonant Whisper", 1, 3, Aim(" in", S::dissonant_whisper), "1d6 + CHA/2 direct damage to first visible target in a direction."),
    class(Bard, b'i', "Identify", 1, 4, Now(S::identify_spell), "Reveal one unidentified scroll or item in the inventory."),
    class(Bard, b'v', "Inspire", 1, 4, Now(S::inspire), "Grants +2 attack and damage for 5 turns (7 for Minstrels)."),
    class(Bard, b't', "Heroic Ballad", 7, 6, Now(S::heroic_ballad), "Grants Bless for 8 turns and Shield for 6 turns."),
    class(Bard, b'o', "Cacophony", 8, 7, Now(S::cacophony), "2d6 + CHA/2 direct damage to foes within 2 squares; staggers."),

    class(Druid, b'f', "Thorn Bolt", 1, 3, Aim(" in", S::thorn_bolt), "1d8 + WIS/2 piercing to first visible target in a direction."),
    class(Druid, b'e', "Entangle", 1, 4, Aim(" in", S::entangle), "Roots first visible target for 2 + level/5 turns; wakes on damage."),
    class(Druid, b'g', "Regrowth", 7, 5, Now(S::regrowth), "Restores 15 + WIS/2 HP and purges poison."),
    class(Druid, b's', "Sunbeam", 8, 7, Aim(" in", S::sunbeam), "2d8 + WIS/2 radiant to enemies in a line up to 6 squares."),

    path(Berserker, b'r', "Rage", Cooldown(6), Now(S::rage), "Grants +2 attack/damage and +0.2 speed for 5 turns."),
    path(Bulwark, b'b', "Shield Bash", Cooldown(4), Aim(" in", S::shield_bash), "1d4 + STR/2 bludgeoning to adjacent foe; stuns. Cooldown 4."),
    path(Bulwark, b'v', "Bulwark Stance", Cooldown(6), Now(S::bulwark_stance), "Grants +3 AC for 5 turns. Cooldown 6."),
    path(Assassin, b's', "Shadow Strike", Cooldown(4), Aim(" in", S::shadow_strike), "Dashes up to 4 squares and strikes for double weapon damage."),
    path(Assassin, b'v', "Venom Cloud", Cooldown(4), Aim(" in", S::venom_cloud), "2d4 poison to enemies within 1 of a visible target. Cooldown 4."),
    path(Shadowdancer, b'x', "Smoke Bomb", Cooldown(4), Now(S::smoke_bomb), "Blinds enemies within 2 squares for 1 action. Cooldown 4."),
    path(Shadowdancer, b'm', "Mirror Image", Cooldown(6), Now(S::mirror_image), "Grants +4 AC for 5 turns. Cooldown 6."),
    path(Crusader, b'e', "Consecrate", Mana(5), Now(S::consecrate), "Nearby enemies take 2 holy damage each turn for 5 turns."),
    path(Warden, b'a', "Aegis", Mana(5), Now(S::aegis), "Grants +4 AC for 5 turns."),
    path(Warden, b'e', "Sanctuary", Mana(4), Now(S::warden_sanctuary), "Grants +2 AC and enemy attack penalty for 5 turns."),
    path(Arcanist, b'q', "Fireball", Mana(6), Aim(" in", S::fireball), "3d6 + level/2 fire to enemies within 1 of a visible target."),
    path(Arcanist, b'l', "Chain Lightning", Mana(5), Aim(" in", S::chain_lightning), "2d8 + level/2 lightning to a visible target and up to 2 nearby."),
    path(Arcanist, b'g', "Greater Shield", Mana(5), Now(S::greater_shield), "Grants +7 AC for 6 turns."),
    path(Arcanist, b'h', "Haste", Mana(5), Now(S::haste), "Grants +0.2 speed for 5 turns."),
    path(Necromancer, b'c', "Curse", Mana(4), Aim(" in", S::curse), "Curses a visible target; it takes +2 damage for 4 + level/5 turns."),
    path(Necromancer, b'a', "Bone Armor", Mana(4), Now(S::bone_armor), "Grants +3 AC for 6 turns."),
    path(Necromancer, b'r', "Animate Dead", Mana(6), Now(S::animate_dead), "Raises the nearest corpse within 5 squares as a friendly ally."),
    path(Bishop, b'm', "Mass Heal", Mana(7), Now(S::mass_heal), "Restores 20 + WIS/2 HP and cleanses poison and disease."),
    path(Bishop, b'y', "Sanctuary", Mana(4), Now(S::bishop_sanctuary), "Grants +2 AC and enemy attack penalty for 5 turns."),
    path(Exorcist, b'q', "Holy Fire", Mana(5), Aim(" in", S::holy_fire), "2d6 + WIS/2 holy to all enemies in a line up to 5 squares."),
    path(Exorcist, b'x', "Banish", Mana(6), Aim(" in", S::banish), "2d6 + WIS/2 holy to a visible target; 4d6 + WIS vs undead."),
    path(Hunter, b'm', "Hunter's Mark", Cooldown(4), Aim(" in", S::hunters_mark), "Marks visible target; it takes +2 damage for 5 + level/5 turns."),
    path(Hunter, b's', "Aimed Shot", Cooldown(4), Aim(" in", S::aimed_shot), "1d10 + DEX/2 + level/2 piercing to a visible target. Cooldown 4."),
    path(Beastmaster, b'c', "Call Companion", Cooldown(10), Now(S::call_companion), "Summons a friendly wolf companion. Cooldown 10."),
    path(Beastmaster, b'h', "Mend Beast", Cooldown(5), Now(S::mend_beast), "Heals companion for 10 + WIS/2 HP. Cooldown 5."),
    path(Minstrel, b'h', "Soothing Song", Mana(4), Now(S::soothing_song), "Restores 8 + CHA/2 HP."),
    path(Minstrel, b'y', "Lullaby", Mana(5), Aim(" in", S::lullaby), "Puts visible target to sleep for 3 + level/5 turns."),
    path(Swordsinger, b'f', "Blade Flourish", Mana(3), Aim(" in", S::blade_flourish), "Weapon damage + CHA/2 to an adjacent enemy in a direction."),
    path(Swordsinger, b's', "Sonic Slash", Mana(4), Aim(" in", S::sonic_slash), "2d6 + CHA/2 direct damage to first visible target."),
    path(Shapeshifter, b'w', "Wild Shape", Mana(4), Now(S::wild_shape), "Grants +2 AC and +2 attack/damage for 8 turns."),
    path(Shapeshifter, b'r', "Rend", Mana(3), Aim(" in", S::rend), "2d6 + WIS/2 slashing to an adjacent enemy in a direction."),
    path(GroveWarden, b'b', "Barkskin", Mana(4), Now(S::barkskin), "Grants +4 AC for 6 turns."),
    path(GroveWarden, b'q', "Call Lightning", Mana(5), Aim(" in", S::call_lightning), "2d8 + WIS/2 lightning to target and 1 adjacent enemy."),
];

/// The result of a spell hitting one monster.
struct Strike {
    index: usize,
    /// How messages refer to the monster, e.g. "the rat".
    target: alloc::string::String,
    name: &'static str,
    damage: i32,
    /// 0 when immune, 2 when vulnerable.
    multiplier: i32,
    /// Hit points actually lost, at most what the monster had left.
    dealt: i32,
    hp: i32,
    dead: bool,
}

/// Choosing, checking and paying for spells.
impl DungeonState {
    /// Spells and abilities of this character, including those of a higher
    /// level.
    pub(super) fn spells(&self) -> impl Iterator<Item = &'static Spell> + '_ {
        SPELLS.iter().filter(|spell| spell.belongs_to(self))
    }

    pub(super) fn has_spells(&self) -> bool {
        self.spells().next().is_some()
    }

    pub(super) fn spell(&self, key: u8) -> Option<&'static Spell> {
        self.spells().find(|spell| spell.key == key)
    }

    pub(super) fn spell_cost_label(&self, spell: &Spell) -> alloc::string::String {
        match spell.cost {
            Cost::Mana(_) => alloc::format!("{} MP", self.mana_cost(spell)),
            Cost::Cooldown(turns) => alloc::format!("cooldown {} turns", turns),
        }
    }

    pub(super) fn mana_cost(&self, spell: &Spell) -> i32 {
        match (self.class_path, spell.name, spell.cost) {
            (Some(Bishop), "Heal", _) | (Some(Crusader), "Smite", _) => 3,
            (_, _, Mana(mana)) => mana,
            (_, _, Cooldown(_)) => 0,
        }
    }

    pub(super) fn cast_prompt_text(&self) -> alloc::string::String {
        let mut entries: Vec<_> = self
            .spells()
            .filter(|spell| self.level >= spell.level)
            .map(|spell| {
                alloc::format!("{} {} {}", spell.key as char, spell.name, self.mana_cost(spell))
            })
            .collect();
        for (index, &id) in self.prepared_actives.iter().enumerate() {
            let Some(def) = crate::dungeon::talent_def(id) else {
                continue;
            };
            if self.talent_rank(id) == 0 {
                continue;
            }
            let key = Self::prepared_talent_key(index);
            let cooldown = self.talent_cooldowns[id as usize];
            entries.push(if cooldown > 0 {
                alloc::format!("{} {} (ready in {})", key as char, def.name, cooldown)
            } else {
                alloc::format!("{} {} {}", key as char, def.name, Self::talent_cost_label(def))
            });
        }
        alloc::format!(
            "Cast which spell? [{}, ? help, Esc cancels]",
            entries.join(", ")
        )
    }

    /// The spell for `key` if it can be cast now. Otherwise says why not.
    fn castable_spell(&mut self, key: u8) -> Option<&'static Spell> {
        let Some(spell) = self.spell(key) else {
            self.set_message("You do not know that spell.");
            return None;
        };
        if self.level < spell.level {
            self.set_message(&alloc::format!(
                "You have not learned {} yet (level {}).",
                spell.name, spell.level
            ));
            return None;
        }
        match spell.cost {
            Mana(_) if self.mana < self.mana_cost(spell) => {
                self.set_message("Not enough mana.");
                None
            }
            Cooldown(_) if self.path_cooldown > 0 => {
                self.set_message(&alloc::format!(
                    "That ability is not ready yet ({} turns).",
                    self.path_cooldown
                ));
                None
            }
            _ => Some(spell),
        }
    }

    /// Handle the key chosen at the spell prompt: cast at once, or ask for a
    /// direction. Returns whether a turn has passed.
    pub(super) fn choose_spell(&mut self, key: u8) -> bool {
        if let Some(def) = self.active_talent_for_key(key) {
            return self.choose_talent_active(def);
        }
        let spell_key = if key.is_ascii_uppercase() {
            key.to_ascii_lowercase()
        } else {
            key
        };
        let Some(spell) = self.castable_spell(spell_key) else {
            return false;
        };
        match spell.effect {
            Now(effect) => effect(self, spell),
            Aim(preposition, _) => {
                self.item_prompt = Some(ItemPrompt::SpellTarget(spell_key));
                self.replace_message(&alloc::format!(
                    "{}{} which direction? [move key, Esc cancels]",
                    spell.name, preposition
                ));
                false
            }
        }
    }

    /// Cast a spell, in a direction if it needs one. Returns whether a turn
    /// has passed.
    pub(super) fn cast(&mut self, key: u8, dx: i32, dy: i32) -> bool {
        if let Some(def) = self.active_talent_for_key(key) {
            return self.cast_talent_active(def, dx, dy);
        }
        let spell_key = if key.is_ascii_uppercase() {
            key.to_ascii_lowercase()
        } else {
            key
        };
        let Some(spell) = self.castable_spell(spell_key) else {
            return false;
        };
        match spell.effect {
            Now(effect) => effect(self, spell),
            Aim(_, effect) => effect(self, spell, dx, dy),
        }
    }

    fn pay(&mut self, spell: &Spell) {
        self.mana -= self.mana_cost(spell);
        if let Cooldown(turns) = spell.cost {
            self.path_cooldown = turns;
        }
        if self.class_path == Some(ClassPath::Necromancer) {
            let drain = match spell.name {
                "Animate Dead" => 5,
                "Drain Life" => 4,
                _ => 2,
            };
            self.change_sanity(-drain, "necromancy");
        }
        self.record_recap(alloc::format!("Cast {}.", spell.name));
    }

    pub(super) fn command_direction(ch: u8) -> Option<(i32, i32)> {
        crate::input::char_direction(ch)
    }
}

/// Targeting and damage shared by the effects below.
impl DungeonState {
    /// Squares from the player in one direction, up to a wall or closed door.
    fn squares_in_direction(
        &self,
        dx: i32,
        dy: i32,
        steps: i32,
    ) -> impl Iterator<Item = (usize, usize)> + '_ {
        (1..=steps)
            .map(move |step| (self.px as i32 + dx * step, self.py as i32 + dy * step))
            .take_while(|&(x, y)| x >= 0 && y >= 0 && x < W as i32 && y < H as i32)
            .map(|(x, y)| (x as usize, y as usize))
            .take_while(|&(x, y)| !is_opaque(self.tiles[y * W + x]))
    }

    /// The nearest enemy in a direction, if it can be seen. Companions do not
    /// block the way.
    pub(super) fn find_target(&self, dx: i32, dy: i32) -> Option<usize> {
        let index = self
            .squares_in_direction(dx, dy, W.max(H) as i32)
            .filter_map(|(x, y)| self.find_monster_at(x, y))
            .find(|&index| !self.monsters[index].friendly)?;
        let monster = &self.monsters[index];
        self.compute_visibility()[monster.y * W + monster.x].then_some(index)
    }

    fn target_in_direction(&mut self, spell: &Spell, dx: i32, dy: i32) -> Option<usize> {
        let target = self.find_target(dx, dy);
        if target.is_none() {
            self.set_message(&alloc::format!(
                "{} finds no visible target in that direction.",
                spell.name
            ));
        }
        target
    }

    pub(super) fn adjacent_enemy(&mut self, dx: i32, dy: i32) -> Option<usize> {
        let (x, y) = (self.px as i32 + dx, self.py as i32 + dy);
        let target = (x >= 0 && y >= 0)
            .then(|| self.find_monster_at(x as usize, y as usize))
            .flatten()
            .filter(|&index| !self.monsters[index].friendly);
        if target.is_none() {
            self.set_message("There is no adjacent enemy in that direction.");
        }
        target
    }

    /// Living enemies within `radius` squares, whether seen or not.
    fn enemies_near(&self, x: usize, y: usize, radius: usize) -> Vec<usize> {
        (0..self.monsters.len())
            .filter(|&index| {
                let monster = &self.monsters[index];
                monster.is_alive()
                    && !monster.friendly
                    && monster.x.abs_diff(x).max(monster.y.abs_diff(y)) <= radius
            })
            .collect()
    }

    fn enemies_near_monster(&self, index: usize, radius: usize) -> Vec<usize> {
        self.enemies_near(self.monsters[index].x, self.monsters[index].y, radius)
    }

    /// The first target followed by others near it, `count` at most.
    fn chain_from(&self, first: usize, radius: usize, count: usize) -> Vec<usize> {
        let others = self.enemies_near_monster(first, radius);
        core::iter::once(first)
            .chain(others.into_iter().filter(|&index| index != first))
            .take(count)
            .collect()
    }

    fn enemies_in_line(&self, dx: i32, dy: i32, steps: i32) -> Vec<usize> {
        self.squares_in_direction(dx, dy, steps)
            .filter_map(|(x, y)| self.find_monster_at(x, y))
            .filter(|&index| !self.monsters[index].friendly)
            .collect()
    }

    /// Returns the damage done, its multiplier, and whether the monster died.
    /// The caller still has to report the death.
    pub(super) fn apply_typed_spell_damage(
        &mut self,
        monster_index: usize,
        damage_type: DamageType,
        raw: i32,
    ) -> (i32, i32, bool) {
        let multiplier = self.monsters[monster_index].kind.damage_multiplier(damage_type);
        let damage = self.apply_spell_damage(monster_index, raw, multiplier);
        (damage, multiplier, self.monsters[monster_index].hp <= 0)
    }

    fn apply_spell_damage(&mut self, monster_index: usize, raw: i32, multiplier: i32) -> i32 {
        let monster = &mut self.monsters[monster_index];
        let curse = if monster.curse_turns > 0 { 2 } else { 0 };
        let damage = (raw + curse) * multiplier;
        if damage > 0 {
            monster.hp -= damage;
            monster.sleep_turns = 0;
        }
        damage
    }

    /// Hit one monster. `None` is damage that nothing resists. Follow up with
    /// a message and `finish_strike`.
    fn strike(&mut self, index: usize, damage_type: Option<DamageType>, raw: i32) -> Strike {
        let monster = &self.monsters[index];
        let name = monster.name();
        let target = Self::monster_reference(name, monster.has_proper_name());
        let multiplier =
            damage_type.map_or(1, |damage_type| monster.kind.damage_multiplier(damage_type));
        let hp_before = monster.hp.max(0);
        let damage = self.apply_spell_damage(index, raw, multiplier);
        let hp = self.monsters[index].hp;
        Strike {
            index,
            target,
            name,
            damage,
            multiplier,
            dealt: (hp_before - hp.max(0)).max(0),
            hp: hp.max(0),
            dead: hp <= 0,
        }
    }

    fn finish_strike(&mut self, strike: &Strike) {
        if strike.dead {
            let monster = &self.monsters[strike.index];
            self.handle_monster_death(monster.x, monster.y, monster.kind, strike.name);
        }
    }

    /// Hit one monster, report it in the usual words, and handle its death.
    fn strike_with(
        &mut self,
        index: usize,
        spell: &str,
        damage_type: DamageType,
        raw: i32,
        log: impl FnOnce(&Self, &Strike) -> alloc::string::String,
    ) {
        let strike = self.strike(index, Some(damage_type), raw);
        let label = damage_type.label();
        let Strike { target, damage, .. } = &strike;
        let text = if strike.multiplier == 0 {
            alloc::format!("Your {spell} strikes {target} but it is immune to {label} damage!")
        } else if strike.dead {
            alloc::format!("Your {spell} slays {target}.")
        } else if strike.multiplier == 2 {
            alloc::format!(
                "Your {spell} hits {target} for {damage} {label} damage. It is vulnerable to {label} damage!"
            )
        } else {
            alloc::format!("Your {spell} hits {target} for {damage} {label} damage.")
        };
        self.set_message(&text);
        self.record_debug(log(self, &strike));
        self.finish_strike(&strike);
    }

    /// Like `strike_with`, for damage that nothing resists.
    fn strike_with_force(
        &mut self,
        index: usize,
        spell: &str,
        raw: i32,
        log: impl FnOnce(&Self, &Strike) -> alloc::string::String,
    ) {
        let strike = self.strike(index, None, raw);
        self.set_message(&if strike.dead {
            alloc::format!("Your {spell} slays {}.", strike.target)
        } else {
            alloc::format!(
                "Your {spell} strikes {} for {} damage.",
                strike.target, strike.damage
            )
        });
        self.record_debug(log(self, &strike));
        self.finish_strike(&strike);
    }

    /// Hit several monsters. `raw` gives the damage by position in the list,
    /// and survivors lose `stun` turns. The message comes from the caller,
    /// because deaths are reported after it, by `finish_strikes`.
    fn strike_all(
        &mut self,
        targets: &[usize],
        damage_type: Option<DamageType>,
        raw: impl Fn(usize) -> i32,
        stun: u8,
        log: impl Fn(&Strike) -> alloc::string::String,
    ) -> Vec<Strike> {
        let mut strikes = Vec::with_capacity(targets.len());
        for (position, &index) in targets.iter().enumerate() {
            let strike = self.strike(index, damage_type, raw(position));
            if !strike.dead {
                self.delay_monster(index, stun);
            }
            self.record_debug(log(&strike));
            strikes.push(strike);
        }
        strikes
    }

    fn finish_strikes(&mut self, strikes: &[Strike]) {
        for strike in strikes {
            self.finish_strike(strike);
        }
    }

    /// Make a monster lose at least this many turns.
    fn delay_monster(&mut self, index: usize, turns: u8) {
        let monster = &mut self.monsters[index];
        monster.sleep_turns = monster.sleep_turns.max(turns);
    }

    /// Heal the player and return the hit points gained.
    fn restore_hit_points(&mut self, amount: i32) -> i32 {
        self.heal_player(amount)
    }

    /// Pay for a spell that only changes the player, and report it.
    fn enchant_self(&mut self, spell: &Spell, message: &str, log: &str) -> bool {
        self.pay(spell);
        self.set_message(message);
        self.record_debug(alloc::string::String::from(log));
        true
    }

    fn spell_level(&self) -> i32 {
        self.level.max(1).min(i32::MAX as u32) as i32
    }

    /// Turns for effects that last longer at higher levels.
    fn level_turns(&self, base: u32, levels_per_turn: u32) -> u8 {
        (base + self.level / levels_per_turn).min(255) as u8
    }
}

/// Wizard, Arcanist and Necromancer.
impl DungeonState {
    fn magic_missile(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.find_target(dx, dy) else {
            self.set_message("The magic missile finds no visible target in that direction.");
            return false;
        };
        let level = self.spell_level();
        let intelligence_bonus = self.intelligence.max(0) / 4;
        let roll = Dice::new(1, 4).roll(&mut self.rng);
        let mut raw = roll + level + intelligence_bonus;
        if self.has_path(Arcanist) {
            raw += 2;
        }
        self.pay(spell);
        let strike = self.strike(index, None, raw);
        let Strike { target, name, damage, hp, .. } = &strike;
        self.set_message(&if strike.dead {
            alloc::format!("Your magic missile slays {target}.")
        } else {
            alloc::format!("Your magic missile hits {target} for {damage} damage.")
        });
        self.record_debug(alloc::format!(
            "Wizard cast Magic Missile for {} mana ({} remaining): 1d4 rolled {} + level {} + INT/4 {} = {} damage to {} (hp {}).",
            self.mana_cost(spell), self.mana, roll, level, intelligence_bonus, damage, name, hp
        ));
        self.finish_strike(&strike);
        true
    }

    /// The turn passes once an item has been chosen.
    fn identify_spell(&mut self, spell: &Spell) -> bool {
        if !self.has_unidentified_targets() {
            self.set_message("Nothing happens. You have no unidentified items.");
            return false;
        }
        self.pay(spell);
        self.record_debug(alloc::format!(
            "Wizard cast Identify for {} mana ({} remaining).",
            self.mana_cost(spell), self.mana
        ));
        self.options.inventory_open = true;
        self.item_prompt = Some(ItemPrompt::IdentifyTarget);
        self.replace_message("Identify which item? [a-z]");
        false
    }

    fn firebolt(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let intelligence_bonus = self.intelligence.max(0) / 3;
        let roll = Dice::new(1, 6).roll(&mut self.rng);
        let mut raw = roll + intelligence_bonus;
        if self.has_path(Arcanist) {
            raw += 2;
        }
        self.pay(spell);
        self.strike_with(index, "firebolt", DamageType::Fire, raw, |state, strike| {
            alloc::format!(
                "Wizard cast Firebolt for {} mana ({} remaining): 1d6 rolled {} + INT/3 {} = {} raw x{} = {} fire damage to {} (hp {}).",
                state.mana_cost(spell), state.mana, roll, intelligence_bonus, raw,
                strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        true
    }

    fn shield_spell(&mut self, spell: &Spell) -> bool {
        self.pay(spell);
        self.shield_turns = SHIELD_DURATION;
        self.set_message("A magical shield surrounds you.");
        self.record_debug(alloc::format!(
            "Wizard cast Shield for {} mana ({} remaining): +4 AC for {} turns.",
            self.mana_cost(spell), self.mana, SHIELD_DURATION
        ));
        true
    }

    fn sleep_spell(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let monster = &self.monsters[index];
        let name = monster.name();
        let subject = Self::monster_subject(name, monster.has_proper_name());
        let duration = self.level_turns(3, 2);
        self.pay(spell);
        self.delay_monster(index, duration);
        self.set_message(&alloc::format!("{subject} falls asleep."));
        self.record_debug(alloc::format!(
            "Wizard cast Sleep for {} mana ({} remaining) on {} for {} turn(s).",
            self.mana_cost(spell), self.mana, name, duration
        ));
        true
    }

    fn blink(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let origin = (self.px, self.py);
        let destination = (1..=BLINK_DISTANCE)
            .map(|step| (self.px as i32 + dx * step, self.py as i32 + dy * step))
            .take_while(|&(x, y)| {
                self.is_walkable(x, y) && self.find_monster_at(x as usize, y as usize).is_none()
            })
            .last();
        let Some((x, y)) = destination else {
            self.set_message("The blink fizzles; there is nowhere to go.");
            return false;
        };
        self.pay(spell);
        self.px = x as usize;
        self.py = y as usize;
        let _ = self.auto_pickup_at_player();
        self.set_message("You blink through space.");
        self.record_debug(alloc::format!(
            "Wizard cast Blink for {} mana ({} remaining): ({}, {}) -> ({}, {}).",
            self.mana_cost(spell), self.mana, origin.0, origin.1, x, y
        ));
        true
    }

    fn drain_life(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.adjacent_enemy(dx, dy) else {
            return false;
        };
        let level = self.spell_level();
        let roll = Dice::new(2, 6).roll(&mut self.rng);
        let raw = roll + level;
        self.pay(spell);
        let strike = self.strike(index, Some(DamageType::Necrotic), raw);
        let Strike { target, name, damage, multiplier, dealt, hp, .. } = &strike;
        let restored = self.restore_hit_points(Self::drained_life(*dealt));
        let text = if *multiplier == 0 {
            alloc::format!(
                "Your drain life strikes {target} but it is immune to necrotic damage!"
            )
        } else if strike.dead {
            alloc::format!(
                "Your drain life slays {target}, restoring {restored} hit points."
            )
        } else {
            let vulnerable = if *multiplier == 2 {
                " It is vulnerable to necrotic damage!"
            } else {
                ""
            };
            alloc::format!(
                "Your drain life hits {target} for {damage} necrotic damage, restoring {restored} hit points.{vulnerable}"
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Wizard cast Drain Life for {} mana ({} remaining): 2d6 rolled {} + level {} = {} raw x{} = {} necrotic damage ({} actual) to {} (hp {}), healing {} ({}/{}).",
            self.mana_cost(spell), self.mana, roll, level, raw, multiplier, damage, dealt, name,
            hp, restored, self.hit_points, self.max_hp()
        ));
        self.finish_strike(&strike);
        true
    }

    /// Half the damage dealt, and at least one point if there was any.
    fn drained_life(dealt: i32) -> i32 {
        if dealt > 0 {
            (dealt / 2).max(1)
        } else {
            0
        }
    }

    fn disintegrate(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(4, 6).roll(&mut self.rng) + self.intelligence.max(0) / 2;
        self.pay(spell);
        self.strike_with_force(index, "disintegrate ray", raw, |state, strike| {
            alloc::format!(
                "Wizard cast Disintegrate for 8 mana ({} remaining), dealt {} damage to {} (hp {}).",
                state.mana, strike.damage, strike.name, strike.hp
            )
        });
        true
    }

    fn meteor_swarm(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(center) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let targets = self.enemies_near_monster(center, 2);
        let raw = Dice::new(3, 6).roll(&mut self.rng) + self.intelligence.max(0) / 2;
        self.pay(spell);
        let strikes = self.strike_all(&targets, Some(DamageType::Fire), |_| raw, 0, |strike| {
            alloc::format!(
                "Wizard Meteor Swarm: {} fire damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your meteor swarm slams {} enemies for {} fire damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn fireball(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(center) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let targets = self.enemies_near_monster(center, 1);
        let level_bonus = self.spell_level() / 2;
        let roll = Dice::new(3, 6).roll(&mut self.rng);
        let raw = roll + level_bonus;
        self.pay(spell);
        let strikes = self.strike_all(&targets, Some(DamageType::Fire), |_| raw, 0, |strike| {
            alloc::format!(
                "Arcanist Fireball: 3d6 rolled {} + level/2 {} = {} raw x{} = {} fire damage to {} (hp {}).",
                roll, level_bonus, raw, strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your fireball explodes, hitting {} enemies for {} fire damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn chain_lightning(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(first) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let targets = self.chain_from(first, 2, 3);
        let level_bonus = self.spell_level() / 2;
        let roll = Dice::new(2, 8).roll(&mut self.rng);
        let raw = roll + level_bonus;
        let raw_at = |position| if position == 0 { raw } else { (raw / 2).max(1) };
        self.pay(spell);
        let strikes = self.strike_all(&targets, Some(DamageType::Lightning), raw_at, 0, |strike| {
            alloc::format!(
                "Arcanist Chain Lightning: 2d8 rolled {} + level/2 {} = {} raw x{} = {} lightning damage to {} (hp {}).",
                roll, level_bonus, raw_at(if strike.index == first { 0 } else { 1 }),
                strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your chain lightning arcs through {} enemies for {} lightning damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn greater_shield(&mut self, spell: &Spell) -> bool {
        self.shield_turns = 6;
        self.divine_ward_turns = 6;
        self.enchant_self(
            spell,
            "A greater shield surrounds you.",
            "Arcanist cast Greater Shield: +7 AC for 6 turns.",
        )
    }

    fn haste(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "Your movements speed up.",
            "Arcanist cast Haste: +0.2 speed for 5 turns.",
        )
    }

    fn curse(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        self.pay(spell);
        let duration = self.level_turns(4, 5);
        let monster = &mut self.monsters[index];
        monster.curse_turns = monster.curse_turns.max(duration);
        let name = monster.name();
        self.set_message(&alloc::format!("The {name} is cursed."));
        self.record_debug(alloc::format!(
            "Necromancer cast Curse on {name} for {duration} turns."
        ));
        true
    }

    fn bone_armor(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 6;
        self.enchant_self(
            spell,
            "Bone armor knits around you.",
            "Necromancer cast Bone Armor: +3 AC for 6 turns.",
        )
    }

    fn animate_dead(&mut self, spell: &Spell) -> bool {
        let distance = |monster: &Monster| {
            monster.x.abs_diff(self.px).max(monster.y.abs_diff(self.py))
        };
        let corpse = (0..self.monsters.len())
            .filter(|&index| {
                let monster = &self.monsters[index];
                !monster.is_alive()
                    && !monster.friendly
                    && distance(monster) <= 5
                    // A corpse that something is standing on cannot rise.
                    && (monster.x, monster.y) != (self.px, self.py)
                    && self.find_monster_at(monster.x, monster.y).is_none()
            })
            .min_by_key(|&index| distance(&self.monsters[index]));
        let Some(index) = corpse else {
            self.set_message("There are no corpses nearby to animate.");
            return false;
        };
        self.pay(spell);
        let monster = &mut self.monsters[index];
        monster.hp = (monster.max_hp / 2).max(1);
        monster.sleep_turns = 0;
        monster.curse_turns = 0;
        monster.energy = 0;
        monster.friendly = true;
        let (name, hp, max_hp) = (monster.name(), monster.hp, monster.max_hp);
        self.set_message(&alloc::format!("The {name} rises to serve you!"));
        self.record_debug(alloc::format!(
            "Necromancer cast Animate Dead, raising {name} with {hp}/{max_hp} HP."
        ));
        true
    }
}

/// Cleric, Bishop and Exorcist, and what they share with Paladins.
impl DungeonState {
    fn heal_spell(&mut self, spell: &Spell) -> bool {
        let bishop = self.has_path(Bishop);
        if self.hit_points >= self.max_hp()
            && !(bishop && (self.poisoned_turns > 0 || self.diseased))
        {
            self.set_message("You are already at full health.");
            return false;
        }
        self.pay(spell);
        self.change_sanity(2, "restorative magic");
        let mut heal = 8 + self.wisdom.max(0) / 2;
        if bishop || self.has_path(Warden) {
            heal += 4;
        }
        let restored = self.restore_hit_points(heal);
        let mut text = alloc::format!("Your healing spell restores {restored} hit points.");
        if bishop {
            self.poisoned_turns = 0;
            self.diseased = false;
            text.push_str(" Your ailments are cleansed.");
        }
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "{} cast Heal for {} mana ({} remaining), restoring {} hit points ({}/{}).",
            self.class_title(), self.mana_cost(spell), self.mana, restored, self.hit_points,
            self.max_hp()
        ));
        true
    }

    fn cure_disease(&mut self, spell: &Spell) -> bool {
        if !self.diseased {
            self.set_message("You are not diseased.");
            return false;
        }
        self.pay(spell);
        self.change_sanity(2, "restorative magic");
        self.diseased = false;
        self.set_message("Your disease is cured.");
        self.record_debug(alloc::format!(
            "Cleric cast Cure Disease for {} mana ({} remaining).",
            self.mana_cost(spell), self.mana
        ));
        true
    }

    fn cure_poison(&mut self, spell: &Spell) -> bool {
        if self.poisoned_turns == 0 {
            self.set_message("You are not poisoned.");
            return false;
        }
        self.pay(spell);
        self.change_sanity(2, "restorative magic");
        self.poisoned_turns = 0;
        self.set_message("The poison leaves your body.");
        self.record_debug(alloc::format!(
            "Cleric cast Cure Poison for {} mana ({} remaining).",
            self.mana_cost(spell), self.mana
        ));
        true
    }

    fn sacred_flame(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let wisdom_bonus = self.wisdom.max(0) / 2;
        let roll = Dice::new(1, 6).roll(&mut self.rng);
        let raw = roll + wisdom_bonus + self.exorcist_bonus(index);
        self.pay(spell);
        self.strike_with(index, "sacred flame", DamageType::Radiant, raw, |state, strike| {
            alloc::format!(
                "Cleric cast Sacred Flame for {} mana ({} remaining): 1d6 rolled {} + WIS/2 {} = {} raw x{} = {} radiant damage to {} (hp {}).",
                state.mana_cost(spell), state.mana, roll, wisdom_bonus, raw, strike.multiplier,
                strike.damage, strike.name, strike.hp
            )
        });
        true
    }

    /// Exorcists hit harder with holy light, above all against the undead.
    fn exorcist_bonus(&self, index: usize) -> i32 {
        match (self.has_path(Exorcist), self.monsters[index].kind.is_undead()) {
            (true, true) => 4,
            (true, false) => 2,
            (false, _) => 0,
        }
    }

    fn light_spell(&mut self, spell: &Spell) -> bool {
        self.pay(spell);
        self.light_spell_turns = LIGHT_SPELL_DURATION;
        self.set_message("A bright light surrounds you.");
        self.record_debug(alloc::format!(
            "Cleric cast Light for {} mana ({} remaining): +5 light radius for {} turns.",
            self.mana_cost(spell), self.mana, LIGHT_SPELL_DURATION
        ));
        true
    }

    fn smite(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.adjacent_enemy(dx, dy) else {
            return false;
        };
        let level = self.spell_level();
        let (dice, level_bonus) = if self.class == Cleric {
            (Dice::new(2, 6), level)
        } else {
            (Dice::new(1, 6), level / 2)
        };
        let crusader = self.has_path(Crusader);
        let roll = dice.roll(&mut self.rng);
        let mut raw = roll + level_bonus + self.exorcist_bonus(index);
        if crusader {
            raw += 2;
        }
        // The splash and the log count the bonus that `strike` adds itself.
        let cursed = if self.monsters[index].curse_turns > 0 { raw + 2 } else { raw };
        self.pay(spell);
        let strike = self.strike(index, Some(DamageType::Holy), raw);
        let Strike { target, name, damage, multiplier, hp, .. } = &strike;
        let mut text = if *multiplier == 0 {
            alloc::format!("Your smite strikes {target} but it is immune to holy damage!")
        } else if strike.dead {
            alloc::format!("Your smite slays {target}.")
        } else if *multiplier == 2 {
            alloc::format!(
                "Your smite strikes {target} for {damage} holy damage. It is vulnerable to holy damage!"
            )
        } else {
            alloc::format!("Your smite strikes {target} for {damage} holy damage.")
        };
        let splash_target = self
            .enemies_near_monster(index, 1)
            .into_iter()
            .find(|&other| crusader && other != index);
        let splash = splash_target
            .map(|other| self.strike(other, Some(DamageType::Holy), (cursed / 2).max(1)));
        if let Some(splash) = &splash {
            if splash.dead {
                text.push_str(&alloc::format!(
                    " The smite splashes onto the {} and slays it.",
                    splash.name
                ));
            } else {
                text.push_str(&alloc::format!(
                    " The smite splashes onto the {} for {} holy damage.",
                    splash.name, splash.damage
                ));
            }
        }
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "{} cast Smite for {} mana ({} remaining): {}d{} rolled {} + {} = {} raw x{} = {} holy damage to {} (hp {}).",
            self.class_title(), self.mana_cost(spell), self.mana, dice.count, dice.sides, roll,
            level_bonus, cursed, multiplier, damage, name, hp
        ));
        self.finish_strike(&strike);
        if let Some(splash) = &splash {
            self.finish_strike(splash);
        }
        true
    }

    fn turn_undead(&mut self, spell: &Spell) -> bool {
        let (px, py) = (self.px as i32, self.py as i32);
        let mut targets = self.enemies_near(self.px, self.py, TURN_UNDEAD_RADIUS as usize);
        targets.retain(|&index| {
            let monster = &self.monsters[index];
            monster.kind.is_undead()
                && self.has_line_of_sight(px, py, monster.x as i32, monster.y as i32)
        });
        if targets.is_empty() {
            self.set_message("There are no undead within 3 squares.");
            return false;
        }
        self.pay(spell);
        let exorcist = self.has_path(Exorcist);
        let roll = Dice::new(2, 6).roll(&mut self.rng) + if exorcist { 2 } else { 0 };
        let stun = if exorcist { 2 } else { 1 };
        let strikes = self.strike_all(&targets, Some(DamageType::Holy), |_| roll, stun, |strike| {
            alloc::format!(
                "Cleric Turn Undead: 2d6 rolled {} x{} = {} holy damage to {} (hp {}), loses next action.",
                roll, strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        let count = strikes.len();
        let text = if strikes[0].multiplier == 0 {
            alloc::format!(
                "Your turn undead washes over {count} undead, but they are immune to holy damage!"
            )
        } else {
            alloc::format!(
                "Your turn undead sears {count} undead for {} holy damage!",
                strikes[0].damage
            )
        };
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Cleric cast Turn Undead for {} mana ({} remaining): affected {} undead.",
            self.mana_cost(spell), self.mana, count
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn bless_spell(&mut self, spell: &Spell) -> bool {
        self.pay(spell);
        self.bless_turns = BLESS_DURATION;
        self.set_message("You feel blessed.");
        self.record_debug(alloc::format!(
            "{} cast Bless for {} mana ({} remaining): +2 attack and damage for {} turns.",
            self.class_title(), self.mana_cost(spell), self.mana, BLESS_DURATION
        ));
        true
    }

    fn celestial_shield(&mut self, spell: &Spell) -> bool {
        self.shield_turns = 8;
        self.divine_ward_turns = 8;
        self.enchant_self(
            spell,
            "A celestial shield descends around you.",
            "Cleric cast Celestial Shield: +7 AC for 8 turns.",
        )
    }

    fn divine_word(&mut self, spell: &Spell) -> bool {
        let targets = self.enemies_near(self.px, self.py, 3);
        if targets.is_empty() {
            self.set_message("There are no enemies within 3 squares.");
            return false;
        }
        self.pay(spell);
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let strikes = self.strike_all(&targets, Some(DamageType::Holy), |_| raw, 1, |strike| {
            alloc::format!(
                "Cleric Divine Word: {} holy damage (x{}) to {} (hp {}), stunned.",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your divine word sears {} enemies for {} holy damage and stuns them!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn mass_heal(&mut self, spell: &Spell) -> bool {
        if self.hit_points >= self.max_hp() && self.poisoned_turns == 0 && !self.diseased {
            self.set_message("You are already at full health.");
            return false;
        }
        self.pay(spell);
        self.change_sanity(2, "restorative magic");
        let restored = self.restore_hit_points(20 + self.wisdom.max(0) / 2);
        self.poisoned_turns = 0;
        self.diseased = false;
        self.set_message(&alloc::format!(
            "Your mass heal restores {restored} hit points and cleanses your ailments."
        ));
        self.record_debug(alloc::format!(
            "Bishop cast Mass Heal for 7 mana ({} remaining), restoring {} hit points ({}/{}).",
            self.mana, restored, self.hit_points, self.max_hp()
        ));
        true
    }

    fn bishop_sanctuary(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "A sanctuary surrounds you.",
            "Bishop cast Sanctuary: +2 AC and enemy attack penalty for 5 turns.",
        )
    }

    fn holy_fire(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let targets = self.enemies_in_line(dx, dy, 5);
        if targets.is_empty() {
            self.set_message("Holy Fire finds no target in that direction.");
            return false;
        }
        self.pay(spell);
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let strikes = self.strike_all(&targets, Some(DamageType::Holy), |_| raw, 0, |strike| {
            alloc::format!(
                "Exorcist Holy Fire: 2d6 + WIS/2 = {} raw x{} = {} holy damage to {} (hp {}).",
                raw, strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your holy fire scorches {} enemies for {} holy damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn banish(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = if self.monsters[index].kind.is_undead() {
            Dice::new(4, 6).roll(&mut self.rng) + self.wisdom.max(0)
        } else {
            Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2
        };
        self.pay(spell);
        self.strike_with(index, "banishment", DamageType::Holy, raw, |_, strike| {
            alloc::format!(
                "Exorcist Banish dealt {} holy damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        true
    }
}

/// Paladin, Crusader and Warden.
impl DungeonState {
    fn divine_ward(&mut self, spell: &Spell) -> bool {
        self.pay(spell);
        let (duration, bonus) = if self.has_path(Warden) {
            (DIVINE_WARD_DURATION + 2, 5)
        } else {
            (DIVINE_WARD_DURATION, 3)
        };
        self.divine_ward_turns = duration;
        self.set_message("A divine ward protects you.");
        self.record_debug(alloc::format!(
            "Paladin cast Divine Ward for {} mana ({} remaining): +{} AC for {} turns.",
            self.mana_cost(spell), self.mana, bonus, duration
        ));
        true
    }

    fn hammer_of_justice(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(3, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        self.pay(spell);
        self.strike_with(index, "hammer of justice", DamageType::Holy, raw, |state, strike| {
            alloc::format!(
                "Paladin cast Hammer of Justice for 7 mana ({} remaining): {} holy damage (x{}) to {} (hp {}).",
                state.mana, strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        true
    }

    fn divine_retribution(&mut self, spell: &Spell) -> bool {
        let targets = self.enemies_near(self.px, self.py, 2);
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for divine retribution.");
            return false;
        }
        self.pay(spell);
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let strikes = self.strike_all(&targets, Some(DamageType::Holy), |_| raw, 0, |strike| {
            alloc::format!(
                "Paladin Divine Retribution: {} holy damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        let dealt = strikes.iter().map(|strike| strike.dealt).sum();
        let restored = self.restore_hit_points(Self::drained_life(dealt));
        self.set_message(&alloc::format!(
            "Divine retribution sears {} enemies for {} holy damage and restores {} hit points!",
            strikes.len(), strikes[0].damage, restored
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn consecrate(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "The ground glows with holy fire.",
            "Crusader cast Consecrate: nearby enemies take 2 holy damage each turn for 5 turns.",
        )
    }

    fn aegis(&mut self, spell: &Spell) -> bool {
        self.shield_turns = 5;
        self.enchant_self(
            spell,
            "A divine aegis surrounds you.",
            "Warden cast Aegis: +4 AC for 5 turns.",
        )
    }

    fn warden_sanctuary(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "A sanctuary shields you from harm.",
            "Warden cast Sanctuary: +2 AC and enemy attack penalty for 5 turns.",
        )
    }
}

/// Bard, Minstrel and Swordsinger.
impl DungeonState {
    fn dissonant_whisper(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(1, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        self.pay(spell);
        self.strike_with_force(index, "dissonant whisper", raw, |state, strike| {
            alloc::format!(
                "Bard cast Dissonant Whisper for 3 mana ({} remaining), dealt {} damage to {} (hp {}).",
                state.mana, strike.damage, strike.name, strike.hp
            )
        });
        true
    }

    fn inspire(&mut self, spell: &Spell) -> bool {
        self.pay(spell);
        let duration = BLESS_DURATION + if self.has_path(Minstrel) { 2 } else { 0 };
        self.bless_turns = duration;
        self.set_message("Your song lifts your spirits.");
        self.record_debug(alloc::format!(
            "Bard cast Inspire for 4 mana ({} remaining): +2 attack/damage for {} turns.",
            self.mana, duration
        ));
        true
    }

    fn heroic_ballad(&mut self, spell: &Spell) -> bool {
        self.bless_turns = self.bless_turns.max(8);
        self.shield_turns = self.shield_turns.max(6);
        self.enchant_self(
            spell,
            "A heroic ballad lifts your heart and wards you from harm.",
            "Bard cast Heroic Ballad: Bless for 8 turns and Shield for 6 turns.",
        )
    }

    fn cacophony(&mut self, spell: &Spell) -> bool {
        let targets = self.enemies_near(self.px, self.py, 2);
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for a cacophony.");
            return false;
        }
        self.pay(spell);
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        let strikes = self.strike_all(&targets, None, |_| raw, 1, |strike| {
            alloc::format!(
                "Bard Cacophony: {} damage to {} (hp {}).",
                strike.damage, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "A cacophony blasts {} enemies for {} damage and staggers them!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn soothing_song(&mut self, spell: &Spell) -> bool {
        if self.hit_points >= self.max_hp() {
            self.set_message("You are already at full health.");
            return false;
        }
        self.pay(spell);
        let restored = self.restore_hit_points(8 + self.charisma.max(0) / 2);
        self.set_message(&alloc::format!("Your soothing song restores {restored} hit points."));
        self.record_debug(alloc::format!(
            "Minstrel cast Soothing Song for 4 mana ({} remaining), restoring {} HP ({}/{}).",
            self.mana, restored, self.hit_points, self.max_hp()
        ));
        true
    }

    fn lullaby(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        self.pay(spell);
        let duration = self.level_turns(3, 5);
        self.delay_monster(index, duration);
        let name = self.monsters[index].name();
        self.set_message(&alloc::format!("Your lullaby puts the {name} to sleep."));
        self.record_debug(alloc::format!(
            "Minstrel cast Lullaby for 5 mana ({} remaining) on {name} for {duration} turns.",
            self.mana
        ));
        true
    }

    fn blade_flourish(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.adjacent_enemy(dx, dy) else {
            return false;
        };
        let weapon = self.wielded_weapon();
        let parts = self.weapon_damage_parts(weapon, false);
        let roll = parts.dice.roll(&mut self.rng);
        let raw = parts.total_for(roll) + self.charisma.max(0) / 2;
        let damage_type = weapon.map_or(DamageType::Slashing, |gear| gear.damage_type());
        self.pay(spell);
        self.strike_with(index, "blade flourish", damage_type, raw, |state, strike| {
            alloc::format!(
                "Swordsinger Blade Flourish for 3 mana ({} remaining): {} {} damage (x{}) to {} (hp {}).",
                state.mana, strike.damage, damage_type.label(), strike.multiplier, strike.name,
                strike.hp
            )
        });
        true
    }

    fn sonic_slash(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.charisma.max(0) / 2;
        self.pay(spell);
        self.strike_with_force(index, "sonic slash", raw, |state, strike| {
            alloc::format!(
                "Swordsinger Sonic Slash for 4 mana ({} remaining): {} damage to {} (hp {}).",
                state.mana, strike.damage, strike.name, strike.hp
            )
        });
        true
    }
}

/// Druid, Shapeshifter and Grove Warden.
impl DungeonState {
    fn thorn_bolt(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(1, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        self.pay(spell);
        self.strike_with(index, "thorn bolt", DamageType::Piercing, raw, |state, strike| {
            alloc::format!(
                "Druid cast Thorn Bolt for 3 mana ({} remaining): {} piercing damage (x{}) to {} (hp {}).",
                state.mana, strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        true
    }

    fn entangle(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        self.pay(spell);
        let duration = self.level_turns(2, 5);
        self.delay_monster(index, duration);
        let name = self.monsters[index].name();
        self.set_message(&alloc::format!("Thorny vines entangle the {name}."));
        self.record_debug(alloc::format!(
            "Druid cast Entangle for 4 mana ({} remaining) on {name} for {duration} turns.",
            self.mana
        ));
        true
    }

    fn regrowth(&mut self, spell: &Spell) -> bool {
        if self.hit_points >= self.max_hp() && self.poisoned_turns == 0 {
            self.set_message("You are already at full health.");
            return false;
        }
        self.pay(spell);
        let restored = self.restore_hit_points(15 + self.wisdom.max(0) / 2);
        self.poisoned_turns = 0;
        self.set_message(&alloc::format!(
            "Regrowth restores {restored} hit points and purges poison."
        ));
        self.record_debug(alloc::format!(
            "Druid cast Regrowth for 5 mana ({} remaining), restoring {} HP ({}/{}).",
            self.mana, restored, self.hit_points, self.max_hp()
        ));
        true
    }

    fn sunbeam(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let targets = self.enemies_in_line(dx, dy, 6);
        if targets.is_empty() {
            self.set_message("Sunbeam finds no target in that direction.");
            return false;
        }
        self.pay(spell);
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let strikes = self.strike_all(&targets, Some(DamageType::Radiant), |_| raw, 0, |strike| {
            alloc::format!(
                "Druid Sunbeam: {} radiant damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your sunbeam scorches {} enemies for {} radiant damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn wild_shape(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 8;
        self.enchant_self(
            spell,
            "You assume a feral beast form.",
            "Shapeshifter Wild Shape: +2 AC and +2 attack/damage for 8 turns.",
        )
    }

    fn rend(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.adjacent_enemy(dx, dy) else {
            return false;
        };
        let raw = Dice::new(2, 6).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        self.pay(spell);
        self.strike_with(index, "rend", DamageType::Slashing, raw, |state, strike| {
            alloc::format!(
                "Shapeshifter Rend for 3 mana ({} remaining): {} slashing damage (x{}) to {} (hp {}).",
                state.mana, strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        true
    }

    fn barkskin(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 6;
        self.enchant_self(
            spell,
            "Your skin hardens like bark.",
            "Grove Warden Barkskin: +4 AC for 6 turns.",
        )
    }

    fn call_lightning(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(first) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let targets = self.chain_from(first, 1, 2);
        let raw = Dice::new(2, 8).roll(&mut self.rng) + self.wisdom.max(0) / 2;
        let raw_at = |position| if position == 0 { raw } else { (raw / 2).max(1) };
        self.pay(spell);
        let strikes = self.strike_all(&targets, Some(DamageType::Lightning), raw_at, 0, |strike| {
            alloc::format!(
                "Grove Warden Call Lightning: {} lightning damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Call Lightning strikes {} enemies for {} lightning damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }
}

/// Warrior, Rogue and Ranger paths, whose abilities need no mana.
impl DungeonState {
    fn rage(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "You fly into a berserk rage!",
            "Berserker used Rage: +2 attack/damage and +0.2 speed for 5 turns.",
        )
    }

    fn bulwark_stance(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "You brace behind your shield.",
            "Bulwark used Bulwark Stance: +3 AC for 5 turns.",
        )
    }

    fn shield_bash(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.adjacent_enemy(dx, dy) else {
            return false;
        };
        let raw = Dice::new(1, 4).roll(&mut self.rng) + self.strength.max(0) / 2;
        self.pay(spell);
        let strike = self.strike(index, Some(DamageType::Bludgeoning), raw);
        if !strike.dead {
            self.delay_monster(index, 1);
        }
        let Strike { target, damage, .. } = &strike;
        self.set_message(&if strike.multiplier == 0 {
            alloc::format!(
                "Your shield bash strikes {target} but it is immune to bludgeoning damage!"
            )
        } else if strike.dead {
            alloc::format!("Your shield bash slays {target}.")
        } else {
            alloc::format!("Your shield bash hits {target} for {damage} damage and stuns it.")
        });
        self.record_debug(alloc::format!(
            "Bulwark Shield Bash dealt {} bludgeoning damage (x{}) to {} (hp {}); stunned={}.",
            damage, strike.multiplier, strike.name, strike.hp, !strike.dead
        ));
        self.finish_strike(&strike);
        true
    }

    /// Dash up to three squares to an enemy and hit it hard.
    fn shadow_strike(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let visibility = self.compute_visibility();
        let target = self
            .squares_in_direction(dx, dy, 4)
            .find_map(|(x, y)| self.find_monster_at(x, y))
            .filter(|&index| {
                let monster = &self.monsters[index];
                !monster.friendly && visibility[monster.y * W + monster.x]
            });
        let Some(index) = target else {
            self.set_message("Shadow Strike finds no visible target in that direction.");
            return false;
        };
        let landing_x = self.monsters[index].x as i32 - dx;
        let landing_y = self.monsters[index].y as i32 - dy;
        // The squares before the target are free of monsters.
        if (landing_x as usize, landing_y as usize) != (self.px, self.py) {
            if !self.is_walkable(landing_x, landing_y) {
                self.set_message("Shadow Strike finds no room to strike from.");
                return false;
            }
            self.px = landing_x as usize;
            self.py = landing_y as usize;
        }
        let weapon = self.wielded_weapon();
        let parts = self.weapon_damage_parts(weapon, false);
        let roll = parts.dice.roll(&mut self.rng);
        let raw = parts.total_for(roll) * 2 + 3 + (self.level / 5) as i32;
        let damage_type = weapon.map_or(DamageType::Bludgeoning, |gear| gear.damage_type());
        let label = damage_type.label();
        self.pay(spell);
        let strike = self.strike(index, Some(damage_type), raw);
        let Strike { target, damage, .. } = &strike;
        self.set_message(&if strike.multiplier == 0 {
            alloc::format!("Your shadow strike hits {target} but it is immune to {label} damage!")
        } else if strike.dead {
            alloc::format!("Your shadow strike slays {target}.")
        } else {
            alloc::format!("Your shadow strike hits {target} for {damage} damage.")
        });
        self.record_debug(alloc::format!(
            "Assassin Shadow Strike dealt {} {} damage (x{}) to {} (hp {}).",
            damage, label, strike.multiplier, strike.name, strike.hp
        ));
        self.finish_strike(&strike);
        true
    }

    fn venom_cloud(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(center) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let targets = self.enemies_near_monster(center, 1);
        let roll = Dice::new(2, 4).roll(&mut self.rng);
        self.pay(spell);
        let strikes = self.strike_all(&targets, Some(DamageType::Poison), |_| roll, 0, |strike| {
            alloc::format!(
                "Assassin Venom Cloud: 2d4 rolled {} x{} = {} poison damage to {} (hp {}).",
                roll, strike.multiplier, strike.damage, strike.name, strike.hp
            )
        });
        self.set_message(&alloc::format!(
            "Your venom cloud poisons {} enemies for {} poison damage!",
            strikes.len(), strikes[0].damage
        ));
        self.finish_strikes(&strikes);
        true
    }

    fn smoke_bomb(&mut self, spell: &Spell) -> bool {
        let targets = self.enemies_near(self.px, self.py, 2);
        if targets.is_empty() {
            self.set_message("There are no enemies nearby for a smoke bomb.");
            return false;
        }
        self.pay(spell);
        for &index in &targets {
            self.delay_monster(index, 1);
        }
        let count = targets.len();
        self.set_message(&alloc::format!("A cloud of smoke blinds {count} enemies!"));
        self.record_debug(alloc::format!(
            "Shadowdancer Smoke Bomb blinded {count} enemies for 1 action."
        ));
        true
    }

    fn mirror_image(&mut self, spell: &Spell) -> bool {
        self.path_buff_turns = 5;
        self.enchant_self(
            spell,
            "Mirror images swirl around you.",
            "Shadowdancer Mirror Image: +4 AC for 5 turns.",
        )
    }

    fn hunters_mark(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        self.pay(spell);
        let duration = self.level_turns(5, 5);
        let monster = &mut self.monsters[index];
        monster.curse_turns = monster.curse_turns.max(duration);
        let name = monster.name();
        self.set_message(&alloc::format!("You mark the {name} as your quarry."));
        self.record_debug(alloc::format!(
            "Hunter used Hunter's Mark on {name} for {duration} turns."
        ));
        true
    }

    fn aimed_shot(&mut self, spell: &Spell, dx: i32, dy: i32) -> bool {
        let Some(index) = self.target_in_direction(spell, dx, dy) else {
            return false;
        };
        let raw = Dice::new(1, 10).roll(&mut self.rng)
            + self.dexterity.max(0) / 2
            + self.spell_level() / 2;
        self.pay(spell);
        self.strike_with(index, "aimed shot", DamageType::Piercing, raw, |_, strike| {
            alloc::format!(
                "Hunter used Aimed Shot for {} piercing damage (x{}) to {} (hp {}).",
                strike.damage, strike.multiplier, strike.name, strike.hp
            )
        });
        true
    }

    fn call_companion(&mut self, spell: &Spell) -> bool {
        if self.monsters.iter().any(|monster| monster.is_alive() && monster.friendly) {
            self.set_message("Your companion is already here.");
            return false;
        }
        let spot = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
            .into_iter()
            .map(|(dx, dy)| (self.px as i32 + dx, self.py as i32 + dy))
            .find(|&(x, y)| {
                self.is_walkable(x, y) && self.find_monster_at(x as usize, y as usize).is_none()
            });
        let Some((x, y)) = spot else {
            self.set_message("There is no room for your companion.");
            return false;
        };
        let mut companion = Monster::new(MonsterKind::Wolf, x as usize, y as usize, self.depth);
        companion.max_hp += (self.level as i32) * 2;
        companion.hp = companion.max_hp;
        companion.attack += (self.level as i32) / 2;
        companion.friendly = true;
        self.monsters.push(companion);
        self.pay(spell);
        self.set_message("A wolf answers your call!");
        self.record_debug(alloc::format!(
            "Beastmaster called a wolf companion at ({}, {}) with {}/{} HP.",
            x, y, companion.hp, companion.max_hp
        ));
        true
    }

    fn mend_beast(&mut self, spell: &Spell) -> bool {
        let Some(index) =
            self.monsters.iter().position(|monster| monster.is_alive() && monster.friendly)
        else {
            self.set_message("You have no companion to mend.");
            return false;
        };
        let companion = &mut self.monsters[index];
        if companion.hp >= companion.max_hp {
            self.set_message("Your companion is already at full health.");
            return false;
        }
        let before = companion.hp;
        companion.hp = (before + 10 + self.wisdom.max(0) / 2).min(companion.max_hp);
        let (hp, max_hp) = (companion.hp, companion.max_hp);
        let restored = hp - before;
        self.pay(spell);
        self.set_message(&alloc::format!("Your companion recovers {restored} hit points."));
        self.record_debug(alloc::format!(
            "Beastmaster used Mend Beast, restoring {restored} HP to companion ({hp}/{max_hp})."
        ));
        true
    }
}
