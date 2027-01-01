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
    GreaterHealingPotion = 91,
    AntidoteDraught = 92,
    HeartyStew = 93,
    Jar = 94,
    MeatRodent = 95,
    MeatBeast = 96,
    MeatDrake = 97,
    MeatHumanoid = 98,
    MeatAberration = 99,
    CookedRodent = 100,
    CookedBeast = 101,
    CookedDrake = 102,
    CookedHumanoid = 103,
    CookedAberration = 104,
    ScrollRecall = 105,
}

pub(crate) const SLOT_COUNT: usize = 11;
pub(crate) const MAX_CARRY: usize = 8;

/// What an item is for. This decides how it is picked up, used, and listed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ItemCategory {
    Gold,
    Potion,
    Scroll,
    Food,
    Weapon,
    /// Body armor, shields, and everything else worn for protection.
    Armor,
    Jewelry,
    Light,
    Jar,
}

/// Everything the rules need to know about one kind of item. To add an item,
/// add its `ItemKind` and one entry at the same position in `ITEMS`.
pub(super) struct ItemDef {
    pub(super) kind: ItemKind,
    pub(super) category: ItemCategory,
    pub(super) glyph: u8,
    pub(super) name: &'static str,
    /// Name for a stack of several; empty when the item does not stack.
    pub(super) plural: &'static str,
    /// Natural indefinite article or phrase for messages such as pickups.
    pub(super) article: &'static str,
    /// Weight in abstract encumbrance units. A pile of gold is counted per
    /// 100 coins when carried.
    pub(super) weight: i32,
    pub(super) min_depth: u32,
    pub(super) slots: &'static [GearSlot],
    /// Obviously magical, even before it is identified.
    pub(super) magic: bool,
    pub(super) nutrition: i32,
    /// Effect of a scroll, once identified.
    pub(super) spell: &'static str,
    /// Bonuses to STR, DEX, CON, INT, WIS, CHA while equipped.
    pub(super) attributes: [i32; 6],
    pub(super) sight_bonus: i32,
    /// Speed bonus in tenths (2 = +0.2).
    pub(super) speed_bonus: i32,
    /// Percentage chance each turn to perform a free search.
    pub(super) search_chance: u32,
    /// Percentage increase to hunger while worn.
    pub(super) hunger_percent: u32,
    pub(super) dice: Dice,
    pub(super) critical_multiplier: i32,
    pub(super) damage_type: DamageType,
    pub(super) uses_dexterity: bool,
    pub(super) light: bool,
    pub(super) verb: &'static str,
    pub(super) ranged: Option<RangedProfile>,
    /// Base armor class contribution when equipped.
    pub(super) armor_class: i32,
    /// Extra armor class (or penalty) against specific damage types.
    pub(super) armor_class_vs: &'static [(DamageType, i32)],
    /// Flat damage soaked from specific damage types.
    pub(super) soak_vs: &'static [(DamageType, i32)],
    /// Heaviest armor category: 0 light, 1 medium, 2 heavy.
    pub(super) armor_weight: u8,
}

/// Defaults that the templates and entries below build on. The weapon values
/// are those of bare hands.
const PLAIN: ItemDef = ItemDef {
    kind: ItemKind::Gold,
    category: ItemCategory::Gold,
    glyph: b' ',
    name: "",
    plural: "",
    article: "a",
    weight: 1,
    min_depth: 1,
    slots: &[],
    magic: false,
    nutrition: 0,
    spell: "",
    attributes: [0; 6],
    sight_bonus: 0,
    speed_bonus: 0,
    search_chance: 0,
    hunger_percent: 0,
    dice: Dice::new(1, 2),
    critical_multiplier: 2,
    damage_type: DamageType::Slashing,
    uses_dexterity: false,
    light: false,
    verb: "slashes",
    ranged: None,
    armor_class: 0,
    armor_class_vs: &[],
    soak_vs: &[],
    armor_weight: 0,
};

const POTION: ItemDef = ItemDef {
    category: ItemCategory::Potion,
    glyph: b'!',
    ..PLAIN
};

const WEAPON: ItemDef = ItemDef {
    category: ItemCategory::Weapon,
    slots: &[GearSlot::RightHand, GearSlot::LeftHand],
    glyph: b')',
    ..PLAIN
};

const SHIELD: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::LeftHand],
    glyph: b')',
    ..PLAIN
};

const HELMET: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::Head],
    glyph: b'[',
    weight: 2,
    ..PLAIN
};

const EARRING: ItemDef = ItemDef {
    category: ItemCategory::Jewelry,
    slots: &[GearSlot::LeftEarring, GearSlot::RightEarring],
    glyph: b'=',
    article: "an",
    weight: 0,
    ..PLAIN
};

const ARMOR: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::Armor],
    glyph: b'[',
    article: "a suit of",
    ..PLAIN
};

const RING: ItemDef = ItemDef {
    category: ItemCategory::Jewelry,
    slots: &[GearSlot::LeftRing, GearSlot::RightRing],
    glyph: b'=',
    weight: 0,
    ..PLAIN
};

const GLOVES: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::Gloves],
    glyph: b']',
    article: "a pair of",
    ..PLAIN
};

const TROUSERS: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::Trousers],
    glyph: b']',
    article: "a pair of",
    ..PLAIN
};

const BOOTS: ItemDef = ItemDef {
    category: ItemCategory::Armor,
    slots: &[GearSlot::Boots],
    glyph: b']',
    article: "a pair of",
    ..PLAIN
};

const SCROLL: ItemDef = ItemDef {
    category: ItemCategory::Scroll,
    glyph: b'?',
    ..PLAIN
};

