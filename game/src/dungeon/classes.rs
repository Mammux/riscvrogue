//! Character classes, class paths, and starting statistics.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum CharacterClass {
    Warrior = 0,
    Rogue = 1,
    Paladin = 2,
    Wizard = 3,
    Cleric = 4,
    Ranger = 5,
    Bard = 6,
    Druid = 7,
}

impl CharacterClass {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Warrior),
            1 => Some(Self::Rogue),
            2 => Some(Self::Paladin),
            3 => Some(Self::Wizard),
            4 => Some(Self::Cleric),
            5 => Some(Self::Ranger),
            6 => Some(Self::Bard),
            7 => Some(Self::Druid),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Warrior => "Warrior",
            Self::Rogue => "Rogue",
            Self::Paladin => "Paladin",
            Self::Wizard => "Wizard",
            Self::Cleric => "Cleric",
            Self::Ranger => "Ranger",
            Self::Bard => "Bard",
            Self::Druid => "Druid",
        }
    }

    pub(super) fn short_label(self) -> &'static str {
        match self {
            Self::Warrior => "WAR",
            Self::Rogue => "ROG",
            Self::Paladin => "PAL",
            Self::Wizard => "WIZ",
            Self::Cleric => "CLR",
            Self::Ranger => "RNG",
            Self::Bard => "BRD",
            Self::Druid => "DRU",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ClassPath {
    Berserker = 1,
    Bulwark = 2,
    Assassin = 3,
    Shadowdancer = 4,
    Crusader = 5,
    Warden = 6,
    Arcanist = 7,
    Necromancer = 8,
    Bishop = 9,
    Exorcist = 10,
    Hunter = 11,
    Beastmaster = 12,
    Minstrel = 13,
    Swordsinger = 14,
    Shapeshifter = 15,
    GroveWarden = 16,
}

impl ClassPath {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Berserker),
            2 => Some(Self::Bulwark),
            3 => Some(Self::Assassin),
            4 => Some(Self::Shadowdancer),
            5 => Some(Self::Crusader),
            6 => Some(Self::Warden),
            7 => Some(Self::Arcanist),
            8 => Some(Self::Necromancer),
            9 => Some(Self::Bishop),
            10 => Some(Self::Exorcist),
            11 => Some(Self::Hunter),
            12 => Some(Self::Beastmaster),
            13 => Some(Self::Minstrel),
            14 => Some(Self::Swordsinger),
            15 => Some(Self::Shapeshifter),
            16 => Some(Self::GroveWarden),
            _ => None,
        }
    }

    pub(crate) fn for_class(class: CharacterClass) -> [Self; 2] {
        match class {
            CharacterClass::Warrior => [Self::Berserker, Self::Bulwark],
            CharacterClass::Rogue => [Self::Assassin, Self::Shadowdancer],
            CharacterClass::Paladin => [Self::Crusader, Self::Warden],
            CharacterClass::Wizard => [Self::Arcanist, Self::Necromancer],
            CharacterClass::Cleric => [Self::Bishop, Self::Exorcist],
            CharacterClass::Ranger => [Self::Hunter, Self::Beastmaster],
            CharacterClass::Bard => [Self::Minstrel, Self::Swordsinger],
            CharacterClass::Druid => [Self::Shapeshifter, Self::GroveWarden],
        }
    }

    pub(crate) fn class(self) -> CharacterClass {
        match self {
            Self::Berserker | Self::Bulwark => CharacterClass::Warrior,
            Self::Assassin | Self::Shadowdancer => CharacterClass::Rogue,
            Self::Crusader | Self::Warden => CharacterClass::Paladin,
            Self::Arcanist | Self::Necromancer => CharacterClass::Wizard,
            Self::Bishop | Self::Exorcist => CharacterClass::Cleric,
            Self::Hunter | Self::Beastmaster => CharacterClass::Ranger,
            Self::Minstrel | Self::Swordsinger => CharacterClass::Bard,
            Self::Shapeshifter | Self::GroveWarden => CharacterClass::Druid,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Berserker => "Berserker",
            Self::Bulwark => "Bulwark",
            Self::Assassin => "Assassin",
            Self::Shadowdancer => "Shadowdancer",
            Self::Crusader => "Crusader",
            Self::Warden => "Warden",
            Self::Arcanist => "Arcanist",
            Self::Necromancer => "Necromancer",
            Self::Bishop => "Bishop",
            Self::Exorcist => "Exorcist",
            Self::Hunter => "Hunter",
            Self::Beastmaster => "Beastmaster",
            Self::Minstrel => "Minstrel",
            Self::Swordsinger => "Swordsinger",
            Self::Shapeshifter => "Shapeshifter",
            Self::GroveWarden => "Grove Warden",
        }
    }

    pub(crate) fn short_label(self) -> &'static str {
        match self {
            Self::Berserker => "BER",
            Self::Bulwark => "BUL",
            Self::Assassin => "ASN",
            Self::Shadowdancer => "SHD",
            Self::Crusader => "CRU",
            Self::Warden => "WRD",
            Self::Arcanist => "ARC",
            Self::Necromancer => "NEC",
            Self::Bishop => "BIS",
            Self::Exorcist => "EXO",
            Self::Hunter => "HUN",
            Self::Beastmaster => "BST",
            Self::Minstrel => "MIN",
            Self::Swordsinger => "SWG",
            Self::Shapeshifter => "SHP",
            Self::GroveWarden => "GRW",
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Berserker => "Bloodlust, reckless fury, and Rage.",
            Self::Bulwark => "Shield mastery, damage reduction, and Shield Bash.",
            Self::Assassin => "Upgraded Sneak Attack, venom, Shadow Strike, Venom Cloud.",
            Self::Shadowdancer => "Evasion, Smoke Bomb, and Mirror Image.",
            Self::Crusader => "Stronger Smite, Cleaving Smite, and Consecrate.",
            Self::Warden => "Greater wards, stronger Heal, Aegis, and Sanctuary.",
            Self::Arcanist => "Fireball, Chain Lightning, Greater Shield, Haste.",
            Self::Necromancer => "Soul Harvest, Curse, Bone Armor, Animate Dead.",
            Self::Bishop => "Merciful Heal, aura, Mass Heal, Sanctuary.",
            Self::Exorcist => "Bane of the Dead, Holy Fire, and Banish.",
            Self::Hunter => "Keen Eye, Hunter's Mark, and Aimed Shot.",
            Self::Beastmaster => "Pack Tactics, Call Companion, and Mend Beast.",
            Self::Minstrel => "Inspiring Tune, Soothing Song, and Lullaby.",
            Self::Swordsinger => "Finesse Flourish, Blade Flourish, Sonic Slash.",
            Self::Shapeshifter => "Wild Shape and Rend.",
            Self::GroveWarden => "Nature's Ward, Barkskin, and Call Lightning.",
        }
    }
}

