//! Permanent patron boons offered after a successful prayer.

use super::*;

pub(crate) const BOON_COUNT: usize = 72;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BoonRarity {
    Common,
    Rare,
    Epic,
}

impl BoonRarity {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
        }
    }

    fn weight(self, piety: i32) -> u32 {
        let piety = piety.clamp(0, 100) as u32;
        match self {
            Self::Common => 60,
            Self::Rare => 30 + piety / 4,
            Self::Epic => 10 + piety / 8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BoonEffect {
    MaxHpPerLevel,
    HealingPercent,
    AcBonus,
    RegenPercent,
    PrayerBlessTurns,
    RadiantSave,
    RangedDamage,
    Stealth,
    BlessedToHit,
    PrayerCooldownPercent,
    PrayerShieldTurns,
    TwilightPact,
    DivineSave,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BoonDef {
    pub(crate) id: u8,
    pub(crate) god: God,
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) rarity: BoonRarity,
    pub(crate) max_rank: u8,
    pub(crate) prereqs: &'static [u8],
    pub(crate) effect: BoonEffect,
    pub(crate) bonus_per_rank: i32,
}

const DESC_HP: &str = "+1 maximum HP per character level per rank.";
const DESC_HEAL: &str = "+10% healing received per rank.";
const DESC_AC: &str = "+1 AC per rank.";
const DESC_REGEN: &str = "Natural regeneration is 10% faster per rank.";
const DESC_BLESS: &str = "Bless granted by prayer lasts longer per rank.";
const DESC_SAVE: &str = "Once per depth, lethal damage leaves you at 1 HP and blinds nearby undead for 3 turns.";
const DESC_RANGED: &str = "+1 ranged damage per rank.";
const DESC_STEALTH: &str = "+1 stealth per rank.";
const DESC_BLESSED_HIT: &str = "+1 to-hit while blessed per rank.";
const DESC_COOLDOWN: &str = "Prayer cooldown is 10% shorter per rank.";
const DESC_SHIELD: &str = "Shield from prayer lasts longer per rank.";
const DESC_TWILIGHT: &str = "Ranged attacks against unaware or sleeping foes deal +50% damage.";

macro_rules! boon {
    ($id:expr, $god:expr, $name:expr, $rarity:expr, $max:expr, $pre:expr, $effect:expr, $bonus:expr, $desc:expr) => {
        BoonDef {
            id: $id,
            god: $god,
            name: $name,
            description: $desc,
            rarity: $rarity,
            max_rank: $max,
            prereqs: $pre,
            effect: $effect,
            bonus_per_rank: $bonus,
        }
    };
}

pub(crate) const BOONS: [BoonDef; BOON_COUNT] = [
    // Dawnmother
    boon!(0, God::Dawnmother, "Sunlit Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(1, God::Dawnmother, "Warm Ember", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(2, God::Dawnmother, "Morning Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(3, God::Dawnmother, "Gentle Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(4, God::Dawnmother, "Daybreak", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 3, DESC_BLESS),
    boon!(5, God::Dawnmother, "Radiant Child", BoonRarity::Epic, 1, &[0, 2], BoonEffect::RadiantSave, 0, DESC_SAVE),
    // Duskfather
    boon!(6, God::Duskfather, "Long Shadow", BoonRarity::Common, 2, &[], BoonEffect::RangedDamage, 1, DESC_RANGED),
    boon!(7, God::Duskfather, "Quiet Step", BoonRarity::Common, 2, &[], BoonEffect::Stealth, 1, DESC_STEALTH),
    boon!(8, God::Duskfather, "Gloaming Edge", BoonRarity::Common, 2, &[], BoonEffect::BlessedToHit, 1, DESC_BLESSED_HIT),
    boon!(9, God::Duskfather, "Night's Patience", BoonRarity::Common, 2, &[], BoonEffect::PrayerCooldownPercent, 10, DESC_COOLDOWN),
    boon!(10, God::Duskfather, "Umbral Veil", BoonRarity::Rare, 1, &[], BoonEffect::PrayerShieldTurns, 2, DESC_SHIELD),
    boon!(11, God::Duskfather, "Twilight Pact", BoonRarity::Epic, 1, &[6, 8], BoonEffect::TwilightPact, 50, DESC_TWILIGHT),
    // Zeus
    boon!(12, God::Zeus, "Storm Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(13, God::Zeus, "Thunder's Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(14, God::Zeus, "Olympian Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(15, God::Zeus, "Storm Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(16, God::Zeus, "Storm Blessing", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(17, God::Zeus, "Sky Father's Oath", BoonRarity::Epic, 1, &[12, 14], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Odin
    boon!(18, God::Odin, "Runic Vitality", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(19, God::Odin, "Runic Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(20, God::Odin, "Runic Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(21, God::Odin, "Runic Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(22, God::Odin, "Allfather's Blessing", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(23, God::Odin, "Wisdom of the Runes", BoonRarity::Epic, 1, &[18, 20], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Ra
    boon!(24, God::Ra, "Solar Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(25, God::Ra, "Sunlit Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(26, God::Ra, "Solar Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(27, God::Ra, "Solar Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(28, God::Ra, "Sun Blessing", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(29, God::Ra, "Eye of Ra", BoonRarity::Epic, 1, &[24, 26], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Ishtar
    boon!(30, God::Ishtar, "Lover's Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(31, God::Ishtar, "Lover's Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(32, God::Ishtar, "Protective Veil", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(33, God::Ishtar, "Enduring Love", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(34, God::Ishtar, "Blessing of Ishtar", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(35, God::Ishtar, "Sacred Union", BoonRarity::Epic, 1, &[30, 32], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Hanuman
    boon!(36, God::Hanuman, "Devoted Vitality", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(37, God::Hanuman, "Faithful Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(38, God::Hanuman, "Devoted Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(39, God::Hanuman, "Steady Breath", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(40, God::Hanuman, "Hanuman's Favor", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(41, God::Hanuman, "Leap of Faith", BoonRarity::Epic, 1, &[36, 38], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Amaterasu
    boon!(42, God::Amaterasu, "Dawn Vitality", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(43, God::Amaterasu, "Dawn Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(44, God::Amaterasu, "Mirror Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(45, God::Amaterasu, "Serene Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(46, God::Amaterasu, "Amaterasu's Favor", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(47, God::Amaterasu, "Imperial Radiance", BoonRarity::Epic, 1, &[42, 44], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Quetzalcoatl
    boon!(48, God::Quetzalcoatl, "Feathered Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(49, God::Quetzalcoatl, "Feathered Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(50, God::Quetzalcoatl, "Wind Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(51, God::Quetzalcoatl, "Patient Coil", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(52, God::Quetzalcoatl, "Quetzalcoatl's Blessing", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(53, God::Quetzalcoatl, "Plumed Serpent", BoonRarity::Epic, 1, &[48, 50], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Shango
    boon!(54, God::Shango, "Storm Blood", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(55, God::Shango, "Thunder's Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(56, God::Shango, "Thunder Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(57, God::Shango, "Storm Recovery", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(58, God::Shango, "Shango's Favor", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(59, God::Shango, "Thunderous Oath", BoonRarity::Epic, 1, &[54, 56], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Brigid
    boon!(60, God::Brigid, "Hearth Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(61, God::Brigid, "Hearth's Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(62, God::Brigid, "Flame Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(63, God::Brigid, "Enduring Flame", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(64, God::Brigid, "Brigid's Favor", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(65, God::Brigid, "Sacred Flame", BoonRarity::Epic, 1, &[60, 62], BoonEffect::DivineSave, 0, DESC_SAVE),
    // Maui
    boon!(66, God::Maui, "Trickster's Vigor", BoonRarity::Common, 2, &[], BoonEffect::MaxHpPerLevel, 1, DESC_HP),
    boon!(67, God::Maui, "Trickster's Mercy", BoonRarity::Common, 2, &[], BoonEffect::HealingPercent, 10, DESC_HEAL),
    boon!(68, God::Maui, "Fishhook Ward", BoonRarity::Common, 2, &[], BoonEffect::AcBonus, 1, DESC_AC),
    boon!(69, God::Maui, "Patient Trickster", BoonRarity::Common, 2, &[], BoonEffect::RegenPercent, 10, DESC_REGEN),
    boon!(70, God::Maui, "Maui's Favor", BoonRarity::Rare, 1, &[], BoonEffect::PrayerBlessTurns, 2, DESC_BLESS),
    boon!(71, God::Maui, "Demigod's Gambit", BoonRarity::Epic, 1, &[66, 68], BoonEffect::DivineSave, 0, DESC_SAVE),
];

pub(crate) fn boon_def(id: u8) -> Option<&'static BoonDef> {
    BOONS.get(id as usize)
}

impl DungeonState {
    pub(crate) fn boon_rank(&self, id: u8) -> u8 {
        self.boon_ranks.get(id as usize).copied().unwrap_or(0)
    }

    pub(crate) fn boon_bonus(&self, effect: BoonEffect) -> i32 {
        let mut total = 0;
        for def in BOONS {
            if def.effect == effect {
                total += self.boon_rank(def.id) as i32 * def.bonus_per_rank;
            }
        }
        total
    }

    pub(crate) fn has_boon_effect(&self, effect: BoonEffect) -> bool {
        BOONS.iter().any(|def| def.effect == effect && self.boon_rank(def.id) > 0)
    }

    fn boon_can_rank(&self, def: &BoonDef) -> bool {
        if self.boon_rank(def.id) >= def.max_rank {
            return false;
        }
        def.prereqs
            .iter()
            .all(|prereq| self.boon_rank(*prereq) > 0)
    }

    pub(crate) fn offer_boon_draft(&mut self) {
        let mut candidates: Vec<&BoonDef> = BOONS
            .iter()
            .filter(|def| def.god == self.god && self.boon_can_rank(def))
            .collect();
        if candidates.is_empty() {
            self.set_message("Your god has no more gifts to give.");
            self.record_debug(alloc::string::String::from(
                "Prayer offered no boons: none available.",
            ));
            return;
        }
        let mut offered: Vec<u8> = Vec::new();
        while offered.len() < 3 && !candidates.is_empty() {
            let total: u32 = candidates
                .iter()
                .map(|def| def.rarity.weight(self.piety))
                .sum();
            let mut roll = self.rng.next_u32() % total.max(1);
            let mut chosen = 0usize;
            for (index, def) in candidates.iter().enumerate() {
                let weight = def.rarity.weight(self.piety);
                if roll < weight {
                    chosen = index;
                    break;
                }
                roll -= weight;
            }
            let def = candidates.remove(chosen);
            offered.push(def.id);
        }
        self.record_debug(alloc::format!(
            "Boon draft offered: {:?}.",
            offered
        ));
        self.boon_choice = Some(BoonDraft { offered });
    }

    pub(crate) fn choose_boon_slot(&mut self, slot: usize) -> bool {
        let Some(draft) = self.boon_choice.clone() else {
            return false;
        };
        let Some(&id) = draft.offered.get(slot) else {
            return false;
        };
        let Some(def) = boon_def(id) else {
            return false;
        };
        if !self.boon_can_rank(def) {
            self.boon_choice = None;
            return false;
        }
        let old_max_hp = self.max_hp();
        self.boon_ranks[id as usize] += 1;
        let new_max_hp = self.max_hp();
        if new_max_hp > old_max_hp {
            self.hit_points = (self.hit_points + (new_max_hp - old_max_hp)).min(new_max_hp);
        }
        self.boon_choice = None;
        self.set_message(&alloc::format!(
            "You gain {} (rank {}/{}).",
            def.name,
            self.boon_rank(id),
            def.max_rank
        ));
        self.record_debug(alloc::format!(
            "Chose boon {} (id {}, rank {}/{}).",
            def.name,
            id,
            self.boon_rank(id),
            def.max_rank
        ));
        true
    }

    pub(crate) fn skip_boon_draft(&mut self) {
        self.boon_choice = None;
        self.record_debug(alloc::string::String::from(
            "Prayer boon draft declined.",
        ));
    }

    pub(crate) fn boon_lines(&self) -> Vec<alloc::string::String> {
        let mut lines = Vec::new();
        for def in BOONS {
            let rank = self.boon_rank(def.id);
            if rank > 0 {
                lines.push(alloc::format!(
                    "{} [{}] rank {}/{} - {}",
                    def.name,
                    def.rarity.label(),
                    rank,
                    def.max_rank,
                    def.description
                ));
            }
        }
        if lines.is_empty() {
            lines.push(alloc::string::String::from(
                "You have no divine boons yet.",
            ));
        }
        lines
    }

    pub(crate) fn apply_boon_lethal_save(&mut self) -> bool {
        let has_radiant = self.has_boon_effect(BoonEffect::RadiantSave);
        let has_divine = self.has_boon_effect(BoonEffect::DivineSave);
        if !has_radiant && !has_divine {
            return false;
        }
        if self.boon_save_depth == self.depth {
            return false;
        }
        self.boon_save_depth = self.depth;
        self.hit_points = 1;
        if has_radiant {
            let px = self.px as i32;
            let py = self.py as i32;
            for monster in &mut self.monsters {
                if monster.is_alive()
                    && monster.kind.is_undead()
                    && (monster.x as i32 - px).abs() <= 4
                    && (monster.y as i32 - py).abs() <= 4
                {
                    monster.sleep_turns = monster.sleep_turns.max(3);
                }
            }
            self.set_message("Radiant light preserves you and blinds nearby undead!");
        } else {
            self.set_message("Your patron's boon preserves you at 1 HP!");
        }
        self.record_debug(alloc::format!(
            "Boon lethal save triggered at depth {} (HP 1).",
            self.depth
        ));
        true
    }
}
