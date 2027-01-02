//! Damage, armor, attack rolls, and the player's attacks.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DamageType {
    Slashing,
    Piercing,
    Bludgeoning,
    Fire,
    Cold,
    Poison,
    Holy,
    Unholy,
    Necrotic,
    Radiant,
    Lightning,
}

impl DamageType {
    pub(crate) fn label(self) -> &'static str {
        match self {
            DamageType::Slashing => "slashing",
            DamageType::Piercing => "piercing",
            DamageType::Bludgeoning => "bludgeoning",
            DamageType::Fire => "fire",
            DamageType::Cold => "cold",
            DamageType::Poison => "poison",
            DamageType::Holy => "holy",
            DamageType::Unholy => "unholy",
            DamageType::Necrotic => "necrotic",
            DamageType::Radiant => "radiant",
            DamageType::Lightning => "lightning",
        }
    }

    pub(crate) fn short_label(self) -> &'static str {
        match self {
            DamageType::Slashing => "slash",
            DamageType::Piercing => "pierce",
            DamageType::Bludgeoning => "blunt",
            DamageType::Fire => "fire",
            DamageType::Cold => "cold",
            DamageType::Poison => "poison",
            DamageType::Holy => "holy",
            DamageType::Unholy => "unholy",
            DamageType::Necrotic => "necro",
            DamageType::Radiant => "radiant",
            DamageType::Lightning => "lightning",
        }
    }
}