impl DungeonState {
    pub(super) fn has_path(&self, path: ClassPath) -> bool {
        self.class_path == Some(path)
    }

    pub(super) fn max_hp(&self) -> i32 {
        let con = self.constitution.max(0) - if self.diseased { 2 } else { 0 };
        (4 + con.max(0) * 2
            + (self.level.saturating_sub(1) as i32) * 4
            + (self.depth as i32 - 1) * 4
            + self.boon_bonus(BoonEffect::MaxHpPerLevel) * self.level as i32
            + self.talent_bonus(PassiveKind::Toughness) * 4)
            .max(1)
    }

    pub(super) fn heal_player(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let percent = 100 + self.boon_bonus(BoonEffect::HealingPercent).max(0);
        let adjusted = (amount * percent / 100).max(1);
        let before = self.hit_points;
        self.hit_points = (self.hit_points + adjusted).min(self.max_hp());
        let healed = self.hit_points - before;
        if healed > 0 {
            self.record_recap(alloc::format!(
                "Recovered {} HP ({}/{}).",
                healed,
                self.hit_points,
                self.max_hp()
            ));
        }
        healed
    }

    pub(crate) fn max_mana(&self) -> i32 {
        let base = match self.class {
            CharacterClass::Wizard => {
                self.intelligence.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4
                    + self.skill_rank(Skill::Arcana) * 2
                    + self.talent_bonus(PassiveKind::Focus) * 2
            }
            CharacterClass::Paladin => {
                self.wisdom.max(0)
                    + (self.level.saturating_sub(1) as i32) * 2
                    + (self.depth as i32 - 1) * 2
                    + self.skill_rank(Skill::Arcana) * 2
                    + self.talent_bonus(PassiveKind::Focus) * 2
            }
            CharacterClass::Cleric | CharacterClass::Druid => {
                self.wisdom.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4
                    + self.skill_rank(Skill::Arcana) * 2
                    + self.talent_bonus(PassiveKind::Focus) * 2
            }
            CharacterClass::Bard => {
                self.charisma.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4
                    + self.skill_rank(Skill::Arcana) * 2
                    + self.talent_bonus(PassiveKind::Focus) * 2
            }
            _ => return 0,
        };
        (base.max(0) * self.sanity_mana_percent()) / 100
    }

    pub(super) fn mana_regeneration_period(&self) -> u8 {
        match self.class {
            CharacterClass::Wizard => {
                (60 / self.intelligence.max(1)).clamp(2, 15) as u8
            }
            CharacterClass::Cleric | CharacterClass::Druid => {
                (60 / self.wisdom.max(1)).clamp(2, 15) as u8
            }
            CharacterClass::Bard => {
                (60 / self.charisma.max(1)).clamp(2, 15) as u8
            }
            CharacterClass::Paladin => {
                (90 / self.wisdom.max(1)).clamp(3, 20) as u8
            }
            _ => 0,
        }
    }

    pub(super) fn regeneration_period(&self) -> u8 {
        if self.poisoned_turns > 0 || self.diseased {
            return 0;
        }
        let con = self.constitution.max(1);
        let base = (50 / con).clamp(1, 20) as i32;
        let bonus = self.boon_bonus(BoonEffect::RegenPercent).max(0);
        let adjusted = base * 100 / (100 + bonus);
        adjusted.clamp(1, 20) as u8
    }