const FOOD: ItemDef = ItemDef {
    category: ItemCategory::Food,
    glyph: b'%',
    ..PLAIN
};

const BOW: ItemDef = ItemDef {
    category: ItemCategory::Weapon,
    slots: &[GearSlot::RightHand, GearSlot::LeftHand],
    glyph: b')',
    uses_dexterity: true,
    verb: "shoots",
    ..PLAIN
};

/// Indexed by `ItemKind`, so the order must match the enum.
pub(super) static ITEMS: [ItemDef; 106] = [
    ItemDef { kind: ItemKind::Potion, name: "healing potion", plural: "healing potions", ..POTION },
    ItemDef { kind: ItemKind::Gold, name: "gold", category: ItemCategory::Gold, glyph: b'$', ..PLAIN },
    ItemDef {
        kind: ItemKind::RustyDagger, name: "rusty dagger", dice: Dice::new(1, 4),
        damage_type: DamageType::Piercing, uses_dexterity: true, light: true, verb: "stabs",
        ..WEAPON
    },
    ItemDef {
        kind: ItemKind::IronLongsword, name: "iron longsword", article: "an", weight: 3,
        min_depth: 2, dice: Dice::new(1, 8), ..WEAPON
    },
    ItemDef {
        kind: ItemKind::SteelLongsword, name: "steel longsword", weight: 3, min_depth: 4,
        dice: Dice::new(1, 10), ..WEAPON
    },
    ItemDef {
        kind: ItemKind::SilveredSword, name: "silvered sword", weight: 3, min_depth: 6,
        dice: Dice::new(1, 10), ..WEAPON
    },
    ItemDef {
        kind: ItemKind::RunedSword, name: "runed longsword", weight: 3, min_depth: 8, magic: true,
        dice: Dice::new(1, 12), ..WEAPON
    },
    ItemDef {
        kind: ItemKind::WoodenShield, name: "wooden shield", weight: 2, armor_class: 1,
        armor_class_vs: &[(DamageType::Piercing, 1), (DamageType::Fire, -1)], ..SHIELD
    },
    ItemDef {
        kind: ItemKind::SteelShield, name: "steel shield", weight: 3, min_depth: 3, armor_class: 2,
        armor_weight: 1,
        armor_class_vs: &[(DamageType::Slashing, 1), (DamageType::Piercing, 1), (DamageType::Bludgeoning, -1)],
        ..SHIELD
    },
    ItemDef {
        kind: ItemKind::LeatherCap, name: "leather cap", weight: 1,
        armor_class_vs: &[(DamageType::Fire, -1), (DamageType::Cold, 1)], ..HELMET
    },
    ItemDef {
        kind: ItemKind::IronHelmet, name: "iron helmet", article: "an", min_depth: 3,
        armor_class: 1, armor_weight: 1,
        armor_class_vs: &[(DamageType::Slashing, 1), (DamageType::Bludgeoning, -1)], ..HELMET
    },
    ItemDef {
        kind: ItemKind::HelmOfInsight, name: "helm of insight", min_depth: 7,
        attributes: [0, 0, 0, 1, 1, 0], magic: true, armor_class: 1, ..HELMET
    },
    ItemDef {
        kind: ItemKind::CopperEarring, name: "earring of protection", hunger_percent: 5,
        armor_class: 1, ..EARRING
    },
    ItemDef {
        kind: ItemKind::SilverEarring, name: "earring of dexterity", min_depth: 2,
        attributes: [0, 1, 0, 0, 0, 0], hunger_percent: 5, ..EARRING
    },
    ItemDef {
        kind: ItemKind::RubyEarring, name: "earring of charisma", min_depth: 3,
        attributes: [0, 0, 0, 0, 0, 1], hunger_percent: 5, ..EARRING
    },
    ItemDef {
        kind: ItemKind::PaddedArmor, name: "padded armor", weight: 3, armor_class: 1,
        armor_class_vs: &[(DamageType::Fire, -1), (DamageType::Cold, 1)],
        soak_vs: &[(DamageType::Cold, 1)], ..ARMOR
    },
    ItemDef {
        kind: ItemKind::LeatherArmor, name: "leather armor", weight: 4, min_depth: 2,
        armor_class: 2, armor_class_vs: &[(DamageType::Bludgeoning, 1), (DamageType::Fire, -1)],
        ..ARMOR
    },
    ItemDef {
        kind: ItemKind::ChainMail, name: "chain mail", weight: 6, min_depth: 4, armor_class: 4,
        armor_weight: 1,
        armor_class_vs: &[(DamageType::Slashing, 2), (DamageType::Bludgeoning, -2)],
        soak_vs: &[(DamageType::Slashing, 1)], ..ARMOR
    },
    ItemDef {
        kind: ItemKind::PlateArmor, name: "plate armor", weight: 9, min_depth: 6, armor_class: 6,
        armor_weight: 2,
        armor_class_vs: &[(DamageType::Slashing, 2), (DamageType::Piercing, 1), (DamageType::Bludgeoning, -2)],
        soak_vs: &[(DamageType::Slashing, 1), (DamageType::Piercing, 1)], ..ARMOR
    },
    ItemDef {
        kind: ItemKind::RunicArmor, name: "runic plate armor", weight: 9, min_depth: 8, magic: true,
        armor_class: 7, armor_weight: 2,
        armor_class_vs: &[(DamageType::Fire, 2), (DamageType::Cold, 2), (DamageType::Unholy, -1)],
        soak_vs: &[(DamageType::Fire, 1), (DamageType::Cold, 1), (DamageType::Necrotic, 1)],
        ..ARMOR
    },
    ItemDef {
        kind: ItemKind::CopperRing, name: "ring of protection", hunger_percent: 5, armor_class: 1,
        ..RING
    },
    ItemDef {
        kind: ItemKind::SilverRing, name: "ring of dexterity", min_depth: 2,
        attributes: [0, 1, 0, 0, 0, 0], hunger_percent: 5, ..RING
    },
    ItemDef {
        kind: ItemKind::GoldRing, name: "ring of fortitude", min_depth: 3,
        attributes: [0, 0, 1, 0, 0, 0], hunger_percent: 5, ..RING
    },
    ItemDef {
        kind: ItemKind::RubyRing, name: "ring of insight", min_depth: 6,
        attributes: [0, 0, -1, 2, 0, 0], hunger_percent: 15, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfPower, name: "ring of strength", min_depth: 6,
        attributes: [2, -1, 0, 0, 0, 0], hunger_percent: 15, ..RING
    },
    ItemDef { kind: ItemKind::ClothGloves, name: "cloth gloves", ..GLOVES },
    ItemDef { kind: ItemKind::LeatherGloves, name: "leather gloves", min_depth: 2, ..GLOVES },
    ItemDef {
        kind: ItemKind::GauntletsOfStrength, name: "gauntlets of strength", weight: 2, min_depth: 6,
        attributes: [2, 0, 0, 0, 0, 0], magic: true, armor_class: 1, ..GLOVES
    },
    ItemDef { kind: ItemKind::ClothTrousers, name: "cloth trousers", ..TROUSERS },
    ItemDef { kind: ItemKind::LeatherTrousers, name: "leather trousers", min_depth: 2, ..TROUSERS },
    ItemDef {
        kind: ItemKind::StuddedTrousers, name: "studded trousers", weight: 2, min_depth: 3,
        armor_class: 1, armor_weight: 1, ..TROUSERS
    },
    ItemDef { kind: ItemKind::SoftBoots, name: "soft boots", ..BOOTS },
    ItemDef { kind: ItemKind::LeatherBoots, name: "leather boots", min_depth: 2, ..BOOTS },
    ItemDef {
        kind: ItemKind::IronBoots, name: "iron boots", weight: 2, min_depth: 4, armor_class: 1,
        armor_weight: 1, ..BOOTS
    },
    ItemDef {
        kind: ItemKind::ElvenBoots, name: "elven boots", min_depth: 7,
        attributes: [0, 1, 0, 0, 0, 0], magic: true, ..BOOTS
    },
    ItemDef {
        kind: ItemKind::GoblinSword, name: "goblin sword", weight: 2, min_depth: 2,
        dice: Dice::new(1, 8), light: true, verb: "hacks", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::GoblinArmor, name: "goblin armor", weight: 4, min_depth: 2, armor_class: 3,
        armor_weight: 1, armor_class_vs: &[(DamageType::Piercing, 1), (DamageType::Holy, -1)],
        ..ARMOR
    },
    ItemDef {
        kind: ItemKind::Rapier, name: "rapier", weight: 2, min_depth: 3, dice: Dice::new(1, 6),
        damage_type: DamageType::Piercing, uses_dexterity: true, light: true, verb: "pierces",
        ..WEAPON
    },
    ItemDef {
        kind: ItemKind::ShortSword, name: "short sword", weight: 2, min_depth: 2,
        dice: Dice::new(1, 6), damage_type: DamageType::Piercing, ..WEAPON
    },
    ItemDef {
        kind: ItemKind::EarringOfLight, name: "earring of light", min_depth: 3, sight_bonus: 3,
        hunger_percent: 5, ..EARRING
    },
    ItemDef {
        kind: ItemKind::RingOfWisdom, name: "ring of wisdom", min_depth: 3,
        attributes: [0, 0, 0, 0, 1, 0], hunger_percent: 5, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfPresence, name: "ring of presence", min_depth: 6,
        attributes: [0, 0, 0, -1, 0, 2], hunger_percent: 15, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfLight, name: "ring of light", min_depth: 4, sight_bonus: 3,
        hunger_percent: 5, ..RING
    },
    ItemDef {
        kind: ItemKind::Scythe, name: "scythe", weight: 4, min_depth: 4, dice: Dice::new(1, 10),
        critical_multiplier: 3, verb: "reaps", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::CurePoisonPotion, name: "potion of cure poison",
        plural: "potions of cure poison", min_depth: 2, ..POTION
    },
    ItemDef {
        kind: ItemKind::CureDiseasePotion, name: "potion of cure disease",
        plural: "potions of cure disease", min_depth: 3, ..POTION
    },
    ItemDef {
        kind: ItemKind::BootsOfSwiftness, name: "boots of swiftness", article: "a pair of", min_depth: 6,
        magic: true, speed_bonus: 2, ..BOOTS
    },
    ItemDef {
        kind: ItemKind::RingOfHaste, name: "ring of haste", min_depth: 7, speed_bonus: 2,
        hunger_percent: 25, ..RING
    },
    ItemDef {
        kind: ItemKind::FlamingLongsword, name: "flaming longsword", weight: 3, min_depth: 6,
        magic: true, dice: Dice::new(1, 8), damage_type: DamageType::Fire, ..WEAPON
    },
    ItemDef {
        kind: ItemKind::FrostLongsword, name: "frost longsword", weight: 3, min_depth: 6,
        magic: true, dice: Dice::new(1, 8), damage_type: DamageType::Cold, ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Warhammer, name: "warhammer", weight: 4, min_depth: 2,
        dice: Dice::new(1, 8), damage_type: DamageType::Bludgeoning, verb: "crushes", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::HolyBlade, name: "holy blade", weight: 4, min_depth: 7, magic: true,
        dice: Dice::new(1, 10), damage_type: DamageType::Holy, ..WEAPON
    },
    ItemDef {
        kind: ItemKind::UnholyBlade, name: "unholy blade", weight: 4, min_depth: 7, magic: true,
        dice: Dice::new(1, 10), damage_type: DamageType::Unholy, ..WEAPON
    },
    ItemDef {
        kind: ItemKind::RadiantMace, name: "radiant mace", weight: 4, min_depth: 4, magic: true,
        sight_bonus: 1, dice: Dice::new(1, 8), damage_type: DamageType::Radiant, verb: "smashes",
        ..WEAPON
    },
    ItemDef {
        kind: ItemKind::NecroticScythe, name: "necrotic scythe", weight: 4, min_depth: 8,
        magic: true, dice: Dice::new(1, 10), critical_multiplier: 3,
        damage_type: DamageType::Necrotic, verb: "reaps", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Battleaxe, name: "battleaxe", weight: 4, min_depth: 4, magic: true,
        dice: Dice::new(1, 10), verb: "cleaves", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Flail, name: "flail", weight: 4, min_depth: 4, magic: true,
        dice: Dice::new(1, 8), damage_type: DamageType::Bludgeoning, verb: "bashes", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::ScaleMail, name: "scale mail", weight: 6, min_depth: 2, armor_class: 4,
        armor_weight: 1, armor_class_vs: &[(DamageType::Slashing, 1), (DamageType::Piercing, -1)],
        soak_vs: &[(DamageType::Slashing, 1)], ..ARMOR
    },
    ItemDef {
        kind: ItemKind::TowerShield, name: "tower shield", weight: 5, min_depth: 4, armor_class: 3,
        armor_weight: 2,
        armor_class_vs: &[(DamageType::Slashing, 1), (DamageType::Piercing, 2), (DamageType::Bludgeoning, -2)],
        soak_vs: &[(DamageType::Piercing, 1)], ..SHIELD
    },
    ItemDef {
        kind: ItemKind::GreatHelm, name: "great helm", min_depth: 4, armor_class: 2,
        armor_weight: 1, armor_class_vs: &[(DamageType::Slashing, 1), (DamageType::Piercing, -1)],
        ..HELMET
    },
    ItemDef {
        kind: ItemKind::Spear, name: "spear", weight: 3, min_depth: 2, dice: Dice::new(1, 8),
        damage_type: DamageType::Piercing, verb: "pierces", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Trident, name: "trident", weight: 3, min_depth: 4, dice: Dice::new(1, 10),
        damage_type: DamageType::Piercing, verb: "pierces", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Claymore, name: "claymore", weight: 5, min_depth: 6, dice: Dice::new(1, 12),
        verb: "cleaves", ..WEAPON
    },
    ItemDef {
        kind: ItemKind::Robes, name: "robes", min_depth: 2, armor_class: 1,
        armor_class_vs: &[(DamageType::Fire, -1), (DamageType::Cold, 1)],
        soak_vs: &[(DamageType::Cold, 1)], ..ARMOR
    },
    ItemDef {
        kind: ItemKind::Lantern, name: "lantern", category: ItemCategory::Light,
        slots: &[GearSlot::RightHand, GearSlot::LeftHand], glyph: b'(', weight: 2, sight_bonus: 5,
        ..PLAIN
    },
    ItemDef {
        kind: ItemKind::ScrollEnchantArmor, name: "unidentified scroll", spell: "enchant armor",
        min_depth: 2, ..SCROLL
    },
    ItemDef {
        kind: ItemKind::ScrollDestroyArmor, name: "unidentified scroll", spell: "destroy armor",
        min_depth: 3, ..SCROLL
    },
    ItemDef {
        kind: ItemKind::FoodRation, name: "food ration", plural: "food rations", nutrition: 400,
        ..FOOD
    },
    ItemDef {
        kind: ItemKind::FoodBread, name: "loaf of bread", plural: "loaves of bread", nutrition: 250,
        ..FOOD
    },
    ItemDef {
        kind: ItemKind::FoodCheese, name: "wheel of cheese", plural: "wheels of cheese",
        nutrition: 300, ..FOOD
    },
    ItemDef { kind: ItemKind::FoodApple, name: "red apple", plural: "red apples", nutrition: 120, ..FOOD },
    ItemDef {
        kind: ItemKind::FoodJerky, name: "strip of jerky", plural: "strips of jerky",
        nutrition: 200, ..FOOD
    },
    ItemDef {
        kind: ItemKind::FoodMeat, name: "raw meat", plural: "portions of raw meat", article: "some",
        nutrition: 200, ..FOOD
    },
    ItemDef {
        kind: ItemKind::ShortBow, name: "short bow", weight: 2, min_depth: 2, dice: Dice::new(1, 6),
        damage_type: DamageType::Piercing,
        ranged: Some(RangedProfile { min_range: 1, ideal_min: 2, ideal_max: 4, max_range: 6 }),
        ..BOW
    },
    ItemDef {
        kind: ItemKind::Bow, name: "bow", weight: 3, min_depth: 3, dice: Dice::new(1, 8),
        damage_type: DamageType::Piercing,
        ranged: Some(RangedProfile { min_range: 1, ideal_min: 3, ideal_max: 5, max_range: 7 }),
        ..BOW
    },
    ItemDef {
        kind: ItemKind::Longbow, name: "longbow", weight: 4, min_depth: 4, dice: Dice::new(1, 10),
        damage_type: DamageType::Piercing,
        ranged: Some(RangedProfile { min_range: 1, ideal_min: 4, ideal_max: 6, max_range: 9 }),
        ..BOW
    },
    ItemDef {
        kind: ItemKind::Crossbow, name: "crossbow", weight: 4, min_depth: 4, dice: Dice::new(1, 10),
        damage_type: DamageType::Piercing,
        ranged: Some(RangedProfile { min_range: 1, ideal_min: 2, ideal_max: 6, max_range: 8 }),
        ..BOW
    },
    ItemDef {
        kind: ItemKind::SiegeBallista, name: "siege ballista", weight: 12, min_depth: 7,
        dice: Dice::new(2, 8), damage_type: DamageType::Piercing,
        ranged: Some(RangedProfile { min_range: 3, ideal_min: 4, ideal_max: 8, max_range: 10 }),
        ..BOW
    },
    ItemDef {
        kind: ItemKind::ScrollEnchantWeapon, name: "unidentified scroll", spell: "enchant weapon",
        min_depth: 2, ..SCROLL
    },
    ItemDef {
        kind: ItemKind::ScrollDestroyWeapon, name: "unidentified scroll", spell: "destroy weapon",
        min_depth: 3, ..SCROLL
    },
    ItemDef { kind: ItemKind::ScrollIdentify, name: "unidentified scroll", spell: "identify", ..SCROLL },
    ItemDef {
        kind: ItemKind::EarringOfFortitude, name: "earring of fortitude", min_depth: 3,
        attributes: [0, 0, 1, 0, 0, 0], hunger_percent: 5, ..EARRING
    },
    ItemDef {
        kind: ItemKind::EarringOfInsight, name: "earring of insight", min_depth: 4,
        attributes: [0, 0, 0, 1, 0, 0], hunger_percent: 8, ..EARRING
    },
    ItemDef {
        kind: ItemKind::EarringOfWisdom, name: "earring of wisdom", min_depth: 4,
        attributes: [0, 0, 0, 0, 1, 0], hunger_percent: 8, ..EARRING
    },
    ItemDef {
        kind: ItemKind::EarringOfStrength, name: "earring of strength", min_depth: 4,
        attributes: [1, 0, 0, 0, 0, 0], hunger_percent: 8, ..EARRING
    },
    ItemDef {
        kind: ItemKind::EarringOfWarding, name: "earring of warding", min_depth: 5,
        hunger_percent: 10, armor_class: 2, ..EARRING
    },
    ItemDef {
        kind: ItemKind::RingOfFocus, name: "ring of focus", min_depth: 4,
        attributes: [0, 0, 0, 1, 0, 0], hunger_percent: 8, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfWarding, name: "ring of warding", min_depth: 5, hunger_percent: 10,
        armor_class: 2, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfTheSage, name: "ring of the sage", min_depth: 6,
        attributes: [-1, 0, 0, 1, 1, 0], hunger_percent: 15, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfVigor, name: "ring of vigor", min_depth: 6,
        attributes: [1, -1, 1, 0, 0, 0], hunger_percent: 15, ..RING
    },
    ItemDef {
        kind: ItemKind::RingOfSeeking, name: "ring of seeking", min_depth: 5,
        search_chance: RING_OF_SEEKING_SEARCH_CHANCE, hunger_percent: 10, ..RING
    },
    ItemDef {
        kind: ItemKind::GreaterHealingPotion, name: "greater healing potion",
        plural: "greater healing potions", min_depth: 4, ..POTION
    },
    ItemDef {
        kind: ItemKind::AntidoteDraught, name: "antidote draught",
        plural: "antidote draughts", min_depth: 4, ..POTION
    },
    ItemDef {
        kind: ItemKind::HeartyStew, name: "hearty stew", plural: "bowls of hearty stew",
        article: "some", nutrition: 600, min_depth: 3, ..FOOD
    },
    ItemDef {
        kind: ItemKind::Jar, name: "jar", plural: "jars", category: ItemCategory::Jar,
        glyph: b'&', weight: 2, min_depth: 3, ..PLAIN
    },
    ItemDef {
        kind: ItemKind::MeatRodent, name: "raw rodent meat", plural: "portions of raw rodent meat",
        article: "some", nutrition: 90, ..FOOD
    },
    ItemDef {
        kind: ItemKind::MeatBeast, name: "raw beast meat", plural: "portions of raw beast meat",
        article: "some", nutrition: 150, ..FOOD
    },
    ItemDef {
        kind: ItemKind::MeatDrake, name: "raw drake meat", plural: "portions of raw drake meat",
        article: "some", nutrition: 170, ..FOOD
    },
    ItemDef {
        kind: ItemKind::MeatHumanoid, name: "raw humanoid meat",
        plural: "portions of raw humanoid meat", article: "some", nutrition: 130, ..FOOD
    },
    ItemDef {
        kind: ItemKind::MeatAberration, name: "raw aberration meat",
        plural: "portions of raw aberration meat", article: "some", nutrition: 110, ..FOOD
    },
    ItemDef {
        kind: ItemKind::CookedRodent, name: "cooked rodent meat",
        plural: "portions of cooked rodent meat", article: "some", nutrition: 210, ..FOOD
    },
    ItemDef {
        kind: ItemKind::CookedBeast, name: "cooked beast meat",
        plural: "portions of cooked beast meat", article: "some", nutrition: 330, ..FOOD
    },
    ItemDef {
        kind: ItemKind::CookedDrake, name: "cooked drake meat",
        plural: "portions of cooked drake meat", article: "some", nutrition: 370, ..FOOD
    },
    ItemDef {
        kind: ItemKind::CookedHumanoid, name: "cooked humanoid meat",
        plural: "portions of cooked humanoid meat", article: "some", nutrition: 290, ..FOOD
    },
    ItemDef {
        kind: ItemKind::CookedAberration, name: "cooked aberration meat",
        plural: "portions of cooked aberration meat", article: "some", nutrition: 250, ..FOOD
    },
    ItemDef {
        kind: ItemKind::ScrollRecall, name: "word of recall scroll",
        spell: "word of recall", min_depth: 3, ..SCROLL
    },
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

impl ItemKind {
    pub(super) fn def(self) -> &'static ItemDef {
        &ITEMS[self as usize]
    }

    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        ITEMS.get(value as usize).map(|def| def.kind)
    }

    pub(crate) fn glyph(self) -> u8 {
        self.def().glyph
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
        } else if matches!(self, ItemKind::GreaterHealingPotion) {
            95
        } else if matches!(self, ItemKind::AntidoteDraught) {
            92
        } else if matches!(self, ItemKind::Jar) {
            96
        } else if matches!(self, ItemKind::Potion) {
            95
        } else {
            97
        }
    }

    pub(crate) fn name(self) -> &'static str {
        self.def().name
    }

    pub(crate) fn plural_name(self) -> &'static str {
        let def = self.def();
        if def.plural.is_empty() { def.name } else { def.plural }
    }

    pub(crate) fn is_ranged_weapon(self) -> bool {
        self.def().ranged.is_some()
    }

    pub(crate) fn ranged_profile(self) -> Option<RangedProfile> {
        self.def().ranged
    }

    pub(crate) fn is_food(self) -> bool {
        self.def().category == ItemCategory::Food
    }

    pub(crate) fn food_nutrition(self) -> i32 {
        self.def().nutrition
    }

    pub(crate) fn is_scroll(self) -> bool {
        self.def().category == ItemCategory::Scroll
    }

    /// Position of a scroll in the per-game label table and in the saved
    /// identification bits.
    pub(super) fn scroll_index(self) -> Option<usize> {
        [
            ItemKind::ScrollEnchantArmor,
            ItemKind::ScrollDestroyArmor,
            ItemKind::ScrollEnchantWeapon,
            ItemKind::ScrollDestroyWeapon,
            ItemKind::ScrollIdentify,
            ItemKind::ScrollRecall,
        ]
        .iter()
        .position(|&kind| kind == self)
    }

    pub(crate) fn spell_name(self) -> &'static str {
        self.def().spell
    }

    pub(crate) fn can_be_enchanted_armor(self) -> bool {
        self.def().category == ItemCategory::Armor
    }

    pub(crate) fn article(self) -> &'static str {
        self.def().article
    }

    pub(crate) fn is_gear(self) -> bool {
        !self.slots().is_empty()
    }

    pub(crate) fn is_identifiable_gear(self) -> bool {
        matches!(
            self.def().category,
            ItemCategory::Weapon | ItemCategory::Armor | ItemCategory::Jewelry
        )
    }

    pub(crate) fn is_potion(self) -> bool {
        self.def().category == ItemCategory::Potion
    }

    pub(crate) fn is_jar(self) -> bool {
        self.def().category == ItemCategory::Jar
    }

    pub(crate) fn is_raw_meat(self) -> bool {
        matches!(
            self,
            ItemKind::MeatRodent
                | ItemKind::MeatBeast
                | ItemKind::MeatDrake
                | ItemKind::MeatHumanoid
                | ItemKind::MeatAberration
        )
    }

    pub(crate) fn is_cooked_meat(self) -> bool {
        matches!(
            self,
            ItemKind::CookedRodent
                | ItemKind::CookedBeast
                | ItemKind::CookedDrake
                | ItemKind::CookedHumanoid
                | ItemKind::CookedAberration
        )
    }

    pub(crate) fn cooked_meat(self) -> Option<ItemKind> {
        match self {
            ItemKind::MeatRodent => Some(ItemKind::CookedRodent),
            ItemKind::MeatBeast => Some(ItemKind::CookedBeast),
            ItemKind::MeatDrake => Some(ItemKind::CookedDrake),
            ItemKind::MeatHumanoid => Some(ItemKind::CookedHumanoid),
            ItemKind::MeatAberration => Some(ItemKind::CookedAberration),
            _ => None,
        }
    }

    pub(crate) fn is_magic(self) -> bool {
        self.def().magic
    }

    pub(crate) fn is_jewelry(self) -> bool {
        self.def().category == ItemCategory::Jewelry
    }

    pub(crate) fn weight(self) -> i32 {
        self.def().weight
    }

    pub(crate) fn min_depth(self) -> u32 {
        self.def().min_depth
    }

    pub(crate) fn slots(self) -> &'static [GearSlot] {
        self.def().slots
    }

    pub(crate) fn attribute_bonuses(self) -> [i32; 6] {
        self.def().attributes
    }

    pub(crate) fn sight_bonus(self) -> i32 {
        self.def().sight_bonus
    }

    pub(crate) fn speed_bonus(self) -> i32 {
        self.def().speed_bonus
    }

    pub(crate) fn search_chance(self) -> u32 {
        self.def().search_chance
    }

    pub(crate) fn hunger_increase_percent(self) -> u32 {
        self.def().hunger_percent
    }

    pub(crate) fn resistance_mask(self) -> u8 {
        match self {
            ItemKind::FlamingLongsword => RESIST_FIRE,
            ItemKind::FrostLongsword => RESIST_COLD,
            ItemKind::RunicArmor => RESIST_FIRE | RESIST_COLD | RESIST_MAGIC,
            ItemKind::Robes => RESIST_MAGIC,
            ItemKind::EarringOfWarding | ItemKind::RingOfWarding => RESIST_MAGIC,
            _ => 0,
        }
    }

    pub(crate) fn base_value(self) -> u32 {
        match self {
            ItemKind::Gold => 1,
            ItemKind::Potion => 18,
            ItemKind::GreaterHealingPotion => 40,
            ItemKind::AntidoteDraught => 35,
            ItemKind::Jar => 30,
            ItemKind::CurePoisonPotion | ItemKind::CureDiseasePotion => 15,
            ItemKind::ScrollIdentify => 20,
            ItemKind::ScrollEnchantArmor | ItemKind::ScrollEnchantWeapon => 35,
            ItemKind::ScrollDestroyArmor | ItemKind::ScrollDestroyWeapon => 15,
            ItemKind::FoodRation => 8,
            ItemKind::HeartyStew => 14,
            ItemKind::FoodBread | ItemKind::FoodCheese => 6,
            ItemKind::FoodApple | ItemKind::FoodJerky | ItemKind::FoodMeat => 5,
            ItemKind::Lantern => 25,
            _ if self.is_jewelry() => 45,
            _ if self.is_weapon() => {
                let die = self.weapon_dice();
                18 + (die.count * die.sides) as u32 * 2
            }
            _ if self.is_gear() => 14 + self.gear_ac().max(1) as u32 * 2,
            _ => 10,
        }
    }

    pub(crate) fn is_weapon(self) -> bool {
        self.def().category == ItemCategory::Weapon
    }

    pub(crate) fn weapon_dice(self) -> Dice {
        self.def().dice
    }

    pub(crate) fn critical_multiplier(self) -> i32 {
        self.def().critical_multiplier
    }

    pub(crate) fn damage_type(self) -> DamageType {
        self.def().damage_type
    }

    pub(crate) fn weapon_uses_dexterity(self) -> bool {
        self.def().uses_dexterity
    }

    pub(crate) fn is_light_weapon(self) -> bool {
        self.def().light
    }

    pub(crate) fn attack_verb(self) -> &'static str {
        self.def().verb
    }

    /// Second-person form for player action messages ("you slash ...").
    pub(crate) fn attack_verb_second_person(self) -> &'static str {
        match self.attack_verb() {
            "slashes" => "slash",
            "stabs" => "stab",
            "hacks" => "hack",
            "pierces" => "pierce",
            "reaps" => "reap",
            "crushes" => "crush",
            "smashes" => "smash",
            "cleaves" => "cleave",
            "bashes" => "bash",
            "shoots" => "shoot",
            _ => "hit",
        }
    }

    pub(crate) fn gear_ac(self) -> i32 {
        self.def().armor_class
    }

    /// Extra AC (or penalty) against a specific damage type while worn.
    pub(crate) fn ac_modifier_vs(self, damage_type: DamageType) -> i32 {
        modifier_for(self.def().armor_class_vs, damage_type)
    }

    /// Flat damage soaked from the first points of a specific damage type.
    pub(crate) fn soak_vs(self, damage_type: DamageType) -> i32 {
        modifier_for(self.def().soak_vs, damage_type)
    }

    pub(crate) fn armor_weight(self) -> u8 {
        self.def().armor_weight
    }
}