pub(crate) const ALL_DAMAGE_TYPES: [DamageType; 11] = [
    DamageType::Slashing,
    DamageType::Piercing,
    DamageType::Bludgeoning,
    DamageType::Fire,
    DamageType::Cold,
    DamageType::Poison,
    DamageType::Holy,
    DamageType::Unholy,
    DamageType::Necrotic,
    DamageType::Radiant,
    DamageType::Lightning,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Dice {
    pub(crate) count: u8,
    pub(crate) sides: u8,
}

impl Dice {
    pub(crate) const fn new(count: u8, sides: u8) -> Self {
        Self { count, sides }
    }

    pub(crate) fn roll<R: RngCore>(&self, rng: &mut R) -> i32 {
        let mut total = 0;
        for _ in 0..self.count {
            total += (rng.next_u32() % self.sides.max(1) as u32 + 1) as i32;
        }
        total
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DamageParts {
    pub(crate) dice: Dice,
    pub(crate) magic: i32,
    pub(crate) ability: i32,
    pub(crate) ability_name: &'static str,
    pub(crate) paladin: i32,
    pub(crate) bless: i32,
    pub(crate) level: i32,
    pub(crate) penalized: bool,
}

impl DamageParts {
    pub(crate) fn modifier_total(&self) -> i32 {
        self.magic + self.ability + self.paladin + self.bless + self.level
    }

    fn apply_penalty(&self, raw: i32) -> i32 {
        let raw = raw.max(1);
        if self.penalized {
            ((raw * 3) / 4).max(1)
        } else {
            raw
        }
    }

    pub(crate) fn total_for(&self, roll: i32) -> i32 {
        self.apply_penalty(roll + self.modifier_total())
    }

    pub(crate) fn min_total(&self) -> i32 {
        self.apply_penalty(self.dice.count as i32 + self.modifier_total())
    }

    pub(crate) fn max_total(&self) -> i32 {
        self.apply_penalty(
            self.dice.count as i32 * self.dice.sides as i32 + self.modifier_total(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RangedProfile {
    pub(crate) min_range: i32,
    pub(crate) ideal_min: i32,
    pub(crate) ideal_max: i32,
    pub(crate) max_range: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RangeBand {
    Ideal,
    Poor,
    Impossible,
}

impl RangedProfile {
    pub(crate) fn band(self, distance: i32) -> RangeBand {
        if distance < self.min_range || distance > self.max_range {
            RangeBand::Impossible
        } else if distance >= self.ideal_min && distance <= self.ideal_max {
            RangeBand::Ideal
        } else {
            RangeBand::Poor
        }
    }

    pub(crate) fn hit_penalty(self, distance: i32) -> i32 {
        if self.band(distance) == RangeBand::Poor {
            -2
        } else {
            0
        }
    }

    pub(crate) fn damage_after_range(self, damage: i32, distance: i32) -> i32 {
        match self.band(distance) {
            RangeBand::Ideal => damage,
            RangeBand::Poor => (damage / 2).max(1),
            RangeBand::Impossible => 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ResolvedDamage {
    pub(crate) parts: DamageParts,
    pub(crate) roll: i32,
    pub(crate) total: i32,
}

struct AttackOutcome {
    verb: &'static str,
    weapon: Option<alloc::string::String>,
    offhand: bool,
    missed: bool,
    killed: bool,
    extras: alloc::string::String,
}

impl AttackOutcome {
    fn clause(&self, target: &str) -> alloc::string::String {
        let mut text = alloc::format!("{} {}", self.verb, target);
        if let Some(weapon) = &self.weapon {
            text.push_str(" with your ");
            if self.offhand {
                text.push_str("offhand ");
            }
            text.push_str(weapon);
        }
        text
    }
}

fn outcome_weapon_list(outcomes: &[AttackOutcome]) -> alloc::string::String {
    let mut weapons = alloc::string::String::new();
    for outcome in outcomes {
        let Some(weapon) = &outcome.weapon else {
            continue;
        };
        if !weapons.is_empty() {
            weapons.push_str(" and ");
        }
        if outcome.offhand {
            weapons.push_str("offhand ");
        }
        weapons.push_str(weapon);
    }
    weapons
}

fn format_attack_outcomes(outcomes: &[AttackOutcome], monster_ref: &str) -> alloc::string::String {
    let Some(first) = outcomes.first() else {
        return alloc::string::String::new();
    };
    if outcomes.len() == 1 {
        let mut text = alloc::format!("You {}.", first.clause(monster_ref));
        text.push_str(&first.extras);
        return text;
    }
    let all_missed = outcomes.iter().all(|outcome| outcome.missed);
    let all_same_hit = outcomes.iter().all(|outcome| {
        !outcome.missed
            && !outcome.killed
            && outcome.verb == first.verb
            && outcome.extras.is_empty()
    });
    if all_missed || all_same_hit {
        let verb = if all_missed { "miss" } else { first.verb };
        let weapons = outcome_weapon_list(outcomes);
        if weapons.is_empty() {
            return alloc::format!("You {} {} twice.", verb, monster_ref);
        }
        return alloc::format!(
            "You {} {} twice with your {}.",
            verb,
            monster_ref,
            weapons
        );
    }
    let any_extras = outcomes.iter().any(|outcome| !outcome.extras.is_empty());
    if !any_extras && outcomes.len() == 2 {
        return alloc::format!(
            "You {} and {}.",
            first.clause(monster_ref),
            outcomes[1].clause("it")
        );
    }
    let mut text = alloc::string::String::new();
    for (index, outcome) in outcomes.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        let target = if index == 0 { monster_ref } else { "it" };
        text.push_str("You ");
        text.push_str(&outcome.clause(target));
        text.push('.');
        text.push_str(&outcome.extras);
    }
    text
}

impl DungeonState {
    pub(super) fn wake_monster(&mut self, index: usize) {
        if index >= self.monsters.len() {
            return;
        }
        let before = self.monsters[index].sleep_turns;
        self.monsters[index].awareness = AWARENESS_AWARE;
        if before == 0 {
            return;
        }
        self.monsters[index].sleep_turns = 0;
        self.wake_house_members(index, before);
    }

    pub(super) fn wake_house_members(&mut self, origin: usize, origin_sleep_before: u8) {
        if origin_sleep_before < 8 || origin >= self.monsters.len() {
            return;
        }
        let (ox, oy) = (self.monsters[origin].x, self.monsters[origin].y);
        let mut woke = false;
        for (index, monster) in self.monsters.iter_mut().enumerate() {
            if index == origin
                || !monster.is_alive()
                || monster.friendly
                || monster.sleep_turns == 0
            {
                continue;
            }
            if monster.x.abs_diff(ox) <= 6 && monster.y.abs_diff(oy) <= 6 {
                monster.sleep_turns = 0;
                monster.awareness = AWARENESS_AWARE;
                woke = true;
            }
        }
        if woke && !self.house_door_slam_shown {
            self.house_door_slam_shown = true;
            self.set_message("The door slams shut!");
            self.record_debug(alloc::string::String::from(
                "A monster house awoke; nearby sleepers woke and the door slammed shut.",
            ));
        }
    }

    pub(super) fn check_house_awareness(&mut self) {
        let mut wake: Option<usize> = None;
        let visibility = self.compute_visibility();
        for (index, monster) in self.monsters.iter().enumerate() {
            if !monster.is_alive()
                || monster.friendly
                || monster.sleep_turns < 8
            {
                continue;
            }
            let distance = (monster.x as i32 - self.px as i32)
                .abs()
                .max((monster.y as i32 - self.py as i32).abs());
            if distance <= 4 && visibility[monster.y * W + monster.x] {
                wake = Some(index);
                break;
            }
        }
        if let Some(index) = wake {
            self.wake_monster(index);
        }
    }

    #[allow(dead_code)]
    pub(super) fn wielded_weapon(&self) -> Option<Gear> {
        self.equipment[GearSlot::RightHand.index()]
            .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon())
            .or_else(|| {
                self.equipment[GearSlot::LeftHand.index()]
                    .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon())
            })
    }

    pub(super) fn equipped_ranged_weapon(&self) -> Option<Gear> {
        self.equipment[GearSlot::RightHand.index()]
            .filter(|gear| gear.kind.is_ranged_weapon())
            .or_else(|| {
                self.equipment[GearSlot::LeftHand.index()].filter(|gear| gear.kind.is_ranged_weapon())
            })
    }

    pub(super) fn weapon_damage_parts(&self, weapon: Option<Gear>, penalized: bool) -> DamageParts {
        let (dice, uses_dex, magic) = match weapon {
            Some(gear) => (
                gear.kind.weapon_dice(),
                gear.kind.weapon_uses_dexterity(),
                gear.damage_bonus(),
            ),
            None => (Dice::new(1, 2), false, 0),
        };
        let (ability, ability_name) = if uses_dex {
            let dex = self.dexterity.max(0);
            let bonus = match self.class {
                CharacterClass::Rogue | CharacterClass::Ranger => dex / 2,
                _ => dex / 3,
            };
            (bonus, "DEX")
        } else {
            let strength = self.strength.max(0);
            let bonus = match self.class {
                CharacterClass::Warrior => strength / 2,
                _ => strength / 3,
            };
            (bonus, "STR")
        };
        let paladin = if self.class == CharacterClass::Paladin {
            self.wisdom.max(0) / 10
        } else {
            0
        };
        DamageParts {
            dice,
            magic,
            ability,
            ability_name,
            paladin,
            bless: {
                let mut bonus = if self.bless_turns > 0 { 2 } else { 0 };
                if self.class_path == Some(ClassPath::Berserker) {
                    if self.path_buff_turns > 0 {
                        bonus += 2;
                    }
                    if self.hit_points * 2 <= self.max_hp() {
                        bonus += 2;
                    }
                }
                if self.class_path == Some(ClassPath::Swordsinger)
                    && weapon
                        .map(|gear| gear.kind.weapon_uses_dexterity())
                        .unwrap_or(false)
                {
                    bonus += 2;
                }
                if self.class_path == Some(ClassPath::Shapeshifter) && self.path_buff_turns > 0 {
                    bonus += 2;
                }
                bonus
            },
            level: (self.level.saturating_sub(1) / 2) as i32,
            penalized,
        }
    }

    pub(super) fn roll_weapon_damage(&mut self, weapon: Option<Gear>, penalized: bool) -> ResolvedDamage {
        let parts = self.weapon_damage_parts(weapon, penalized);
        let roll = parts.dice.roll(&mut self.rng);
        let total = parts.total_for(roll) + self.skill_rank(Skill::Melee);
        ResolvedDamage { parts, roll, total }
    }

    pub(super) fn resistance_mask(&self) -> u8 {
        self.equipment
            .iter()
            .flatten()
            .fold(0u8, |mask, gear| mask | gear.resistance_mask())
    }

    #[allow(dead_code)]
    fn weapon_damage(&mut self, weapon: Option<Gear>, penalized: bool) -> i32 {
        self.roll_weapon_damage(weapon, penalized).total
    }

    #[allow(dead_code)]
    fn melee_damage(&mut self) -> i32 {
        self.weapon_damage(self.wielded_weapon(), false)
    }

    pub(super) fn attack_plan(&self) -> Vec<(Option<Gear>, bool, bool)> {
        let right = self.equipment[GearSlot::RightHand.index()]
            .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon());
        let left = self.equipment[GearSlot::LeftHand.index()]
            .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon());
        match (right, left) {
            (Some(main), Some(off)) => {
                let penalized = !(main.kind.is_light_weapon() && off.kind.is_light_weapon())
                    && self.class_path != Some(ClassPath::Berserker);
                vec![(Some(main), false, penalized), (Some(off), true, penalized)]
            }
            (Some(main), None) => vec![(Some(main), false, false)],
            (None, Some(off)) => vec![(Some(off), false, false)],
            (None, None) => vec![(None, false, false)],
        }
    }

    pub(super) fn monster_reference(name: &str, proper: bool) -> alloc::string::String {
        if proper {
            alloc::string::String::from(name)
        } else {
            alloc::format!("the {}", name)
        }
    }

    pub(super) fn monster_subject(name: &str, proper: bool) -> alloc::string::String {
        if proper {
            alloc::string::String::from(name)
        } else {
            alloc::format!("The {}", name)
        }
    }

    #[cfg(test)]
    pub(super) fn attack_misses_description(
        &self,
        weapon: Option<Gear>,
        offhand: bool,
        monster: &str,
        monster_proper: bool,
    ) -> alloc::string::String {
        let monster_ref = Self::monster_reference(monster, monster_proper);
        match weapon {
            Some(gear) => {
                let mut text = alloc::format!("You miss {} with your ", monster_ref);
                if offhand {
                    text.push_str("offhand ");
                }
                text.push_str(&gear.message_name());
                text.push('.');
                text
            }
            None => alloc::format!("You miss {}.", monster_ref),
        }
    }

    pub(super) fn player_attack_roll(&mut self, weapon: Option<Gear>) -> (i32, i32, i32) {
        let raw = ((self.rng.next_u32() % 20) + 1) as i32;
        let magic = weapon
            .map(|gear| gear.to_hit_bonus() + gear.blessing_to_hit())
            .unwrap_or(0);
        let mut bless = if self.bless_turns > 0 { 2 } else { 0 };
        if self.bless_turns > 0 {
            bless += self.boon_bonus(BoonEffect::BlessedToHit);
        }
        if self.class_path == Some(ClassPath::Berserker) && self.path_buff_turns > 0 {
            bless += 2;
        }
        (raw, magic, bless)
    }

    fn has_shield_equipped(&self) -> bool {
        self.equipment.iter().flatten().any(|gear| {
            matches!(
                gear.kind,
                ItemKind::WoodenShield | ItemKind::SteelShield | ItemKind::TowerShield
            )
        })
    }

    pub(super) fn armor_weight_cap(&self) -> i32 {
        let mut weight = 0u8;
        for item in self.equipment.iter().flatten() {
            weight = weight.max(item.kind.armor_weight());
        }
        match weight {
            0 => 5,
            1 => 2,
            _ => 0,
        }
    }

    fn dexterity_armor_bonus(&self) -> i32 {
        // D&D ability modifier: 8-9 => -1, 10-11 => 0, 12-13 => +1, ...
        let modifier = (self.dexterity - 10).div_euclid(2);
        modifier.min(self.armor_weight_cap())
    }

    fn armor_class_with_modifier(&self, damage_type: Option<DamageType>) -> i32 {
        let mut ac = 10;
        for item in self.equipment.iter().flatten() {
            let base = item.kind.gear_ac() + item.ac_bonus();
            let contribution = match damage_type {
                Some(kind) => (base + item.kind.ac_modifier_vs(kind)).max(0),
                None => base,
            };
            ac += contribution;
        }
        ac += self.dexterity_armor_bonus();
        if self
            .equipment
            .iter()
            .flatten()
            .any(|gear| {
                gear.kind.is_weapon()
                    && gear.active_blessing() == Blessing::Blessed(God::Amaterasu)
            })
        {
            ac += 1;
        }
        if self.class == CharacterClass::Paladin {
            ac += self.wisdom.max(0) / 10;
        }
        if self.shield_turns > 0 {
            ac += 4;
        }
        if self.divine_ward_turns > 0 {
            ac += if self.class_path == Some(ClassPath::Warden) {
                5
            } else {
                3
            };
        }
        if self.class_path == Some(ClassPath::Bulwark) && self.has_shield_equipped() {
            ac += 2;
        }
        if self.path_buff_turns > 0 {
            ac += match self.class_path {
                Some(ClassPath::Bulwark) => 3,
                Some(ClassPath::Shadowdancer) => 4,
                Some(ClassPath::Warden) => 2,
                Some(ClassPath::Necromancer) => 3,
                Some(ClassPath::Bishop) => 2,
                Some(ClassPath::Shapeshifter) => 2,
                Some(ClassPath::GroveWarden) => 4,
                _ => 0,
            };
        }
        if self.class_path == Some(ClassPath::GroveWarden) {
            ac += 1;
        }
        ac += self.skill_rank(Skill::Armor);
        ac += self.boon_bonus(BoonEffect::AcBonus);
        ac += self.talent_bonus(PassiveKind::Warding);
        ac += self.sanity_ac_penalty();
        ac.max(1)
    }

    pub(super) fn armor_class(&self) -> i32 {
        self.armor_class_with_modifier(None)
    }

    pub(super) fn armor_class_vs(&self, damage_type: DamageType) -> i32 {
        self.armor_class_with_modifier(Some(damage_type))
    }

    pub(super) fn armor_soak_vs(&self, damage_type: DamageType) -> i32 {
        self.equipment
            .iter()
            .flatten()
            .map(|gear| gear.kind.soak_vs(damage_type))
            .sum()
    }

    pub(super) fn mitigate_incoming(&self, raw: i32, damage_type: DamageType) -> (i32, i32, bool) {
        let soak = self.armor_soak_vs(damage_type);
        let mut after_soak = (raw - soak).max(0);
        if self.class_path == Some(ClassPath::Bulwark)
            && self.has_shield_equipped()
            && matches!(
                damage_type,
                DamageType::Slashing | DamageType::Piercing | DamageType::Bludgeoning
            )
            && after_soak > 0
        {
            after_soak -= 1;
        }
        if self.class_path == Some(ClassPath::Shadowdancer)
            && self.armor_weight_cap() > 0
            && after_soak > 0
        {
            after_soak -= 1;
        }
        let mask = self.resistance_mask();
        let resisted = match damage_type {
            DamageType::Fire => mask & RESIST_FIRE != 0,
            DamageType::Cold => mask & RESIST_COLD != 0,
            DamageType::Poison => mask & RESIST_POISON != 0,
            DamageType::Unholy | DamageType::Necrotic => mask & RESIST_MAGIC != 0,
            _ => false,
        };
        let halved = (self.class == CharacterClass::Paladin && damage_type == DamageType::Holy)
            || (self.class_path == Some(ClassPath::Necromancer)
                && matches!(damage_type, DamageType::Necrotic | DamageType::Poison))
            || resisted;
        let final_damage = if halved { after_soak / 2 } else { after_soak };
        (final_damage, soak, halved)
    }

    pub(super) fn apply_damage(&mut self, amount: i32) {
        if amount <= 0 {
            return;
        }
        let remaining = (self.hit_points - amount).max(0);
        if remaining == 0 && self.hit_points > 0 && self.apply_boon_lethal_save() {
            self.record_recap(alloc::string::String::from(
                "A divine boon prevented lethal damage.",
            ));
            return;
        }
        if remaining == 0 && self.hit_points > 0 && self.consume_empty_seat_boon() {
            self.hit_points = 1;
            self.set_message("Your seat is still empty. Death will wait.");
            self.record_debug(alloc::string::String::from(
                "The Empty Seat boon kept the player at 1 HP.",
            ));
            self.record_recap(alloc::string::String::from(
                "The Empty Seat prevented death.",
            ));
            return;
        }
        if remaining == 0
            && self.hit_points > 0
            && self.perk_active_mask(PERK_SECOND_WIND)
            && !self.second_wind_used
        {
            self.second_wind_used = true;
            self.hit_points = 1;
            self.set_message("Your Second Wind carries you back from the brink!");
            self.record_debug(alloc::string::String::from(
                "Second Wind legacy perk prevented death at 1 HP.",
            ));
            self.record_recap(alloc::string::String::from(
                "Second Wind prevented death.",
            ));
            return;
        }
        self.hit_points = remaining;
        self.record_recap(alloc::format!(
            "Took {} damage (HP {}/{}).",
            amount,
            self.hit_points,
            self.max_hp()
        ));
    }

    pub(super) fn attack_monster(&mut self, monster_index: usize) {
        if monster_index >= self.monsters.len() {
            return;
        }
        let kind = self.monsters[monster_index].kind;
        let (mx, my) = (self.monsters[monster_index].x, self.monsters[monster_index].y);
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let monster_ac = kind.def().ac;
        let plan = self.attack_plan();
        let mut outcomes: Vec<AttackOutcome> = Vec::new();
        let mut kill_weapon: Option<Option<Gear>> = None;

        for (weapon, offhand, penalized) in plan {
            if self.monsters[monster_index].hp <= 0 {
                break;
            }
            let (raw_roll, magic_bonus, bless_bonus) = self.player_attack_roll(weapon);
            let to_hit_bonus = magic_bonus
                + bless_bonus
                + self.skill_rank(Skill::Melee)
                + self.sanity_to_hit_penalty();
            let total_roll = raw_roll + to_hit_bonus;
            let weapon_text = match weapon {
                Some(gear) => {
                    let mut text = alloc::string::String::new();
                    if offhand {
                        text.push_str("offhand ");
                    }
                    text.push_str(&gear.name());
                    text
                }
                None => alloc::string::String::from("bare hands"),
            };

            let hit = if raw_roll == 20 {
                true
            } else if raw_roll == 1 {
                false
            } else {
                total_roll >= monster_ac
            };
            if !hit {
                outcomes.push(AttackOutcome {
                    verb: "miss",
                    weapon: weapon.map(|gear| gear.message_name()),
                    offhand,
                    missed: true,
                    killed: false,
                    extras: alloc::string::String::new(),
                });
                let hp = self.monsters[monster_index].hp.max(0);
                self.record_debug(alloc::format!(
                    "Player attacked a {} with {}, rolled {} to hit plus {} magic + {} bless = {}, missed AC {} ({} had AC {}). {} still has {} hit points.",
                    monster_name,
                    weapon_text,
                    raw_roll,
                    magic_bonus,
                    bless_bonus,
                    total_roll,
                    monster_ac,
                    monster_name,
                    monster_ac,
                    capitalize(monster_name),
                    hp
                ));
                continue;
            }

            let critical = raw_roll != 1 && total_roll - monster_ac >= 10;
            let crit_multiplier = if critical {
                weapon.map(|gear| gear.kind.critical_multiplier()).unwrap_or(2)
            } else {
                1
            };
            let resolved = self.roll_weapon_damage(weapon, penalized);
            let parts = resolved.parts;
            let target_asleep = self.monsters[monster_index].sleep_turns > 0;
            let target_unaware =
                self.monsters[monster_index].awareness == AWARENESS_UNAWARE;
            let target_full = self.monsters[monster_index].hp
                == self.monsters[monster_index].max_hp;
            let weapon_blessing_damage = weapon
                .map(|gear| {
                    gear.blessing_extra_damage(
                        kind,
                        target_asleep,
                        target_full,
                        self.hit_points * 2 < self.max_hp(),
                    )
                })
                .unwrap_or(0);
            let sneak = if self.class == CharacterClass::Rogue {
                let eligible = target_asleep
                    || target_unaware
                    || target_full
                    || self.class_path == Some(ClassPath::Assassin);
                if eligible {
                    if self.class_path == Some(ClassPath::Assassin) {
                        3 + (self.level / 2) as i32
                    } else {
                        1 + (self.level / 3) as i32
                    }
                } else {
                    0
                }
            } else {
                0
            };
            let unaware_bonus = if target_unaware { 2 } else { 0 };
            let normal_damage = resolved.total + sneak + unaware_bonus;
            let crit_bonus = if critical {
                weapon
                    .map(|gear| gear.blessing_crit_bonus())
                    .unwrap_or(0)
            } else {
                0
            };
            let crit_damage = normal_damage * crit_multiplier + crit_bonus;
            let damage_type = weapon
                .map(|gear| gear.damage_type())
                .unwrap_or(DamageType::Bludgeoning);
            let type_multiplier = kind.damage_multiplier(damage_type);
            let typed_damage = crit_damage * type_multiplier;
            let soak = if matches!(damage_type, DamageType::Slashing | DamageType::Piercing) {
                kind.damage_soak()
            } else {
                0
            };
            let base_damage = if type_multiplier == 0 {
                0
            } else {
                (typed_damage - soak).max(1)
            };
            let poison_bonus = if self.class_path == Some(ClassPath::Assassin) {
                let mult = kind.damage_multiplier(DamageType::Poison);
                if mult > 0 { 2 * mult } else { 0 }
            } else {
                0
            };
            let curse_bonus = if self.monsters[monster_index].curse_turns > 0 {
                2
            } else {
                0
            };
            let damage = base_damage
                + poison_bonus
                + curse_bonus
                + weapon_blessing_damage
                + self.talent_bonus(PassiveKind::Might);
            self.monsters[monster_index].hp -= damage;
            if damage > 0 {
                self.wake_monster(monster_index);
            }
            let remaining = self.monsters[monster_index].hp.max(0);
            let dead = self.monsters[monster_index].hp <= 0;
            let thunderstruck = critical
                && !dead
                && weapon
                    .map(|gear| gear.blessing_stuns_on_crit())
                    .unwrap_or(false);
            if thunderstruck {
                self.monsters[monster_index].sleep_turns =
                    self.monsters[monster_index].sleep_turns.max(1);
            }
            let verb = if dead {
                if weapon.is_some() {
                    "slay"
                } else {
                    "strike down"
                }
            } else {
                match weapon {
                    Some(gear) => gear.kind.attack_verb_second_person(),
                    None => "punch",
                }
            };
            let mut extras = alloc::string::String::new();
            if sneak > 0 {
                extras.push_str(" Sneak attack!");
            }
            if critical {
                extras.push_str(" Critical hit!");
            }
            if thunderstruck {
                extras.push_str(" Shango's thunder stuns it!");
            }
            if type_multiplier == 0 {
                extras.push_str(&alloc::format!(
                    " It is immune to {} damage!",
                    damage_type.label()
                ));
            } else if type_multiplier == 2 {
                extras.push_str(&alloc::format!(
                    " It {} vulnerable to {} damage!",
                    if dead { "was" } else { "is" },
                    damage_type.label()
                ));
            }
            outcomes.push(AttackOutcome {
                verb,
                weapon: weapon.map(|gear| gear.message_name()),
                offhand,
                missed: false,
                killed: dead,
                extras,
            });
            let penalty = if parts.penalized {
                ", then 25% dual-wield penalty"
            } else {
                ""
            };
            let critical_note = if critical {
                alloc::format!(", critical x{} = {}", crit_multiplier, crit_damage)
            } else {
                alloc::string::String::new()
            };
            let soak_note = if soak > 0 {
                alloc::format!(", bones absorbed {}", soak)
            } else {
                alloc::string::String::new()
            };
            let type_note = match type_multiplier {
                0 => alloc::format!(", immune to {} (0 damage)", damage_type.label()),
                2 => alloc::format!(", vulnerable to {} x2", damage_type.label()),
                _ => alloc::string::String::new(),
            };
            self.record_debug(alloc::format!(
                "Player attacked a {} with {}, rolled {} to hit plus {} magic + {} bless = {}, hit AC {} ({} had AC {}). Player did {}d{} (rolled {}) + {} {} + {} magic + {} bless + {} WIS + {} level = {}{}{} damage. {} {} {} hit points.",
                monster_name,
                weapon_text,
                raw_roll,
                magic_bonus,
                bless_bonus,
                total_roll,
                monster_ac,
                monster_name,
                monster_ac,
                parts.dice.count,
                parts.dice.sides,
                resolved.roll,
                parts.ability,
                parts.ability_name,
                parts.magic,
                parts.bless,
                parts.paladin,
                parts.level,
                normal_damage,
                penalty,
                alloc::format!("{}{}{}", critical_note, type_note, soak_note),
                capitalize(monster_name),
                if dead { "has 0" } else { "still has" },
                remaining
            ));

            if dead {
                kill_weapon = Some(weapon);
                break;
            }
        }
        if !outcomes.is_empty() {
            let message = format_attack_outcomes(&outcomes, &monster_ref);
            self.set_message(&message);
        }
        if let Some(weapon) = kill_weapon {
            self.apply_weapon_kill_blessing(weapon);
            self.handle_monster_death(mx, my, kind, monster_name);
        }
        let radius = self.noise_radius(4);
        self.alert_around((mx, my), radius);
    }

    pub(super) fn apply_weapon_kill_blessing(&mut self, weapon: Option<Gear>) {
        let Some(gear) = weapon else {
            return;
        };
        let Some(god) = gear.active_blessing().blessed_god() else {
            return;
        };
        match god {
            God::Brigid => {
                let heal = gear.blessing_kill_heal();
                let max_hp = self.max_hp();
                if heal > 0 && self.hit_points > 0 && self.hit_points < max_hp {
                    let healed = self.heal_player(heal);
                    if healed > 0 {
                        self.record_debug(alloc::format!(
                            "Brigid's blessing healed {} hit point(s) on the kill ({}/{}).",
                            healed,
                            self.hit_points,
                            max_hp
                        ));
                    }
                }
            }
            God::Quetzalcoatl => {
                let gain = gear.blessing_kill_mana();
                let max_mana = self.max_mana();
                if gain > 0 && self.mana < max_mana {
                    let before = self.mana;
                    self.mana = (self.mana + gain).min(max_mana);
                    let restored = self.mana - before;
                    if restored > 0 {
                        self.record_debug(alloc::format!(
                            "Quetzalcoatl's blessing restored {} mana on the kill ({}/{}).",
                            restored,
                            self.mana,
                            max_mana
                        ));
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn player_fire(&mut self, dx: i32, dy: i32) -> bool {
        if dx == 0 && dy == 0 {
            return false;
        }
        let Some(weapon) = self.equipped_ranged_weapon() else {
            self.set_message("You have no ranged weapon ready.");
            return false;
        };
        let Some(profile) = weapon.kind.ranged_profile() else {
            return false;
        };
        let mut target: Option<(usize, i32)> = None;
        for step in 1..=profile.max_range {
            let tx = self.px as i32 + dx * step;
            let ty = self.py as i32 + dy * step;
            if tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 {
                break;
            }
            let ux = tx as usize;
            let uy = ty as usize;
            if let Some(monster_index) = self.find_monster_at(ux, uy) {
                // Shots pass allies, like directional spells do.
                if !self.monsters[monster_index].friendly {
                    target = Some((monster_index, step));
                    break;
                }
            }
            if is_opaque(self.tiles[uy * W + ux]) {
                break;
            }
        }
        let Some((monster_index, distance)) = target else {
            let msg = alloc::format!(
                "Your {} fires into the empty air.",
                weapon.kind.name()
            );
            self.set_message(&msg);
            self.record_debug(alloc::format!("Player fired {} with no target.", weapon.name()));
            return true;
        };
        let band = profile.band(distance);
        if band == RangeBand::Impossible {
            let reason = if distance < profile.min_range {
                "too close"
            } else {
                "out of range"
            };
            self.set_message(&alloc::format!(
                "The {} cannot hit a target at distance {} ({}).",
                weapon.kind.name(),
                distance,
                reason
            ));
            self.record_debug(alloc::format!(
                "Player could not fire {} at distance {} ({}).",
                weapon.name(),
                distance,
                reason
            ));
            return true;
        }
        let monster_kind = self.monsters[monster_index].kind;
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ref = Self::monster_reference(monster_name, monster_proper);
        let monster_ac = monster_kind.def().ac;
        let range_penalty = profile.hit_penalty(distance);
        let raw_roll = ((self.rng.next_u32() % 20) + 1) as i32;
        let ranger_bonus = if self.class == CharacterClass::Ranger { 2 } else { 0 }
            + if self.class_path == Some(ClassPath::Hunter) { 2 } else { 0 };
        let ranged_skill = self.skill_rank(Skill::Ranged);
        let blessed_boon = if self.bless_turns > 0 {
            self.boon_bonus(BoonEffect::BlessedToHit)
        } else {
            0
        };
        let total_roll = raw_roll
            + weapon.to_hit_bonus()
            + weapon.blessing_to_hit()
            + range_penalty
            + ranger_bonus
            + ranged_skill
            + blessed_boon
            + self.sanity_to_hit_penalty();
        let hit = raw_roll == 20 || (raw_roll != 1 && total_roll >= monster_ac);
        if !hit {
            let mut text = alloc::format!(
                "Your shot from the {} misses {}.",
                weapon.kind.name(),
                monster_ref
            );
            if band == RangeBand::Poor {
                text.push_str(" The shot is poorly ranged.");
            }
            self.set_message(&text);
            self.record_debug(alloc::format!(
                "Player fired {} at {} at distance {} ({:?}, hit {:?}), rolled {} to hit plus {} magic = {} against AC {}; missed.",
                weapon.name(),
                monster_name,
                distance,
                band,
                range_penalty,
                raw_roll,
                weapon.to_hit_bonus(),
                total_roll,
                monster_ac
            ));
            return true;
        }
        let target_asleep = self.monsters[monster_index].sleep_turns > 0;
        let target_unaware = self.monsters[monster_index].awareness == AWARENESS_UNAWARE;
        let target_full =
            self.monsters[monster_index].hp == self.monsters[monster_index].max_hp;
        let weapon_blessing_damage = weapon.blessing_extra_damage(
            monster_kind,
            target_asleep,
            target_full,
            self.hit_points * 2 < self.max_hp(),
        );
        let parts = self.weapon_damage_parts(Some(weapon), false);
        let roll = parts.dice.roll(&mut self.rng);
        let mut base_damage = parts.total_for(roll) + weapon_blessing_damage + ranged_skill;
        if self.class == CharacterClass::Ranger {
            base_damage += 2;
        }
        if self.class_path == Some(ClassPath::Hunter) {
            base_damage += 2;
        }
        base_damage += self.boon_bonus(BoonEffect::RangedDamage);
        base_damage += self.talent_bonus(PassiveKind::Might);
        if target_unaware {
            base_damage += 2;
        }
        if self.has_boon_effect(BoonEffect::TwilightPact) && target_asleep {
            base_damage += base_damage / 2;
        }
        let ranged_damage = profile.damage_after_range(base_damage, distance);
        let damage_type = weapon.damage_type();
        let type_multiplier = monster_kind.damage_multiplier(damage_type);
        let soak = if matches!(damage_type, DamageType::Slashing | DamageType::Piercing) {
            monster_kind.damage_soak()
        } else {
            0
        };
        let damage = if type_multiplier == 0 {
            0
        } else {
            ((ranged_damage * type_multiplier) - soak).max(1)
        };
        self.monsters[monster_index].hp -= damage;
        if damage > 0 {
            self.wake_monster(monster_index);
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let mut text = if dead {
            alloc::format!("You slay {} with your {}.", monster_ref, weapon.message_name())
        } else {
            alloc::format!(
                "You hit {} with your {}.",
                monster_ref,
                weapon.message_name()
            )
        };
        if band == RangeBand::Poor {
            text.push_str(" The shot is poorly ranged.");
        }
        if type_multiplier == 0 {
            text.push_str(&alloc::format!(
                " It is immune to {} damage!",
                damage_type.label()
            ));
        } else if type_multiplier == 2 {
            text.push_str(&alloc::format!(
                " It {} vulnerable to {} damage!",
                if dead { "was" } else { "is" },
                damage_type.label()
            ));
        }
        self.set_message(&text);
        self.record_debug(alloc::format!(
            "Player fired {} at {} at distance {} ({:?}, hit {:?}), rolled {} to hit plus {} magic = {} against AC {}; hit for {}d{} (rolled {}) + {} = {} base, {} after range, {} {} final; target hp {}.",
            weapon.name(),
            monster_name,
            distance,
            band,
            range_penalty,
            raw_roll,
            weapon.to_hit_bonus(),
            total_roll,
            monster_ac,
            parts.dice.count,
            parts.dice.sides,
            roll,
            parts.modifier_total(),
            base_damage,
            ranged_damage,
            damage,
            damage_type.label(),
            self.monsters[monster_index].hp.max(0)
        ));
        if dead {
            self.apply_weapon_kill_blessing(Some(weapon));
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            self.handle_monster_death(mx, my, monster_kind, monster_name);
        }
        let radius = self.noise_radius(5);
        self.alert_around((self.px, self.py), radius);
        true
    }

    pub(super) fn handle_monster_death(
        &mut self,
        mx: usize,
        my: usize,
        kind: MonsterKind,
        monster_name: &str,
    ) {
            self.record_recap(alloc::format!("Slew {}.", monster_name));
            self.spawn_corpse(mx, my, kind);
            self.record_kill_standing(kind, monster_name);
            self.break_conduct(CONDUCT_PACIFIST);
            if kind.is_undead() {
                self.shift_alignment(true);
                if matches!(self.god, God::Dawnmother | God::Amaterasu | God::Ra | God::Brigid) {
                    self.piety = (self.piety + 1).min(100);
                }
            } else if matches!(self.god, God::Duskfather | God::Shango | God::Odin) {
                self.piety = (self.piety + 1).min(100);
            }
            let named = NAMED_MONSTERS
                .iter()
                .any(|def| def.name == monster_name)
                || LEGENDS.iter().any(|def| def.name == monster_name);
            if named {
                self.gain_xp(10);
            }
            if self.class_path == Some(ClassPath::Berserker) && self.hit_points > 0 {
                let heal = 2 + (self.level / 5) as i32;
                let healed = self.heal_player(heal);
                if healed > 0 {
                    self.record_debug(alloc::format!(
                        "Berserker Bloodlust healed {} hit point(s) ({}/{}).",
                        healed,
                        self.hit_points,
                        self.max_hp()
                    ));
                }
            }
            if self.class_path == Some(ClassPath::Necromancer) && self.mana < self.max_mana() {
                self.mana += 1;
                self.record_debug(alloc::format!(
                    "Necromancer Soul Harvest restored 1 mana ({}/{}).",
                    self.mana,
                    self.max_mana()
                ));
            }
            if kind.is_goblinoid()
                && (self.rng.next_u32() % 100)
                    < (45 + self.charisma.max(0) / 2).min(70) as u32
            {
                let drop_kind = if self.rng.next_u32() % 2 == 0 {
                    ItemKind::GoblinSword
                } else {
                    ItemKind::GoblinArmor
                };
                let mut drop = roll_magic_bonus(drop_kind, self.depth, &mut self.rng);
                if monster_drop_is_identified(drop.kind) {
                    drop.bonus_known = true;
                }
                self.items.push(Item {
                    x: mx,
                    y: my,
                    kind: drop.kind,
                    amount: 0,
                    bonus: drop.bonus,
                    bonus_known: drop.bonus_known,
                    unique: drop.unique,
                    myth_id: drop.myth_id,
                    blessing: drop.blessing,
                });
                let mut msg = alloc::string::String::from("It drops ");
                msg.push_str(drop.kind.article());
                msg.push(' ');
                msg.push_str(&drop.name());
                msg.push('.');
                self.set_message(&msg);
                self.record_debug(alloc::format!("{} dropped {}.", capitalize(monster_name), drop.name()));
            }
            let drop_chance =
                (8 + self.depth * 2 + (self.charisma.max(0) / 2) as u32).min(50);
            if self.rng.next_u32() % 100 < drop_chance {
                let mut drop = random_magic_gear(self.depth, &mut self.rng);
                if monster_drop_is_identified(drop.kind) {
                    drop.bonus_known = true;
                }
                self.items.push(Item {
                    x: mx,
                    y: my,
                    kind: drop.kind,
                    amount: 0,
                    bonus: drop.bonus,
                    bonus_known: drop.bonus_known,
                    unique: drop.unique,
                    myth_id: drop.myth_id,
                    blessing: drop.blessing,
                });
                let mut msg = alloc::string::String::from("It drops ");
                msg.push_str(drop.kind.article());
                msg.push(' ');
                msg.push_str(&drop.name());
                msg.push('.');
                self.set_message(&msg);
                self.record_debug(alloc::format!("{} dropped {}.", capitalize(monster_name), drop.name()));
            }
            let unique_chance = unique_monster_chance_per_mille(self.depth, named);
            if unique_chance > 0
                && self.rng.next_u32() % UNIQUE_ROLL_SCALE < unique_chance
            {
                let mut mask = self.unique_mask;
                if let Some(unique) =
                    take_random_unique(self.depth, &mut self.rng, &mut mask)
                {
                    self.unique_mask = mask;
                    let name = unique.name();
                    self.items.push(Item {
                        x: mx,
                        y: my,
                        kind: unique.kind,
                        amount: 0,
                        bonus: unique.bonus,
                        bonus_known: monster_drop_is_identified(unique.kind),
                        unique: unique.unique,
                        myth_id: 0,
                        blessing: unique.blessing,
                    });
                    let mut msg = alloc::string::String::from("It drops ");
                    msg.push_str(&name);
                    msg.push('!');
                    self.set_message(&msg);
                    self.record_debug(alloc::format!(
                        "{} dropped the unique item {}.",
                        capitalize(monster_name),
                        name
                    ));
                }
            }
            let myth_chance = (2 + self.depth / 2).min(10);
            if self.depth >= 2 && self.rng.next_u32() % 100 < myth_chance {
                let mut mask = self.mythic_mask.clone();
                if let Some(myth) = take_random_myth(self.depth, &mut self.rng, &mut mask) {
                    self.mythic_mask = mask;
                    let name = myth.name();
                    self.items.push(Item {
                        x: mx,
                        y: my,
                        kind: myth.kind,
                        amount: 0,
                        bonus: myth.bonus,
                        bonus_known: monster_drop_is_identified(myth.kind),
                        unique: 0,
                        myth_id: myth.myth_id,
                        blessing: myth.blessing,
                    });
                    let msg = alloc::format!("It drops {}!", name);
                    self.set_message(&msg);
                    self.record_debug(alloc::format!(
                        "{} dropped the legendary object {}.",
                        capitalize(monster_name),
                        name
                    ));
                }
            }
            if kind.is_goblinoid() && self.rng.next_u32() % 100 < 45 {
                let food = random_meal_kind(&mut self.rng);
                let label = alloc::format!("{} {}", food.article(), food.name());
                self.items.push(Item {
                    x: mx,
                    y: my,
                    kind: food,
                    amount: 0,
                    bonus: 0, bonus_known: false,
                    unique: 0,
                    myth_id: 0,
                    blessing: Blessing::Uncursed,
                });
                self.set_message(&alloc::format!("It drops {}.", label));
                self.record_debug(alloc::format!(
                    "{} dropped {}.",
                    capitalize(monster_name),
                    label
                ));
            }
            // Normal monsters yield raw meat through their corpse and
            // butchering; only explicit exceptions drop it directly.
            if let Some(food) = kind.direct_meat_drop() {
                if self.rng.next_u32() % 100 < 25 {
                    let label = alloc::format!("{} {}", food.article(), food.name());
                    self.items.push(Item {
                        blessing: Blessing::Uncursed,
                        x: mx,
                        y: my,
                        kind: food,
                        amount: 0,
                        bonus: 0, bonus_known: false,
                        unique: 0,
                        myth_id: 0,
                    });
                    self.set_message(&alloc::format!("It drops {}.", label));
                    self.record_debug(alloc::format!(
                        "{} dropped {}.",
                        capitalize(monster_name),
                        label
                    ));
                }
            }
            let scroll_chance = (1 + self.depth / 3).min(4);
            if self.rng.next_u32() % 100 < scroll_chance {
                let kind =
                    monster_scroll_kind_for_roll(self.rng.next_u32() % 100);
                let label = self.scroll_display_name(kind, self.is_scroll_identified(kind));
                self.items.push(Item {
                    x: mx,
                    y: my,
                    kind,
                    amount: 0,
                    bonus: 0, bonus_known: false,
                    unique: 0,
                    myth_id: 0,
                    blessing: Blessing::Uncursed,
                });
                self.set_message(&alloc::format!("It drops a {}.", label));
                self.record_debug(alloc::format!(
                    "{} dropped {}.",
                    capitalize(monster_name),
                    label
                ));
            }
            self.complete_plot_opponent_if_needed(monster_name);
    }
}
