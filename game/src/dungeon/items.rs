//! Item kinds, gear, unique items, and the stacks carried in the pack.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ItemKind {
    Potion = 0,
    Gold = 1,
    RustyDagger = 2,
    IronLongsword = 3,
    SteelLongsword = 4,
    SilveredSword = 5,
    RunedSword = 6,
    WoodenShield = 7,
    SteelShield = 8,
    LeatherCap = 9,
    IronHelmet = 10,
    HelmOfInsight = 11,
    CopperEarring = 12,
    SilverEarring = 13,
    RubyEarring = 14,
    PaddedArmor = 15,
    LeatherArmor = 16,
    ChainMail = 17,
    PlateArmor = 18,
    RunicArmor = 19,
    CopperRing = 20,
    SilverRing = 21,
    GoldRing = 22,
    RubyRing = 23,
    RingOfPower = 24,
    ClothGloves = 25,
    LeatherGloves = 26,
    GauntletsOfStrength = 27,
    ClothTrousers = 28,
    LeatherTrousers = 29,
    StuddedTrousers = 30,
    SoftBoots = 31,
    LeatherBoots = 32,
    IronBoots = 33,
    ElvenBoots = 34,
    GoblinSword = 35,
    GoblinArmor = 36,
    Rapier = 37,
    ShortSword = 38,
    EarringOfLight = 39,
    RingOfWisdom = 40,
    RingOfPresence = 41,
    RingOfLight = 42,
    Scythe = 43,
    CurePoisonPotion = 44,
    CureDiseasePotion = 45,
    BootsOfSwiftness = 46,
    RingOfHaste = 47,
    FlamingLongsword = 48,
    FrostLongsword = 49,
    Warhammer = 50,
    HolyBlade = 51,
    UnholyBlade = 52,
    RadiantMace = 53,
    NecroticScythe = 54,
    Battleaxe = 55,
    Flail = 56,
    ScaleMail = 57,
    TowerShield = 58,
    GreatHelm = 59,
    Spear = 60,
    Trident = 61,
    Claymore = 62,
    Robes = 63,
    Lantern = 64,
    ScrollEnchantArmor = 65,
    ScrollDestroyArmor = 66,
    FoodRation = 67,
    FoodBread = 68,
    FoodCheese = 69,
    FoodApple = 70,
    FoodJerky = 71,
    FoodMeat = 72,
    ShortBow = 73,
    Bow = 74,
    Longbow = 75,
    Crossbow = 76,
    SiegeBallista = 77,
    ScrollEnchantWeapon = 78,
    ScrollDestroyWeapon = 79,
    ScrollIdentify = 80,
    EarringOfFortitude = 81,
    EarringOfInsight = 82,
    EarringOfWisdom = 83,
    EarringOfStrength = 84,
    EarringOfWarding = 85,
    RingOfFocus = 86,
    RingOfWarding = 87,
    RingOfTheSage = 88,
    RingOfVigor = 89,
    RingOfSeeking = 90,
}

pub(crate) const SLOT_COUNT: usize = 11;
pub(crate) const MAX_CARRY: usize = 8;

pub(super) const ITEM_KINDS: [ItemKind; 91] = [
    ItemKind::Potion,
    ItemKind::Gold,
    ItemKind::RustyDagger,
    ItemKind::IronLongsword,
    ItemKind::SteelLongsword,
    ItemKind::SilveredSword,
    ItemKind::RunedSword,
    ItemKind::WoodenShield,
    ItemKind::SteelShield,
    ItemKind::LeatherCap,
    ItemKind::IronHelmet,
    ItemKind::HelmOfInsight,
    ItemKind::CopperEarring,
    ItemKind::SilverEarring,
    ItemKind::RubyEarring,
    ItemKind::PaddedArmor,
    ItemKind::LeatherArmor,
    ItemKind::ChainMail,
    ItemKind::PlateArmor,
    ItemKind::RunicArmor,
    ItemKind::CopperRing,
    ItemKind::SilverRing,
    ItemKind::GoldRing,
    ItemKind::RubyRing,
    ItemKind::RingOfPower,
    ItemKind::ClothGloves,
    ItemKind::LeatherGloves,
    ItemKind::GauntletsOfStrength,
    ItemKind::ClothTrousers,
    ItemKind::LeatherTrousers,
    ItemKind::StuddedTrousers,
    ItemKind::SoftBoots,
    ItemKind::LeatherBoots,
    ItemKind::IronBoots,
    ItemKind::ElvenBoots,
    ItemKind::GoblinSword,
    ItemKind::GoblinArmor,
    ItemKind::Rapier,
    ItemKind::ShortSword,
    ItemKind::EarringOfLight,
    ItemKind::RingOfWisdom,
    ItemKind::RingOfPresence,
    ItemKind::RingOfLight,
    ItemKind::Scythe,
    ItemKind::CurePoisonPotion,
    ItemKind::CureDiseasePotion,
    ItemKind::BootsOfSwiftness,
    ItemKind::RingOfHaste,
    ItemKind::FlamingLongsword,
    ItemKind::FrostLongsword,
    ItemKind::Warhammer,
    ItemKind::HolyBlade,
    ItemKind::UnholyBlade,
    ItemKind::RadiantMace,
    ItemKind::NecroticScythe,
    ItemKind::Battleaxe,
    ItemKind::Flail,
    ItemKind::ScaleMail,
    ItemKind::TowerShield,
    ItemKind::GreatHelm,
    ItemKind::Spear,
    ItemKind::Trident,
    ItemKind::Claymore,
    ItemKind::Robes,
    ItemKind::Lantern,
    ItemKind::ScrollEnchantArmor,
    ItemKind::ScrollDestroyArmor,
    ItemKind::FoodRation,
    ItemKind::FoodBread,
    ItemKind::FoodCheese,
    ItemKind::FoodApple,
    ItemKind::FoodJerky,
    ItemKind::FoodMeat,
    ItemKind::ShortBow,
    ItemKind::Bow,
    ItemKind::Longbow,
    ItemKind::Crossbow,
    ItemKind::SiegeBallista,
    ItemKind::ScrollEnchantWeapon,
    ItemKind::ScrollDestroyWeapon,
    ItemKind::ScrollIdentify,
    ItemKind::EarringOfFortitude,
    ItemKind::EarringOfInsight,
    ItemKind::EarringOfWisdom,
    ItemKind::EarringOfStrength,
    ItemKind::EarringOfWarding,
    ItemKind::RingOfFocus,
    ItemKind::RingOfWarding,
    ItemKind::RingOfTheSage,
    ItemKind::RingOfVigor,
    ItemKind::RingOfSeeking,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum GearSlot {
    LeftHand = 0,
    RightHand = 1,
    Head = 2,
    LeftEarring = 3,
    RightEarring = 4,
    Armor = 5,
    LeftRing = 6,
    RightRing = 7,
    Gloves = 8,
    Trousers = 9,
    Boots = 10,
}

pub(crate) const ALL_SLOTS: [GearSlot; SLOT_COUNT] = [
    GearSlot::LeftHand,
    GearSlot::RightHand,
    GearSlot::Head,
    GearSlot::LeftEarring,
    GearSlot::RightEarring,
    GearSlot::Armor,
    GearSlot::LeftRing,
    GearSlot::RightRing,
    GearSlot::Gloves,
    GearSlot::Trousers,
    GearSlot::Boots,
];

impl GearSlot {
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            GearSlot::LeftHand => "left hand",
            GearSlot::RightHand => "right hand",
            GearSlot::Head => "head",
            GearSlot::LeftEarring => "left earring",
            GearSlot::RightEarring => "right earring",
            GearSlot::Armor => "armor",
            GearSlot::LeftRing => "left ring",
            GearSlot::RightRing => "right ring",
            GearSlot::Gloves => "gloves",
            GearSlot::Trousers => "trousers",
            GearSlot::Boots => "boots",
        }
    }

    pub(crate) fn short_label(self) -> &'static str {
        match self {
            GearSlot::LeftHand => "LH",
            GearSlot::RightHand => "RH",
            GearSlot::Head => "Head",
            GearSlot::LeftEarring => "L-ear",
            GearSlot::RightEarring => "R-ear",
            GearSlot::Armor => "Armor",
            GearSlot::LeftRing => "L-ring",
            GearSlot::RightRing => "R-ring",
            GearSlot::Gloves => "Gloves",
            GearSlot::Trousers => "Trousers",
            GearSlot::Boots => "Boots",
        }
    }
}