fn modifier_for(modifiers: &[(DamageType, i32)], damage_type: DamageType) -> i32 {
    modifiers
        .iter()
        .find(|(kind, _)| *kind == damage_type)
        .map_or(0, |&(_, amount)| amount)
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
        description: "The legendary sword of a great king, said to shine with holy light against the wicked.",
    },
    UniqueDef {
        id: 10,
        name: "Gungnir",
        base: ItemKind::Spear,
        bonus: 3,
        damage_type: DamageType::Piercing,
        min_depth: 7,
        description: "A rune-etched spear, said to strike true no matter how it is thrown.",
    },
    UniqueDef {
        id: 11,
        name: "Mjolnir",
        base: ItemKind::Warhammer,
        bonus: 3,
        damage_type: DamageType::Radiant,
        min_depth: 8,
        description: "A thunder hammer crackling with radiant storm-light.",
    },
    UniqueDef {
        id: 12,
        name: "Kusanagi",
        base: ItemKind::SteelLongsword,
        bonus: 3,
        damage_type: DamageType::Slashing,
        min_depth: 8,
        description: "The grass-cutting sword, a sacred blade of the imperial regalia.",
    },
    UniqueDef {
        id: 13,
        name: "Gae Bolg",
        base: ItemKind::Spear,
        bonus: 3,
        damage_type: DamageType::Piercing,
        min_depth: 8,
        description: "The barbed spear of a legendary hero, fated to wound mortally.",
    },
    UniqueDef {
        id: 14,
        name: "Nandaka",
        base: ItemKind::HolyBlade,
        bonus: 3,
        damage_type: DamageType::Holy,
        min_depth: 8,
        description: "A sacred sword of dharma and light.",
    },
    UniqueDef {
        id: 15,
        name: "Sekhem",
        base: ItemKind::Battleaxe,
        bonus: 3,
        damage_type: DamageType::Radiant,
        min_depth: 8,
        description: "A sun-forged axe blazing with radiant power.",
    },
    UniqueDef {
        id: 16,
        name: "Macuahuitl",
        base: ItemKind::Battleaxe,
        bonus: 3,
        damage_type: DamageType::Slashing,
        min_depth: 7,
        description: "An obsidian-edged war club, wickedly sharp and feared in battle.",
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

pub(super) const WHETSTONE_MYTH_NAME: &str = "Whetstone of Tudwal Tudglyd";

pub(super) fn is_whetstone_myth(id: u16) -> bool {
    myth_def(id)
        .map(|def| def.name == WHETSTONE_MYTH_NAME)
        .unwrap_or(false)
}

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
pub enum Blessing {
    Uncursed,
    Blessed(God),
    Cursed(God),
}

impl Blessing {
    pub(crate) fn god(self) -> Option<God> {
        match self {
            Self::Uncursed => None,
            Self::Blessed(god) | Self::Cursed(god) => Some(god),
        }
    }

    pub(crate) fn blessed_god(self) -> Option<God> {
        match self {
            Self::Blessed(god) => Some(god),
            _ => None,
        }
    }

    pub(crate) fn is_cursed(self) -> bool {
        matches!(self, Self::Cursed(_))
    }

    pub(crate) fn modifier(self) -> i32 {
        match self {
            Self::Cursed(_) => -1,
            Self::Uncursed => 0,
            Self::Blessed(_) => 1,
        }
    }

    pub(crate) fn phrase(self) -> Option<alloc::string::String> {
        match self {
            Self::Uncursed => None,
            Self::Blessed(god) | Self::Cursed(god) => {
                Some(alloc::format!("{} by {}", self.label(), god.label()))
            }
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Cursed(_) => "cursed",
            Self::Uncursed => "uncursed",
            Self::Blessed(_) => "blessed",
        }
    }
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
    /// Divine blessing or curse and the god responsible.
    pub(crate) blessing: Blessing,
    /// Whether this item's generic magical enhancement (+N) is known.
    pub(crate) bonus_known: bool,
}

impl Gear {
    pub(crate) fn new(kind: ItemKind) -> Self {
        Self {
            kind,
            blessing: Blessing::Uncursed,
            bonus: 0,
            letter: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        }
    }

    pub(crate) fn with_bonus(kind: ItemKind, bonus: u8) -> Self {
        // Jewelry carries exactly one fixed effect and never a generic +N.
        // +6 is the highest enhancement that can survive scroll enchantment;
        // random loot still caps at +5.
        let bonus = if kind.is_jewelry() { 0 } else { bonus.min(6) };
        Self {
            kind,
            blessing: Blessing::Uncursed,
            bonus,
            letter: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: true,
        }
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
        if self.bonus_known {
            if let Some(phrase) = self.blessing.phrase() {
                return alloc::format!("{} ({})", base, phrase);
            }
        }
        base
    }

    /// Name shown in the inventory list: blessed items use color instead of
    /// a wrapping "(blessed by ...)" suffix, while curses keep their warning.
    pub(crate) fn inventory_name(&self) -> alloc::string::String {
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
        if self.bonus_known {
            if let Blessing::Cursed(_) = self.blessing {
                if let Some(phrase) = self.blessing.phrase() {
                    return alloc::format!("{} ({})", base, phrase);
                }
            }
        }
        base
    }

    pub(crate) fn has_known_blessing(&self) -> bool {
        self.bonus_known && matches!(self.blessing, Blessing::Blessed(_))
    }

    pub(crate) fn active_blessing(&self) -> Blessing {
        if self.bonus_known {
            self.blessing
        } else {
            Blessing::Uncursed
        }
    }

    pub(crate) fn blessing_to_hit(&self) -> i32 {
        match self.active_blessing().blessed_god() {
            Some(God::Zeus) => 1,
            _ => 0,
        }
    }

    pub(crate) fn blessing_crit_bonus(&self) -> i32 {
        match self.active_blessing().blessed_god() {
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
        match self.active_blessing().blessed_god() {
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
        self.active_blessing().blessed_god() == Some(God::Shango)
    }

    pub(crate) fn blessing_kill_heal(&self) -> i32 {
        match self.active_blessing().blessed_god() {
            Some(God::Brigid) => 2,
            _ => 0,
        }
    }

    pub(crate) fn blessing_kill_mana(&self) -> i32 {
        match self.active_blessing().blessed_god() {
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
        if self.kind.is_weapon() && self.active_blessing() == Blessing::Blessed(God::Ra) {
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

    pub(crate) fn resistance_mask(&self) -> u8 {
        self.kind.resistance_mask()
    }

    pub(crate) fn name_with_article(&self) -> alloc::string::String {
        if self.unique > 0 || self.myth_id > 0 {
            self.name()
        } else {
            alloc::format!("{} {}", self.kind.article(), self.name())
        }
    }

    /// Short player-facing name used in action messages: keeps unique and
    /// legendary names, but omits known +N modifiers and blessing suffixes.
    pub(crate) fn message_name(&self) -> alloc::string::String {
        if let Some(def) = unique_def(self.unique) {
            return alloc::string::String::from(def.name);
        }
        if let Some(def) = self.myth_def() {
            return alloc::string::String::from(def.name);
        }
        alloc::string::String::from(self.kind.name())
    }

    pub(crate) fn message_name_with_article(&self) -> alloc::string::String {
        if self.unique > 0 || self.myth_id > 0 {
            self.message_name()
        } else {
            alloc::format!("{} {}", self.kind.article(), self.message_name())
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
            self.active_bonus() + self.active_blessing().modifier()
        }
    }

    pub(crate) fn to_hit_bonus(&self) -> i32 {
        if self.kind.is_weapon() {
            self.active_bonus() + self.active_blessing().modifier()
        } else {
            0
        }
    }

    pub(crate) fn damage_bonus(&self) -> i32 {
        if self.kind.is_weapon() {
            self.active_bonus() + self.active_blessing().modifier()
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
    pub(crate) blessing: Blessing,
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

pub(crate) const RESIST_FIRE: u8 = 1;
pub(crate) const RESIST_COLD: u8 = 2;
pub(crate) const RESIST_POISON: u8 = 4;
pub(crate) const RESIST_DISEASE: u8 = 8;
pub(crate) const RESIST_MAGIC: u8 = 16;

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
            alloc::format!("{} {}", self.count, self.kind.plural_name())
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
            alloc::format!("{} {}", self.count, self.kind.plural_name())
        }
    }
}