    pub(super) fn xp_for_next_level(level: u32) -> i32 {
        let l = level.min(1000) as i64;
        (20 * l * l).min(i32::MAX as i64) as i32
    }

    pub(super) fn gain_xp(&mut self, amount: i32) {
        self.xp = self.xp.saturating_add(amount.max(0));
        while self.xp >= Self::xp_for_next_level(self.level) {
            self.level += 1;
            self.hit_points = (self.hit_points + 4).min(self.max_hp());
            match self.class {
                CharacterClass::Wizard
                | CharacterClass::Cleric
                | CharacterClass::Bard
                | CharacterClass::Druid => {
                    self.mana = (self.mana + 4).min(self.max_mana());
                }
                CharacterClass::Paladin => {
                    self.mana = (self.mana + 2).min(self.max_mana());
                }
                _ => {}
            }
            self.skill_points = self.skill_points.saturating_add(1);
            self.talent_points = self.talent_points.saturating_add(1);
            let mut msg = alloc::string::String::from("You attain level ");
            msg.push_str(&alloc::format!("{}!", self.level));
            self.set_message(&msg);
        }
        if self.level >= 10 && self.class_path.is_none() && !self.choosing_path {
            self.choosing_path = true;
            self.set_message("Choose your path.");
        }
    }

    pub(crate) fn depth_xp(depth: u32) -> i32 {
        let n = depth.saturating_sub(1).min(100) as i64;
        (25 * n * n).min(i32::MAX as i64) as i32
    }

    fn roll_starting_stats(&mut self) {
        let mut stats = [0i32; 6];
        for stat in &mut stats {
            *stat = 8 + (self.rng.next_u32() % 4) as i32;
        }
        let primary = match self.class {
            CharacterClass::Warrior => 0,
            CharacterClass::Rogue | CharacterClass::Ranger => 1,
            CharacterClass::Paladin | CharacterClass::Cleric | CharacterClass::Druid => 4,
            CharacterClass::Wizard => 3,
            CharacterClass::Bard => 5,
        };
        stats[primary] = 12 + (self.rng.next_u32() % 4) as i32;
        self.strength = stats[0];
        self.dexterity = stats[1];
        self.constitution = stats[2];
        self.intelligence = stats[3];
        self.wisdom = stats[4];
        self.charisma = stats[5];
        self.hit_points = self.max_hp();
        self.mana = self.max_mana();
    }

    pub(crate) fn select_class(&mut self, class: CharacterClass) {
        let initial_selection = self.choosing_class;
        self.class = class;
        self.class_path = None;
        self.choosing_path = false;
        self.path_buff_turns = 0;
        self.path_cooldown = 0;
        self.talent_points = 0;
        self.talent_ranks = [0; TALENT_COUNT];
        self.prepared_actives.clear();
        self.talent_cooldowns = [0; TALENT_COUNT];
        self.talent_screen = false;
        self.talent_cursor = 0;
        self.sanity = 100;
        self.madness_turns = 0;
        self.horror_seen = vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
        self.roll_starting_stats();
        self.mana = self.max_mana();
        if initial_selection {
            let starting_weapon = match class {
                CharacterClass::Rogue => Some(ItemKind::RustyDagger),
                CharacterClass::Ranger => Some(ItemKind::ShortBow),
                _ => None,
            };
            if let Some(kind) = starting_weapon {
                if self.equipment[GearSlot::RightHand.index()].is_none() {
                    let mut weapon = Gear::new(kind);
                    weapon.letter = b'b';
                    self.equipment[GearSlot::RightHand.index()] = Some(weapon);
                }
            }
        }
        if initial_selection {
            self.apply_starting_perks();
        }
        self.choosing_class = false;
        self.record_recap(alloc::format!(
            "Began as {} following {}.",
            class.label(),
            self.god.label()
        ));
        let msg = alloc::format!(
            "You begin as a {} and follow the {}.",
            class.label(),
            self.god.label()
        );
        self.replace_message(&msg);
    }

    pub(crate) fn class_title(&self) -> &'static str {
        self.class_path
            .map(|path| path.label())
            .unwrap_or_else(|| self.class.label())
    }

    pub(crate) fn class_short_title(&self) -> &'static str {
        self.class_path
            .map(|path| path.short_label())
            .unwrap_or_else(|| self.class.short_label())
    }

    pub(crate) fn select_path(&mut self, path: ClassPath) {
        if path.class() != self.class || self.class_path.is_some() {
            return;
        }
        self.class_path = Some(path);
        self.choosing_path = false;
        if path == ClassPath::Necromancer {
            self.sanity = self.sanity.min(80);
        }
        let msg = alloc::format!("You become a {}!", path.label());
        self.replace_message(&msg);
        self.record_debug(alloc::format!("Player chose the {} path.", path.label()));
    }
}