static WEAPON_SLOTS: [GearSlot; 2] = [GearSlot::RightHand, GearSlot::LeftHand];
static EAR_SLOTS: [GearSlot; 2] = [GearSlot::LeftEarring, GearSlot::RightEarring];
static RING_SLOTS: [GearSlot; 2] = [GearSlot::LeftRing, GearSlot::RightRing];
static LEFT_HAND_ONLY: [GearSlot; 1] = [GearSlot::LeftHand];
static HEAD_ONLY: [GearSlot; 1] = [GearSlot::Head];
static ARMOR_ONLY: [GearSlot; 1] = [GearSlot::Armor];
static GLOVES_ONLY: [GearSlot; 1] = [GearSlot::Gloves];
static TROUSERS_ONLY: [GearSlot; 1] = [GearSlot::Trousers];
static BOOTS_ONLY: [GearSlot; 1] = [GearSlot::Boots];
static NO_SLOTS: [GearSlot; 0] = [];

impl ItemKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        ITEM_KINDS.get(value as usize).copied()
    }

    pub(crate) fn glyph(self) -> u8 {
        match self {
            ItemKind::Potion | ItemKind::CurePoisonPotion | ItemKind::CureDiseasePotion => b'!',
            ItemKind::Gold => b'$',
            ItemKind::RustyDagger
            | ItemKind::IronLongsword
            | ItemKind::SteelLongsword
            | ItemKind::SilveredSword
            | ItemKind::RunedSword
            | ItemKind::GoblinSword
            | ItemKind::Rapier
            | ItemKind::ShortSword
            | ItemKind::Scythe
            | ItemKind::FlamingLongsword
            | ItemKind::FrostLongsword
            | ItemKind::Warhammer
            | ItemKind::HolyBlade
            | ItemKind::UnholyBlade
            | ItemKind::RadiantMace
            | ItemKind::NecroticScythe
            | ItemKind::Battleaxe
            | ItemKind::Flail
            | ItemKind::TowerShield
            | ItemKind::Spear
            | ItemKind::Trident
            | ItemKind::Claymore
            | ItemKind::WoodenShield
            | ItemKind::SteelShield
            | ItemKind::ShortBow
            | ItemKind::Bow
            | ItemKind::Longbow
            | ItemKind::Crossbow
            | ItemKind::SiegeBallista => b')',
            ItemKind::CopperEarring
            | ItemKind::SilverEarring
            | ItemKind::RubyEarring
            | ItemKind::CopperRing
            | ItemKind::SilverRing
            | ItemKind::GoldRing
            | ItemKind::RubyRing
            | ItemKind::RingOfPower
            | ItemKind::EarringOfLight
            | ItemKind::RingOfWisdom
            | ItemKind::RingOfPresence
            | ItemKind::RingOfLight
            | ItemKind::RingOfHaste
            | ItemKind::EarringOfFortitude
            | ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::EarringOfWarding
            | ItemKind::RingOfFocus
            | ItemKind::RingOfWarding
            | ItemKind::RingOfTheSage
            | ItemKind::RingOfVigor
            | ItemKind::RingOfSeeking => b'=',
            ItemKind::PaddedArmor
            | ItemKind::LeatherArmor
            | ItemKind::ChainMail
            | ItemKind::PlateArmor
            | ItemKind::RunicArmor
            | ItemKind::GoblinArmor
            | ItemKind::LeatherCap
            | ItemKind::IronHelmet
            | ItemKind::HelmOfInsight
            | ItemKind::ScaleMail
            | ItemKind::GreatHelm
            | ItemKind::Robes => b'[',
            ItemKind::ClothGloves
            | ItemKind::LeatherGloves
            | ItemKind::GauntletsOfStrength
            | ItemKind::ClothTrousers
            | ItemKind::LeatherTrousers
            | ItemKind::StuddedTrousers
            | ItemKind::SoftBoots
            | ItemKind::LeatherBoots
            | ItemKind::IronBoots
            | ItemKind::ElvenBoots
            | ItemKind::BootsOfSwiftness => b']',
            ItemKind::Lantern => b'(',
            ItemKind::ScrollEnchantArmor
            | ItemKind::ScrollDestroyArmor
            | ItemKind::ScrollEnchantWeapon
            | ItemKind::ScrollDestroyWeapon
            | ItemKind::ScrollIdentify => b'?',
            ItemKind::FoodRation
            | ItemKind::FoodBread
            | ItemKind::FoodCheese
            | ItemKind::FoodApple
            | ItemKind::FoodJerky
            | ItemKind::FoodMeat => b'%',
        }
    }

    pub(crate) fn color(self) -> u8 {
        if self.is_food() {
            33
        } else if matches!(self, ItemKind::Lantern) {
            93
        } else if self.is_magic() {
            95
        } else if self.is_jewelry() {
            96
        } else if matches!(self, ItemKind::Gold) {
            93
        } else if matches!(self, ItemKind::GoblinSword | ItemKind::GoblinArmor) {
            92
        } else if matches!(self, ItemKind::CurePoisonPotion) {
            92
        } else if matches!(self, ItemKind::CureDiseasePotion) {
            96
        } else if matches!(self, ItemKind::Potion) {
            95
        } else {
            97
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            ItemKind::Potion => "healing potion",
            ItemKind::CurePoisonPotion => "potion of cure poison",
            ItemKind::CureDiseasePotion => "potion of cure disease",
            ItemKind::Gold => "gold",
            ItemKind::RustyDagger => "rusty dagger",
            ItemKind::IronLongsword => "iron longsword",
            ItemKind::SteelLongsword => "steel longsword",
            ItemKind::SilveredSword => "silvered sword",
            ItemKind::RunedSword => "runed longsword",
            ItemKind::WoodenShield => "wooden shield",
            ItemKind::SteelShield => "steel shield",
            ItemKind::LeatherCap => "leather cap",
            ItemKind::IronHelmet => "iron helmet",
            ItemKind::HelmOfInsight => "helm of insight",
            ItemKind::CopperEarring => "earring of protection",
            ItemKind::SilverEarring => "earring of dexterity",
            ItemKind::RubyEarring => "earring of charisma",
            ItemKind::PaddedArmor => "padded armor",
            ItemKind::LeatherArmor => "leather armor",
            ItemKind::ChainMail => "chain mail",
            ItemKind::PlateArmor => "plate armor",
            ItemKind::RunicArmor => "runic plate armor",
            ItemKind::CopperRing => "ring of protection",
            ItemKind::SilverRing => "ring of dexterity",
            ItemKind::GoldRing => "ring of fortitude",
            ItemKind::RubyRing => "ring of insight",
            ItemKind::RingOfPower => "ring of strength",
            ItemKind::ClothGloves => "cloth gloves",
            ItemKind::LeatherGloves => "leather gloves",
            ItemKind::GauntletsOfStrength => "gauntlets of strength",
            ItemKind::ClothTrousers => "cloth trousers",
            ItemKind::LeatherTrousers => "leather trousers",
            ItemKind::StuddedTrousers => "studded trousers",
            ItemKind::SoftBoots => "soft boots",
            ItemKind::LeatherBoots => "leather boots",
            ItemKind::IronBoots => "iron boots",
            ItemKind::ElvenBoots => "elven boots",
            ItemKind::GoblinSword => "goblin sword",
            ItemKind::GoblinArmor => "goblin armor",
            ItemKind::Rapier => "rapier",
            ItemKind::ShortSword => "short sword",
            ItemKind::EarringOfLight => "earring of light",
            ItemKind::RingOfWisdom => "ring of wisdom",
            ItemKind::RingOfPresence => "ring of presence",
            ItemKind::EarringOfFortitude => "earring of fortitude",
            ItemKind::EarringOfInsight => "earring of insight",
            ItemKind::EarringOfWisdom => "earring of wisdom",
            ItemKind::EarringOfStrength => "earring of strength",
            ItemKind::EarringOfWarding => "earring of warding",
            ItemKind::RingOfFocus => "ring of focus",
            ItemKind::RingOfWarding => "ring of warding",
            ItemKind::RingOfTheSage => "ring of the sage",
            ItemKind::RingOfVigor => "ring of vigor",
            ItemKind::RingOfSeeking => "ring of seeking",
            ItemKind::RingOfLight => "ring of light",
            ItemKind::Scythe => "scythe",
            ItemKind::BootsOfSwiftness => "boots of swiftness",
            ItemKind::RingOfHaste => "ring of haste",
            ItemKind::FlamingLongsword => "flaming longsword",
            ItemKind::FrostLongsword => "frost longsword",
            ItemKind::Warhammer => "warhammer",
            ItemKind::HolyBlade => "holy blade",
            ItemKind::UnholyBlade => "unholy blade",
            ItemKind::RadiantMace => "radiant mace",
            ItemKind::NecroticScythe => "necrotic scythe",
            ItemKind::Battleaxe => "battleaxe",
            ItemKind::Flail => "flail",
            ItemKind::ScaleMail => "scale mail",
            ItemKind::TowerShield => "tower shield",
            ItemKind::GreatHelm => "great helm",
            ItemKind::Spear => "spear",
            ItemKind::Trident => "trident",
            ItemKind::Claymore => "claymore",
            ItemKind::Robes => "robes",
            ItemKind::Lantern => "lantern",
            ItemKind::ScrollEnchantArmor
            | ItemKind::ScrollDestroyArmor
            | ItemKind::ScrollEnchantWeapon
            | ItemKind::ScrollDestroyWeapon
            | ItemKind::ScrollIdentify => "unidentified scroll",
            ItemKind::FoodRation => "food ration",
            ItemKind::FoodBread => "loaf of bread",
            ItemKind::FoodCheese => "wheel of cheese",
            ItemKind::FoodApple => "red apple",
            ItemKind::FoodJerky => "strip of jerky",
            ItemKind::FoodMeat => "raw meat",
            ItemKind::ShortBow => "short bow",
            ItemKind::Bow => "bow",
            ItemKind::Longbow => "longbow",
            ItemKind::Crossbow => "crossbow",
            ItemKind::SiegeBallista => "siege ballista",
        }
    }

    pub(crate) fn is_ranged_weapon(self) -> bool {
        matches!(
            self,
            ItemKind::ShortBow
                | ItemKind::Bow
                | ItemKind::Longbow
                | ItemKind::Crossbow
                | ItemKind::SiegeBallista
        )
    }

    pub(crate) fn ranged_profile(self) -> Option<RangedProfile> {
        match self {
            ItemKind::ShortBow => Some(RangedProfile {
                min_range: 1,
                ideal_min: 2,
                ideal_max: 4,
                max_range: 6,
            }),
            ItemKind::Bow => Some(RangedProfile {
                min_range: 1,
                ideal_min: 3,
                ideal_max: 5,
                max_range: 7,
            }),
            ItemKind::Longbow => Some(RangedProfile {
                min_range: 1,
                ideal_min: 4,
                ideal_max: 6,
                max_range: 9,
            }),
            ItemKind::Crossbow => Some(RangedProfile {
                min_range: 1,
                ideal_min: 2,
                ideal_max: 6,
                max_range: 8,
            }),
            ItemKind::SiegeBallista => Some(RangedProfile {
                min_range: 3,
                ideal_min: 4,
                ideal_max: 8,
                max_range: 10,
            }),
            _ => None,
        }
    }

    pub(crate) fn is_food(self) -> bool {
        matches!(
            self,
            ItemKind::FoodRation
                | ItemKind::FoodBread
                | ItemKind::FoodCheese
                | ItemKind::FoodApple
                | ItemKind::FoodJerky
                | ItemKind::FoodMeat
        )
    }

    pub(crate) fn food_nutrition(self) -> i32 {
        match self {
            ItemKind::FoodRation => 400,
            ItemKind::FoodBread => 250,
            ItemKind::FoodCheese => 300,
            ItemKind::FoodApple => 120,
            ItemKind::FoodJerky => 200,
            ItemKind::FoodMeat => 200,
            _ => 0,
        }
    }

    pub(crate) fn food_plural_name(self) -> &'static str {
        match self {
            ItemKind::FoodRation => "food rations",
            ItemKind::FoodBread => "loaves of bread",
            ItemKind::FoodCheese => "wheels of cheese",
            ItemKind::FoodApple => "red apples",
            ItemKind::FoodJerky => "strips of jerky",
            ItemKind::FoodMeat => "portions of raw meat",
            _ => self.name(),
        }
    }

    pub(crate) fn is_scroll(self) -> bool {
        matches!(
            self,
            ItemKind::ScrollEnchantArmor
                | ItemKind::ScrollDestroyArmor
                | ItemKind::ScrollEnchantWeapon
                | ItemKind::ScrollDestroyWeapon
                | ItemKind::ScrollIdentify
        )
    }

    pub(crate) fn spell_name(self) -> &'static str {
        match self {
            ItemKind::ScrollEnchantArmor => "enchant armor",
            ItemKind::ScrollDestroyArmor => "destroy armor",
            ItemKind::ScrollEnchantWeapon => "enchant weapon",
            ItemKind::ScrollDestroyWeapon => "destroy weapon",
            ItemKind::ScrollIdentify => "identify",
            _ => "",
        }
    }

    pub(crate) fn can_be_enchanted_armor(self) -> bool {
        self.is_gear()
            && !self.is_weapon()
            && !self.is_jewelry()
            && !self.is_scroll()
            && self != ItemKind::Lantern
    }

    /// Natural indefinite article/phrase for messages such as pickups.
    pub(crate) fn article(self) -> &'static str {
        match self {
            ItemKind::ClothGloves
            | ItemKind::LeatherGloves
            | ItemKind::GauntletsOfStrength
            | ItemKind::ClothTrousers
            | ItemKind::LeatherTrousers
            | ItemKind::StuddedTrousers
            | ItemKind::SoftBoots
            | ItemKind::LeatherBoots
            | ItemKind::IronBoots
            | ItemKind::ElvenBoots => "a pair of",
            ItemKind::PaddedArmor
            | ItemKind::LeatherArmor
            | ItemKind::ChainMail
            | ItemKind::PlateArmor
            | ItemKind::RunicArmor
            | ItemKind::GoblinArmor
            | ItemKind::ScaleMail
            | ItemKind::Robes => "a suit of",
            ItemKind::IronLongsword
            | ItemKind::IronHelmet
            | ItemKind::CopperEarring
            | ItemKind::SilverEarring
            | ItemKind::RubyEarring
            | ItemKind::EarringOfFortitude
            | ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::EarringOfWarding
            | ItemKind::EarringOfLight => "an",
            ItemKind::FoodMeat => "some",
            _ => "a",
        }
    }

    pub(crate) fn is_gear(self) -> bool {
        !self.slots().is_empty()
    }

    pub(crate) fn is_identifiable_gear(self) -> bool {
        self.is_weapon() || self.can_be_enchanted_armor() || self.is_jewelry()
    }

    pub(crate) fn is_potion(self) -> bool {
        matches!(
            self,
            ItemKind::Potion | ItemKind::CurePoisonPotion | ItemKind::CureDiseasePotion
        )
    }

    pub(crate) fn is_magic(self) -> bool {
        matches!(
            self,
            ItemKind::RunedSword
                | ItemKind::HelmOfInsight
                | ItemKind::RunicArmor
                | ItemKind::GauntletsOfStrength
                | ItemKind::ElvenBoots
                | ItemKind::BootsOfSwiftness
                | ItemKind::FlamingLongsword
                | ItemKind::FrostLongsword
                | ItemKind::HolyBlade
                | ItemKind::UnholyBlade
                | ItemKind::RadiantMace
                | ItemKind::NecroticScythe
                | ItemKind::Battleaxe
                | ItemKind::Flail
        )
    }

    pub(crate) fn is_jewelry(self) -> bool {
        matches!(
            self,
            ItemKind::CopperEarring
                | ItemKind::SilverEarring
                | ItemKind::RubyEarring
                | ItemKind::CopperRing
                | ItemKind::SilverRing
                | ItemKind::GoldRing
                | ItemKind::RubyRing
                | ItemKind::RingOfPower
                | ItemKind::EarringOfLight
                | ItemKind::RingOfWisdom
                | ItemKind::RingOfPresence
                | ItemKind::RingOfLight
                | ItemKind::RingOfHaste
                | ItemKind::EarringOfFortitude
                | ItemKind::EarringOfInsight
                | ItemKind::EarringOfWisdom
                | ItemKind::EarringOfStrength
                | ItemKind::EarringOfWarding
                | ItemKind::RingOfFocus
                | ItemKind::RingOfWarding
                | ItemKind::RingOfTheSage
                | ItemKind::RingOfVigor
                | ItemKind::RingOfSeeking
        )
    }

    /// Weight in abstract encumbrance units. Non-jewelry items have a positive
    /// weight, jewelry is weightless, and a pile of gold is counted per 100
    /// coins when carried.
    pub(crate) fn weight(self) -> i32 {
        match self {
            ItemKind::Potion
            | ItemKind::CurePoisonPotion
            | ItemKind::CureDiseasePotion
            | ItemKind::ScrollEnchantArmor
            | ItemKind::ScrollDestroyArmor
            | ItemKind::ScrollEnchantWeapon
            | ItemKind::ScrollDestroyWeapon
            | ItemKind::ScrollIdentify
            | ItemKind::FoodRation
            | ItemKind::FoodBread
            | ItemKind::FoodCheese
            | ItemKind::FoodApple
            | ItemKind::FoodJerky
            | ItemKind::FoodMeat => 1,
            ItemKind::Gold => 1,
            ItemKind::RustyDagger => 1,
            ItemKind::Rapier | ItemKind::ShortSword | ItemKind::GoblinSword => 2,
            ItemKind::IronLongsword
            | ItemKind::SteelLongsword
            | ItemKind::SilveredSword
            | ItemKind::RunedSword
            | ItemKind::FlamingLongsword
            | ItemKind::FrostLongsword
            | ItemKind::Spear
            | ItemKind::Trident => 3,
            ItemKind::Scythe
            | ItemKind::Warhammer
            | ItemKind::HolyBlade
            | ItemKind::UnholyBlade
            | ItemKind::RadiantMace
            | ItemKind::NecroticScythe
            | ItemKind::Battleaxe
            | ItemKind::Flail => 4,
            ItemKind::Claymore => 5,
            ItemKind::ShortBow => 2,
            ItemKind::Bow => 3,
            ItemKind::Longbow | ItemKind::Crossbow => 4,
            ItemKind::SiegeBallista => 12,
            ItemKind::WoodenShield => 2,
            ItemKind::SteelShield => 3,
            ItemKind::TowerShield => 5,
            ItemKind::PaddedArmor => 3,
            ItemKind::LeatherArmor | ItemKind::GoblinArmor => 4,
            ItemKind::ChainMail | ItemKind::ScaleMail => 6,
            ItemKind::PlateArmor | ItemKind::RunicArmor => 9,
            ItemKind::LeatherCap
            | ItemKind::ClothGloves
            | ItemKind::LeatherGloves
            | ItemKind::ClothTrousers
            | ItemKind::LeatherTrousers
            | ItemKind::SoftBoots
            | ItemKind::LeatherBoots
            | ItemKind::ElvenBoots
            | ItemKind::BootsOfSwiftness
            | ItemKind::Robes => 1,
            ItemKind::CopperEarring
            | ItemKind::SilverEarring
            | ItemKind::RubyEarring
            | ItemKind::CopperRing
            | ItemKind::SilverRing
            | ItemKind::GoldRing
            | ItemKind::RubyRing
            | ItemKind::RingOfPower
            | ItemKind::EarringOfLight
            | ItemKind::RingOfWisdom
            | ItemKind::RingOfPresence
            | ItemKind::RingOfLight
            | ItemKind::RingOfHaste
            | ItemKind::EarringOfFortitude
            | ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::EarringOfWarding
            | ItemKind::RingOfFocus
            | ItemKind::RingOfWarding
            | ItemKind::RingOfTheSage
            | ItemKind::RingOfVigor
            | ItemKind::RingOfSeeking => 0,
            ItemKind::IronHelmet
            | ItemKind::HelmOfInsight
            | ItemKind::GreatHelm
            | ItemKind::StuddedTrousers
            | ItemKind::IronBoots
            | ItemKind::GauntletsOfStrength => 2,
            ItemKind::Lantern => 2,
        }
    }

    pub(crate) fn min_depth(self) -> u32 {
        match self {
            ItemKind::RustyDagger
            | ItemKind::WoodenShield
            | ItemKind::LeatherCap
            | ItemKind::CopperEarring
            | ItemKind::PaddedArmor
            | ItemKind::CopperRing
            | ItemKind::ClothGloves
            | ItemKind::ClothTrousers
            | ItemKind::SoftBoots
            | ItemKind::Lantern => 1,
            ItemKind::IronLongsword
            | ItemKind::ShortSword
            | ItemKind::LeatherArmor
            | ItemKind::LeatherGloves
            | ItemKind::LeatherTrousers
            | ItemKind::LeatherBoots
            | ItemKind::GoblinSword
            | ItemKind::GoblinArmor
            | ItemKind::SilverEarring
            | ItemKind::SilverRing
            | ItemKind::Warhammer
            | ItemKind::ScaleMail
            | ItemKind::Spear
            | ItemKind::Robes => 2,
            ItemKind::SteelShield
            | ItemKind::IronHelmet
            | ItemKind::StuddedTrousers
            | ItemKind::Rapier
            | ItemKind::RubyEarring
            | ItemKind::GoldRing
            | ItemKind::EarringOfLight
            | ItemKind::RingOfWisdom
            | ItemKind::EarringOfFortitude => 3,
            ItemKind::SteelLongsword
            | ItemKind::ChainMail
            | ItemKind::IronBoots
            | ItemKind::Scythe
            | ItemKind::RingOfLight
            | ItemKind::RadiantMace
            | ItemKind::Battleaxe
            | ItemKind::Flail
            | ItemKind::TowerShield
            | ItemKind::GreatHelm
            | ItemKind::Trident
            | ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::RingOfFocus => 4,
            ItemKind::SilveredSword
            | ItemKind::PlateArmor
            | ItemKind::GauntletsOfStrength
            | ItemKind::RubyRing
            | ItemKind::RingOfPower
            | ItemKind::RingOfPresence
            | ItemKind::RingOfTheSage
            | ItemKind::RingOfVigor => 6,
            ItemKind::HelmOfInsight | ItemKind::ElvenBoots | ItemKind::RingOfHaste => 7,
            ItemKind::BootsOfSwiftness
            | ItemKind::FlamingLongsword
            | ItemKind::FrostLongsword
            | ItemKind::Claymore => 6,
            ItemKind::HolyBlade | ItemKind::UnholyBlade => 7,
            ItemKind::RunedSword | ItemKind::RunicArmor | ItemKind::NecroticScythe => 8,
            ItemKind::Potion
            | ItemKind::Gold
            | ItemKind::ScrollIdentify
            | ItemKind::FoodRation
            | ItemKind::FoodBread
            | ItemKind::FoodCheese
            | ItemKind::FoodApple
            | ItemKind::FoodJerky
            | ItemKind::FoodMeat => 1,
            ItemKind::ShortBow => 2,
            ItemKind::Bow => 3,
            ItemKind::Longbow | ItemKind::Crossbow => 4,
            ItemKind::SiegeBallista => 7,
            ItemKind::CurePoisonPotion
            | ItemKind::ScrollEnchantArmor
            | ItemKind::ScrollEnchantWeapon => 2,
            ItemKind::CureDiseasePotion
            | ItemKind::ScrollDestroyArmor
            | ItemKind::ScrollDestroyWeapon => 3,
            ItemKind::EarringOfWarding | ItemKind::RingOfWarding | ItemKind::RingOfSeeking => 5,
        }
    }

    pub(crate) fn slots(self) -> &'static [GearSlot] {
        match self {
            ItemKind::RustyDagger
            | ItemKind::IronLongsword
            | ItemKind::SteelLongsword
            | ItemKind::SilveredSword
            | ItemKind::RunedSword
            | ItemKind::GoblinSword
            | ItemKind::Rapier
            | ItemKind::ShortSword
            | ItemKind::Scythe
            | ItemKind::FlamingLongsword
            | ItemKind::FrostLongsword
            | ItemKind::Warhammer
            | ItemKind::HolyBlade
            | ItemKind::UnholyBlade
            | ItemKind::RadiantMace
            | ItemKind::NecroticScythe
            | ItemKind::Battleaxe
            | ItemKind::Flail
            | ItemKind::Spear
            | ItemKind::Trident
            | ItemKind::Claymore
            | ItemKind::ShortBow
            | ItemKind::Bow
            | ItemKind::Longbow
            | ItemKind::Crossbow
            | ItemKind::SiegeBallista
            | ItemKind::Lantern => &WEAPON_SLOTS,
            ItemKind::WoodenShield
            | ItemKind::SteelShield
            | ItemKind::TowerShield => &LEFT_HAND_ONLY,
            ItemKind::LeatherCap
            | ItemKind::IronHelmet
            | ItemKind::HelmOfInsight
            | ItemKind::GreatHelm => &HEAD_ONLY,
            ItemKind::CopperEarring
            | ItemKind::SilverEarring
            | ItemKind::RubyEarring
            | ItemKind::EarringOfLight
            | ItemKind::EarringOfFortitude
            | ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::EarringOfWarding => &EAR_SLOTS,
            ItemKind::PaddedArmor
            | ItemKind::LeatherArmor
            | ItemKind::ChainMail
            | ItemKind::PlateArmor
            | ItemKind::RunicArmor
            | ItemKind::GoblinArmor
            | ItemKind::ScaleMail
            | ItemKind::Robes => &ARMOR_ONLY,
            ItemKind::CopperRing
            | ItemKind::SilverRing
            | ItemKind::GoldRing
            | ItemKind::RubyRing
            | ItemKind::RingOfPower
            | ItemKind::RingOfWisdom
            | ItemKind::RingOfPresence
            | ItemKind::RingOfLight
            | ItemKind::RingOfHaste
            | ItemKind::RingOfFocus
            | ItemKind::RingOfWarding
            | ItemKind::RingOfTheSage
            | ItemKind::RingOfVigor
            | ItemKind::RingOfSeeking => &RING_SLOTS,
            ItemKind::ClothGloves | ItemKind::LeatherGloves | ItemKind::GauntletsOfStrength => {
                &GLOVES_ONLY
            }
            ItemKind::ClothTrousers | ItemKind::LeatherTrousers | ItemKind::StuddedTrousers => {
                &TROUSERS_ONLY
            }
            ItemKind::SoftBoots
            | ItemKind::LeatherBoots
            | ItemKind::IronBoots
            | ItemKind::ElvenBoots
            | ItemKind::BootsOfSwiftness => &BOOTS_ONLY,
            ItemKind::Potion
            | ItemKind::CurePoisonPotion
            | ItemKind::CureDiseasePotion
            | ItemKind::Gold
            | ItemKind::ScrollEnchantArmor
            | ItemKind::ScrollDestroyArmor
            | ItemKind::ScrollEnchantWeapon
            | ItemKind::ScrollDestroyWeapon
            | ItemKind::ScrollIdentify
            | ItemKind::FoodRation
            | ItemKind::FoodBread
            | ItemKind::FoodCheese
            | ItemKind::FoodApple
            | ItemKind::FoodJerky
            | ItemKind::FoodMeat => &NO_SLOTS,
        }
    }

    /// Bonuses to STR, DEX, CON, INT, WIS, CHA while equipped.
    pub(crate) fn attribute_bonuses(self) -> [i32; 6] {
        match self {
            ItemKind::HelmOfInsight => [0, 0, 0, 1, 1, 0],
            ItemKind::SilverEarring => [0, 1, 0, 0, 0, 0],
            ItemKind::RubyEarring => [0, 0, 0, 0, 0, 1],
            ItemKind::SilverRing => [0, 1, 0, 0, 0, 0],
            ItemKind::GoldRing => [0, 0, 1, 0, 0, 0],
            ItemKind::RubyRing => [0, 0, -1, 2, 0, 0],
            ItemKind::RingOfPower => [2, -1, 0, 0, 0, 0],
            ItemKind::RingOfWisdom => [0, 0, 0, 0, 1, 0],
            ItemKind::RingOfPresence => [0, 0, 0, -1, 0, 2],
            ItemKind::EarringOfFortitude => [0, 0, 1, 0, 0, 0],
            ItemKind::EarringOfInsight | ItemKind::RingOfFocus => [0, 0, 0, 1, 0, 0],
            ItemKind::EarringOfWisdom => [0, 0, 0, 0, 1, 0],
            ItemKind::EarringOfStrength => [1, 0, 0, 0, 0, 0],
            ItemKind::RingOfTheSage => [-1, 0, 0, 1, 1, 0],
            ItemKind::RingOfVigor => [1, -1, 1, 0, 0, 0],
            ItemKind::GauntletsOfStrength => [2, 0, 0, 0, 0, 0],
            ItemKind::ElvenBoots => [0, 1, 0, 0, 0, 0],
            _ => [0; 6],
        }
    }

    pub(crate) fn sight_bonus(self) -> i32 {
        match self {
            ItemKind::EarringOfLight | ItemKind::RingOfLight => 3,
            ItemKind::Lantern => 5,
            ItemKind::RadiantMace => 1,
            _ => 0,
        }
    }

    /// Speed bonus in tenths (2 = +0.2).
    pub(crate) fn speed_bonus(self) -> i32 {
        match self {
            ItemKind::BootsOfSwiftness | ItemKind::RingOfHaste => 2,
            _ => 0,
        }
    }

    /// Percentage chance each turn to perform a free search.
    pub(crate) fn search_chance(self) -> u32 {
        match self {
            ItemKind::RingOfSeeking => RING_OF_SEEKING_SEARCH_CHANCE,
            _ => 0,
        }
    }

    /// Percentage increase to hunger from wearing this jewelry.
    pub(crate) fn hunger_increase_percent(self) -> u32 {
        match self {
            ItemKind::CopperEarring
            | ItemKind::CopperRing
            | ItemKind::SilverEarring
            | ItemKind::SilverRing
            | ItemKind::RubyEarring
            | ItemKind::GoldRing
            | ItemKind::EarringOfLight
            | ItemKind::RingOfWisdom
            | ItemKind::RingOfLight
            | ItemKind::EarringOfFortitude => 5,
            ItemKind::EarringOfInsight
            | ItemKind::EarringOfWisdom
            | ItemKind::EarringOfStrength
            | ItemKind::RingOfFocus => 8,
            ItemKind::EarringOfWarding
            | ItemKind::RingOfWarding
            | ItemKind::RingOfSeeking => 10,
            ItemKind::RubyRing
            | ItemKind::RingOfPower
            | ItemKind::RingOfPresence
            | ItemKind::RingOfTheSage
            | ItemKind::RingOfVigor => 15,
            ItemKind::RingOfHaste => 25,
            _ => 0,
        }
    }

    pub(crate) fn is_weapon(self) -> bool {
        matches!(
            self,
            ItemKind::RustyDagger
                | ItemKind::Rapier
                | ItemKind::ShortSword
                | ItemKind::IronLongsword
                | ItemKind::SteelLongsword
                | ItemKind::SilveredSword
                | ItemKind::RunedSword
                | ItemKind::GoblinSword
                | ItemKind::Scythe
                | ItemKind::FlamingLongsword
                | ItemKind::FrostLongsword
                | ItemKind::Warhammer
                | ItemKind::HolyBlade
                | ItemKind::UnholyBlade
                | ItemKind::RadiantMace
                | ItemKind::NecroticScythe
                | ItemKind::Battleaxe
                | ItemKind::Flail
                | ItemKind::Spear
                | ItemKind::Trident
                | ItemKind::Claymore
                | ItemKind::ShortBow
                | ItemKind::Bow
                | ItemKind::Longbow
                | ItemKind::Crossbow
                | ItemKind::SiegeBallista
        )
    }

    pub(crate) fn weapon_dice(self) -> Dice {
        match self {
            ItemKind::RustyDagger => Dice::new(1, 4),
            ItemKind::Rapier | ItemKind::ShortSword => Dice::new(1, 6),
            ItemKind::IronLongsword
            | ItemKind::GoblinSword
            | ItemKind::FlamingLongsword
            | ItemKind::FrostLongsword
            | ItemKind::Warhammer
            | ItemKind::RadiantMace
            | ItemKind::Flail
            | ItemKind::Spear => Dice::new(1, 8),
            ItemKind::SteelLongsword
            | ItemKind::SilveredSword
            | ItemKind::Scythe
            | ItemKind::HolyBlade
            | ItemKind::UnholyBlade
            | ItemKind::NecroticScythe
            | ItemKind::Battleaxe
            | ItemKind::Trident => Dice::new(1, 10),
            ItemKind::RunedSword | ItemKind::Claymore => Dice::new(1, 12),
            ItemKind::ShortBow => Dice::new(1, 6),
            ItemKind::Bow => Dice::new(1, 8),
            ItemKind::Longbow | ItemKind::Crossbow => Dice::new(1, 10),
            ItemKind::SiegeBallista => Dice::new(2, 8),
            _ => Dice::new(1, 2),
        }
    }

    pub(crate) fn critical_multiplier(self) -> i32 {
        match self {
            ItemKind::Scythe | ItemKind::NecroticScythe => 3,
            _ => 2,
        }
    }

    pub(crate) fn damage_type(self) -> DamageType {
        match self {
            ItemKind::RustyDagger
            | ItemKind::Rapier
            | ItemKind::ShortSword
            | ItemKind::Spear
            | ItemKind::Trident
            | ItemKind::ShortBow
            | ItemKind::Bow
            | ItemKind::Longbow
            | ItemKind::Crossbow
            | ItemKind::SiegeBallista => DamageType::Piercing,
            ItemKind::Warhammer | ItemKind::Flail => DamageType::Bludgeoning,
            ItemKind::FlamingLongsword => DamageType::Fire,
            ItemKind::FrostLongsword => DamageType::Cold,
            ItemKind::HolyBlade => DamageType::Holy,
            ItemKind::UnholyBlade => DamageType::Unholy,
            ItemKind::RadiantMace => DamageType::Radiant,
            ItemKind::NecroticScythe => DamageType::Necrotic,
            _ => DamageType::Slashing,
        }
    }

    pub(crate) fn weapon_uses_dexterity(self) -> bool {
        matches!(self, ItemKind::RustyDagger | ItemKind::Rapier)
            || self.is_ranged_weapon()
    }

    pub(crate) fn is_light_weapon(self) -> bool {
        matches!(
            self,
            ItemKind::RustyDagger | ItemKind::Rapier | ItemKind::GoblinSword
        )
    }

    pub(crate) fn attack_verb(self) -> &'static str {
        match self {
            ItemKind::RustyDagger => "stabs",
            ItemKind::Rapier | ItemKind::Spear | ItemKind::Trident => "pierces",
            ItemKind::GoblinSword => "hacks",
            ItemKind::Warhammer => "crushes",
            ItemKind::Battleaxe | ItemKind::Claymore => "cleaves",
            ItemKind::Flail => "bashes",
            ItemKind::RadiantMace => "smashes",
            ItemKind::Scythe | ItemKind::NecroticScythe => "reaps",
            ItemKind::ShortBow
            | ItemKind::Bow
            | ItemKind::Longbow
            | ItemKind::Crossbow
            | ItemKind::SiegeBallista => "shoots",
            _ => "slashes",
        }
    }

    /// Base armor class contribution when equipped.
    pub(crate) fn gear_ac(self) -> i32 {
        match self {
            ItemKind::PaddedArmor | ItemKind::Robes => 1,
            ItemKind::LeatherArmor => 2,
            ItemKind::GoblinArmor => 3,
            ItemKind::ChainMail => 4,
            ItemKind::ScaleMail => 4,
            ItemKind::PlateArmor => 6,
            ItemKind::RunicArmor => 7,
            ItemKind::WoodenShield => 1,
            ItemKind::SteelShield => 2,
            ItemKind::TowerShield => 3,
            ItemKind::LeatherCap => 0,
            ItemKind::IronHelmet | ItemKind::HelmOfInsight => 1,
            ItemKind::GreatHelm => 2,
            ItemKind::CopperRing | ItemKind::CopperEarring => 1,
            ItemKind::EarringOfWarding | ItemKind::RingOfWarding => 2,
            ItemKind::LeatherTrousers
            | ItemKind::ClothGloves
            | ItemKind::LeatherGloves
            | ItemKind::LeatherBoots => 0,
            ItemKind::GauntletsOfStrength
            | ItemKind::StuddedTrousers
            | ItemKind::IronBoots => 1,
            ItemKind::ClothTrousers
            | ItemKind::SoftBoots
            | ItemKind::ElvenBoots
            | ItemKind::BootsOfSwiftness => 0,
            _ => 0,
        }
    }

    /// Extra AC (or penalty) against a specific damage type while worn.
    pub(crate) fn ac_modifier_vs(self, damage_type: DamageType) -> i32 {
        use DamageType::*;
        match (self, damage_type) {
            (ItemKind::PaddedArmor | ItemKind::Robes, Cold) => 1,
            (ItemKind::PaddedArmor | ItemKind::Robes, Fire) => -1,
            (ItemKind::LeatherArmor, Bludgeoning) => 1,
            (ItemKind::LeatherArmor, Fire) => -1,
            (ItemKind::ChainMail, Slashing) => 2,
            (ItemKind::ChainMail, Bludgeoning) => -2,
            (ItemKind::PlateArmor, Slashing) => 2,
            (ItemKind::PlateArmor, Piercing) => 1,
            (ItemKind::PlateArmor, Bludgeoning) => -2,
            (ItemKind::RunicArmor, Fire) | (ItemKind::RunicArmor, Cold) => 2,
            (ItemKind::RunicArmor, Unholy) => -1,
            (ItemKind::GoblinArmor, Piercing) => 1,
            (ItemKind::GoblinArmor, Holy) => -1,
            (ItemKind::WoodenShield, Piercing) => 1,
            (ItemKind::WoodenShield, Fire) => -1,
            (ItemKind::SteelShield, Slashing) | (ItemKind::SteelShield, Piercing) => 1,
            (ItemKind::SteelShield, Bludgeoning) => -1,
            (ItemKind::LeatherCap, Cold) => 1,
            (ItemKind::LeatherCap, Fire) => -1,
            (ItemKind::IronHelmet, Slashing) => 1,
            (ItemKind::IronHelmet, Bludgeoning) => -1,
            (ItemKind::ScaleMail, Slashing) => 1,
            (ItemKind::ScaleMail, Piercing) => -1,
            (ItemKind::TowerShield, Piercing) => 2,
            (ItemKind::TowerShield, Slashing) => 1,
            (ItemKind::TowerShield, Bludgeoning) => -2,
            (ItemKind::GreatHelm, Slashing) => 1,
            (ItemKind::GreatHelm, Piercing) => -1,
            _ => 0,
        }
    }

    /// Flat damage soaked from the first points of a specific damage type.
    pub(crate) fn soak_vs(self, damage_type: DamageType) -> i32 {
        use DamageType::*;
        match (self, damage_type) {
            (ItemKind::PaddedArmor | ItemKind::Robes, Cold) => 1,
            (ItemKind::ChainMail, Slashing) => 1,
            (ItemKind::PlateArmor, Slashing) | (ItemKind::PlateArmor, Piercing) => 1,
            (ItemKind::RunicArmor, Fire)
            | (ItemKind::RunicArmor, Cold)
            | (ItemKind::RunicArmor, Necrotic) => 1,
            (ItemKind::ScaleMail, Slashing) | (ItemKind::TowerShield, Piercing) => 1,
            _ => 0,
        }
    }

    /// Heaviest armor category: 0 light, 1 medium, 2 heavy.
    pub(crate) fn armor_weight(self) -> u8 {
        match self {
            ItemKind::PlateArmor | ItemKind::RunicArmor | ItemKind::TowerShield => 2,
            ItemKind::ScaleMail
            | ItemKind::GreatHelm
            | ItemKind::ChainMail
            | ItemKind::GoblinArmor
            | ItemKind::SteelShield
            | ItemKind::IronHelmet
            | ItemKind::IronBoots
            | ItemKind::StuddedTrousers => 1,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct UniqueDef {
    pub(crate) id: u8,
    pub(crate) name: &'static str,
    pub(crate) base: ItemKind,
    pub(crate) bonus: u8,
    pub(crate) damage_type: DamageType,
    pub(crate) min_depth: u32,
    pub(crate) description: &'static str,
}

pub(crate) const UNIQUE_ITEMS: [UniqueDef; 26] = [
    UniqueDef {
        id: 1,
        name: "Restbringer",
        base: ItemKind::SteelLongsword,
        bonus: 2,
        damage_type: DamageType::Holy,
        min_depth: 4,
        description: "A gleaming longsword whose edge burns with holy light against the unholy.",
    },
    UniqueDef {
        id: 2,
        name: "Frostfang",
        base: ItemKind::Rapier,
        bonus: 2,
        damage_type: DamageType::Cold,
        min_depth: 4,
        description: "A slender rapier rimed in perpetual frost that freezes what it pierces.",
    },
    UniqueDef {
        id: 3,
        name: "Emberbrand",
        base: ItemKind::IronLongsword,
        bonus: 2,
        damage_type: DamageType::Fire,
        min_depth: 3,
        description: "A longsword wreathed in banked flame that scorches every foe it strikes.",
    },
    UniqueDef {
        id: 4,
        name: "Grimhold",
        base: ItemKind::Warhammer,
        bonus: 2,
        damage_type: DamageType::Unholy,
        min_depth: 5,
        description: "A brutal warhammer forged in the dark and hungry for desecration.",
    },
    UniqueDef {
        id: 5,
        name: "Nightreaver",
        base: ItemKind::Scythe,
        bonus: 2,
        damage_type: DamageType::Necrotic,
        min_depth: 6,
        description: "A black scythe that reaps souls and drinks their fading life.",
    },
    UniqueDef {
        id: 6,
        name: "Dawnbreaker",
        base: ItemKind::Warhammer,
        bonus: 3,
        damage_type: DamageType::Radiant,
        min_depth: 7,
        description: "A radiant warhammer that blazes like sunrise when it crushes the wicked.",
    },
    UniqueDef {
        id: 7,
        name: "Aegis of Dawn",
        base: ItemKind::TowerShield,
        bonus: 2,
        damage_type: DamageType::Holy,
        min_depth: 5,
        description: "A tower shield said to have sheltered a dawnlit saint from a thousand blows.",
    },
    UniqueDef {
        id: 8,
        name: "Wyrmscale",
        base: ItemKind::ScaleMail,
        bonus: 3,
        damage_type: DamageType::Fire,
        min_depth: 6,
        description: "Scale armor hammered from a wyrm's hide and tempered in dragonfire.",
    },
    UniqueDef {
        id: 9,
        name: "Excalibur",
        base: ItemKind::SteelLongsword,
        bonus: 3,
        damage_type: DamageType::Holy,
        min_depth: 7,
        description: "The legendary sword of British kings, said to shine with holy light against the wicked.",
    },
    UniqueDef {
        id: 10,
        name: "Gungnir",
        base: ItemKind::Spear,
        bonus: 3,
        damage_type: DamageType::Piercing,
        min_depth: 7,
        description: "The Allfather's spear from Norse myth, said to strike true no matter how it is thrown.",
    },
    UniqueDef {
        id: 11,
        name: "Mjolnir",
        base: ItemKind::Warhammer,
        bonus: 3,
        damage_type: DamageType::Radiant,
        min_depth: 8,
        description: "The thunder hammer of Norse legend, crackling with radiant storm-light.",
    },
    UniqueDef {
        id: 12,
        name: "Kusanagi",
        base: ItemKind::SteelLongsword,
        bonus: 3,
        damage_type: DamageType::Slashing,
        min_depth: 8,
        description: "The grass-cutting sword of Japanese myth, a sacred blade of the imperial regalia.",
    },
    UniqueDef {
        id: 13,
        name: "Gae Bolg",
        base: ItemKind::Spear,
        bonus: 3,
        damage_type: DamageType::Piercing,
        min_depth: 8,
        description: "The barbed spear of Irish hero Cu Chulainn, fated to wound mortally.",
    },
    UniqueDef {
        id: 14,
        name: "Nandaka",
        base: ItemKind::HolyBlade,
        bonus: 3,
        damage_type: DamageType::Holy,
        min_depth: 8,
        description: "The sacred sword of Hindu tradition, a blade of dharma and light.",
    },
    UniqueDef {
        id: 15,
        name: "Sekhem",
        base: ItemKind::Battleaxe,
        bonus: 3,
        damage_type: DamageType::Radiant,
        min_depth: 8,
        description: "A sun-forged axe of ancient Egypt, blazing with radiant power.",
    },
    UniqueDef {
        id: 16,
        name: "Macuahuitl",
        base: ItemKind::Battleaxe,
        bonus: 3,
        damage_type: DamageType::Slashing,
        min_depth: 7,
        description: "The obsidian-edged war club of Mesoamerica, wickedly sharp and feared by conquistadors.",
    },
    UniqueDef {
        id: 17,
        name: "Voidcaller",
        base: ItemKind::RunedSword,
        bonus: 4,
        damage_type: DamageType::Necrotic,
        min_depth: 9,
        description: "A black runed longsword that whispers with the hunger of the void.",
    },
    UniqueDef {
        id: 18,
        name: "Thunderchild",
        base: ItemKind::Warhammer,
        bonus: 4,
        damage_type: DamageType::Lightning,
        min_depth: 9,
        description: "A storm-forged hammer whose every blow cracks with thunder and lightning.",
    },
    UniqueDef {
        id: 19,
        name: "Sylvan Fang",
        base: ItemKind::Longbow,
        bonus: 4,
        damage_type: DamageType::Piercing,
        min_depth: 9,
        description: "A living longbow of ancient heartwood that never misses its quarry in the wild.",
    },
    UniqueDef {
        id: 20,
        name: "Mooncleaver",
        base: ItemKind::Claymore,
        bonus: 4,
        damage_type: DamageType::Cold,
        min_depth: 9,
        description: "A great claymore forged under a frozen moon, its edge rimed in eternal winter.",
    },
    UniqueDef {
        id: 21,
        name: "Sunfire",
        base: ItemKind::RadiantMace,
        bonus: 4,
        damage_type: DamageType::Radiant,
        min_depth: 9,
        description: "A blazing mace whose radiant head burns like a captured piece of the sun.",
    },
    UniqueDef {
        id: 22,
        name: "Doomspike",
        base: ItemKind::Spear,
        bonus: 4,
        damage_type: DamageType::Unholy,
        min_depth: 9,
        description: "A cruel black spear that drinks the light and leaves only despair in its wake.",
    },
    UniqueDef {
        id: 23,
        name: "Titanhide",
        base: ItemKind::RunicArmor,
        bonus: 4,
        damage_type: DamageType::Holy,
        min_depth: 10,
        description: "Colossal plate armor stitched from the hides of forgotten titans and runed against ruin.",
    },
    UniqueDef {
        id: 24,
        name: "Mirrorwall",
        base: ItemKind::TowerShield,
        bonus: 4,
        damage_type: DamageType::Holy,
        min_depth: 10,
        description: "A tower shield of polished starlight that turns aside even the fiercest assault.",
    },
    UniqueDef {
        id: 25,
        name: "Stormweave",
        base: ItemKind::Robes,
        bonus: 4,
        damage_type: DamageType::Lightning,
        min_depth: 10,
        description: "Enchanted robes woven from storm clouds and lightning thread, crackling with power.",
    },
    UniqueDef {
        id: 26,
        name: "Dragonsoul",
        base: ItemKind::PlateArmor,
        bonus: 4,
        damage_type: DamageType::Fire,
        min_depth: 10,
        description: "Plate armor tempered in a dragon's dying heart, radiating ancient fire.",
    },
];

pub(super) fn myth_def(id: u16) -> Option<&'static MythItemDef> {
    if id == 0 {
        None
    } else {
        MYTH_ITEMS.get(id as usize - 1)
    }
}

pub(super) fn unique_def(id: u8) -> Option<&'static UniqueDef> {
    if id == 0 {
        return None;
    }
    UNIQUE_ITEMS.get(id as usize - 1)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Gear {
    pub(crate) kind: ItemKind,
    /// Magical enhancement, 0 for mundane gear and 1..=5 for magic gear.
    pub(crate) bonus: u8,
    /// Sticky inventory letter (b'a'..=b'z'), or 0 when not in inventory.
    pub(crate) letter: u8,
    /// Unique artifact id (0 for ordinary gear).
    pub(crate) unique: u8,
    /// Imported mythological object id (0 for ordinary gear).
    pub(crate) myth_id: u16,
    /// Patron god whose divine blessing empowers this weapon, if any.
    pub(crate) blessing: Option<God>,
    /// Whether this item's generic magical enhancement (+N) is known.
    pub(crate) bonus_known: bool,
}

impl Gear {
    pub(crate) fn new(kind: ItemKind) -> Self {
        Self { kind, blessing: None, bonus: 0, letter: 0, unique: 0, myth_id: 0, bonus_known: false }
    }

    pub(crate) fn with_bonus(kind: ItemKind, bonus: u8) -> Self {
        // Jewelry carries exactly one fixed effect and never a generic +N.
        // +6 is the highest enhancement that can survive scroll enchantment;
        // random loot still caps at +5.
        let bonus = if kind.is_jewelry() { 0 } else { bonus.min(6) };
        Self { kind, blessing: None, bonus, letter: 0, unique: 0, myth_id: 0, bonus_known: true }
    }

    pub(crate) fn name(&self) -> alloc::string::String {
        if let Some(def) = unique_def(self.unique) {
            return alloc::string::String::from(def.name);
        }
        if let Some(def) = self.myth_def() {
            return alloc::string::String::from(def.name);
        }
        let base = if self.kind.is_identifiable_gear() && self.bonus_known {
            alloc::format!("{} +{}", self.kind.name(), self.bonus)
        } else {
            alloc::string::String::from(self.kind.name())
        };
        if let Some(god) = self.blessing {
            alloc::format!("{} of {}", base, god.label())
        } else {
            base
        }
    }

    pub(crate) fn blessing_to_hit(&self) -> i32 {
        match self.blessing {
            Some(God::Zeus) => 1,
            _ => 0,
        }
    }

    pub(crate) fn blessing_crit_bonus(&self) -> i32 {
        match self.blessing {
            Some(God::Odin) => 3,
            _ => 0,
        }
    }

    pub(crate) fn blessing_extra_damage(
        &self,
        kind: MonsterKind,
        target_asleep: bool,
        target_full: bool,
        below_half: bool,
    ) -> i32 {
        match self.blessing {
            Some(God::Dawnmother) if kind.is_undead() => 2,
            Some(God::Duskfather) if target_asleep => 2,
            Some(God::Ishtar) if target_full => 2,
            Some(God::Hanuman)
                if matches!(
                    kind,
                    MonsterKind::Ogre
                        | MonsterKind::Troll
                        | MonsterKind::FrostTroll
                        | MonsterKind::Oni
                ) =>
            {
                2
            }
            Some(God::Maui) if below_half => 2,
            _ => 0,
        }
    }

    pub(crate) fn blessing_stuns_on_crit(&self) -> bool {
        matches!(self.blessing, Some(God::Shango))
    }

    pub(crate) fn blessing_kill_heal(&self) -> i32 {
        match self.blessing {
            Some(God::Brigid) => 2,
            _ => 0,
        }
    }

    pub(crate) fn blessing_kill_mana(&self) -> i32 {
        match self.blessing {
            Some(God::Quetzalcoatl) => 1,
            _ => 0,
        }
    }

    pub(crate) fn needs_identification(&self) -> bool {
        self.kind.is_identifiable_gear() && !self.is_named() && !self.bonus_known
    }

    fn active_bonus(&self) -> i32 {
        if self.is_named() || self.bonus_known {
            self.bonus as i32
        } else {
            0
        }
    }

    pub(crate) fn myth_def(&self) -> Option<&'static MythItemDef> {
        myth_def(self.myth_id)
    }

    pub(crate) fn is_named(&self) -> bool {
        self.unique > 0 || self.myth_id > 0
    }

    pub(crate) fn attribute_bonuses(&self) -> [i32; 6] {
        let mut bonuses = self.kind.attribute_bonuses();
        if let Some(def) = self.myth_def() {
            for (total, extra) in bonuses.iter_mut().zip(def.attributes.iter()) {
                *total += *extra as i32;
            }
        }
        bonuses
    }

    pub(crate) fn sight_bonus(&self) -> i32 {
        let mut bonus = self.kind.sight_bonus();
        if let Some(def) = self.myth_def() {
            bonus += def.sight_bonus as i32;
        }
        bonus
    }

    /// Radius of light contributed by this equipped item. Lanterns are in
    /// `WEAPON_SLOTS`, so a lantern carried in a hand counts here while one
    /// left in the pack does not. Burning weapons also shed a little light.
    pub(crate) fn light_radius(&self) -> i32 {
        let mut radius = self.sight_bonus();
        if self.kind.is_weapon() && self.damage_type() == DamageType::Fire {
            radius += FLAME_LIGHT_RADIUS;
        }
        if self.kind.is_weapon() && self.blessing == Some(God::Ra) {
            radius += 2;
        }
        radius
    }

    pub(crate) fn speed_bonus(&self) -> i32 {
        let mut bonus = self.kind.speed_bonus();
        if let Some(def) = self.myth_def() {
            bonus += def.speed_bonus as i32;
        }
        bonus
    }

    pub(crate) fn search_chance(&self) -> u32 {
        self.kind.search_chance()
    }

    pub(crate) fn hunger_increase_percent(&self) -> u32 {
        self.kind.hunger_increase_percent()
    }

    pub(crate) fn name_with_article(&self) -> alloc::string::String {
        if self.unique > 0 || self.myth_id > 0 {
            self.name()
        } else {
            alloc::format!("{} {}", self.kind.article(), self.name())
        }
    }

    pub(crate) fn myth_gear(id: u16) -> Option<Self> {
        let def = MYTH_ITEMS.get(id as usize - 1)?;
        let bonus = if def.base.is_jewelry() { 0 } else { def.bonus.min(5) };
        let mut gear = Self::with_bonus(def.base, bonus);
        gear.myth_id = id;
        Some(gear)
    }

    pub(crate) fn damage_type(&self) -> DamageType {
        if let Some(def) = unique_def(self.unique) {
            return def.damage_type;
        }
        if let Some(def) = self.myth_def() {
            if let Some(damage_type) = def.damage_type {
                return damage_type;
            }
        }
        self.kind.damage_type()
    }

    pub(crate) fn unique_gear(id: u8) -> Option<Self> {
        let def = unique_def(id)?;
        let mut gear = Self::with_bonus(def.base, def.bonus);
        gear.unique = def.id;
        Some(gear)
    }

    pub(crate) fn ac_bonus(&self) -> i32 {
        if self.kind.is_weapon() || self.kind.is_jewelry() {
            0
        } else {
            self.active_bonus()
        }
    }

    pub(crate) fn to_hit_bonus(&self) -> i32 {
        if self.kind.is_weapon() {
            self.active_bonus()
        } else {
            0
        }
    }

    pub(crate) fn damage_bonus(&self) -> i32 {
        if self.kind.is_weapon() {
            self.active_bonus()
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) kind: ItemKind,
    pub(crate) amount: u16,
    pub(crate) bonus: u8,
    pub(crate) unique: u8,
    pub(crate) myth_id: u16,
    pub(crate) blessing: Option<God>,
    pub(crate) bonus_known: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chest {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) contents: Vec<Item>,
}

impl Item {
    pub(super) fn myth_def(&self) -> Option<&'static MythItemDef> {
        myth_def(self.myth_id)
    }

    pub(super) fn is_myth_food(&self) -> bool {
        self.myth_def().map(|def| def.food).unwrap_or(false)
    }

    pub(super) fn glyph(&self) -> u8 {
        if self.is_myth_food() {
            b'%'
        } else {
            self.kind.glyph()
        }
    }

    pub(super) fn gear(&self) -> Option<Gear> {
        if self.kind.is_gear() {
            let mut gear = Gear::with_bonus(self.kind, self.bonus);
            gear.unique = self.unique;
            gear.myth_id = self.myth_id;
            gear.blessing = self.blessing;
            gear.bonus_known = self.bonus_known;
            Some(gear)
        } else {
            None
        }
    }
}

