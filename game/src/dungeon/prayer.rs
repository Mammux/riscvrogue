//! Gods, prayer, and divine help.

use super::*;

pub(super) const PRAY_COOLDOWN_BASE: i32 = 500;
pub(super) const PRAY_COOLDOWN_JITTER: i32 = 150;
pub(super) const PRAY_EARLY_PENALTY_TURNS: u16 = 100;
pub(super) const PRAY_PROBLEM_HELP_CHANCE: u32 = 30;
pub(super) const PRAYER_WEAPON_BLESSING_CHANCE: u32 = 2;
pub(super) const WEAPON_BLESSING_CHANCE: u32 = 1;
pub(super) const GOD_STANDING_START: i32 = 0;
pub(super) const PRAY_EARLY_STANDING_PENALTY: i32 = 5;
pub(super) const CANNIBALISM_STANDING_PENALTY: i32 = 10;
pub(super) const CANNIBALISM_PIETY_PENALTY: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GodRelation {
    Enemy,
    Neutral,
    Friend,
    Family,
}

impl GodRelation {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Enemy => "enemy",
            Self::Neutral => "neutral",
            Self::Friend => "friend",
            Self::Family => "family",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum God {
    Dawnmother = 0,
    Duskfather = 1,
    Zeus = 2,
    Odin = 3,
    Ra = 4,
    Ishtar = 5,
    Hanuman = 6,
    Amaterasu = 7,
    Quetzalcoatl = 8,
    Shango = 9,
    Brigid = 10,
    Maui = 11,
}

impl God {
    pub(crate) const ALL: [Self; 12] = [
        Self::Dawnmother,
        Self::Duskfather,
        Self::Zeus,
        Self::Odin,
        Self::Ra,
        Self::Ishtar,
        Self::Hanuman,
        Self::Amaterasu,
        Self::Quetzalcoatl,
        Self::Shango,
        Self::Brigid,
        Self::Maui,
    ];

    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Dawnmother),
            1 => Some(Self::Duskfather),
            2 => Some(Self::Zeus),
            3 => Some(Self::Odin),
            4 => Some(Self::Ra),
            5 => Some(Self::Ishtar),
            6 => Some(Self::Hanuman),
            7 => Some(Self::Amaterasu),
            8 => Some(Self::Quetzalcoatl),
            9 => Some(Self::Shango),
            10 => Some(Self::Brigid),
            11 => Some(Self::Maui),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Dawnmother => "Dawnmother",
            Self::Duskfather => "Duskfather",
            Self::Zeus => "Zeus",
            Self::Odin => "Odin",
            Self::Ra => "Ra",
            Self::Ishtar => "Ishtar",
            Self::Hanuman => "Hanuman",
            Self::Amaterasu => "Amaterasu",
            Self::Quetzalcoatl => "Quetzalcoatl",
            Self::Shango => "Shango",
            Self::Brigid => "Brigid",
            Self::Maui => "Maui",
        }
    }

    pub(super) fn prayer_help(self) -> &'static str {
        match self {
            Self::Dawnmother => "heals half max HP, cures ailments, grants Bless",
            Self::Duskfather => "grants Shield and Bless for 6 turns",
            Self::Zeus => "calls lightning down on nearby foes",
            Self::Odin => "restores mana, grants Light and Bless",
            Self::Ra => "heals 30% HP, cures ailments, grants Light",
            Self::Ishtar => "dazes nearby foes and grants Bless",
            Self::Hanuman => "grants Bless 10 turns and Shield 6",
            Self::Amaterasu => "heals 25% HP, grants Light and Bless",
            Self::Quetzalcoatl => "cures ailments, restores 25% HP and mana",
            Self::Shango => "strikes nearby foes with thunder, grants Bless",
            Self::Brigid => "heals 30% HP, cures ailments, sates hunger",
            Self::Maui => "heals 20% HP, sates hunger, grants Bless",
        }
    }

    /// Notable ties between patron gods. All unlisted pairs are neutral.
    pub(crate) fn relationships(self) -> &'static [(GodRelation, God)] {
        match self {
            Self::Dawnmother => &[(GodRelation::Enemy, Self::Duskfather)],
            Self::Duskfather => &[(GodRelation::Enemy, Self::Dawnmother)],
            Self::Zeus => &[(GodRelation::Enemy, Self::Shango)],
            Self::Shango => &[(GodRelation::Enemy, Self::Zeus)],
            Self::Odin => &[(GodRelation::Friend, Self::Brigid)],
            Self::Brigid => &[(GodRelation::Friend, Self::Odin)],
            Self::Hanuman => &[(GodRelation::Friend, Self::Maui)],
            Self::Maui => &[(GodRelation::Friend, Self::Hanuman)],
            Self::Ishtar => &[(GodRelation::Friend, Self::Quetzalcoatl)],
            Self::Quetzalcoatl => &[(GodRelation::Friend, Self::Ishtar)],
            Self::Ra => &[(GodRelation::Family, Self::Amaterasu)],
            Self::Amaterasu => &[(GodRelation::Family, Self::Ra)],
        }
    }

    pub(crate) fn relation_to(self, other: Self) -> GodRelation {
        if self == other {
            return GodRelation::Neutral;
        }
        self.relationships()
            .iter()
            .find(|(_, god)| *god == other)
            .map(|(relation, _)| *relation)
            .unwrap_or(GodRelation::Neutral)
    }

    pub(crate) fn relation_summary(self) -> alloc::string::String {
        let mut text = alloc::string::String::new();
        for (relation, god) in self.relationships() {
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(relation.label());
            text.push(' ');
            text.push_str(god.label());
        }
        if text.is_empty() {
            text.push_str("none");
        }
        text
    }

    pub(crate) fn favored_alignment(self) -> Option<Alignment> {
        match self {
            Self::Dawnmother | Self::Amaterasu | Self::Ra | Self::Brigid => {
                Some(Alignment::Lawful)
            }
            Self::Duskfather | Self::Odin | Self::Shango | Self::Ishtar => {
                Some(Alignment::Chaotic)
            }
            _ => None,
        }
    }

    /// The human-mythology gods consider eating humanoid flesh cannibalism.
    /// The Dawnmother and Duskfather, being older primal powers, are unmoved.
    pub(crate) fn abhors_cannibalism(self) -> bool {
        !matches!(self, Self::Dawnmother | Self::Duskfather)
    }

    pub(crate) fn weapon_blessing_help(self) -> &'static str {
        match self {
            Self::Dawnmother => "+2 damage against undead",
            Self::Duskfather => "+2 damage against sleeping foes",
            Self::Zeus => "+1 to hit",
            Self::Odin => "+3 damage on critical hits",
            Self::Ra => "sheds light radius +2",
            Self::Ishtar => "+2 damage against uninjured foes",
            Self::Hanuman => "+2 damage against ogres and trolls",
            Self::Amaterasu => "+1 AC while wielded",
            Self::Quetzalcoatl => "kills restore 1 mana",
            Self::Shango => "critical hits stun for 1 turn",
            Self::Brigid => "kills restore 2 HP",
            Self::Maui => "+2 damage while below half HP",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PrayerProblem {
    Hunger,
    Poison,
    Disease,
    LowHealth,
}

impl DungeonState {
    /// Apply the patron's reaction to eating humanoid meat, returning a
    /// sentence to append to the eating message when the god is angered.
    pub(super) fn punish_cannibalism(&mut self, kind: ItemKind) -> Option<alloc::string::String> {
        if !matches!(kind, ItemKind::MeatHumanoid | ItemKind::CookedHumanoid)
            || !self.god.abhors_cannibalism()
        {
            return None;
        }
        let before = self.god_standing;
        self.god_standing = (self.god_standing - CANNIBALISM_STANDING_PENALTY).clamp(-100, 100);
        self.piety = (self.piety - CANNIBALISM_PIETY_PENALTY).max(0);
        self.record_debug(alloc::format!(
            "Ate humanoid meat; {} is angry, standing {} -> {}, piety {}.",
            self.god.label(),
            before,
            self.god_standing,
            self.piety
        ));
        Some(alloc::format!(
            " {} is angry with you for eating human flesh; your standing falls to {}.",
            self.god.label(),
            self.god_standing
        ))
    }

    pub(super) fn biggest_prayer_problem(&self) -> Option<PrayerProblem> {
        let mut best: Option<(i32, PrayerProblem)> = None;
        let mut consider = |score: i32, problem: PrayerProblem| {
            if score > 0 && best.map(|(best_score, _)| score > best_score).unwrap_or(true) {
                best = Some((score, problem));
            }
        };
        let hunger_score = match self.hunger_stage() {
            HungerStage::Starving => 90,
            HungerStage::VeryHungry => 70,
            HungerStage::Hungry => 40,
            HungerStage::Normal | HungerStage::WellFed => 0,
        };
        consider(hunger_score, PrayerProblem::Hunger);
        if self.poisoned_turns > 0 {
            consider(45 + self.poisoned_turns.min(30) as i32, PrayerProblem::Poison);
        }
        if self.diseased {
            consider(60, PrayerProblem::Disease);
        }
        let max_hp = self.max_hp().max(1);
        let missing = (max_hp - self.hit_points.clamp(0, max_hp)).max(0);
        if missing > 0 {
            consider(missing * 100 / max_hp, PrayerProblem::LowHealth);
        }
        best.map(|(_, problem)| problem)
    }

    fn apply_prayer_problem_help(&mut self, problem: PrayerProblem) -> bool {
        let god = self.god.label();
        match problem {
            PrayerProblem::Hunger => {
                if self.satiety >= MAX_SATIETY {
                    return false;
                }
                self.satiety = MAX_SATIETY;
                self.set_message(&alloc::format!(
                    "Moved by your need, {} grants you a sustaining boon.",
                    god
                ));
            }
            PrayerProblem::Poison => {
                if self.poisoned_turns == 0 {
                    return false;
                }
                self.poisoned_turns = 0;
                self.set_message(&alloc::format!(
                    "Moved by your need, {} purges the poison from your veins.",
                    god
                ));
            }
            PrayerProblem::Disease => {
                if !self.diseased {
                    return false;
                }
                self.diseased = false;
                self.hit_points = self.hit_points.min(self.max_hp());
                self.set_message(&alloc::format!(
                    "Moved by your need, {} cleanses your disease.",
                    god
                ));
            }
            PrayerProblem::LowHealth => {
                let max_hp = self.max_hp();
                if self.hit_points >= max_hp {
                    return false;
                }
                self.hit_points = max_hp;
                self.set_message(&alloc::format!(
                    "Moved by your need, {} mends your wounds completely.",
                    god
                ));
            }
        }
        true
    }

    fn prayer_heal(&mut self, percent: i32, minimum: i32) -> i32 {
        let max_hp = self.max_hp();
        let amount = ((max_hp * percent) / 100).max(minimum);
        self.heal_player(amount)
    }

    fn prayer_cure_ailments(&mut self) -> bool {
        let cured = self.poisoned_turns > 0 || self.diseased;
        self.poisoned_turns = 0;
        self.diseased = false;
        cured
    }

    fn prayer_visible_hostiles_within(&self, radius: i32) -> Vec<usize> {
        let px = self.px as i32;
        let py = self.py as i32;
        self.monsters
            .iter()
            .enumerate()
            .filter(|(_, monster)| {
                monster.is_alive()
                    && !monster.friendly
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs())
                        <= radius
                    && self.has_line_of_sight(px, py, monster.x as i32, monster.y as i32)
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn prayer_lightning(&mut self, radius: i32, raw: i32, stun_turns: u8) -> (usize, i32) {
        let targets = self.prayer_visible_hostiles_within(radius);
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut struck = 0usize;
        let mut total_damage = 0i32;
        for monster_index in targets {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, _, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Lightning, raw);
            if !dead && stun_turns > 0 {
                self.monsters[monster_index].sleep_turns =
                    self.monsters[monster_index].sleep_turns.max(stun_turns);
            }
            total_damage += damage;
            struck += 1;
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
        (struck, total_damage)
    }

    fn prayer_daze(&mut self, radius: i32, turns: u8) -> usize {
        let targets = self.prayer_visible_hostiles_within(radius);
        let affected = targets.len();
        for monster_index in targets {
            self.monsters[monster_index].sleep_turns =
                self.monsters[monster_index].sleep_turns.max(turns);
        }
        affected
    }

    fn prayer_bless_wielded_weapon(&mut self) -> bool {
        let candidates: Vec<usize> = ALL_SLOTS
            .iter()
            .map(|slot| slot.index())
            .filter(|&slot| {
                self.equipment[slot]
                    .map(|gear| {
                        gear.kind.is_weapon()
                            && !gear.kind.is_ranged_weapon()
                            && !gear.is_named()
                            && gear.blessing == Blessing::Uncursed
                    })
                    .unwrap_or(false)
            })
            .collect();
        if candidates.is_empty() {
            return false;
        }
        if self.rng.next_u32() % 100 >= PRAYER_WEAPON_BLESSING_CHANCE {
            return false;
        }
        let slot = candidates[(self.rng.next_u32() as usize) % candidates.len()];
        let god = self.god;
        let old_name = self.equipment[slot].unwrap().name();
        self.equipment[slot].as_mut().unwrap().blessing = Blessing::Blessed(god);
        self.equipment[slot].as_mut().unwrap().bonus_known = true;
        let short_name = self.equipment[slot].unwrap().message_name();
        self.set_message(&alloc::format!(
            "Your devotion is rewarded: {} is blessed by {}!",
            short_name,
            god.label()
        ));
        self.record_debug(alloc::format!(
            "Prayer to {} blessed the wielded {}.",
            god.label(),
            old_name
        ));
        true
    }

    pub(super) fn roll_pray_cooldown(&mut self) -> u16 {
        let span = (PRAY_COOLDOWN_JITTER * 2 + 1) as u32;
        let jitter = (self.rng.next_u32() % span) as i32 - PRAY_COOLDOWN_JITTER;
        let wisdom_reduction = self.wisdom.max(0) / 2;
        let base = (PRAY_COOLDOWN_BASE + jitter - wisdom_reduction)
            .clamp(200, u16::MAX as i32);
        let reduction = self
            .boon_bonus(BoonEffect::PrayerCooldownPercent)
            .clamp(0, 90) as i32;
        (base * (100 - reduction) / 100).clamp(100, u16::MAX as i32) as u16
    }

    pub(super) fn pray(&mut self) -> bool {
        self.break_conduct(CONDUCT_ATHEIST);
        if self.pray_cooldown > 0 {
            let remaining = self.pray_cooldown;
            self.pray_cooldown = self
                .pray_cooldown
                .saturating_add(PRAY_EARLY_PENALTY_TURNS);
            self.piety = (self.piety - 3).max(0);
            let standing_before = self.god_standing;
            self.god_standing = self
                .god_standing
                .saturating_sub(PRAY_EARLY_STANDING_PENALTY);
            let msg = alloc::format!(
                "{} is silent for now ({} turns remaining). Your impatience adds {} turns of penance ({} remaining). Your standing with {} falls to {}.",
                self.god.label(),
                remaining,
                PRAY_EARLY_PENALTY_TURNS,
                self.pray_cooldown,
                self.god.label(),
                self.god_standing
            );
            self.replace_message(&msg);
            self.record_debug(alloc::format!(
                "Prayed too early; cooldown extended from {} to {} turns and standing fell from {} to {}.",
                remaining,
                self.pray_cooldown,
                standing_before,
                self.god_standing
            ));
            return false;
        }
        let god = self.god;
        match god.favored_alignment() {
            Some(Alignment::Lawful) => self.shift_alignment(true),
            Some(Alignment::Chaotic) => self.shift_alignment(false),
            _ => {}
        }
        self.piety = (self.piety + 5).min(100);
        if god.favored_alignment() == Some(self.alignment) {
            self.piety = (self.piety + 2).min(100);
        }
        let bless_before = self.bless_turns;
        let shield_before = self.shield_turns;
        match god {
            God::Dawnmother => {
                let mut heal = (self.max_hp() / 2).max(12);
                if self.piety >= 50 {
                    heal += self.piety / 10;
                }
                let restored = self.heal_player(heal);
                let cured = self.poisoned_turns > 0 || self.diseased;
                self.poisoned_turns = 0;
                self.diseased = false;
                self.bless_turns = self.bless_turns.max(5);
                let sanity_gain = 10 + self.piety.max(0) / 10;
                self.change_sanity(sanity_gain, "Dawnmother's comfort");
                let mut msg = if restored > 0 {
                    alloc::format!(
                        "The Dawnmother answers your prayer, restoring {} hit points.",
                        restored
                    )
                } else {
                    alloc::string::String::from("The Dawnmother answers your prayer.")
                };
                if cured {
                    msg.push_str(" Your ailments fade.");
                }
                msg.push_str(" You feel blessed.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Dawnmother restored {} HP, cured ailments: {}, and granted Bless for 5 turns.",
                    restored,
                    cured
                ));
            }
            God::Duskfather => {
                let mut duration = 6u8;
                if self.piety >= 50 {
                    duration = duration.saturating_add(((self.piety - 25) / 25) as u8);
                }
                self.shield_turns = self.shield_turns.max(duration);
                self.bless_turns = self.bless_turns.max(duration);
                self.set_message(
                    "The Duskfather answers your prayer, shrouding you in shadow and guiding your strikes.",
                );
                self.record_debug(alloc::string::String::from(
                    "Prayer to Duskfather granted Shield and Bless for 6 turns.",
                ));
            }
            God::Zeus => {
                let roll = Dice::new(2, 8).roll(&mut self.rng);
                let level = self.level.max(1).min(i32::MAX as u32) as i32;
                let raw = roll + level;
                let (struck, damage) = self.prayer_lightning(5, raw, 0);
                let msg = if struck == 0 {
                    alloc::string::String::from(
                        "Zeus answers your prayer, but no foes stand in the storm.",
                    )
                } else {
                    alloc::format!(
                        "Zeus answers your prayer, smiting {} foe(s) for {} lightning damage.",
                        struck,
                        damage
                    )
                };
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Zeus struck {} foe(s) for {} lightning damage (2d8 rolled {} + level {} = {} raw).",
                    struck,
                    damage,
                    roll,
                    level,
                    raw
                ));
            }
            God::Odin => {
                self.mana = self.max_mana();
                self.light_spell_turns = self.light_spell_turns.max(20);
                self.bless_turns = self.bless_turns.max(6);
                self.set_message(
                    "Odin answers your prayer, filling your mind with runes and sharpening your strikes.",
                );
                self.record_debug(alloc::string::String::from(
                    "Prayer to Odin restored mana, granted Light for 20 turns, and granted Bless for 6 turns.",
                ));
            }
            God::Ra => {
                let restored = self.prayer_heal(30, 8);
                let cured = self.prayer_cure_ailments();
                self.light_spell_turns = self.light_spell_turns.max(20);
                let mut msg = if restored > 0 {
                    alloc::format!(
                        "Ra answers your prayer, restoring {} hit points in the sunlight.",
                        restored
                    )
                } else {
                    alloc::string::String::from("Ra answers your prayer, bathing you in sunlight.")
                };
                if cured {
                    msg.push_str(" Your ailments fade.");
                }
                msg.push_str(" A bright light surrounds you.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Ra restored {} HP, cured ailments: {}, and granted Light for 20 turns.",
                    restored,
                    cured
                ));
            }
            God::Ishtar => {
                let dazed = self.prayer_daze(4, 2);
                self.bless_turns = self.bless_turns.max(5);
                let msg = if dazed > 0 {
                    alloc::format!(
                        "Ishtar answers your prayer, dazing {} nearby foe(s) and blessing you.",
                        dazed
                    )
                } else {
                    alloc::string::String::from(
                        "Ishtar answers your prayer, blessing you with allure and resolve.",
                    )
                };
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Ishtar dazed {} foe(s) for 2 turns and granted Bless for 5 turns.",
                    dazed
                ));
            }
            God::Hanuman => {
                self.bless_turns = self.bless_turns.max(10);
                self.shield_turns = self.shield_turns.max(6);
                self.set_message(
                    "Hanuman answers your prayer, filling you with courage and guarding you from harm.",
                );
                self.record_debug(alloc::string::String::from(
                    "Prayer to Hanuman granted Bless for 10 turns and Shield for 6 turns.",
                ));
            }
            God::Amaterasu => {
                let restored = self.prayer_heal(25, 8);
                self.light_spell_turns = self.light_spell_turns.max(30);
                self.bless_turns = self.bless_turns.max(6);
                let msg = if restored > 0 {
                    alloc::format!(
                        "Amaterasu answers your prayer, dawn light restoring {} hit points.",
                        restored
                    )
                } else {
                    alloc::string::String::from(
                        "Amaterasu answers your prayer, bathing you in dawn light.",
                    )
                };
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Amaterasu restored {} HP, granted Light for 30 turns, and granted Bless for 6 turns.",
                    restored
                ));
            }
            God::Quetzalcoatl => {
                let restored = self.prayer_heal(25, 8);
                let cured = self.prayer_cure_ailments();
                let max_mana = self.max_mana();
                let mana_before = self.mana;
                self.mana = max_mana;
                let mana_restored = self.mana - mana_before;
                let mut msg = if restored > 0 {
                    alloc::format!(
                        "Quetzalcoatl answers your prayer, restoring {} hit points.",
                        restored
                    )
                } else {
                    alloc::string::String::from("Quetzalcoatl answers your prayer.")
                };
                if cured {
                    msg.push_str(" Your ailments fade.");
                }
                if mana_restored > 0 {
                    msg.push_str(&alloc::format!(
                        " {} mana returns to you.",
                        mana_restored
                    ));
                }
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Quetzalcoatl restored {} HP, cured ailments: {}, and restored {} mana.",
                    restored,
                    cured,
                    mana_restored
                ));
            }
            God::Shango => {
                let roll = Dice::new(2, 6).roll(&mut self.rng);
                let level = self.level.max(1).min(i32::MAX as u32) as i32;
                let raw = roll + level / 2;
                let (struck, damage) = self.prayer_lightning(3, raw, 1);
                self.bless_turns = self.bless_turns.max(5);
                let msg = if struck == 0 {
                    alloc::string::String::from(
                        "Shango answers your prayer, thunder rolling in the distance as you feel blessed.",
                    )
                } else {
                    alloc::format!(
                        "Shango answers your prayer, smiting {} foe(s) with thunder for {} lightning damage and blessing you.",
                        struck,
                        damage
                    )
                };
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Shango struck {} foe(s) for {} lightning damage (2d6 rolled {} + level/2 {} = {} raw), stunned survivors, and granted Bless for 5 turns.",
                    struck,
                    damage,
                    roll,
                    level / 2,
                    raw
                ));
            }
            God::Brigid => {
                let restored = self.prayer_heal(30, 10);
                let cured = self.prayer_cure_ailments();
                self.satiety = MAX_SATIETY;
                let mut msg = if restored > 0 {
                    alloc::format!(
                        "Brigid answers your prayer, hearth-fire restoring {} hit points.",
                        restored
                    )
                } else {
                    alloc::string::String::from(
                        "Brigid answers your prayer, kindling the warmth of the hearth.",
                    )
                };
                if cured {
                    msg.push_str(" Your ailments fade.");
                }
                msg.push_str(" You feel fully sated.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Brigid restored {} HP, cured ailments: {}, and sated hunger.",
                    restored,
                    cured
                ));
            }
            God::Maui => {
                let restored = self.prayer_heal(20, 8);
                self.satiety = MAX_SATIETY;
                self.bless_turns = self.bless_turns.max(6);
                let mut msg = if restored > 0 {
                    alloc::format!(
                        "Maui answers your prayer, restoring {} hit points with island bounty.",
                        restored
                    )
                } else {
                    alloc::string::String::from(
                        "Maui answers your prayer, sharing the bounty of the islands.",
                    )
                };
                msg.push_str(" You feel sated and blessed.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Prayer to Maui restored {} HP, sated hunger, and granted Bless for 6 turns.",
                    restored
                ));
            }
        }
        if self.bless_turns > bless_before {
            let bonus = self.boon_bonus(BoonEffect::PrayerBlessTurns).max(0) as u8;
            self.bless_turns = self.bless_turns.saturating_add(bonus);
        }
        if self.shield_turns > shield_before {
            let bonus = self.boon_bonus(BoonEffect::PrayerShieldTurns).max(0) as u8;
            self.shield_turns = self.shield_turns.saturating_add(bonus);
        }
        if let Some(problem) = self.biggest_prayer_problem() {
            if self.rng.next_u32() % 100 < PRAY_PROBLEM_HELP_CHANCE {
                if self.apply_prayer_problem_help(problem) {
                    self.record_debug(alloc::format!(
                        "{} also chose to help with your {}.",
                        self.god.label(),
                        match problem {
                            PrayerProblem::Hunger => "hunger",
                            PrayerProblem::Poison => "poison",
                            PrayerProblem::Disease => "disease",
                            PrayerProblem::LowHealth => "low health",
                        }
                    ));
                }
            }
        }
        self.pray_cooldown = self.roll_pray_cooldown();
        self.record_recap(alloc::format!("Prayed to {}.", self.god.label()));
        self.shift_reputation_from_prayer();
        let _ = self.prayer_bless_wielded_weapon();
        self.offer_boon_draft();
        true
    }
}