pub(super) const RING_OF_SEEKING_SEARCH_CHANCE: u32 = 10;

/// Possible gibberish labels for unidentified scrolls. Each new game assigns
/// distinct entries at random to each scroll spell and stores that mapping in
/// the save.
pub(crate) const SCROLL_LABELS: [&str; 10] = [
    "AB RACA DABRA",
    "KAZAM ZOT BAM",
    "XYZZY PHLORP",
    "HOCUS POCUS",
    "FIZZLE WAZZLE",
    "GLORP ZANZIBAR",
    "BIBBIDI BOBBIDI",
    "RAZZMATAZZ FOOM",
    "WIBBLE WOBBLE",
    "MUMBO JUMBO",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PotionStack {
    pub(crate) kind: ItemKind,
    pub(crate) count: u16,
    pub(crate) letter: u8,
    pub(crate) myth_id: u16,
}

impl PotionStack {
    pub(crate) fn name(self) -> alloc::string::String {
        if let Some(def) = myth_def(self.myth_id) {
            if self.count == 1 {
                return alloc::string::String::from(def.name);
            }
            return alloc::format!("{} {}", self.count, def.name);
        }
        if self.count == 1 {
            alloc::string::String::from(self.kind.name())
        } else {
            let name = match self.kind {
                ItemKind::Potion => "healing potions",
                ItemKind::CurePoisonPotion => "potions of cure poison",
                ItemKind::CureDiseasePotion => "potions of cure disease",
                _ => self.kind.name(),
            };
            alloc::format!("{} {}", self.count, name)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScrollStack {
    pub(crate) kind: ItemKind,
    pub(crate) count: u16,
    pub(crate) letter: u8,
}

impl ScrollStack {
    pub(crate) fn name(self, identified: bool, label: &str) -> alloc::string::String {
        if self.count == 1 {
            if identified {
                alloc::format!("scroll of {}", self.kind.spell_name())
            } else {
                alloc::format!("scroll labeled {}", label)
            }
        } else if identified {
            alloc::format!("{} scrolls of {}", self.count, self.kind.spell_name())
        } else {
            alloc::format!("{} scrolls labeled {}", self.count, label)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FoodStack {
    pub(crate) kind: ItemKind,
    pub(crate) count: u16,
    pub(crate) letter: u8,
    pub(crate) myth_id: u16,
}

impl FoodStack {
    pub(crate) fn name(self) -> alloc::string::String {
        if let Some(def) = myth_def(self.myth_id) {
            if self.count == 1 {
                return alloc::string::String::from(def.name);
            }
            return alloc::format!("{} {}", self.count, def.name);
        }
        if self.count == 1 {
            alloc::string::String::from(self.kind.name())
        } else {
            alloc::format!("{} {}", self.count, self.kind.food_plural_name())
        }
    }
}
