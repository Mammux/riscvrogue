use alloc::vec;
use alloc::vec::Vec;

use rand_core::RngCore;

use crate::engine::{BTerm, GameState, TickResult};
use crate::input::GameKey;
use crate::io::Console;
use crate::legendary::{LegendDef, LEGENDS};
use crate::mythic_items::{MythItemDef, MYTH_ITEMS};
use crate::plotlines;
use crate::rng::GameRng;

pub(crate) const W: usize = 60;
pub(crate) const H: usize = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum MonsterKind {
    Rat = 0,
    Goblin = 1,
    Orc = 2,
    Ogre = 3,
    Troll = 4,
    Hobgoblin = 5,
    Bugbear = 6,
    Bat = 7,
    Snake = 8,
    Wraith = 9,
    Skeleton = 10,
    GoblinArcher = 11,
    OrcArcher = 12,
    FrostTroll = 13,
    FireImp = 14,
    Zealot = 15,
    Wolf = 16,
    GiantSpider = 17,
    Minotaur = 18,
    Lich = 19,
    DragonWhelp = 20,
    Sphinx = 21,
    Griffin = 22,
    Kitsune = 23,
    Jiangshi = 24,
    Rakshasa = 25,
    Oni = 26,
    Dullahan = 27,
    Banshee = 28,
    Wendigo = 29,
    Draugr = 30,
    Ifrit = 31,
    Manticore = 32,
    FeatheredSerpent = 33,
    Taniwha = 34,
    Bunyip = 35,
    Rusalka = 36,
}

pub(crate) struct MonsterDef {
    pub(crate) glyph: u8,
    pub(crate) color: u8,
    pub(crate) hp: i32,
    pub(crate) attack: i32,
    pub(crate) ac: i32,
    pub(crate) xp: i32,
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
}

pub(crate) const MONSTERS: [MonsterDef; 37] = [
    MonsterDef { glyph: b'r', color: 90, hp: 4, attack: 1, ac: 9, xp: 4, name: "rat", description: "A mangy dungeon rat that bites when cornered." },
    MonsterDef { glyph: b'g', color: 92, hp: 7, attack: 2, ac: 10, xp: 10, name: "goblin", description: "A small goblinoid raider that fights in packs." },
    MonsterDef { glyph: b'o', color: 91, hp: 12, attack: 3, ac: 12, xp: 20, name: "orc", description: "A brutish orc warrior that prefers slashing weapons." },
    MonsterDef { glyph: b'O', color: 95, hp: 20, attack: 5, ac: 13, xp: 35, name: "ogre", description: "A huge, slow ogre that crushes foes with heavy blows." },
    MonsterDef { glyph: b'T', color: 95, hp: 30, attack: 7, ac: 14, xp: 60, name: "troll", description: "A hulking troll whose wounds knit shut every turn." },
    MonsterDef { glyph: b'h', color: 92, hp: 10, attack: 3, ac: 11, xp: 15, name: "hobgoblin", description: "A disciplined goblinoid soldier that stabs with cunning." },
    MonsterDef { glyph: b'B', color: 94, hp: 16, attack: 4, ac: 12, xp: 28, name: "bugbear", description: "A large, sneaky goblinoid bruiser that leads raids." },
    MonsterDef { glyph: b'b', color: 90, hp: 5, attack: 1, ac: 11, xp: 6, name: "bat", description: "A fast cave bat whose bite can spread disease." },
    MonsterDef { glyph: b's', color: 92, hp: 8, attack: 2, ac: 11, xp: 12, name: "snake", description: "A venomous snake whose bite poisons the blood." },
    MonsterDef { glyph: b'W', color: 95, hp: 18, attack: 4, ac: 13, xp: 42, name: "wraith", description: "A restless wraith that drains life and resists poison and necrotic magic." },
    MonsterDef { glyph: b'Z', color: 97, hp: 14, attack: 3, ac: 13, xp: 24, name: "skeleton", description: "An animated skeleton whose bones resist blades but shatter under blunt blows." },
    MonsterDef { glyph: b'a', color: 93, hp: 6, attack: 2, ac: 10, xp: 12, name: "goblin archer", description: "A goblin archer that shoots from range and advances when sight is blocked." },
    MonsterDef { glyph: b'A', color: 91, hp: 11, attack: 3, ac: 12, xp: 24, name: "orc archer", description: "An orc marksman whose heavy arrows hit harder than a goblin's." },
    MonsterDef { glyph: b'F', color: 96, hp: 28, attack: 6, ac: 14, xp: 55, name: "frost troll", description: "A frost troll that regenerates, deals cold damage, and fears fire." },
    MonsterDef { glyph: b'i', color: 91, hp: 10, attack: 3, ac: 12, xp: 18, name: "fire imp", description: "A cackling fire imp immune to flame but vulnerable to cold and holy power." },
    MonsterDef { glyph: b'z', color: 93, hp: 12, attack: 3, ac: 12, xp: 20, name: "zealot", description: "A masked zealot whose blade burns with holy power." },
    MonsterDef { glyph: b'w', color: 97, hp: 9, attack: 2, ac: 11, xp: 14, name: "wolf", description: "A lean wolf that runs down prey with quick bites." },
    MonsterDef { glyph: b'S', color: 92, hp: 8, attack: 2, ac: 11, xp: 16, name: "giant spider", description: "A giant spider whose poisonous bite can stop a careless adventurer." },
    MonsterDef { glyph: b'M', color: 93, hp: 26, attack: 6, ac: 14, xp: 60, name: "minotaur", description: "A maze-dwelling minotaur that gores intruders with its horns." },
    MonsterDef { glyph: b'L', color: 95, hp: 24, attack: 6, ac: 15, xp: 80, name: "lich", description: "An undead lich that wields necrotic magic and hates holy light." },
    MonsterDef { glyph: b'D', color: 91, hp: 30, attack: 7, ac: 15, xp: 90, name: "dragon whelp", description: "A young dragon whose fiery breath is deadly but vulnerable to cold." },
    MonsterDef { glyph: b'X', color: 93, hp: 22, attack: 4, ac: 14, xp: 45, name: "sphinx", description: "An Egyptian riddle-guardian with a lion's body and a taste for riddling trespassers." },
    MonsterDef { glyph: b'G', color: 93, hp: 18, attack: 4, ac: 13, xp: 40, name: "griffin", description: "A Persian-Greek eagle-lion that tears at prey with hooked talons." },
    MonsterDef { glyph: b'K', color: 95, hp: 14, attack: 3, ac: 13, xp: 35, name: "kitsune", description: "A Japanese fox spirit wreathed in fox-fire and weak to cold." },
    MonsterDef { glyph: b'J', color: 95, hp: 22, attack: 4, ac: 13, xp: 50, name: "jiangshi", description: "A Chinese hopping vampire that drains life and dreads holy radiance." },
    MonsterDef { glyph: b'R', color: 91, hp: 20, attack: 5, ac: 14, xp: 50, name: "rakshasa", description: "An Indian shapeshifting demon that rends foes with tiger claws." },
    MonsterDef { glyph: b'Y', color: 91, hp: 26, attack: 6, ac: 14, xp: 55, name: "oni", description: "A Japanese horned ogre that smashes heroes with an iron club." },
    MonsterDef { glyph: b'U', color: 95, hp: 24, attack: 5, ac: 14, xp: 55, name: "dullahan", description: "An Irish headless rider whose chill touch drains the living." },
    MonsterDef { glyph: b'Q', color: 96, hp: 16, attack: 4, ac: 12, xp: 40, name: "banshee", description: "A Gaelic wailing spirit whose cry steals warmth and breath." },
    MonsterDef { glyph: b'V', color: 96, hp: 24, attack: 6, ac: 14, xp: 60, name: "wendigo", description: "An Algonquian winter horror whose frozen claws fear fire." },
    MonsterDef { glyph: b'E', color: 95, hp: 20, attack: 4, ac: 13, xp: 45, name: "draugr", description: "A Norse barrow-wight that rises cold and relentless from its grave." },
    MonsterDef { glyph: b'I', color: 91, hp: 20, attack: 5, ac: 14, xp: 50, name: "ifrit", description: "An Arabian desert spirit of smokeless flame, vulnerable to cold." },
    MonsterDef { glyph: b'C', color: 93, hp: 22, attack: 5, ac: 14, xp: 50, name: "manticore", description: "A Persian man-eating beast with a lion's body, wings, and a venomous tail." },
    MonsterDef { glyph: b'P', color: 93, hp: 30, attack: 6, ac: 15, xp: 80, name: "feathered serpent", description: "A Mesoamerican sky serpent covered in radiant quetzal feathers." },
    MonsterDef { glyph: b'N', color: 92, hp: 28, attack: 6, ac: 14, xp: 65, name: "taniwha", description: "A Maori water guardian that drags intruders beneath the river." },
    MonsterDef { glyph: b'f', color: 92, hp: 16, attack: 4, ac: 12, xp: 35, name: "bunyip", description: "An Australian swamp terror that lurks in billabongs and strikes without warning." },
    MonsterDef { glyph: b'x', color: 96, hp: 16, attack: 4, ac: 12, xp: 35, name: "rusalka", description: "A Slavic river spirit whose cold embrace lures the unwary to drown." },
];

impl MonsterKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Rat),
            1 => Some(Self::Goblin),
            2 => Some(Self::Orc),
            3 => Some(Self::Ogre),
            4 => Some(Self::Troll),
            5 => Some(Self::Hobgoblin),
            6 => Some(Self::Bugbear),
            7 => Some(Self::Bat),
            8 => Some(Self::Snake),
            9 => Some(Self::Wraith),
            10 => Some(Self::Skeleton),
            11 => Some(Self::GoblinArcher),
            12 => Some(Self::OrcArcher),
            13 => Some(Self::FrostTroll),
            14 => Some(Self::FireImp),
            15 => Some(Self::Zealot),
            16 => Some(Self::Wolf),
            17 => Some(Self::GiantSpider),
            18 => Some(Self::Minotaur),
            19 => Some(Self::Lich),
            20 => Some(Self::DragonWhelp),
            21 => Some(Self::Sphinx),
            22 => Some(Self::Griffin),
            23 => Some(Self::Kitsune),
            24 => Some(Self::Jiangshi),
            25 => Some(Self::Rakshasa),
            26 => Some(Self::Oni),
            27 => Some(Self::Dullahan),
            28 => Some(Self::Banshee),
            29 => Some(Self::Wendigo),
            30 => Some(Self::Draugr),
            31 => Some(Self::Ifrit),
            32 => Some(Self::Manticore),
            33 => Some(Self::FeatheredSerpent),
            34 => Some(Self::Taniwha),
            35 => Some(Self::Bunyip),
            36 => Some(Self::Rusalka),
            _ => None,
        }
    }

    pub(crate) fn def(self) -> &'static MonsterDef {
        &MONSTERS[self as usize]
    }

    pub(crate) fn attack_verb(self) -> &'static str {
        match self {
            MonsterKind::Rat | MonsterKind::Bat | MonsterKind::Snake => "bites",
            MonsterKind::Goblin | MonsterKind::Hobgoblin => "stabs",
            MonsterKind::Orc | MonsterKind::Bugbear => "slashes",
            MonsterKind::Ogre => "clubs",
            MonsterKind::Troll => "claws",
            MonsterKind::Wraith => "drains the life from",
            MonsterKind::Skeleton => "claws",
            MonsterKind::GoblinArcher | MonsterKind::OrcArcher => "shoots",
            MonsterKind::FrostTroll => "claws",
            MonsterKind::FireImp => "burns",
            MonsterKind::Zealot => "smites",
            MonsterKind::Wolf => "bites",
            MonsterKind::GiantSpider => "bites",
            MonsterKind::Minotaur => "gores",
            MonsterKind::Lich => "drains the life from",
            MonsterKind::DragonWhelp => "burns",
            MonsterKind::Sphinx | MonsterKind::Griffin | MonsterKind::Rakshasa => "claws",
            MonsterKind::Kitsune | MonsterKind::Ifrit => "burns",
            MonsterKind::Jiangshi | MonsterKind::Dullahan | MonsterKind::Banshee | MonsterKind::Rusalka => {
                "drains the life from"
            }
            MonsterKind::Oni => "clubs",
            MonsterKind::Wendigo | MonsterKind::Draugr => "mauls",
            MonsterKind::Manticore | MonsterKind::Taniwha | MonsterKind::Bunyip => "bites",
            MonsterKind::FeatheredSerpent => "crushes",
        }
    }

    pub(crate) fn is_goblinoid(self) -> bool {
        matches!(
            self,
            MonsterKind::Goblin
                | MonsterKind::Hobgoblin
                | MonsterKind::Orc
                | MonsterKind::Bugbear
                | MonsterKind::GoblinArcher
                | MonsterKind::OrcArcher
        )
    }

    /// Effective Constitution used for natural regeneration (10 = 1 HP / 5 turns).
    pub(crate) fn regeneration_constitution(self) -> i32 {
        match self {
            MonsterKind::Troll | MonsterKind::FrostTroll => 18,
            MonsterKind::Skeleton
            | MonsterKind::Wraith
            | MonsterKind::Lich
            | MonsterKind::Jiangshi
            | MonsterKind::Dullahan
            | MonsterKind::Banshee
            | MonsterKind::Draugr
            | MonsterKind::Rusalka => 0,
            _ => 10,
        }
    }

    pub(crate) fn regeneration_period(self) -> u8 {
        let con = self.regeneration_constitution();
        if con <= 0 {
            0
        } else {
            (50 / con).clamp(1, 20) as u8
        }
    }

    pub(crate) fn regeneration(self) -> i32 {
        i32::from(self.regeneration_period() > 0)
    }

    #[allow(dead_code)]
    pub(crate) fn regenerates(self) -> bool {
        self.regeneration() > 0
    }

    pub(crate) fn is_undead(self) -> bool {
        matches!(
            self,
            MonsterKind::Skeleton
                | MonsterKind::Wraith
                | MonsterKind::Lich
                | MonsterKind::Jiangshi
                | MonsterKind::Dullahan
                | MonsterKind::Banshee
                | MonsterKind::Draugr
        )
    }

    pub(crate) fn damage_type(self) -> DamageType {
        match self {
            MonsterKind::Rat | MonsterKind::Bat | MonsterKind::Snake | MonsterKind::Wolf | MonsterKind::GiantSpider | MonsterKind::Minotaur => DamageType::Piercing,
            MonsterKind::Wraith | MonsterKind::Lich | MonsterKind::Jiangshi | MonsterKind::Dullahan | MonsterKind::Banshee | MonsterKind::Rusalka => DamageType::Necrotic,
            MonsterKind::FireImp | MonsterKind::DragonWhelp | MonsterKind::Kitsune | MonsterKind::Ifrit => DamageType::Fire,
            MonsterKind::FrostTroll | MonsterKind::Wendigo | MonsterKind::Draugr => DamageType::Cold,
            MonsterKind::Griffin | MonsterKind::Manticore | MonsterKind::Taniwha | MonsterKind::Bunyip => DamageType::Piercing,
            MonsterKind::FeatheredSerpent => DamageType::Radiant,
            MonsterKind::Zealot => DamageType::Holy,
            _ => DamageType::Slashing,
        }
    }

    /// Damage multiplier when this monster is hit by a damage type:
    /// 0 = immune, 2 = vulnerable, 1 = normal.
    pub(crate) fn damage_multiplier(self, damage_type: DamageType) -> i32 {
        use DamageType::*;
        match (self, damage_type) {
            (MonsterKind::FrostTroll, Cold)
            | (MonsterKind::FireImp, Fire | Unholy)
            | (MonsterKind::Skeleton, Poison | Necrotic)
            | (
                MonsterKind::Wraith
                | MonsterKind::Lich
                | MonsterKind::Jiangshi
                | MonsterKind::Dullahan
                | MonsterKind::Banshee
                | MonsterKind::Rusalka,
                Poison | Necrotic | Unholy,
            )
            | (MonsterKind::Kitsune | MonsterKind::Ifrit, Fire | Unholy)
            | (MonsterKind::Wendigo | MonsterKind::Draugr, Cold)
            | (MonsterKind::DragonWhelp, Fire)
            | (MonsterKind::FeatheredSerpent, Radiant) => 0,
            (MonsterKind::FrostTroll, Fire)
            | (MonsterKind::FireImp, Cold | Holy)
            | (MonsterKind::Skeleton, Bludgeoning | Holy | Radiant)
            | (
                MonsterKind::Wraith
                | MonsterKind::Lich
                | MonsterKind::Jiangshi
                | MonsterKind::Dullahan
                | MonsterKind::Banshee,
                Holy | Radiant,
            )
            | (MonsterKind::DragonWhelp | MonsterKind::Kitsune | MonsterKind::Ifrit, Cold)
            | (MonsterKind::Wendigo | MonsterKind::Draugr | MonsterKind::Rusalka, Fire)
            | (MonsterKind::Rusalka, Radiant)
            | (MonsterKind::FeatheredSerpent, Unholy) => 2,
            _ => 1,
        }
    }

    pub(crate) fn life_drain(self) -> bool {
        matches!(
            self,
            MonsterKind::Wraith | MonsterKind::Dullahan | MonsterKind::Banshee | MonsterKind::Rusalka
        )
    }

    pub(crate) fn venom_damage(self) -> i32 {
        if matches!(
            self,
            MonsterKind::Snake | MonsterKind::GiantSpider | MonsterKind::Manticore
        ) {
            2
        } else {
            0
        }
    }

    pub(crate) fn damage_soak(self) -> i32 {
        if self == MonsterKind::Skeleton { 2 } else { 0 }
    }

    pub(crate) fn ranged_profile(self) -> Option<RangedProfile> {
        match self {
            MonsterKind::GoblinArcher => Some(RangedProfile {
                min_range: 1,
                ideal_min: 3,
                ideal_max: 5,
                max_range: 6,
            }),
            MonsterKind::OrcArcher => Some(RangedProfile {
                min_range: 1,
                ideal_min: 3,
                ideal_max: 5,
                max_range: 7,
            }),
            _ => None,
        }
    }

    pub(crate) fn ranged_range(self) -> i32 {
        self.ranged_profile().map(|p| p.max_range).unwrap_or(0)
    }

    pub(crate) fn melee_attack_verb(self) -> &'static str {
        if self.ranged_profile().is_some() {
            "strikes"
        } else {
            self.attack_verb()
        }
    }

    pub(crate) fn ranged_dice(self) -> Dice {
        match self {
            MonsterKind::GoblinArcher => Dice::new(1, 6),
            MonsterKind::OrcArcher => Dice::new(1, 8),
            _ => Dice::new(1, 4),
        }
    }

    /// Base speed in tenths (10 = 1.0).
    pub(crate) fn speed(self) -> u8 {
        match self {
            MonsterKind::Wolf
            | MonsterKind::Griffin
            | MonsterKind::Kitsune
            | MonsterKind::Wendigo
            | MonsterKind::Banshee
            | MonsterKind::Ifrit => 13,
            MonsterKind::Jiangshi => 8,
            MonsterKind::Dullahan => 9,
            MonsterKind::Bat => 16,
            MonsterKind::Rat => 12,
            MonsterKind::GiantSpider => 11,
            MonsterKind::DragonWhelp => 9,
            MonsterKind::Wraith => 11,
            MonsterKind::Ogre | MonsterKind::Troll => 8,
            MonsterKind::Skeleton => 9,
            _ => 10,
        }
    }

    pub(crate) fn edible_meat(self) -> Option<ItemKind> {
        match self {
            MonsterKind::Rat
            | MonsterKind::Bat
            | MonsterKind::Snake
            | MonsterKind::Wolf
            | MonsterKind::GiantSpider
            | MonsterKind::Griffin
            | MonsterKind::Manticore
            | MonsterKind::Taniwha
            | MonsterKind::Bunyip => Some(ItemKind::FoodMeat),
            _ => None,
        }
    }
}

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

const ITEM_KINDS: [ItemKind; 91] = [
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

fn myth_def(id: u16) -> Option<&'static MythItemDef> {
    if id == 0 {
        None
    } else {
        MYTH_ITEMS.get(id as usize - 1)
    }
}

fn unique_def(id: u8) -> Option<&'static UniqueDef> {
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

#[derive(Clone, Copy)]
pub(crate) struct NamedMonsterDef {
    pub(crate) id: u8,
    pub(crate) name: &'static str,
    pub(crate) kind: MonsterKind,
    pub(crate) min_depth: u32,
    pub(crate) hp_bonus: i32,
    pub(crate) attack_bonus: i32,
    pub(crate) description: &'static str,
}

pub(crate) const NAMED_MONSTERS: [NamedMonsterDef; 14] = [
    NamedMonsterDef { id: 1, name: "Mirefang", kind: MonsterKind::Bat, min_depth: 2, hp_bonus: 6, attack_bonus: 1, description: "Mirefang is a diseased dire bat whose bite spreads fever." },
    NamedMonsterDef { id: 2, name: "Gorgor the Cleaver", kind: MonsterKind::Bugbear, min_depth: 3, hp_bonus: 10, attack_bonus: 1, description: "Gorgor the Cleaver is a scarred bugbear warlord who rallies goblinoid warbands." },
    NamedMonsterDef { id: 3, name: "Frostmaw", kind: MonsterKind::FrostTroll, min_depth: 6, hp_bonus: 12, attack_bonus: 2, description: "Frostmaw is an ancient frost troll whose icy wounds close as fast as they are cut." },
    NamedMonsterDef { id: 4, name: "Saint Pell the Unyielding", kind: MonsterKind::Zealot, min_depth: 6, hp_bonus: 10, attack_bonus: 2, description: "Saint Pell the Unyielding is a fallen zealot who smites intruders with blinding holy fury." },
    NamedMonsterDef { id: 5, name: "Vaelthorn, the Ashen Wyrm", kind: MonsterKind::DragonWhelp, min_depth: 8, hp_bonus: 55, attack_bonus: 5, description: "Vaelthorn is an ash-scaled wyrm whose breath leaves only cinders and ruin." },
    NamedMonsterDef { id: 6, name: "Morvath the Soul Drinker", kind: MonsterKind::Wraith, min_depth: 8, hp_bonus: 45, attack_bonus: 4, description: "Morvath is a hungry wraith that drinks the life of any mortal who draws near." },
    NamedMonsterDef { id: 7, name: "Queen Arachnia", kind: MonsterKind::GiantSpider, min_depth: 8, hp_bonus: 35, attack_bonus: 4, description: "Queen Arachnia is a monstrous brood-mother whose venom can fell an armored knight." },
    NamedMonsterDef { id: 8, name: "Thromgar the Bonebreaker", kind: MonsterKind::Ogre, min_depth: 8, hp_bonus: 50, attack_bonus: 5, description: "Thromgar is a towering ogre brute who shatters shields and bones alike." },
    NamedMonsterDef { id: 9, name: "Seraphine the Fallen", kind: MonsterKind::Zealot, min_depth: 9, hp_bonus: 50, attack_bonus: 5, description: "Seraphine is a fallen zealot whose holy blade burns with merciless judgment." },
    NamedMonsterDef { id: 10, name: "Bael the Infernal", kind: MonsterKind::Ifrit, min_depth: 9, hp_bonus: 55, attack_bonus: 6, description: "Bael is an infernal spirit of smokeless flame whose touch scorches stone." },
    NamedMonsterDef { id: 11, name: "Korrath the Frostbound", kind: MonsterKind::FrostTroll, min_depth: 9, hp_bonus: 65, attack_bonus: 5, description: "Korrath is an ancient frost troll whose frozen wounds close as quickly as they are cut." },
    NamedMonsterDef { id: 12, name: "Nyx the Nightmare", kind: MonsterKind::Manticore, min_depth: 10, hp_bonus: 60, attack_bonus: 6, description: "Nyx is a winged nightmare whose barbed tail drips with deadly venom." },
    NamedMonsterDef { id: 13, name: "Aurelius the Sunward", kind: MonsterKind::Sphinx, min_depth: 10, hp_bonus: 60, attack_bonus: 6, description: "Aurelius is a golden sphinx who guards ancient secrets with lethal riddles." },
    NamedMonsterDef { id: 14, name: "Malakar the Deathless", kind: MonsterKind::Lich, min_depth: 10, hp_bonus: 70, attack_bonus: 7, description: "Malakar is a deathless lich whose necrotic magic withers everything it touches." },
];

fn named_def(id: u8) -> Option<&'static NamedMonsterDef> {
    if id == 0 {
        return None;
    }
    NAMED_MONSTERS.get(id as usize - 1)
}

#[derive(Clone, Copy, Debug)]
pub struct Monster {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) hp: i32,
    pub(crate) max_hp: i32,
    pub(crate) attack: i32,
    pub(crate) energy: u16,
    pub(crate) name_id: u8,
    pub(crate) legend_id: u16,
    pub(crate) sleep_turns: u8,
    pub(crate) curse_turns: u8,
    pub(crate) friendly: bool,
    pub(crate) kind: MonsterKind,
}

impl Monster {
    fn new(kind: MonsterKind, x: usize, y: usize, depth: u32) -> Self {
        let def = kind.def();
        let bonus = (depth.saturating_sub(1)) as i32;
        let hp = def.hp + bonus * 2;
        Self {
            x,
            y,
            hp,
            max_hp: hp,
            attack: def.attack + bonus / 2,
            energy: 0,
            name_id: 0,
            legend_id: 0,
            sleep_turns: 0,
            curse_turns: 0,
            friendly: false,
            kind,
        }
    }

    fn new_legend(id: u16, x: usize, y: usize, depth: u32) -> Option<Self> {
        let def = LEGENDS.get(id as usize - 1)?;
        let mut monster = Self::new(def.base, x, y, depth);
        let hp = (monster.max_hp + def.hp_bonus as i32).max(1);
        monster.hp = hp;
        monster.max_hp = hp;
        monster.attack = (monster.attack + def.attack_bonus as i32).max(1);
        monster.legend_id = id;
        Some(monster)
    }

    pub(crate) fn legend(&self) -> Option<&'static LegendDef> {
        if self.legend_id == 0 {
            None
        } else {
            LEGENDS.get(self.legend_id as usize - 1)
        }
    }

    pub(crate) fn is_alive(&self) -> bool {
        self.hp > 0
    }

    pub(crate) fn name(&self) -> &'static str {
        if let Some(legend) = self.legend() {
            return legend.name;
        }
        named_def(self.name_id)
            .map(|def| def.name)
            .or_else(|| plotlines::opponent_by_name_id(self.name_id).map(|def| def.name))
            .unwrap_or(self.kind.def().name)
    }

    pub(crate) fn has_proper_name(&self) -> bool {
        self.name_id > 0 || self.legend_id > 0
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
    fn myth_def(&self) -> Option<&'static MythItemDef> {
        myth_def(self.myth_id)
    }

    fn is_myth_food(&self) -> bool {
        self.myth_def().map(|def| def.food).unwrap_or(false)
    }

    fn glyph(&self) -> u8 {
        if self.is_myth_food() {
            b'%'
        } else {
            self.kind.glyph()
        }
    }

    fn gear(&self) -> Option<Gear> {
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
const GRID_W: usize = 3;
const GRID_H: usize = 3;
const MIN_ROOM_W: i32 = 4;
const MIN_ROOM_H: i32 = 3;
const FLAME_LIGHT_RADIUS: i32 = 2;
const CAMPFIRE_LIGHT_RADIUS: i32 = 3;
const MAX_SATIETY: i32 = 600;
/// Within 50 points of the maximum counts as almost completely full.
const EAT_FORBIDDEN_AT_SATIETY: i32 = 550;
const HUNGER_PER_TURN: i32 = 1;
const HUNGER_WELL_FED_ABOVE: i32 = 400;
const HUNGER_HUNGRY_AT: i32 = 250;
const HUNGER_VERY_HUNGRY_AT: i32 = 100;
const MYTH_FOOD_SATIETY: i32 = 250;
const MAGIC_MISSILE_COST: i32 = 3;
const IDENTIFY_SPELL_COST: i32 = 4;
const HEAL_SPELL_COST: i32 = 4;
const CURE_DISEASE_COST: i32 = 3;
const CURE_POISON_COST: i32 = 3;
const SMITE_SPELL_COST: i32 = 5;
const FIREBOLT_COST: i32 = 2;
const SHIELD_COST: i32 = 4;
const SLEEP_COST: i32 = 5;
const BLINK_COST: i32 = 5;
const DRAIN_LIFE_COST: i32 = 6;
const SACRED_FLAME_COST: i32 = 3;
const LIGHT_SPELL_COST: i32 = 2;
const TURN_UNDEAD_COST: i32 = 5;
const BLESS_COST: i32 = 5;
const DIVINE_WARD_COST: i32 = 4;
const SHIELD_DURATION: u8 = 4;
const BLESS_DURATION: u8 = 5;
const DIVINE_WARD_DURATION: u8 = 5;
const PRAY_COOLDOWN_BASE: i32 = 500;
const PRAY_COOLDOWN_JITTER: i32 = 150;
const PRAY_EARLY_PENALTY_TURNS: u16 = 100;
const PRAY_PROBLEM_HELP_CHANCE: u32 = 30;
const PRAYER_WEAPON_BLESSING_CHANCE: u32 = 2;
const WEAPON_BLESSING_CHANCE: u32 = 1;
const GOD_STANDING_START: i32 = 0;
const PRAY_EARLY_STANDING_PENALTY: i32 = 5;
const LIGHT_SPELL_DURATION: u8 = 30;
const BLINK_DISTANCE: i32 = 6;
const TURN_UNDEAD_RADIUS: i32 = 3;
const MESSAGE_LINES: usize = 3;
const MESSAGE_WIDTH: usize = 78;

struct DisplayLine {
    text: alloc::string::String,
}
const MONSTER_PAGE_SIZE: usize = 18;
const MESSAGE_HISTORY: usize = 64;

const TILE_ROCK: u8 = b' ';
const TILE_WALL: u8 = b'#';
const TILE_ROOM: u8 = b'.';
const TILE_CORRIDOR: u8 = b',';
const TILE_DOOR: u8 = b'+';
const TILE_DOOR_OPEN: u8 = b'\'';
const TILE_HIDDEN_DOOR: u8 = 0x01;
const TILE_CHEST: u8 = b'"';
const SEARCH_RADIUS: i32 = 2;
const RING_OF_SEEKING_SEARCH_CHANCE: u32 = 10;
const TILE_STAIRS: u8 = b'>';
const TILE_STATUE: u8 = b'&';
const TILE_BONES: u8 = b'%';
const TILE_GRAVE: u8 = b'|';
const TILE_WEB: u8 = b'~';
const TILE_CAMPFIRE: u8 = b'^';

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

/// Ability labels in score order: STR, DEX, CON, INT, WIS, CHA.
const ABILITY_NAMES: [&str; 6] = [
    "Strength",
    "Dexterity",
    "Constitution",
    "Intelligence",
    "Wisdom",
    "Charisma",
];

/// Inclusive starting ranges in ability order, indexed by `CharacterClass`
/// discriminant: Warrior, Rogue, Paladin, Wizard, Cleric, Ranger, Bard,
/// Druid. Every range spans three values and every class averages 64 points.
const CLASS_STAT_RANGES: [[(i32, i32); 6]; 8] = [
    [(15, 17), (10, 12), (12, 14), (7, 9), (8, 10), (6, 8)],
    [(9, 11), (15, 17), (10, 12), (9, 11), (7, 9), (8, 10)],
    [(10, 12), (10, 12), (11, 13), (6, 8), (13, 15), (8, 10)],
    [(7, 9), (10, 12), (9, 11), (15, 17), (9, 11), (8, 10)],
    [(10, 12), (8, 10), (11, 13), (8, 10), (14, 16), (7, 9)],
    [(9, 11), (15, 17), (10, 12), (8, 10), (9, 11), (7, 9)],
    [(7, 9), (10, 12), (10, 12), (9, 11), (8, 10), (14, 16)],
    [(9, 11), (9, 11), (11, 13), (8, 10), (14, 16), (7, 9)],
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EncounteredMonster {
    Kind(MonsterKind),
    Named(u8),
    Legend(u16),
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

    fn prayer_help(self) -> &'static str {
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
enum PrayerProblem {
    Hunger,
    Poison,
    Disease,
    LowHealth,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HungerStage {
    WellFed,
    Normal,
    Hungry,
    VeryHungry,
    Starving,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemPrompt {
    Equip,
    Unequip,
    Drop,
    Quaff,
    ReadScroll,
    IdentifyTarget,
    CastSpell,
    MagicMissileTarget,
    SmiteTarget,
    PathDirectionTarget,
    FireboltTarget,
    SleepTarget,
    BlinkTarget,
    DrainLifeTarget,
    SacredFlameTarget,
    Eat,
    Examine,
    Pickup,
    Monster,
    SurveyCairn,
    TollHouse,
    Cellar,
}

pub struct DungeonState {
    pub(crate) tiles: Vec<u8>,
    pub(crate) explored: Vec<bool>,
    pub(crate) lit: Vec<bool>,
    pub(crate) px: usize,
    pub(crate) py: usize,
    pub(crate) hit_points: i32,
    pub(crate) mana: i32,
    pub(crate) strength: i32,
    pub(crate) dexterity: i32,
    pub(crate) constitution: i32,
    pub(crate) intelligence: i32,
    pub(crate) wisdom: i32,
    pub(crate) charisma: i32,
    pub(crate) xp: i32,
    pub(crate) monsters: Vec<Monster>,
    pub(crate) options: DisplayOptions,
    pub(crate) font_dirty: bool,
    pub(crate) keymap_dirty: bool,
    pub(crate) seed: u64,
    pub(crate) depth: u32,
    pub(crate) speed: u8,
    pub(crate) unique_mask: u32,
    pub(crate) mythic_mask: Vec<u64>,
    pub(crate) named_mask: u16,
    pub(crate) class: CharacterClass,
    pub(crate) class_path: Option<ClassPath>,
    pub(crate) god: God,
    pub(crate) god_standing: i32,
    pub(crate) pray_cooldown: u16,
    pub(crate) level: u32,
    pub(crate) choosing_class: bool,
    pub(crate) choosing_path: bool,
    pub(crate) turn: u64,
    pub(crate) rng: GameRng,
    pub(crate) items: Vec<Item>,
    pub(crate) hidden_items: Vec<Item>,
    pub(crate) chests: Vec<Chest>,
    pub(crate) threads: Vec<plotlines::ThreadSlot>,
    pub(crate) plot_sites: Vec<plotlines::PlotSite>,
    pub(crate) inventory: Vec<Gear>,
    pub(crate) potion_stacks: Vec<PotionStack>,
    pub(crate) scroll_stacks: Vec<ScrollStack>,
    pub(crate) scrolls_identified: u8,
    pub(crate) scroll_labels: [u8; 5],
    pub(crate) food_stacks: Vec<FoodStack>,
    pub(crate) satiety: i32,
    pub(crate) poisoned_turns: u8,
    pub(crate) diseased: bool,
    pub(crate) shield_turns: u8,
    pub(crate) divine_ward_turns: u8,
    pub(crate) bless_turns: u8,
    pub(crate) light_spell_turns: u8,
    pub(crate) path_buff_turns: u8,
    pub(crate) path_cooldown: u8,
    pub(crate) equipment: [Option<Gear>; SLOT_COUNT],
    pub(crate) money: u32,
    pub(crate) item_prompt: Option<ItemPrompt>,
    pub(crate) pickup_list: bool,
    pub(crate) monster_list: bool,
    pub(crate) encountered_kinds: u64,
    pub(crate) encountered_names: u16,
    pub(crate) encountered_legends: Vec<u16>,
    pub(crate) monster_page: usize,
    pub(crate) pickup_edit: Option<Vec<u8>>,
    pub(crate) debug_log: Vec<Vec<u8>>,
    pub(crate) message_serial: u64,
    pub(crate) action_serial: u64,
    pub(crate) messages: Vec<Vec<u8>>,
    pub(crate) message_shown: usize,
    pub(crate) message_line_offset: usize,
    pub(crate) command_buf: Vec<u8>,
    pub(crate) confirm_quit: bool,
    pub(crate) look_cursor: Option<(usize, usize)>,
    pub(crate) fire_mode: bool,
    pub(crate) autorunning: bool,
    pub(crate) pending_path_spell: u8,
}

impl DungeonState {
    pub fn new() -> Self {
        Self::new_with_seed(0x00C0_FFEE_F00D_BAAD)
    }

    pub fn new_with_seed(seed: u64) -> Self {
        let mut rng = GameRng::new(seed);
        let (mut tiles, rooms, _stairs, level_kind, lit) = generate_level(seed, 1);
        let threads = plotlines::initial_threads(seed, |depth| {
            level_kind_at_depth(seed, depth) == LevelKind::Normal
        });
        let (px, py) = rooms.first().map(Room::center).unwrap_or((2, 2));
        let mut named_mask = 0u16;
        let monsters =
            spawn_monsters(&tiles, &rooms, level_kind, 1, &mut rng, &mut named_mask);
        let mut unique_mask = 0u32;
        let mut mythic_mask = vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
        let items = spawn_items(&tiles, &rooms, 1, &mut rng, &mut unique_mask, &mut mythic_mask);
        let mut extras_rng = GameRng::new(seed ^ 0x6A09_E667_F3BC_C909);
        let mut occupied: Vec<(usize, usize)> = items
            .iter()
            .map(|item| (item.x, item.y))
            .chain(monsters.iter().map(|monster| (monster.x, monster.y)))
            .collect();
        occupied.push((px as usize, py as usize));
        let hidden_items =
            spawn_hidden_items(&tiles, &rooms, 1, &mut extras_rng, &occupied);
        occupied.extend(hidden_items.iter().map(|item| (item.x, item.y)));
        let chests = spawn_chests(&mut tiles, &rooms, 1, &mut extras_rng, &occupied);
        let mut equipment = [None; SLOT_COUNT];
        let mut starter_lantern = Gear::new(ItemKind::Lantern);
        starter_lantern.letter = b'a';
        equipment[GearSlot::LeftHand.index()] = Some(starter_lantern);
        let mut scroll_label_rng = GameRng::new(seed ^ 0x5C40_11A5_7EED);
        let scroll_labels = randomize_scroll_labels(&mut scroll_label_rng);
        let mut patron_rng = GameRng::new(seed ^ 0x0DDB_1A5E_5BAD_5EED);
        let god = God::ALL[(patron_rng.next_u32() as usize) % God::ALL.len()];

        let mut state = Self {
            tiles,
            explored: vec![false; W * H],
            lit,
            px: px as usize,
            py: py as usize,
            hit_points: 24,
            mana: 0,
            strength: 10,
            dexterity: 10,
            constitution: 10,
            intelligence: 10,
            wisdom: 10,
            charisma: 10,
            xp: 0,
            monsters,
            options: DisplayOptions::default(),
            font_dirty: true,
            keymap_dirty: true,
            seed,
            depth: 1,
            speed: 10,
            class: CharacterClass::Warrior,
            class_path: None,
            god,
            god_standing: GOD_STANDING_START,
            pray_cooldown: 0,
            level: 1,
            choosing_class: true,
            choosing_path: false,
            turn: 0,
            rng,
            items,
            hidden_items,
            chests,
            threads,
            plot_sites: Vec::new(),
            unique_mask,
            mythic_mask,
            named_mask,
            inventory: Vec::new(),
            potion_stacks: Vec::new(),
            scroll_stacks: Vec::new(),
            scrolls_identified: 0,
            scroll_labels,
            food_stacks: Vec::new(),
            satiety: MAX_SATIETY,
            poisoned_turns: 0,
            diseased: false,
            shield_turns: 0,
            divine_ward_turns: 0,
            bless_turns: 0,
            light_spell_turns: 0,
            path_buff_turns: 0,
            path_cooldown: 0,
            equipment,
            money: 0,
            item_prompt: None,
            pickup_list: false,
            monster_list: false,
            encountered_kinds: 0,
            encountered_names: 0,
            encountered_legends: Vec::new(),
            monster_page: 0,
            pickup_edit: None,
            debug_log: Vec::new(),
            message_serial: 0,
            action_serial: 0,
            messages: vec![b"Welcome to the dungeon.".to_vec()],
            message_shown: 0,
            message_line_offset: 0,
            command_buf: Vec::new(),
            confirm_quit: false,
            look_cursor: None,
            fire_mode: false,
            autorunning: false,
            pending_path_spell: 0,
        };
        state.place_plot_sites(&rooms);
        state
    }

    pub(crate) fn stairs_pos(&self) -> Option<(usize, usize)> {
        self.tiles.iter().position(|&t| t == TILE_STAIRS).map(|i| (i % W, i / W))
    }

    fn set_message(&mut self, text: &str) {
        self.message_serial = self.message_serial.wrapping_add(1);
        self.messages.push(text.as_bytes().to_vec());
        if self.messages.len() > MESSAGE_HISTORY {
            let drop = self.messages.len() - MESSAGE_HISTORY;
            self.messages.drain(0..drop);
            if self.message_shown < drop {
                self.message_shown = 0;
                self.message_line_offset = 0;
            } else {
                self.message_shown -= drop;
            }
        }
    }

    fn record_debug(&mut self, text: alloc::string::String) {
        self.debug_log.push(text.into_bytes());
        if self.debug_log.len() > 32 {
            let drop = self.debug_log.len() - 32;
            self.debug_log.drain(0..drop);
        }
    }

    fn flowed_message_lines(&self) -> Vec<alloc::string::String> {
        let mut lines: Vec<alloc::string::String> = Vec::new();
        let mut current = alloc::string::String::new();
        let start = self.message_shown.min(self.messages.len());
        for bytes in &self.messages[start..] {
            let text = core::str::from_utf8(bytes).unwrap_or("");
            for word in text.split_whitespace() {
                if word.len() > MESSAGE_WIDTH {
                    if !current.is_empty() {
                        lines.push(core::mem::take(&mut current));
                    }
                    let mut chunk = alloc::string::String::new();
                    for ch in word.chars() {
                        if chunk.len() + ch.len_utf8() > MESSAGE_WIDTH {
                            lines.push(core::mem::take(&mut chunk));
                        }
                        chunk.push(ch);
                    }
                    if !chunk.is_empty() {
                        lines.push(chunk);
                    }
                    continue;
                }
                if !current.is_empty() && current.len() + 1 + word.len() > MESSAGE_WIDTH {
                    lines.push(core::mem::take(&mut current));
                }
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        lines
    }

    fn wrapped_message_page(&self) -> (Vec<DisplayLine>, bool) {
        let all_lines = self.flowed_message_lines();
        let offset = self.message_line_offset.min(all_lines.len());
        let lines: Vec<DisplayLine> = all_lines
            .into_iter()
            .skip(offset)
            .map(|text| DisplayLine { text })
            .collect();
        let more = lines.len() > MESSAGE_LINES;
        (lines, more)
    }

    fn has_more_messages(&self) -> bool {
        self.wrapped_message_page().1
    }

    fn acknowledge_messages(&mut self) {
        let (lines, more) = self.wrapped_message_page();
        if !more || lines.is_empty() {
            self.message_shown = self.messages.len();
            self.message_line_offset = 0;
            return;
        }
        self.message_line_offset = self.message_line_offset.saturating_add(MESSAGE_LINES);
    }

    fn note_visible_monsters(&mut self, visibility: &[bool]) {
        for monster in &self.monsters {
            if !monster.is_alive() {
                continue;
            }
            let index = monster.y * W + monster.x;
            if visibility.get(index).copied().unwrap_or(false) {
                self.encountered_kinds |= 1u64 << (monster.kind as u32);
                if named_def(monster.name_id).is_some() {
                    self.encountered_names |= 1u16 << (monster.name_id as u32 - 1);
                }
                if monster.legend_id > 0
                    && !self.encountered_legends.contains(&monster.legend_id)
                {
                    self.encountered_legends.push(monster.legend_id);
                }
            }
        }
    }

    fn encountered_monsters(&self) -> Vec<EncounteredMonster> {
        let mut entries = Vec::new();
        for index in 0..MONSTERS.len() {
            if self.encountered_kinds & (1u64 << index as u32) != 0 {
                if let Some(kind) = MonsterKind::from_u8(index as u8) {
                    entries.push(EncounteredMonster::Kind(kind));
                }
            }
        }
        for def in NAMED_MONSTERS {
            if self.encountered_names & (1u16 << (def.id - 1)) != 0 {
                entries.push(EncounteredMonster::Named(def.id));
            }
        }
        for id in &self.encountered_legends {
            entries.push(EncounteredMonster::Legend(*id));
        }
        entries
    }

    fn encountered_monster_name(entry: EncounteredMonster) -> &'static str {
        match entry {
            EncounteredMonster::Kind(kind) => kind.def().name,
            EncounteredMonster::Named(id) => named_def(id).map(|d| d.name).unwrap_or("unknown"),
            EncounteredMonster::Legend(id) => LEGENDS
                .get(id as usize - 1)
                .map(|def| def.name)
                .unwrap_or("unknown"),
        }
    }

    fn monster_info(&self, entry: EncounteredMonster) -> Vec<alloc::string::String> {
        let (kind, description) = match entry {
            EncounteredMonster::Kind(kind) => (kind, kind.def().description),
            EncounteredMonster::Named(id) => {
                let def = named_def(id).unwrap();
                (def.kind, def.description)
            }
            EncounteredMonster::Legend(id) => {
                let def = LEGENDS.get(id as usize - 1).unwrap();
                (def.base, def.description)
            }
        };
        let name = Self::encountered_monster_name(entry);
        let mut prose = match entry {
            EncounteredMonster::Legend(_) => {
                alloc::format!("{} is {}", name, lowercase_first(description))
            }
            _ => alloc::string::String::from(description),
        };
        let lower = description.to_ascii_lowercase();
        let mut sentences: Vec<alloc::string::String> = Vec::new();

        let fast = kind.speed() >= 13;
        let slow = kind.speed() <= 9;
        let speed_described = lower.contains("quick")
            || lower.contains("fast")
            || lower.contains("slow")
            || lower.contains("speed")
            || lower.contains("swift");
        let regen = kind.regeneration() > 0;
        let regen_described = lower.contains("regenerat")
            || lower.contains("knit")
            || lower.contains("heal");
        if !speed_described && (fast || slow) && !regen_described && regen {
            if fast {
                sentences.push(alloc::string::String::from(
                    "It moves quickly, and regenerates damage.",
                ));
            } else {
                sentences.push(alloc::string::String::from(
                    "It moves slowly, and regenerates damage.",
                ));
            }
        } else {
            if !speed_described && fast {
                sentences.push(alloc::string::String::from("It moves quickly."));
            } else if !speed_described && slow {
                sentences.push(alloc::string::String::from("It moves slowly."));
            }
            if !regen_described && regen {
                if kind.regeneration_period() <= 2 {
                    sentences.push(alloc::string::String::from(
                        "It regenerates damage quickly.",
                    ));
                } else {
                    sentences.push(alloc::string::String::from("It regenerates damage."));
                }
            }
        }

        if kind.is_goblinoid()
            && !lower.contains("warband")
            && !lower.contains("pack")
            && !lower.contains("raid")
        {
            sentences.push(alloc::string::String::from(
                "It fights in goblinoid warbands.",
            ));
        }
        if kind.ranged_range() > 0
            && !lower.contains("shoot")
            && !lower.contains("arrow")
            && !lower.contains("marksman")
            && !lower.contains("ranged")
            && !lower.contains("distance")
        {
            sentences.push(alloc::string::String::from(
                "It attacks from a distance.",
            ));
        }
        if kind.venom_damage() > 0
            && !lower.contains("poison")
            && !lower.contains("venom")
            && !lower.contains("toxic")
        {
            sentences.push(alloc::string::String::from(
                "Its attacks carry venom.",
            ));
        }
        if kind.life_drain()
            && !lower.contains("drain")
            && !lower.contains("steals")
            && !lower.contains("steal")
        {
            sentences.push(alloc::string::String::from(
                "It drains life from its victims.",
            ));
        }
        if kind.damage_soak() > 0
            && !lower.contains("bone")
            && !lower.contains("blunt")
        {
            sentences.push(alloc::string::String::from(
                "Its bones absorb the impact of blows.",
            ));
        }

        let mut immune: Vec<&str> = Vec::new();
        let mut vulnerable: Vec<&str> = Vec::new();
        for damage_type in ALL_DAMAGE_TYPES {
            match kind.damage_multiplier(damage_type) {
                0 => immune.push(damage_type.label()),
                2 => vulnerable.push(damage_type.label()),
                _ => {}
            }
        }
        if !immune.is_empty() && !vulnerable.is_empty() {
            sentences.push(alloc::format!(
                "It is immune to {} damage, but vulnerable to {} damage.",
                join_prose_list(&immune),
                join_prose_list(&vulnerable)
            ));
        } else if !immune.is_empty() {
            sentences.push(alloc::format!(
                "It is immune to {} damage.",
                join_prose_list(&immune)
            ));
        } else if !vulnerable.is_empty() {
            sentences.push(alloc::format!(
                "It is vulnerable to {} damage.",
                join_prose_list(&vulnerable)
            ));
        }

        if matches!(entry, EncounteredMonster::Legend(_)) && !sentences.is_empty() {
            prose.push(' ');
            prose.push_str(&join_prose_clauses(&sentences));
        } else {
            for sentence in sentences {
                prose.push(' ');
                prose.push_str(&sentence);
            }
        }
        vec![prose]
    }

    fn pickup_item_label(&self, item: &Item) -> alloc::string::String {
        if item.kind == ItemKind::Gold {
            alloc::format!("{} gold", item.amount.max(1))
        } else if item.kind.is_scroll() {
            self.scroll_display_name(item.kind, self.is_scroll_identified(item.kind))
        } else if let Some(gear) = item.gear() {
            gear.name()
        } else if let Some(def) = item.myth_def() {
            alloc::string::String::from(def.name)
        } else {
            alloc::string::String::from(item.kind.name())
        }
    }

    fn is_scroll_identified(&self, kind: ItemKind) -> bool {
        let bit = match kind {
            ItemKind::ScrollEnchantArmor => 1,
            ItemKind::ScrollDestroyArmor => 2,
            ItemKind::ScrollEnchantWeapon => 4,
            ItemKind::ScrollDestroyWeapon => 8,
            ItemKind::ScrollIdentify => 16,
            _ => 0,
        };
        bit != 0 && self.scrolls_identified & bit != 0
    }

    pub(crate) fn scroll_label(&self, kind: ItemKind) -> &'static str {
        let index = match kind {
            ItemKind::ScrollEnchantArmor => self.scroll_labels[0],
            ItemKind::ScrollDestroyArmor => self.scroll_labels[1],
            ItemKind::ScrollEnchantWeapon => self.scroll_labels[2],
            ItemKind::ScrollDestroyWeapon => self.scroll_labels[3],
            ItemKind::ScrollIdentify => self.scroll_labels[4],
            _ => 0,
        };
        SCROLL_LABELS
            .get(index as usize)
            .copied()
            .unwrap_or(SCROLL_LABELS[0])
    }

    fn scroll_display_name(&self, kind: ItemKind, identified: bool) -> alloc::string::String {
        if identified {
            alloc::format!("scroll of {}", kind.spell_name())
        } else {
            alloc::format!("scroll labeled {}", self.scroll_label(kind))
        }
    }

    pub(crate) fn scroll_stack_name(&self, stack: ScrollStack) -> alloc::string::String {
        stack.name(
            self.is_scroll_identified(stack.kind),
            self.scroll_label(stack.kind),
        )
    }

    fn mark_scroll_identified(&mut self, kind: ItemKind) {
        let bit = match kind {
            ItemKind::ScrollEnchantArmor => 1,
            ItemKind::ScrollDestroyArmor => 2,
            ItemKind::ScrollEnchantWeapon => 4,
            ItemKind::ScrollDestroyWeapon => 8,
            ItemKind::ScrollIdentify => 16,
            _ => 0,
        };
        self.scrolls_identified |= bit;
    }

    /// Handle the `,` command. Returns true when a single item was picked up
    /// immediately (the caller should consume a turn). Multiple items open the
    /// pickup chooser instead.
    fn start_pickup(&mut self) -> bool {
        let indices: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.x == self.px && item.y == self.py)
            .map(|(index, _)| index)
            .collect();
        match indices.len() {
            0 => {
                self.set_message("There is nothing here to pick up.");
                false
            }
            1 => self.pick_item_at(indices[0]),
            _ => {
                self.options.inventory_open = false;
                self.options.menu_open = false;
                self.options.help_open = false;
                self.pickup_list = true;
                self.item_prompt = Some(ItemPrompt::Pickup);
                self.replace_message("Pick up which item? [a-z]");
                false
            }
        }
    }

    #[allow(dead_code)]
    fn pick_item_at_player(&mut self) -> bool {
        let Some(index) = self.items.iter().position(|i| i.x == self.px && i.y == self.py) else {
            return false;
        };
        self.pick_item_at(index)
    }

    fn auto_pickup_at_player(&mut self) -> bool {
        let setting = self.options.autopickup;
        if setting == AutoPickup::Off {
            return false;
        }
        let mut picked = false;
        loop {
            let Some(index) = self.items.iter().position(|i| {
                i.x == self.px && i.y == self.py && setting.matches(i.glyph())
            }) else {
                break;
            };
            if !self.pick_item_at(index) {
                break;
            }
            picked = true;
        }
        picked
    }

    fn pick_item_at(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        let item = self.items.remove(index);
        if item.kind == ItemKind::Gold {
            let mut amount = item.amount.max(1) as u32;
            if self.threads.iter().any(|thread| {
                thread.id == plotlines::UNPAID_TOLL_ID && thread.is_complete()
            }) {
                amount = plotlines::gold_with_toll_bonus(amount);
            }
            self.money = self.money.saturating_add(amount);
            let mut msg = alloc::string::String::from("You pick up ");
            msg.push_str(&alloc::format!("{} gold.", amount));
            self.set_message(&msg);
            self.record_debug(alloc::format!("Player picked up {} gold.", amount));
            return true;
        }
        if item.is_myth_food() {
            if let Some(stack) = self
                .food_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
            {
                stack.count = stack.count.saturating_add(1);
            } else {
                if self.carried_len() >= MAX_CARRY {
                    self.items.push(item);
                    self.set_message("Your pack is full.");
                    return false;
                }
                let Some(letter) = self.allocate_letter() else {
                    self.items.push(item);
                    self.set_message("No free inventory letter.");
                    return false;
                };
                self.food_stacks.push(FoodStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                    myth_id: item.myth_id,
                });
            }
            let name = item.myth_def().unwrap().name;
            self.set_message(&alloc::format!("You pick up {}.", name));
            self.record_debug(alloc::format!("Player picked up {}.", name));
            return true;
        }
        if item.kind.is_potion() {
            if let Some(stack) = self
                .potion_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
            {
                stack.count = stack.count.saturating_add(1);
            } else {
                if self.carried_len() >= MAX_CARRY {
                    self.items.push(item);
                    self.set_message("Your pack is full.");
                    return false;
                }
                let Some(letter) = self.allocate_letter() else {
                    self.items.push(item);
                    self.set_message("No free inventory letter.");
                    return false;
                };
                self.potion_stacks.push(PotionStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                    myth_id: item.myth_id,
                });
            }
            let (msg, debug_name) = if let Some(def) = item.myth_def() {
                (
                    alloc::format!("You pick up {}.", def.name),
                    alloc::string::String::from(def.name),
                )
            } else {
                (
                    alloc::format!("You pick up a {}.", item.kind.name()),
                    alloc::format!("a {}", item.kind.name()),
                )
            };
            self.set_message(&msg);
            self.record_debug(alloc::format!("Player picked up {}.", debug_name));
            return true;
        }
        if item.kind.is_scroll() {
            if let Some(stack) = self
                .scroll_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind)
            {
                stack.count = stack.count.saturating_add(1);
            } else {
                if self.carried_len() >= MAX_CARRY {
                    self.items.push(item);
                    self.set_message("Your pack is full.");
                    return false;
                }
                let Some(letter) = self.allocate_letter() else {
                    self.items.push(item);
                    self.set_message("No free inventory letter.");
                    return false;
                };
                self.scroll_stacks.push(ScrollStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                });
            }
            let label = self.scroll_display_name(
                item.kind,
                self.is_scroll_identified(item.kind),
            );
            let msg = alloc::format!("You pick up a {}.", label);
            self.set_message(&msg);
            self.record_debug(alloc::format!("Player picked up {}.", label));
            return true;
        }
        if item.kind.is_food() {
            if let Some(stack) = self
                .food_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind)
            {
                stack.count = stack.count.saturating_add(1);
            } else {
                if self.carried_len() >= MAX_CARRY {
                    self.items.push(item);
                    self.set_message("Your pack is full.");
                    return false;
                }
                let Some(letter) = self.allocate_letter() else {
                    self.items.push(item);
                    self.set_message("No free inventory letter.");
                    return false;
                };
                self.food_stacks.push(FoodStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                    myth_id: 0,
                });
            }
            let label = alloc::format!("{} {}", item.kind.article(), item.kind.name());
            self.set_message(&alloc::format!("You pick up {}.", label));
            self.record_debug(alloc::format!("Player picked up {}.", label));
            return true;
        }
        if self.carried_len() >= MAX_CARRY {
            self.items.push(item);
            self.set_message("Your pack is full.");
            return false;
        }
        let mut gear = item.gear().expect("non-consumable item is gear");
        let Some(letter) = self.allocate_letter() else {
            self.items.push(item);
            self.set_message("No free inventory letter.");
            return false;
        };
        gear.letter = letter;
        self.inventory.push(gear);
        let mut msg = alloc::string::String::from("You pick up ");
        msg.push_str(&gear.name_with_article());
        msg.push('.');
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player picked up {}.", gear.name()));
        true
    }

    fn describe_current_space(&mut self) {
        let items: Vec<&Item> = self
            .items
            .iter()
            .filter(|i| i.x == self.px && i.y == self.py)
            .collect();
        if items.is_empty() {
            if let Some(site) = self.plot_site_at(self.px, self.py) {
                self.set_message(site.kind.look_text());
                return;
            }
            let tile = self.tile(self.px, self.py);
            let text = match tile {
                TILE_STAIRS => "You are standing on a staircase leading down.",
                TILE_DOOR => "You are standing at a closed door.",
                TILE_DOOR_OPEN => "You are standing in an open doorway.",
                TILE_CHEST => "You are standing beside a chest.",
                TILE_CORRIDOR => "You are standing in a corridor.",
                TILE_BONES => "You are standing among old bones.",
                TILE_WEB => "You are standing in sticky spider webs.",
                _ => "The floor here is empty.",
            };
            self.set_message(text);
            return;
        }
        let mut msg = alloc::string::String::from("On the ground here: ");
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                msg.push_str(", ");
            }
            if item.kind == ItemKind::Gold {
                msg.push_str(&alloc::format!("{} gold", item.amount.max(1)));
            } else if item.kind.is_scroll() {
                msg.push_str(&self.pickup_item_label(item));
            } else if let Some(gear) = item.gear() {
                msg.push_str(&gear.name_with_article());
            } else if let Some(def) = item.myth_def() {
                msg.push_str(def.name);
            } else {
                msg.push_str(item.kind.article());
                msg.push(' ');
                msg.push_str(item.kind.name());
            }
        }
        msg.push('.');
        if self.tile(self.px, self.py) == TILE_STAIRS {
            msg.push_str(" A staircase leads down here.");
        }
        self.set_message(&msg);
    }

    fn start_look_mode(&mut self) {
        self.look_cursor = Some((self.px, self.py));
        let description = self.describe_look_at(self.px, self.py);
        self.replace_message(&description);
    }

    fn handle_look_cursor(&mut self, key: GameKey) {
        match key {
            GameKey::Move { dx, dy } | GameKey::Run { dx, dy } => {
                let Some((cx, cy)) = self.look_cursor else {
                    return;
                };
                let nx = (cx as i32 + dx).clamp(0, W as i32 - 1) as usize;
                let ny = (cy as i32 + dy).clamp(0, H as i32 - 1) as usize;
                self.look_cursor = Some((nx, ny));
                let description = self.describe_look_at(nx, ny);
                self.replace_message(&description);
            }
            GameKey::Char(0x1b)
            | GameKey::Char(b'/')
            | GameKey::Char(b'\n')
            | GameKey::Char(b'\r')
            | GameKey::Char(b' ') => {
                self.look_cursor = None;
            }
            GameKey::Quit => {
                self.look_cursor = None;
                self.confirm_quit = true;
                self.replace_message("Really quit? [yn]");
            }
            _ => {}
        }
    }

    fn monster_look_text(monster: &Monster) -> alloc::string::String {
        let (name, description, kind) = if let Some(legend) = monster.legend() {
            (legend.name, legend.description, legend.base)
        } else if let Some(def) = named_def(monster.name_id) {
            (def.name, def.description, def.kind)
        } else if let Some(def) = plotlines::opponent_by_name_id(monster.name_id) {
            (def.name, def.description, def.kind)
        } else {
            let def = monster.kind.def();
            (def.name, def.description, monster.kind)
        };
        alloc::format!(
            "{}: {} (HP {}/{}, attack {}, AC {}).",
            name,
            description,
            monster.hp.max(0),
            monster.max_hp,
            monster.attack,
            kind.def().ac
        )
    }

    fn items_look_text(&self, x: usize, y: usize) -> alloc::string::String {
        let mut labels: Vec<alloc::string::String> = Vec::new();
        for item in self.items.iter().filter(|item| item.x == x && item.y == y) {
            labels.push(self.pickup_item_label(item));
        }
        if labels.is_empty() {
            return alloc::string::String::new();
        }
        let mut text = alloc::string::String::from(" On the ground: ");
        let shown = labels.len().min(3);
        for (index, label) in labels.iter().take(shown).enumerate() {
            if index > 0 {
                text.push_str(", ");
            }
            text.push_str(label);
        }
        if labels.len() > shown {
            text.push_str(&alloc::format!(", and {} more", labels.len() - shown));
        }
        text.push('.');
        text
    }

    fn terrain_look_text(tile: u8) -> &'static str {
        match tile {
            TILE_WALL | TILE_HIDDEN_DOOR => "A rough stone wall.",
            TILE_ROCK => "Solid unworked rock.",
            TILE_ROOM => "An open dungeon floor.",
            TILE_CORRIDOR => "A narrow corridor.",
            TILE_DOOR => "A closed door.",
            TILE_DOOR_OPEN => "An open doorway.",
            TILE_CHEST => "A sturdy wooden chest.",
            TILE_STAIRS => "A staircase leading down.",
            TILE_STATUE => "A weathered stone statue, perhaps a petrified adventurer.",
            TILE_BONES => "Old bones scattered across the floor.",
            TILE_GRAVE => "A cold stone gravestone.",
            TILE_WEB => "Thick, sticky spider webs.",
            TILE_CAMPFIRE => "A crackling campfire.",
            _ => "Unremarkable ground.",
        }
    }

    fn describe_look_at(&self, x: usize, y: usize) -> alloc::string::String {
        let index = y * W + x;
        let prefix = alloc::format!("({}, {}) ", x + 1, y + 1);
        if !self.explored[index] {
            return alloc::format!("{}Unexplored darkness.", prefix);
        }
        let visibility = self.compute_visibility();
        let visible = visibility[index];
        if x == self.px && y == self.py {
            let mut text = alloc::format!("{}You are here.", prefix);
            if let Some(site) = self.plot_site_at(x, y) {
                text.push(' ');
                text.push_str(site.kind.look_text());
            }
            let terrain = Self::terrain_look_text(self.tile(x, y));
            if self.tile(x, y) != TILE_ROOM {
                text.push(' ');
                text.push_str(terrain);
            }
            text.push_str(&self.items_look_text(x, y));
            return text;
        }
        if visible {
            if let Some(monster) = self
                .monsters
                .iter()
                .find(|m| m.is_alive() && m.x == x && m.y == y)
            {
                let mut text = alloc::format!("{}{}", prefix, Self::monster_look_text(monster));
                text.push_str(&self.items_look_text(x, y));
                return text;
            }
            if let Some(site) = self.plot_site_at(x, y) {
                let mut text = alloc::format!("{}{}", prefix, site.kind.look_text());
                text.push_str(&self.items_look_text(x, y));
                return text;
            }
        } else if let Some(site) = self.plot_site_at(x, y) {
            return alloc::format!(
                "{}{} (remembered, out of sight)",
                prefix,
                site.kind.look_text()
            );
        }
        let mut text = alloc::format!("{}{}", prefix, Self::terrain_look_text(self.tile(x, y)));
        if visible {
            text.push_str(&self.items_look_text(x, y));
        } else {
            text.push_str(" (remembered, out of sight)");
        }
        text
    }

    fn carried_len(&self) -> usize {
        self.inventory.len()
            + self.potion_stacks.len()
            + self.scroll_stacks.len()
            + self.food_stacks.len()
    }

    fn drop_inventory_index(&mut self, index: usize) -> bool {
        if index >= self.inventory.len() {
            return false;
        }
        let gear = self.inventory.remove(index);
        self.items.push(Item {
            x: self.px,
            y: self.py,
            kind: gear.kind,
            amount: 0,
            bonus: gear.bonus,
            unique: gear.unique,
            myth_id: gear.myth_id,
            blessing: gear.blessing,
            bonus_known: gear.bonus_known,
        });
        let msg = if gear.is_named() {
            alloc::format!("You drop {}.", gear.name())
        } else {
            alloc::format!("You drop the {}.", gear.name())
        };
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player dropped {}.", gear.name()));
        true
    }

    fn drop_one_potion(&mut self, letter: u8) -> bool {
        let Some(index) = self
            .potion_stacks
            .iter()
            .position(|stack| stack.letter == letter)
        else {
            return false;
        };
        let kind = self.potion_stacks[index].kind;
        let myth_id = self.potion_stacks[index].myth_id;
        self.potion_stacks[index].count -= 1;
        if self.potion_stacks[index].count == 0 {
            self.potion_stacks.remove(index);
        }
        self.items.push(Item { blessing: None, x: self.px, y: self.py, kind, amount: 0, bonus: 0, bonus_known: false, unique: 0, myth_id });
        let msg = if let Some(def) = myth_def(myth_id) {
            alloc::format!("You drop {}.", def.name)
        } else {
            alloc::format!("You drop a {}.", kind.name())
        };
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player dropped {}.", if myth_def(myth_id).is_some() { msg.trim_start_matches("You drop ").trim_end_matches('.') } else { kind.name() }));
        true
    }

    fn drop_one_scroll(&mut self, letter: u8) -> bool {
        let Some(index) = self
            .scroll_stacks
            .iter()
            .position(|stack| stack.letter == letter)
        else {
            return false;
        };
        let kind = self.scroll_stacks[index].kind;
        self.scroll_stacks[index].count -= 1;
        if self.scroll_stacks[index].count == 0 {
            self.scroll_stacks.remove(index);
        }
        self.items.push(Item {
            blessing: None,
            x: self.px,
            y: self.py,
            kind,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        let label = self.scroll_display_name(kind, self.is_scroll_identified(kind));
        self.set_message(&alloc::format!("You drop a {}.", label));
        self.record_debug(alloc::format!("Player dropped {}.", label));
        true
    }

    fn drop_one_food(&mut self, letter: u8) -> bool {
        let Some(index) = self
            .food_stacks
            .iter()
            .position(|stack| stack.letter == letter)
        else {
            return false;
        };
        let kind = self.food_stacks[index].kind;
        let myth_id = self.food_stacks[index].myth_id;
        self.food_stacks[index].count -= 1;
        if self.food_stacks[index].count == 0 {
            self.food_stacks.remove(index);
        }
        self.items.push(Item {
            blessing: None,
            x: self.px,
            y: self.py,
            kind,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id,
        });
        if let Some(def) = myth_def(myth_id) {
            self.set_message(&alloc::format!("You drop {}.", def.name));
            self.record_debug(alloc::format!("Player dropped {}.", def.name));
        } else {
            let label = alloc::format!("{} {}", kind.article(), kind.name());
            self.set_message(&alloc::format!("You drop {}.", label));
            self.record_debug(alloc::format!("Player dropped {}.", label));
        }
        true
    }

    fn occupied_slots(&self) -> Vec<usize> {
        let mut occupied = Vec::new();
        for slot in ALL_SLOTS {
            if self.equipment[slot.index()].is_some() {
                occupied.push(slot.index());
            }
        }
        occupied
    }

    fn letter_in_use(&self, letter: u8) -> bool {
        self.potion_stacks.iter().any(|stack| stack.letter == letter)
            || self.scroll_stacks.iter().any(|stack| stack.letter == letter)
            || self.food_stacks.iter().any(|stack| stack.letter == letter)
            || self.inventory.iter().any(|gear| gear.letter == letter)
            || self
                .equipment
                .iter()
                .flatten()
                .any(|gear| gear.letter == letter)
    }

    fn potion_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.potion_stacks.iter().position(|stack| stack.letter == letter)
    }

    fn scroll_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.scroll_stacks.iter().position(|stack| stack.letter == letter)
    }

    fn food_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.food_stacks.iter().position(|stack| stack.letter == letter)
    }

    fn total_potions(&self) -> u16 {
        self.potion_stacks
            .iter()
            .fold(0u16, |sum, stack| sum.saturating_add(stack.count))
    }

    fn allocate_letter(&self) -> Option<u8> {
        (b'a'..=b'z').find(|letter| !self.letter_in_use(*letter))
    }

    fn carried_index_for_letter(&self, letter: u8) -> Option<usize> {
        self.inventory.iter().position(|gear| gear.letter == letter)
    }

    fn slot_for_letter(&self, letter: u8) -> Option<usize> {
        ALL_SLOTS
            .iter()
            .map(|slot| slot.index())
            .find(|index| {
                self.equipment[*index]
                    .map(|gear| gear.letter == letter)
                    .unwrap_or(false)
            })
    }

    fn apply_item_attributes(&mut self, gear: Gear, sign: i32) {
        let bonus = gear.attribute_bonuses();
        self.strength += sign * bonus[0];
        self.dexterity += sign * bonus[1];
        self.constitution += sign * bonus[2];
        self.intelligence += sign * bonus[3];
        self.wisdom += sign * bonus[4];
        self.charisma += sign * bonus[5];
        self.hit_points = self.hit_points.min(self.max_hp());
    }

    fn equip_carried(&mut self, inventory_index: usize) -> bool {
        let Some(&gear) = self.inventory.get(inventory_index) else {
            return false;
        };
        let candidates = gear.kind.slots();
        if !gear.kind.is_gear() {
            self.set_message("That item cannot be equipped.");
            return false;
        }
        let mut target = candidates[0];
        for &slot in candidates {
            if self.equipment[slot.index()].is_none() {
                target = slot;
                break;
            }
        }
        self.inventory.remove(inventory_index);
        let previous = self.equipment[target.index()].replace(gear);
        if let Some(old) = previous {
            self.apply_item_attributes(old, -1);
            self.inventory.push(old);
        }
        self.apply_item_attributes(gear, 1);
        let mut msg = if gear.is_named() {
            alloc::format!("You equip {}", gear.name())
        } else {
            alloc::format!("You equip the {}", gear.name())
        };
        msg.push_str(" (");
        msg.push_str(target.label());
        msg.push_str(").");
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player equipped {} ({}).", gear.name(), target.label()));
        true
    }

    fn unequip_slot(&mut self, slot_index: usize) -> bool {
        let Some(gear) = self.equipment.get(slot_index).copied().flatten() else {
            return false;
        };
        if self.carried_len() >= MAX_CARRY {
            self.set_message("Your pack is full.");
            return false;
        }
        self.equipment[slot_index] = None;
        self.inventory.push(gear);
        self.apply_item_attributes(gear, -1);
        let msg = if gear.is_named() {
            alloc::format!("You remove {}.", gear.name())
        } else {
            alloc::format!("You remove the {}.", gear.name())
        };
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player unequipped {}.", gear.name()));
        true
    }

    fn advance_action_turns(&mut self, turns: u8) {
        for _ in 0..turns {
            if self.is_dead() {
                break;
            }
            self.end_turn();
        }
    }

    fn equip_turn_cost(kind: ItemKind) -> u8 {
        if kind.can_be_enchanted_armor() {
            2
        } else {
            1
        }
    }

    fn handle_item_prompt(&mut self, key: GameKey) {
        let Some(prompt) = self.item_prompt.take() else {
            return;
        };
        self.pickup_list = false;
        self.monster_list = false;
        self.begin_action();
        let Some(ch) = Self::command_char(key) else {
            self.set_message("Cancelled.");
            return;
        };
        let letter = ch.to_ascii_lowercase();
        match prompt {
            ItemPrompt::SurveyCairn => {
                if matches!(letter, b'k' | b'b') {
                    if self.resolve_survey_cairn(letter) {
                        self.end_turn();
                    } else {
                        self.set_message("There is nothing here to resolve.");
                    }
                } else {
                    self.item_prompt = Some(ItemPrompt::SurveyCairn);
                    self.replace_message(
                        "Take the surveyor's kit [k] or copy the bearings [b]? Esc leaves it.",
                    );
                }
            }
            ItemPrompt::TollHouse => {
                if matches!(letter, b'p' | b'r') {
                    if self.resolve_toll_house(letter) {
                        self.end_turn();
                    }
                } else {
                    self.item_prompt = Some(ItemPrompt::TollHouse);
                    self.replace_message(
                        "Pay the 60-gold toll [p] or tear up the demand [r]? Esc steps away.",
                    );
                }
            }
            ItemPrompt::Cellar => {
                if matches!(letter, b'd' | b't') {
                    if self.resolve_cellar(letter) {
                        self.end_turn();
                    }
                } else {
                    self.item_prompt = Some(ItemPrompt::Cellar);
                    self.replace_message(
                        "Drink the Steward's toast [d] or take the bottle [t]? Esc leaves it.",
                    );
                }
            }
            ItemPrompt::Equip => match self.carried_index_for_letter(letter) {
                Some(index) => {
                    let turns = self
                        .inventory
                        .get(index)
                        .map(|gear| Self::equip_turn_cost(gear.kind))
                        .unwrap_or(1);
                    if self.equip_carried(index) {
                        self.advance_action_turns(turns);
                    }
                }
                None => self.set_message("No such carried item."),
            },
            ItemPrompt::Unequip => match self.slot_for_letter(letter) {
                Some(slot) => {
                    let turns = self
                        .equipment
                        .get(slot)
                        .and_then(|gear| *gear)
                        .map(|gear| Self::equip_turn_cost(gear.kind))
                        .unwrap_or(1);
                    if self.unequip_slot(slot) {
                        self.advance_action_turns(turns);
                    }
                }
                None => self.set_message("No gear with that letter."),
            },
            ItemPrompt::Drop => {
                let dropped = if self.potion_stack_for_letter(letter).is_some() {
                    self.drop_one_potion(letter)
                } else if self.scroll_stack_for_letter(letter).is_some() {
                    self.drop_one_scroll(letter)
                } else if self.food_stack_for_letter(letter).is_some() {
                    self.drop_one_food(letter)
                } else if let Some(index) = self.carried_index_for_letter(letter) {
                    self.drop_inventory_index(index)
                } else {
                    false
                };
                if dropped {
                    self.end_turn();
                } else {
                    self.set_message("No carried item with that letter.");
                }
            }
            ItemPrompt::Quaff => {
                if self.quaff_potion(letter) {
                    self.end_turn();
                }
            }
            ItemPrompt::ReadScroll => {
                if self.read_scroll(letter) {
                    self.end_turn();
                }
            }
            ItemPrompt::IdentifyTarget => {
                if self.identify_item(letter) {
                    self.end_turn();
                } else {
                    self.item_prompt = Some(ItemPrompt::IdentifyTarget);
                }
            }
            ItemPrompt::CastSpell => {
                let Some(required_level) = self.required_spell_level(letter) else {
                    self.set_message("You do not know that spell.");
                    return;
                };
                if self.level < required_level {
                    let spell = self.spell_name_for_key(letter);
                    self.set_message(&alloc::format!(
                        "You have not learned {} yet (level {}).",
                        spell, required_level
                    ));
                    return;
                }
                let cost = self.spell_cost(letter).unwrap_or(0);
                if self.mana < cost {
                    self.set_message("Not enough mana.");
                    return;
                }
                if self.path_spell_uses_cooldown(letter) && self.path_cooldown > 0 {
                    self.set_message(&alloc::format!(
                        "That ability is not ready yet ({} turns).",
                        self.path_cooldown
                    ));
                    return;
                }
                match (self.class, letter) {
                    (CharacterClass::Wizard, b'm') => {
                        self.item_prompt = Some(ItemPrompt::MagicMissileTarget);
                        self.replace_message("Magic Missile at which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Wizard, b'i') => {
                        let _ = self.cast_identify_spell();
                    }
                    (CharacterClass::Wizard, b'f') => {
                        self.item_prompt = Some(ItemPrompt::FireboltTarget);
                        self.replace_message("Firebolt at which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Wizard, b's') => {
                        if self.cast_shield_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Wizard, b'z') => {
                        self.item_prompt = Some(ItemPrompt::SleepTarget);
                        self.replace_message("Sleep at which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Wizard, b'b') => {
                        self.item_prompt = Some(ItemPrompt::BlinkTarget);
                        self.replace_message("Blink in which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Wizard, b'd') => {
                        self.item_prompt = Some(ItemPrompt::DrainLifeTarget);
                        self.replace_message("Drain Life at which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Paladin | CharacterClass::Cleric, b'h') => {
                        if self.cast_heal_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric, b'd') => {
                        if self.cast_cure_disease_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric, b'p') => {
                        if self.cast_cure_poison_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric, b'f') => {
                        self.item_prompt = Some(ItemPrompt::SacredFlameTarget);
                        self.replace_message("Sacred Flame at which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Cleric, b'l') => {
                        if self.cast_light_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric | CharacterClass::Paladin, b's') => {
                        self.item_prompt = Some(ItemPrompt::SmiteTarget);
                        self.replace_message("Smite which direction? [move key, Esc cancels]");
                    }
                    (CharacterClass::Cleric, b't') => {
                        if self.cast_turn_undead() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric | CharacterClass::Paladin, b'b') => {
                        if self.cast_bless_spell() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Paladin, b'w') => {
                        if self.cast_divine_ward() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Bard, b'd')
                    | (CharacterClass::Druid, b'f' | b'e' | b's')
                    | (CharacterClass::Wizard, b'x' | b'o')
                    | (CharacterClass::Paladin, b'j') => {
                        self.pending_path_spell = letter;
                        self.item_prompt = Some(ItemPrompt::PathDirectionTarget);
                        let name = self.spell_name_for_key(letter);
                        self.replace_message(&alloc::format!(
                            "{} in which direction? [move key, Esc cancels]",
                            name
                        ));
                    }
                    (CharacterClass::Cleric, b'g') => {
                        if self.cast_celestial_shield() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Cleric, b'w') => {
                        if self.cast_divine_word() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Druid, b'g') => {
                        if self.cast_regrowth() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Bard, b't') => {
                        if self.cast_heroic_ballad() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Bard, b'o') => {
                        if self.cast_cacophony() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Paladin, b'r') => {
                        if self.cast_divine_retribution() {
                            self.end_turn();
                        }
                    }
                    (CharacterClass::Bard, b'i') => {
                        let _ = self.cast_identify_spell();
                    }
                    (CharacterClass::Bard, b'v') => {
                        if self.cast_inspire() {
                            self.end_turn();
                        }
                    }
                    _ => match (self.class_path, letter) {
                        (Some(ClassPath::Berserker), b'r') => {
                            if self.cast_rage() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Bulwark), b'b')
                        | (Some(ClassPath::Assassin), b's' | b'v')
                        | (Some(ClassPath::Arcanist), b'q' | b'l')
                        | (Some(ClassPath::Necromancer), b'c')
                        | (Some(ClassPath::Exorcist), b'q' | b'x')
                        | (Some(ClassPath::Hunter), b'm' | b's')
                        | (Some(ClassPath::Minstrel), b'y')
                        | (Some(ClassPath::Swordsinger), b'f' | b's')
                        | (Some(ClassPath::Shapeshifter), b'r')
                        | (Some(ClassPath::GroveWarden), b'q') => {
                            self.pending_path_spell = letter;
                            self.item_prompt = Some(ItemPrompt::PathDirectionTarget);
                            let name = self.spell_name_for_key(letter);
                            self.replace_message(&alloc::format!(
                                "{} in which direction? [move key, Esc cancels]",
                                name
                            ));
                        }
                        (Some(ClassPath::Bulwark), b'v') => {
                            if self.cast_bulwark_stance() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Shadowdancer), b'x') => {
                            if self.cast_smoke_bomb() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Shadowdancer), b'm') => {
                            if self.cast_mirror_image() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Crusader), b'e') => {
                            if self.cast_consecrate() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Warden), b'a') => {
                            if self.cast_warden_aegis() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Warden), b'e') => {
                            if self.cast_warden_sanctuary() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Arcanist), b'g') => {
                            if self.cast_greater_shield() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Arcanist), b'h') => {
                            if self.cast_haste() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Necromancer), b'a') => {
                            if self.cast_bone_armor() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Necromancer), b'r') => {
                            if self.cast_animate_dead() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Bishop), b'm') => {
                            if self.cast_mass_heal() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Bishop), b'y') => {
                            if self.cast_bishop_sanctuary() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Beastmaster), b'c') => {
                            if self.cast_call_companion() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Beastmaster), b'h') => {
                            if self.cast_mend_beast() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Minstrel), b'h') => {
                            if self.cast_soothing_song() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::Shapeshifter), b'w') => {
                            if self.cast_wild_shape() {
                                self.end_turn();
                            }
                        }
                        (Some(ClassPath::GroveWarden), b'b') => {
                            if self.cast_barkskin() {
                                self.end_turn();
                            }
                        }
                        _ => self.set_message("You do not know that spell."),
                    },
                }
            }
            ItemPrompt::PathDirectionTarget => {
                let spell_letter = self.pending_path_spell;
                self.pending_path_spell = 0;
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                let used = match (self.class, self.class_path, spell_letter) {
                    (CharacterClass::Bard, _, b'd') => self.cast_dissonant_whisper(dx, dy),
                    (CharacterClass::Druid, _, b'f') => self.cast_thorn_bolt(dx, dy),
                    (CharacterClass::Druid, _, b'e') => self.cast_entangle(dx, dy),
                    (CharacterClass::Druid, _, b's') => self.cast_sunbeam(dx, dy),
                    (CharacterClass::Wizard, _, b'x') => self.cast_disintegrate(dx, dy),
                    (CharacterClass::Wizard, _, b'o') => self.cast_meteor_swarm(dx, dy),
                    (CharacterClass::Paladin, _, b'j') => self.cast_hammer_of_justice(dx, dy),
                    (_, Some(ClassPath::Bulwark), b'b') => self.cast_shield_bash(dx, dy),
                    (_, Some(ClassPath::Assassin), b's') => self.cast_shadow_strike(dx, dy),
                    (_, Some(ClassPath::Assassin), b'v') => self.cast_venom_cloud(dx, dy),
                    (_, Some(ClassPath::Arcanist), b'q') => self.cast_fireball(dx, dy),
                    (_, Some(ClassPath::Arcanist), b'l') => self.cast_chain_lightning(dx, dy),
                    (_, Some(ClassPath::Necromancer), b'c') => self.cast_curse(dx, dy),
                    (_, Some(ClassPath::Exorcist), b'q') => self.cast_holy_fire(dx, dy),
                    (_, Some(ClassPath::Exorcist), b'x') => self.cast_banish(dx, dy),
                    (_, Some(ClassPath::Hunter), b'm') => self.cast_hunters_mark(dx, dy),
                    (_, Some(ClassPath::Hunter), b's') => self.cast_aimed_shot(dx, dy),
                    (_, Some(ClassPath::Minstrel), b'y') => self.cast_lullaby(dx, dy),
                    (_, Some(ClassPath::Swordsinger), b'f') => self.cast_blade_flourish(dx, dy),
                    (_, Some(ClassPath::Swordsinger), b's') => self.cast_sonic_slash(dx, dy),
                    (_, Some(ClassPath::Shapeshifter), b'r') => self.cast_rend(dx, dy),
                    (_, Some(ClassPath::GroveWarden), b'q') => self.cast_call_lightning(dx, dy),
                    _ => false,
                };
                if used {
                    self.end_turn();
                }
            }
            ItemPrompt::MagicMissileTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_magic_missile(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::SmiteTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_smite(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::FireboltTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_firebolt(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::SleepTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_sleep(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::BlinkTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_blink(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::DrainLifeTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_drain_life(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::SacredFlameTarget => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast_sacred_flame(dx, dy) {
                    self.end_turn();
                }
            }
            ItemPrompt::Eat => {
                if self.eat_food(letter) {
                    self.end_turn();
                }
            }
            ItemPrompt::Examine => {
                if let Some(text) = self.examine_item(letter) {
                    self.set_message(&text);
                    self.record_debug(alloc::format!(
                        "Player examined inventory letter {}.",
                        letter as char
                    ));
                } else {
                    self.set_message("No such item.");
                }
            }
            ItemPrompt::Pickup => {
                let index = (letter.wrapping_sub(b'a')) as usize;
                let ground: Vec<usize> = self
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.x == self.px && item.y == self.py)
                    .map(|(index, _)| index)
                    .collect();
                if (b'a'..=b'z').contains(&letter) {
                    if let Some(&item_index) = ground.get(index) {
                        if self.pick_item_at(item_index) {
                            self.end_turn();
                        }
                    } else {
                        self.set_message("No such item here.");
                    }
                } else {
                    self.set_message("Cancelled.");
                }
            }
            ItemPrompt::Monster => {
                let entries = self.encountered_monsters();
                let pages = (entries.len() + MONSTER_PAGE_SIZE - 1) / MONSTER_PAGE_SIZE;
                if ch == b'>' || ch == b'<' {
                    if ch == b'>' {
                        self.monster_page = (self.monster_page + 1) % pages.max(1);
                    } else {
                        self.monster_page = self
                            .monster_page
                            .checked_sub(1)
                            .unwrap_or_else(|| pages.saturating_sub(1));
                    }
                    self.monster_list = true;
                    self.item_prompt = Some(ItemPrompt::Monster);
                    self.replace_message("Which monster? [a-r]  < > change page");
                    return;
                }
                let page = self.monster_page.min(pages.saturating_sub(1));
                let index = page * MONSTER_PAGE_SIZE + (letter.wrapping_sub(b'a')) as usize;
                if (b'a'..=b'z').contains(&letter) {
                    if let Some(&entry) = entries.get(index) {
                        for line in self.monster_info(entry) {
                            self.set_message(&line);
                        }
                    } else {
                        self.set_message("No such encountered monster on this page.");
                    }
                } else {
                    self.set_message("Cancelled.");
                }
            }
        }
    }

    fn consumable_effect_text(kind: ItemKind) -> &'static str {
        match kind {
            ItemKind::Potion => "restores 8 + WIS/2 hit points",
            ItemKind::CurePoisonPotion => "cures poison",
            ItemKind::CureDiseasePotion => "cures disease",
            _ => "has no effect",
        }
    }

    fn examine_item(&self, letter: u8) -> Option<alloc::string::String> {
        if let Some(stack) = self
            .scroll_stacks
            .iter()
            .find(|stack| stack.letter == letter)
        {
            let identified = self.is_scroll_identified(stack.kind);
            if !identified {
                return Some(alloc::format!(
                    "{}: its magical writing is gibberish and its spell is unknown.",
                    self.scroll_stack_name(*stack)
                ));
            }
            let effect = match stack.kind {
                ItemKind::ScrollEnchantArmor => {
                    "reading it enchants a random worn armor piece, raising its magical bonus by 1; armor raised above +3 may be destroyed by the unstable magic"
                }
                ItemKind::ScrollDestroyArmor => {
                    "reading it destroys a random worn armor piece"
                }
                ItemKind::ScrollEnchantWeapon => {
                    "reading it enchants a random wielded weapon, raising its magical bonus by 1; weapons raised above +3 may be destroyed by the unstable magic"
                }
                ItemKind::ScrollDestroyWeapon => {
                    "reading it destroys a random wielded weapon"
                }
                ItemKind::ScrollIdentify => {
                    "reading it reveals the identity of one other unidentified item chosen by inventory letter; currently only unidentified scrolls can be targeted"
                }
                _ => "it has no known effect",
            };
            return Some(alloc::format!(
                "{}: {}; {}.",
                self.scroll_stack_name(*stack),
                stack.kind.spell_name(),
                effect
            ));
        }
        if let Some(stack) = self
            .potion_stacks
            .iter()
            .find(|stack| stack.letter == letter)
        {
            let effect = Self::consumable_effect_text(stack.kind);
            if let Some(def) = myth_def(stack.myth_id) {
                return Some(alloc::format!("{} The {} {}.", def.description, def.name, effect));
            }
            return Some(alloc::format!("{}: each {}.", stack.name(), effect));
        }
        if let Some(stack) = self
            .food_stacks
            .iter()
            .find(|stack| stack.letter == letter)
        {
            if let Some(def) = myth_def(stack.myth_id) {
                let effect = Self::consumable_effect_text(stack.kind);
                return Some(alloc::format!(
                    "{} It is a legendary food; eating {} restores {} satiety and {}.",
                    def.description,
                    def.name,
                    MYTH_FOOD_SATIETY,
                    effect
                ));
            }
            return Some(alloc::format!(
                "{}: eating one restores {} satiety.",
                stack.name(),
                stack.kind.food_nutrition()
            ));
        }
        let gear = self
            .inventory
            .iter()
            .find(|gear| gear.letter == letter)
            .or_else(|| {
                self.equipment
                    .iter()
                    .flatten()
                    .find(|gear| gear.letter == letter)
            })
            .copied()?;

        let kind = gear.kind;
        let mut text = alloc::string::String::new();
        let mut parts = alloc::string::String::new();

        let attributes = gear.attribute_bonuses();
        let names = ["STR", "DEX", "CON", "INT", "WIS", "CHA"];
        for (index, bonus) in attributes.iter().enumerate() {
            if *bonus != 0 {
                if !parts.is_empty() {
                    parts.push_str(", ");
                }
                parts.push_str(&alloc::format!("{} {:+}", names[index], bonus));
            }
        }
        if !parts.is_empty() {
            text.push_str(&alloc::format!("It grants {}. ", parts));
        }
        if gear.sight_bonus() > 0 {
            let squares = if gear.sight_bonus() == 1 { "square" } else { "squares" };
            text.push_str(&alloc::format!(
                "It extends light radius by {} {}. ",
                gear.sight_bonus(),
                squares
            ));
        }
        if gear.speed_bonus() > 0 {
            text.push_str(&alloc::format!(
                "It increases speed by 0.{}. ",
                gear.speed_bonus()
            ));
        }
        if gear.search_chance() > 0 {
            text.push_str(&alloc::format!(
                "It has a {}% chance each turn to search nearby for hidden things. ",
                gear.search_chance()
            ));
        }
        if gear.hunger_increase_percent() > 0 {
            text.push_str(&alloc::format!(
                "It increases hunger rate by {}%. ",
                gear.hunger_increase_percent()
            ));
        }
        if let Some(god) = gear.blessing {
            text.push_str(&alloc::format!(
                "It carries the blessing of {}: {}. ",
                god.label(),
                god.weapon_blessing_help()
            ));
        }

        if kind == ItemKind::Lantern {
            return Some(alloc::string::String::from(
                "A hand-held lantern that shines in the dark. It extends light radius by 5 squares while carried in a hand.",
            ));
        }

        if kind.is_weapon() {
            let die = kind.weapon_dice();
            let ability = if kind.weapon_uses_dexterity() { "DEX" } else { "STR" };
            if gear.unique > 0 {
                if let Some(def) = unique_def(gear.unique) {
                    text.push_str(&alloc::format!(
                        "{} It is {}, a unique {} +{} that deals {}d{} {} damage, adds +{} to hit and damage, and has x{} critical hits.",
                        def.description,
                        gear.name(),
                        kind.name(),
                        gear.bonus,
                        die.count,
                        die.sides,
                        gear.damage_type().label(),
                        gear.bonus,
                        kind.critical_multiplier()
                    ));
                }
            } else if let Some(def) = gear.myth_def() {
                text.push_str(&alloc::format!(
                    "{} It is {}, a legendary {} +{} that deals {}d{} {} damage, adds +{} to hit and damage, and has x{} critical hits; its ability is {}.",
                    def.description,
                    gear.name(),
                    kind.name(),
                    gear.bonus,
                    die.count,
                    die.sides,
                    gear.damage_type().label(),
                    gear.bonus,
                    kind.critical_multiplier(),
                    ability
                ));
            } else if gear.needs_identification() {
                let magical = if kind.is_magic() { "magical " } else { "" };
                text.push_str(&alloc::format!(
                    "The {}{} is a {} weapon that deals {}d{} {} damage and has x{} critical hits; its ability is {}; its enhancement bonus has not been identified.",
                    magical,
                    gear.name(),
                    gear.damage_type().label(),
                    die.count,
                    die.sides,
                    gear.damage_type().label(),
                    kind.critical_multiplier(),
                    ability
                ));
            } else if gear.bonus > 0 {
                text.push_str(&alloc::format!(
                    "The magical {} is a {} weapon that deals {}d{} {} damage, adds +{} to hit and damage, and has x{} critical hits; its ability is {}.",
                    gear.name(),
                    gear.damage_type().label(),
                    die.count,
                    die.sides,
                    gear.damage_type().label(),
                    gear.bonus,
                    kind.critical_multiplier(),
                    ability
                ));
            } else if kind.is_magic() {
                text.push_str(&alloc::format!(
                    "The magical {} is a {} weapon that deals {}d{} {} damage and has x{} critical hits; its ability is {}.",
                    gear.name(),
                    gear.damage_type().label(),
                    die.count,
                    die.sides,
                    gear.damage_type().label(),
                    kind.critical_multiplier(),
                    ability
                ));
            } else {
                text.push_str(&alloc::format!(
                    "The mundane {} is a {} weapon that deals {}d{} {} damage and has x{} critical hits; its ability is {}.",
                    gear.name(),
                    gear.damage_type().label(),
                    die.count,
                    die.sides,
                    gear.damage_type().label(),
                    kind.critical_multiplier(),
                    ability
                ));
            }
            if kind.is_weapon() && gear.damage_type() == DamageType::Fire {
                text.push_str(" It burns brightly and lights the surrounding squares.");
            }
            return Some(alloc::string::String::from(text.trim_end()));
        }

        let total_ac = kind.gear_ac() + gear.ac_bonus();
        let myth_intro = gear
            .myth_def()
            .map(|def| alloc::format!("{} ", def.description))
            .unwrap_or_default();
        if kind.is_jewelry() {
            let unknown_suffix = if gear.needs_identification() {
                " Its enhancement bonus has not been identified."
            } else {
                ""
            };
            let mut effects = alloc::string::String::new();
            if total_ac > 0 {
                effects.push_str(&alloc::format!("{} AC", total_ac));
            }
            if !parts.is_empty() {
                if !effects.is_empty() {
                    effects.push_str(" and ");
                }
                effects.push_str(&parts);
            }
            if gear.hunger_increase_percent() > 0 {
                if !effects.is_empty() {
                    effects.push_str(" and ");
                }
                effects.push_str(&alloc::format!(
                    "increases hunger rate by {}%",
                    gear.hunger_increase_percent()
                ));
            }
            if gear.sight_bonus() > 0 || gear.speed_bonus() > 0 || gear.search_chance() > 0 {
                return Some(alloc::format!(
                    "{}{} {}{}",
                    myth_intro,
                    if gear.myth_id > 0 { alloc::format!("The legendary {} is jewelry.", gear.name()) } else { alloc::format!("The {} is jewelry.", gear.name()) },
                    text.trim_end(),
                    unknown_suffix
                ));
            }
            if effects.is_empty() {
                return Some(alloc::format!(
                    "{}{}{}",
                    myth_intro,
                    if gear.myth_id > 0 { alloc::format!("The legendary {} is jewelry.", gear.name()) } else { alloc::format!("The {} is inert jewelry.", gear.name()) },
                    unknown_suffix
                ));
            }
            return Some(alloc::format!(
                "{}{} {} grants {}.{}",
                myth_intro,
                if gear.myth_id > 0 { "Legendary jewelry" } else { "The jewelry" },
                gear.name(),
                effects,
                unknown_suffix
            ));
        }

        if gear.unique > 0 {
            if let Some(def) = unique_def(gear.unique) {
                text.push_str(&alloc::format!(
                    "{} It is {}, a unique {} +{} that gives {} base AC plus {} magical AC ({} total).",
                    def.description,
                    gear.name(),
                    kind.name(),
                    gear.bonus,
                    kind.gear_ac(),
                    gear.bonus,
                    total_ac
                ));
            }
        } else if let Some(def) = gear.myth_def() {
            text.push_str(&alloc::format!(
                "{} It is {}, a legendary {} +{} that gives {} base AC plus {} magical AC ({} total).",
                def.description,
                gear.name(),
                kind.name(),
                gear.bonus,
                kind.gear_ac(),
                gear.bonus,
                total_ac
            ));
        } else if gear.needs_identification() {
            let magical = if kind.is_magic() { "magical " } else { "" };
            text.push_str(&alloc::format!(
                "The {}{} gives {} base AC; its enhancement bonus has not been identified.",
                magical,
                gear.name(),
                kind.gear_ac()
            ));
        } else if gear.bonus > 0 {
            text.push_str(&alloc::format!(
                "The magical {} gives {} base AC plus {} magical AC ({} total).",
                gear.name(),
                kind.gear_ac(),
                gear.bonus,
                total_ac
            ));
        } else if kind.is_magic() {
            text.push_str(&alloc::format!(
                "The magical {} gives {} base AC.",
                gear.name(),
                kind.gear_ac()
            ));
        } else {
            text.push_str(&alloc::format!(
                "The mundane {} gives {} base AC.",
                gear.name(),
                kind.gear_ac()
            ));
        }

        let mut modifiers = alloc::string::String::new();
        let mut soaks = alloc::string::String::new();
        for damage_type in ALL_DAMAGE_TYPES {
            let delta = kind.ac_modifier_vs(damage_type);
            if delta != 0 {
                if !modifiers.is_empty() {
                    modifiers.push_str(", ");
                }
                modifiers.push_str(&alloc::format!(
                    "{} {:+}",
                    damage_type.label(),
                    delta
                ));
            }
            let soak = kind.soak_vs(damage_type);
            if soak > 0 {
                if !soaks.is_empty() {
                    soaks.push_str(", ");
                }
                soaks.push_str(&alloc::format!(
                    "{} {}",
                    damage_type.label(),
                    soak
                ));
            }
        }
        if !modifiers.is_empty() || !soaks.is_empty() {
            text.push(' ');
            if !modifiers.is_empty() {
                text.push_str(&alloc::format!(
                    "Against specific damage types its AC is adjusted by {}",
                    modifiers
                ));
                if !soaks.is_empty() {
                    text.push_str(" and");
                }
            }
            if !soaks.is_empty() {
                if modifiers.is_empty() {
                    text.push_str(&alloc::format!(
                        "It soaks {} damage",
                        soaks
                    ));
                } else {
                    text.push_str(&alloc::format!(" it soaks {}", soaks));
                }
            }
            text.push('.');
        }
        Some(alloc::string::String::from(text.trim()))
    }

    fn eat_food(&mut self, letter: u8) -> bool {
        let Some(index) = self.food_stack_for_letter(letter) else {
            if self.potion_stack_for_letter(letter).is_some() {
                self.set_message("That is a potion; quaff it with q.");
            } else {
                self.set_message("No food with that letter.");
            }
            return false;
        };
        if self.satiety >= EAT_FORBIDDEN_AT_SATIETY {
            self.set_message("You are too full to eat.");
            return false;
        }
        let kind = self.food_stacks[index].kind;
        let myth_id = self.food_stacks[index].myth_id;
        self.food_stacks[index].count -= 1;
        if self.food_stacks[index].count == 0 {
            self.food_stacks.remove(index);
        }
        let before = self.satiety;
        if let Some(def) = myth_def(myth_id) {
            self.satiety = (self.satiety + MYTH_FOOD_SATIETY).min(MAX_SATIETY);
            self.set_message(&alloc::format!("You eat the {}.", def.name));
            match kind {
                ItemKind::CurePoisonPotion => {
                    if self.poisoned_turns > 0 {
                        self.poisoned_turns = 0;
                        self.set_message("The poison leaves your body.");
                    }
                }
                ItemKind::CureDiseasePotion => {
                    if self.diseased {
                        self.diseased = false;
                        self.set_message("Your disease is cured.");
                    }
                }
                ItemKind::Potion => {
                    let heal = 8 + (self.wisdom.max(0) / 2);
                    self.hit_points = (self.hit_points + heal).min(self.max_hp());
                    self.set_message("You feel better.");
                }
                _ => {}
            }
            self.record_debug(alloc::format!(
                "Player ate {} (satiety {} -> {}/{}).",
                def.name,
                before,
                self.satiety,
                MAX_SATIETY
            ));
        } else {
            self.satiety = (self.satiety + kind.food_nutrition()).min(MAX_SATIETY);
            self.set_message(&alloc::format!("You eat the {}.", kind.name()));
            self.record_debug(alloc::format!(
                "Player ate {} (satiety {} -> {}/{}).",
                kind.name(),
                before,
                self.satiety,
                MAX_SATIETY
            ));
        }
        true
    }

    fn read_scroll(&mut self, letter: u8) -> bool {
        let Some(index) = self.scroll_stack_for_letter(letter) else {
            self.set_message("No scroll with that letter.");
            return false;
        };
        let kind = self.scroll_stacks[index].kind;
        let was_identified = self.is_scroll_identified(kind);
        let old_name = self.scroll_display_name(kind, was_identified);
        let new_name = self.scroll_display_name(kind, true);
        self.scroll_stacks[index].count -= 1;
        if self.scroll_stacks[index].count == 0 {
            self.scroll_stacks.remove(index);
        }
        if !was_identified {
            self.mark_scroll_identified(kind);
            self.set_message(&alloc::format!(
                "You read the {}. It is a {}!",
                old_name, new_name
            ));
        } else {
            self.set_message(&alloc::format!("You read the {}.", new_name));
        }
        self.record_debug(alloc::format!("Player read {}.", new_name));
        match kind {
            ItemKind::ScrollEnchantArmor => self.cast_enchant_armor(),
            ItemKind::ScrollDestroyArmor => self.cast_destroy_armor(),
            ItemKind::ScrollEnchantWeapon => self.cast_enchant_weapon(),
            ItemKind::ScrollDestroyWeapon => self.cast_destroy_weapon(),
            ItemKind::ScrollIdentify => {
                if self.has_unidentified_targets() {
                    self.options.inventory_open = true;
                    self.item_prompt = Some(ItemPrompt::IdentifyTarget);
                    return false;
                }
                self.set_message("Nothing happens. You have no unidentified items.");
            }
            _ => {}
        }
        true
    }

    fn command_direction(ch: u8) -> Option<(i32, i32)> {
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

    fn cast_identify_spell(&mut self) -> bool {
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

    fn cast_magic_missile(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_heal_spell(&mut self) -> bool {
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

    fn cast_cure_disease_spell(&mut self) -> bool {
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

    fn cast_cure_poison_spell(&mut self) -> bool {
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

    fn has_smite(&self) -> bool {
        self.smite_level_requirement()
            .map(|required| self.level >= required)
            .unwrap_or(false)
    }

    fn cast_smite(&mut self, dx: i32, dy: i32) -> bool {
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

    fn path_spell_uses_cooldown(&self, letter: u8) -> bool {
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

    fn spell_name_for_key(&self, letter: u8) -> &'static str {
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

    fn required_spell_level(&self, letter: u8) -> Option<u32> {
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

    fn spell_cost(&self, letter: u8) -> Option<i32> {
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

    fn cast_prompt_text(&self) -> alloc::string::String {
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

    fn apply_typed_spell_damage(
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

    fn cast_firebolt(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_sacred_flame(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_sleep(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_blink(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_drain_life(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_shield_spell(&mut self) -> bool {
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

    fn cast_light_spell(&mut self) -> bool {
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

    fn cast_bless_spell(&mut self) -> bool {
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

    fn cast_divine_ward(&mut self) -> bool {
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

    fn cast_turn_undead(&mut self) -> bool {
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

    fn has_path(&self, path: ClassPath) -> bool {
        self.class_path == Some(path)
    }

    fn cast_rage(&mut self) -> bool {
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

    fn cast_bulwark_stance(&mut self) -> bool {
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

    fn cast_shield_bash(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_shadow_strike(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_venom_cloud(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_smoke_bomb(&mut self) -> bool {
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

    fn cast_mirror_image(&mut self) -> bool {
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

    fn cast_consecrate(&mut self) -> bool {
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

    fn cast_warden_aegis(&mut self) -> bool {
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

    fn cast_warden_sanctuary(&mut self) -> bool {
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

    fn cast_fireball(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_chain_lightning(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_greater_shield(&mut self) -> bool {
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

    fn cast_haste(&mut self) -> bool {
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

    fn cast_curse(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_bone_armor(&mut self) -> bool {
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

    fn cast_animate_dead(&mut self) -> bool {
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

    fn cast_mass_heal(&mut self) -> bool {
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

    fn cast_bishop_sanctuary(&mut self) -> bool {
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

    fn cast_holy_fire(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_banish(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_dissonant_whisper(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_inspire(&mut self) -> bool {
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

    fn cast_thorn_bolt(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_entangle(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_hunters_mark(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_aimed_shot(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_call_companion(&mut self) -> bool {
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

    fn cast_mend_beast(&mut self) -> bool {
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

    fn cast_soothing_song(&mut self) -> bool {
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

    fn cast_lullaby(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_blade_flourish(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_sonic_slash(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_wild_shape(&mut self) -> bool {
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

    fn cast_rend(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_barkskin(&mut self) -> bool {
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

    fn cast_call_lightning(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_disintegrate(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_meteor_swarm(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_celestial_shield(&mut self) -> bool {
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

    fn cast_divine_word(&mut self) -> bool {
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

    fn cast_sunbeam(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_regrowth(&mut self) -> bool {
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

    fn cast_heroic_ballad(&mut self) -> bool {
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

    fn cast_cacophony(&mut self) -> bool {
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

    fn cast_hammer_of_justice(&mut self, dx: i32, dy: i32) -> bool {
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

    fn cast_divine_retribution(&mut self) -> bool {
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

    fn has_unidentified_targets(&self) -> bool {
        self.scroll_stacks
            .iter()
            .any(|stack| !self.is_scroll_identified(stack.kind))
            || self
                .inventory
                .iter()
                .any(|gear| gear.needs_identification())
            || self
                .equipment
                .iter()
                .flatten()
                .any(|gear| gear.needs_identification())
    }

    fn report_gear_identified(&mut self, old_name: &str, new_name: &str, article: &str) -> bool {
        self.set_message(&alloc::format!(
            "You identify the {}. It is {} {}!",
            old_name, article, new_name
        ));
        self.record_debug(alloc::format!(
            "Player identified the {} as {} {}.",
            old_name, article, new_name
        ));
        true
    }

    fn identify_item(&mut self, letter: u8) -> bool {
        if let Some(index) = self.scroll_stack_for_letter(letter) {
            let kind = self.scroll_stacks[index].kind;
            if self.is_scroll_identified(kind) {
                self.set_message("That item is already identified.");
                return false;
            }
            let old_name = self.scroll_display_name(kind, false);
            let new_name = self.scroll_display_name(kind, true);
            self.mark_scroll_identified(kind);
            self.set_message(&alloc::format!(
                "You identify the {} as a {}!",
                old_name, new_name
            ));
            self.record_debug(alloc::format!(
                "Player identified the {} as a {}.",
                old_name, new_name
            ));
            return true;
        }
        if let Some(index) = self.carried_index_for_letter(letter) {
            let gear = self.inventory[index];
            if !gear.needs_identification() {
                self.set_message("That item is already identified.");
                return false;
            }
            let old_name = gear.name();
            self.inventory[index].bonus_known = true;
            let new_name = self.inventory[index].name();
            return self.report_gear_identified(&old_name, &new_name, gear.kind.article());
        }
        if let Some(slot_index) = self.slot_for_letter(letter) {
            let Some(gear) = self.equipment[slot_index] else {
                return false;
            };
            if !gear.needs_identification() {
                self.set_message("That item is already identified.");
                return false;
            }
            let old_name = gear.name();
            self.equipment[slot_index].as_mut().unwrap().bonus_known = true;
            let new_name = self.equipment[slot_index].unwrap().name();
            return self.report_gear_identified(&old_name, &new_name, gear.kind.article());
        }
        self.set_message("No unidentified item with that letter.");
        false
    }

    fn worn_armor_slots(&self) -> Vec<usize> {
        ALL_SLOTS
            .iter()
            .map(|slot| slot.index())
            .filter(|&index| {
                self.equipment[index]
                    .map(|gear| gear.kind.can_be_enchanted_armor())
                    .unwrap_or(false)
            })
            .collect()
    }

    fn equipped_weapon_slots(&self) -> Vec<usize> {
        ALL_SLOTS
            .iter()
            .map(|slot| slot.index())
            .filter(|&index| {
                self.equipment[index]
                    .map(|gear| gear.kind.is_weapon())
                    .unwrap_or(false)
            })
            .collect()
    }

    fn enchant_destruction_chance(bonus: u8) -> u32 {
        if bonus <= 3 {
            0
        } else {
            (((bonus - 3) as u32) * 30).min(100)
        }
    }

    fn pick_worn_armor_slot(&mut self, candidates: &[usize]) -> Option<usize> {
        if candidates.is_empty() {
            None
        } else if candidates.len() == 1 {
            Some(candidates[0])
        } else {
            Some(candidates[(self.rng.next_u32() as usize) % candidates.len()])
        }
    }

    fn cast_enchant_armor(&mut self) {
        let candidates = self.worn_armor_slots();
        let Some(slot) = self.pick_worn_armor_slot(&candidates) else {
            self.set_message("Nothing happens. You have no worn armor to enchant.");
            return;
        };
        let mut gear = self.equipment[slot].unwrap();
        gear.bonus = gear.bonus.saturating_add(1);
        gear.bonus_known = true;
        let bonus = gear.bonus;
        let item_name = if gear.is_named() {
            gear.name()
        } else {
            alloc::string::String::from(gear.kind.name())
        };
        let destruction_chance = Self::enchant_destruction_chance(bonus);
        let destroyed = destruction_chance > 0
            && (self.rng.next_u32() % 100) < destruction_chance;
        if destroyed {
            self.equipment[slot] = None;
            self.apply_item_attributes(gear, -1);
            let msg = alloc::format!(
                "The {} glows with magical energy (+{}) but cannot hold the power and is destroyed!",
                item_name,
                bonus
            );
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Enchant armor destroyed the worn {} after raising it to +{}.",
                item_name,
                bonus
            ));
        } else {
            self.equipment[slot] = Some(gear);
            let msg = alloc::format!(
                "The {} glows with magical energy (+{}).",
                item_name,
                bonus
            );
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Enchant armor raised the worn {} to +{}.",
                item_name,
                bonus
            ));
        }
    }

    fn cast_destroy_armor(&mut self) {
        let candidates = self.worn_armor_slots();
        let Some(slot) = self.pick_worn_armor_slot(&candidates) else {
            self.set_message("Nothing happens. You have no worn armor to destroy.");
            return;
        };
        let gear = self.equipment[slot].take().unwrap();
        self.apply_item_attributes(gear, -1);
        let item_name = if gear.is_named() {
            gear.name()
        } else {
            alloc::string::String::from(gear.kind.name())
        };
        self.set_message(&alloc::format!("The {} is destroyed!", item_name));
        self.record_debug(alloc::format!("Destroy armor destroyed the worn {}.", item_name));
    }

    fn cast_enchant_weapon(&mut self) {
        let candidates = self.equipped_weapon_slots();
        let Some(slot) = self.pick_worn_armor_slot(&candidates) else {
            self.set_message("Nothing happens. You have no wielded weapon to enchant.");
            return;
        };
        let mut gear = self.equipment[slot].unwrap();
        gear.bonus = gear.bonus.saturating_add(1);
        gear.bonus_known = true;
        let bonus = gear.bonus;
        let item_name = if gear.is_named() {
            gear.name()
        } else {
            alloc::string::String::from(gear.kind.name())
        };
        let destruction_chance = Self::enchant_destruction_chance(bonus);
        let destroyed = destruction_chance > 0
            && (self.rng.next_u32() % 100) < destruction_chance;
        if destroyed {
            self.equipment[slot] = None;
            self.apply_item_attributes(gear, -1);
            let msg = alloc::format!(
                "The {} glows with magical energy (+{}) but cannot hold the power and is destroyed!",
                item_name,
                bonus
            );
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Enchant weapon destroyed the wielded {} after raising it to +{}.",
                item_name,
                bonus
            ));
        } else {
            self.equipment[slot] = Some(gear);
            let msg = alloc::format!(
                "The {} glows with magical energy (+{}).",
                item_name,
                bonus
            );
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Enchant weapon raised the wielded {} to +{}.",
                item_name,
                bonus
            ));
        }
    }

    fn cast_destroy_weapon(&mut self) {
        let candidates = self.equipped_weapon_slots();
        let Some(slot) = self.pick_worn_armor_slot(&candidates) else {
            self.set_message("Nothing happens. You have no wielded weapon to destroy.");
            return;
        };
        let gear = self.equipment[slot].take().unwrap();
        self.apply_item_attributes(gear, -1);
        let item_name = if gear.is_named() {
            gear.name()
        } else {
            alloc::string::String::from(gear.kind.name())
        };
        self.set_message(&alloc::format!("The {} is destroyed!", item_name));
        self.record_debug(alloc::format!("Destroy weapon destroyed the wielded {}.", item_name));
    }

    fn quaff_potion(&mut self, letter: u8) -> bool {
        let Some(index) = self.potion_stack_for_letter(letter) else {
            if self.food_stack_for_letter(letter).is_some() {
                self.set_message("That is food; eat it with e.");
            } else {
                self.set_message("No potion with that letter.");
            }
            return false;
        };
        let kind = self.potion_stacks[index].kind;
        self.potion_stacks[index].count -= 1;
        if self.potion_stacks[index].count == 0 {
            self.potion_stacks.remove(index);
        }
        match kind {
            ItemKind::CurePoisonPotion => {
                if self.poisoned_turns > 0 {
                    self.poisoned_turns = 0;
                    self.set_message("The poison leaves your body.");
                } else {
                    self.set_message("You were not poisoned.");
                }
                self.record_debug(alloc::string::String::from(
                    "Player drank a potion of cure poison.",
                ));
            }
            ItemKind::CureDiseasePotion => {
                if self.diseased {
                    self.diseased = false;
                    self.set_message("Your disease is cured.");
                } else {
                    self.set_message("You were not diseased.");
                }
                self.record_debug(alloc::string::String::from(
                    "Player drank a potion of cure disease.",
                ));
            }
            _ => {
                let before = self.hit_points;
                let heal = 8 + (self.wisdom.max(0) / 2);
                self.hit_points = (self.hit_points + heal).min(self.max_hp());
                self.set_message("You feel better.");
                self.record_debug(alloc::format!(
                    "Player drank a healing potion, restoring {} hit points ({}/{}).",
                    self.hit_points - before,
                    self.hit_points,
                    self.max_hp()
                ));
            }
        }
        true
    }

    fn descend(&mut self) {
        self.depth += 1;
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(self.depth as u64);
        let (mut tiles, rooms, _stairs, level_kind, lit) = generate_level(self.seed, self.depth);
        let (px, py) = rooms.first().map(Room::center).unwrap_or((2, 2));
        let mut rng = GameRng::new(self.seed ^ 0x5a5a_1234_9876_fedc);
        let mut named_mask = self.named_mask;
        self.monsters = spawn_monsters(
            &tiles,
            &rooms,
            level_kind,
            self.depth,
            &mut rng,
            &mut named_mask,
        );
        self.named_mask = named_mask;
        let mut unique_mask = self.unique_mask;
        let mut mythic_mask = self.mythic_mask.clone();
        self.items = spawn_items(&tiles, &rooms, self.depth, &mut rng, &mut unique_mask, &mut mythic_mask);
        self.unique_mask = unique_mask;
        self.mythic_mask = mythic_mask;
        let mut extras_rng = GameRng::new(self.seed ^ 0x6A09_E667_F3BC_C909);
        let mut occupied: Vec<(usize, usize)> = self
            .items
            .iter()
            .map(|item| (item.x, item.y))
            .chain(self.monsters.iter().map(|monster| (monster.x, monster.y)))
            .collect();
        occupied.push((px as usize, py as usize));
        self.hidden_items =
            spawn_hidden_items(&tiles, &rooms, self.depth, &mut extras_rng, &occupied);
        occupied.extend(self.hidden_items.iter().map(|item| (item.x, item.y)));
        self.chests = spawn_chests(
            &mut tiles,
            &rooms,
            self.depth,
            &mut extras_rng,
            &occupied,
        );
        self.tiles = tiles;
        self.explored = vec![false; W * H];
        self.lit = lit;
        self.px = px as usize;
        self.py = py as usize;
        self.turn = 0;
        self.set_message("You descend deeper into the dungeon.");
        self.place_plot_sites(&rooms);
        self.apply_completed_chart();
        let depth = self.depth;
        self.record_debug(alloc::format!("Player descended to depth {}.", depth));
    }

    /// The Last Survey's boon marks only the stairs, not the floor's contents.
    fn apply_completed_chart(&mut self) {
        if !self.threads.iter().any(|thread| {
            thread.id == plotlines::LAST_SURVEY_ID && thread.is_complete()
        }) {
            return;
        }
        if let Some((sx, sy)) = self.stairs_pos() {
            self.explored[sy * W + sx] = true;
        }
    }

    fn place_plot_sites(&mut self, rooms: &[Room]) {
        self.plot_sites.clear();
        let due: Vec<(usize, plotlines::PlotSiteKind)> = self
            .threads
            .iter()
            .enumerate()
            .filter_map(|(index, thread)| {
                thread
                    .site_for_depth(self.depth)
                    .map(|kind| (index, kind))
            })
            .collect();
        let mut used_rooms: Vec<usize> = Vec::new();
        for (slot_index, (thread_index, kind)) in due.into_iter().enumerate() {
            let Some(room_index) = self.pick_plot_room(rooms, slot_index, &used_rooms) else {
                continue;
            };
            used_rooms.push(room_index);
            let room = rooms[room_index];
            let thread = self.threads[thread_index];
            let mut rng = GameRng::new(
                self.seed
                    ^ 0x706c_6f74_7369_7465
                    ^ ((self.depth as u64) << 24)
                    ^ slot_index as u64,
            );
            let mut occupied: Vec<(usize, usize)> = self
                .items
                .iter()
                .map(|item| (item.x, item.y))
                .chain(self.hidden_items.iter().map(|item| (item.x, item.y)))
                .chain(self.monsters.iter().map(|monster| (monster.x, monster.y)))
                .chain(self.chests.iter().map(|chest| (chest.x, chest.y)))
                .chain(self.plot_sites.iter().map(|site| (site.x, site.y)))
                .collect();
            occupied.push((self.px, self.py));
            if let Some(stairs) = self.stairs_pos() {
                occupied.push(stairs);
            }
            let Some((x, y)) = find_free_floor_spot(&self.tiles, &room, &occupied, &mut rng) else {
                continue;
            };
            self.plot_sites.push(plotlines::PlotSite { x, y, kind });
            occupied.push((x, y));

            match kind {
                plotlines::PlotSiteKind::BlankSpot => {
                    self.spawn_plot_opponent(
                        plotlines::UNMAPPED_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                }
                plotlines::PlotSiteKind::Larder => {
                    self.spawn_plot_opponent(
                        plotlines::COOK_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                }
                plotlines::PlotSiteKind::CountingHouse => {
                    self.spawn_plot_opponent(
                        plotlines::TALLYMAN_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                    if thread.branch == plotlines::TOLL_BRANCH_REFUSED {
                        self.spawn_plot_adds(
                            MonsterKind::Hobgoblin,
                            2,
                            &room,
                            &mut occupied,
                            &mut rng,
                        );
                    }
                }
                plotlines::PlotSiteKind::HeadOfTable => {
                    self.spawn_plot_opponent(
                        plotlines::HOST_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                    if thread.seat_proofs() == 2 {
                        self.spawn_plot_adds(
                            MonsterKind::Skeleton,
                            2,
                            &room,
                            &mut occupied,
                            &mut rng,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn spawn_plot_opponent(
        &mut self,
        name_id: u8,
        room: &Room,
        fallback: (usize, usize),
        occupied: &mut Vec<(usize, usize)>,
        rng: &mut GameRng,
    ) {
        let Some(def) = plotlines::opponent_by_name_id(name_id) else {
            return;
        };
        let mut monster = Monster::new(def.kind, 0, 0, self.depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.name_id;
        let (x, y) =
            find_free_floor_spot(&self.tiles, room, occupied, rng).unwrap_or(fallback);
        monster.x = x;
        monster.y = y;
        self.monsters.push(monster);
        occupied.push((x, y));
    }

    fn spawn_plot_adds(
        &mut self,
        kind: MonsterKind,
        count: usize,
        room: &Room,
        occupied: &mut Vec<(usize, usize)>,
        rng: &mut GameRng,
    ) {
        for _ in 0..count {
            let Some((x, y)) = find_free_floor_spot(&self.tiles, room, occupied, rng) else {
                break;
            };
            self.monsters
                .push(Monster::new(kind, x, y, self.depth));
            occupied.push((x, y));
        }
    }

    /// Spawn generic guards around a point in the room the player currently
    /// occupies. Used when a prompt turns into a fight.
    fn spawn_plot_adds_near(&mut self, center: (usize, usize), kind: MonsterKind, count: usize) {
        for _ in 0..count {
            if let Some((x, y)) = self.find_plot_spawn_spot_near(center) {
                self.monsters
                    .push(Monster::new(kind, x, y, self.depth));
            }
        }
    }

    fn spawn_plot_opponent_near(&mut self, name_id: u8, center: (usize, usize)) -> bool {
        let Some(def) = plotlines::opponent_by_name_id(name_id) else {
            return false;
        };
        let Some((x, y)) = self.find_plot_spawn_spot_near(center) else {
            return false;
        };
        let mut monster = Monster::new(def.kind, x, y, self.depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.name_id;
        self.monsters.push(monster);
        true
    }

    fn find_plot_spawn_spot_near(&self, center: (usize, usize)) -> Option<(usize, usize)> {
        for radius in 1..=8i32 {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dy.abs()) != radius {
                        continue;
                    }
                    let x = center.0 as i32 + dx;
                    let y = center.1 as i32 + dy;
                    if !self.is_walkable(x, y) {
                        continue;
                    }
                    let (x, y) = (x as usize, y as usize);
                    if (x, y) == (self.px, self.py)
                        || self.tile(x, y) == TILE_STAIRS
                        || self.find_monster_at(x, y).is_some()
                        || self.plot_site_at(x, y).is_some()
                    {
                        continue;
                    }
                    return Some((x, y));
                }
            }
        }
        None
    }

    fn pick_plot_room(
        &self,
        rooms: &[Room],
        slot_index: usize,
        used_rooms: &[usize],
    ) -> Option<usize> {
        let mut candidates: Vec<usize> = Vec::new();
        for (allow_themed, require_big, exclude_used) in [
            (false, true, true),
            (false, true, false),
            (true, false, true),
            (true, false, false),
        ] {
            candidates = rooms
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(index, room)| {
                    (!exclude_used || !used_rooms.contains(index))
                        && (allow_themed || room.theme == RoomTheme::Ordinary)
                        && (!require_big
                            || (room.x2 - room.x1 >= 4 && room.y2 - room.y1 >= 4))
                })
                .map(|(index, _)| index)
                .collect();
            if !candidates.is_empty() {
                break;
            }
        }
        if candidates.is_empty() {
            candidates = (1..rooms.len()).collect();
        }
        if candidates.is_empty() {
            candidates = (0..rooms.len()).collect();
        }
        if candidates.is_empty() {
            return None;
        }
        let mut rng = GameRng::new(
            self.seed ^ 0x726f_6f6d_7069_636b ^ ((self.depth as u64) << 16) ^ slot_index as u64,
        );
        Some(candidates[(rng.next_u32() as usize) % candidates.len()])
    }

    fn plot_site_at(&self, x: usize, y: usize) -> Option<plotlines::PlotSite> {
        self.plot_sites
            .iter()
            .copied()
            .find(|site| site.x == x && site.y == y)
    }

    fn interactive_plot_site_at(&self, x: usize, y: usize) -> bool {
        self.plot_site_at(x, y)
            .map(|site| site.kind.is_interactive())
            .unwrap_or(false)
    }

    fn trigger_plot_site(&mut self) {
        let Some(site) = self.plot_site_at(self.px, self.py) else {
            return;
        };
        match site.kind {
            plotlines::PlotSiteKind::SurveyCamp => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::SurveyCamp);
                self.set_message(
                    "A surveyor's camp, abandoned in a hurry. You take the unfinished chart.",
                );
                self.set_message(
                    "One landmark is missing from it: the cairn that should come next.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Last Survey.",
                ));
            }
            plotlines::PlotSiteKind::SurveyCairn => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == plotlines::STAGE_STARTED
                        && thread.sites[1] as u32 == self.depth
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::SurveyCairn);
                self.replace_message(
                    "Take the surveyor's kit [k] or copy the bearings [b]? Esc leaves it.",
                );
            }
            plotlines::PlotSiteKind::WreckedWagon => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::WreckedWagon);
                self.set_message(
                    "The wagon's waybill is made out to Nib's counting house. The caravan never arrived.",
                );
                self.set_message(
                    "If the toll was not delivered, somebody below is still collecting it.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Unpaid Toll.",
                ));
            }
            plotlines::PlotSiteKind::TollHouse => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == plotlines::STAGE_STARTED
                        && thread.sites[1] as u32 == self.depth
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::TollHouse);
                self.replace_message(
                    "Pay the 60-gold toll [p] or tear up the demand [r]? Esc steps away.",
                );
            }
            plotlines::PlotSiteKind::LaidTable => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::LaidTable);
                self.set_message(
                    "The place card bears your name. You take your seat and pocket the card.",
                );
                self.set_message(
                    "One more proof of invitation will admit you at the head of the table.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Empty Seat.",
                ));
            }
            plotlines::PlotSiteKind::Cellar => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.sites[2] as u32 == self.depth
                        && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::Cellar);
                self.replace_message(
                    "Drink the Steward's toast [d] or take the bottle [t]? Esc leaves it.",
                );
            }
            plotlines::PlotSiteKind::BlankSpot
            | plotlines::PlotSiteKind::CountingHouse
            | plotlines::PlotSiteKind::Larder
            | plotlines::PlotSiteKind::HeadOfTable => {}
        }
    }

    /// Resolve the cairn's choice. The site is only removed once a choice is
    /// actually taken, so cancelling the prompt lets the player come back.
    fn resolve_survey_cairn(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::SurveyCairn)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::LAST_SURVEY_ID
                && thread.stage == plotlines::STAGE_STARTED
                && thread.sites[1] as u32 == self.depth
        }) else {
            return false;
        };
        let branch = match letter {
            b'k' => plotlines::SURVEY_BRANCH_KIT,
            b'b' => plotlines::SURVEY_BRANCH_BEARINGS,
            _ => return false,
        };
        if branch == plotlines::SURVEY_BRANCH_KIT {
            let delivered = if let Some(stack) = self
                .potion_stacks
                .iter_mut()
                .find(|stack| stack.kind == ItemKind::Potion && stack.myth_id == 0)
            {
                stack.count = stack.count.saturating_add(1);
                true
            } else if self.carried_len() < MAX_CARRY {
                match self.allocate_letter() {
                    Some(letter) => {
                        self.potion_stacks.push(PotionStack {
                            kind: ItemKind::Potion,
                            count: 1,
                            letter,
                            myth_id: 0,
                        });
                        true
                    }
                    None => false,
                }
            } else {
                false
            };
            if delivered {
                self.set_message("You take a healing potion from the surveyor's kit.");
            } else {
                self.items.push(Item {
                    x: self.px,
                    y: self.py,
                    kind: ItemKind::Potion,
                    amount: 0,
                    bonus: 0,
                    unique: 0,
                    myth_id: 0,
                    blessing: None,
                    bonus_known: false,
                });
                self.set_message(
                    "The kit holds a healing potion, but your pack is full. You leave it at your feet.",
                );
            }
        } else {
            if let Some((sx, sy)) = self.stairs_pos() {
                self.explored[sy * W + sx] = true;
            }
            self.set_message("You copy the bearings. The stairs on this floor appear on your map.");
        }
        self.threads[slot].stage = plotlines::STAGE_MIDDLE;
        self.threads[slot].branch = branch;
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::SurveyCairn);
        self.record_debug(alloc::format!(
            "Player chose {} at the survey cairn.",
            if branch == plotlines::SURVEY_BRANCH_KIT {
                "the kit"
            } else {
                "the bearings"
            }
        ));
        true
    }

    /// Resolve the toll house's pay-or-fight choice. Insufficient gold leaves
    /// the prompt open so the player can refuse or walk away.
    fn resolve_toll_house(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::TollHouse)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::UNPAID_TOLL_ID
                && thread.stage == plotlines::STAGE_STARTED
                && thread.sites[1] as u32 == self.depth
        }) else {
            return false;
        };
        let branch = match letter {
            b'p' => {
                if self.money < plotlines::TOLL_PRICE {
                    self.item_prompt = Some(ItemPrompt::TollHouse);
                    self.replace_message(
                        "You cannot afford the 60-gold toll. Refuse [r], or Esc to step away.",
                    );
                    return false;
                }
                self.money -= plotlines::TOLL_PRICE;
                plotlines::TOLL_BRANCH_PAID
            }
            b'r' => plotlines::TOLL_BRANCH_REFUSED,
            _ => return false,
        };
        self.threads[slot].stage = plotlines::STAGE_MIDDLE;
        self.threads[slot].branch = branch;
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::TollHouse);
        if branch == plotlines::TOLL_BRANCH_PAID {
            self.set_message(
                "You pay 60 gold and receive a stamped receipt. The bailiffs stand down.",
            );
        } else {
            self.set_message("You tear up the demand. The bailiffs draw steel.");
            self.spawn_plot_adds_near((self.px, self.py), MonsterKind::Hobgoblin, 2);
        }
        self.record_debug(alloc::format!(
            "Player chose {} at the toll house.",
            if branch == plotlines::TOLL_BRANCH_PAID {
                "to pay"
            } else {
                "to refuse"
            }
        ));
        true
    }

    /// Resolve the cellar's toast-or-bottle choice. Both choices grant the
    /// proof of invitation; taking the bottle also wakes the Steward.
    fn resolve_cellar(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::Cellar)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::EMPTY_SEAT_ID
                && matches!(
                    thread.stage,
                    plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                )
                && thread.sites[2] as u32 == self.depth
                && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
        }) else {
            return false;
        };
        match letter {
            b'd' => {
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.bless_turns = self.bless_turns.max(12);
                self.set_message(
                    "You drink the Steward's toast. A warm blessing settles over you.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player drank the Steward's toast for the second proof.",
                ));
            }
            b't' => {
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.set_message(
                    "You take the bottle as proof. The Steward rises slowly from his chair.",
                );
                self.spawn_plot_opponent_near(plotlines::STEWARD_NAME_ID, (self.px, self.py));
                self.record_debug(alloc::string::String::from(
                    "Player took the cellar bottle and woke the Steward.",
                ));
            }
            _ => return false,
        }
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::Cellar);
        true
    }

    fn complete_plot_opponent_if_needed(&mut self, monster_name: &str) {
        let Some(def) = plotlines::opponent_by_name(monster_name) else {
            return;
        };
        match def.name_id {
            plotlines::UNMAPPED_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::BlankSpot);
                self.set_message(
                    "The Unmapped unravels. The blank spaces on the chart fill themselves in.",
                );
                self.set_message(
                    "Thread complete: The Last Survey. New floors will show their stairs.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Last Survey.",
                ));
            }
            plotlines::TALLYMAN_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::CountingHouse);
                self.set_message(
                    "Nib's ledger falls open. Every name in it is crossed out but yours.",
                );
                self.set_message(
                    "Thread complete: The Unpaid Toll. Gold finds are worth 20% more.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Unpaid Toll.",
                ));
            }
            plotlines::COOK_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.flags & plotlines::SEAT_PROOF_LARDER == 0
                }) else {
                    return;
                };
                self.threads[slot].flags |= plotlines::SEAT_PROOF_LARDER;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::Larder);
                self.set_message(
                    "The Cook falls. You take the larder key as proof of invitation.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player defeated the Cook for the second proof.",
                ));
            }
            plotlines::STEWARD_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
                }) else {
                    return;
                };
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::Cellar);
                self.set_message(
                    "The Steward falls. The bottle in your hand is proof of invitation.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player defeated the Steward for the second proof.",
                ));
            }
            plotlines::HOST_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::HeadOfTable);
                self.set_message("The Host slumps in his chair. The dinner is over.");
                self.set_message(
                    "Thread complete: The Empty Seat. Death will wait once.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Empty Seat.",
                ));
            }
            _ => {}
        }
    }

    fn tile(&self, x: usize, y: usize) -> u8 {
        self.tiles[y * W + x]
    }

    fn is_walkable(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return false;
        }
        is_walkable_tile(self.tiles[(y as usize) * W + (x as usize)])
    }

    fn max_hp(&self) -> i32 {
        let con = self.constitution.max(0) - if self.diseased { 2 } else { 0 };
        (4 + con.max(0) * 2
            + (self.level.saturating_sub(1) as i32) * 4
            + (self.depth as i32 - 1) * 4)
            .max(1)
    }

    pub(crate) fn max_mana(&self) -> i32 {
        match self.class {
            CharacterClass::Wizard => {
                (self.intelligence.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4)
                    .max(0)
            }
            CharacterClass::Paladin => {
                (self.wisdom.max(0)
                    + (self.level.saturating_sub(1) as i32) * 2
                    + (self.depth as i32 - 1) * 2)
                    .max(0)
            }
            CharacterClass::Cleric | CharacterClass::Druid => {
                (self.wisdom.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4)
                    .max(0)
            }
            CharacterClass::Bard => {
                (self.charisma.max(0) * 2
                    + (self.level.saturating_sub(1) as i32) * 4
                    + (self.depth as i32 - 1) * 4)
                    .max(0)
            }
            _ => 0,
        }
    }

    fn mana_regeneration_period(&self) -> u8 {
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

    fn regeneration_period(&self) -> u8 {
        if self.poisoned_turns > 0 || self.diseased {
            return 0;
        }
        let con = self.constitution.max(1);
        (50 / con).clamp(1, 20) as u8
    }

    fn xp_for_next_level(level: u32) -> i32 {
        let l = level.min(1000) as i64;
        (20 * l * l).min(i32::MAX as i64) as i32
    }

    #[allow(dead_code)]
    fn wielded_weapon(&self) -> Option<Gear> {
        self.equipment[GearSlot::RightHand.index()]
            .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon())
            .or_else(|| {
                self.equipment[GearSlot::LeftHand.index()]
                    .filter(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon())
            })
    }

    fn equipped_ranged_weapon(&self) -> Option<Gear> {
        self.equipment[GearSlot::RightHand.index()]
            .filter(|gear| gear.kind.is_ranged_weapon())
            .or_else(|| {
                self.equipment[GearSlot::LeftHand.index()].filter(|gear| gear.kind.is_ranged_weapon())
            })
    }

    fn weapon_damage_parts(&self, weapon: Option<Gear>, penalized: bool) -> DamageParts {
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

    fn roll_weapon_damage(&mut self, weapon: Option<Gear>, penalized: bool) -> ResolvedDamage {
        let parts = self.weapon_damage_parts(weapon, penalized);
        let roll = parts.dice.roll(&mut self.rng);
        let total = parts.total_for(roll);
        ResolvedDamage { parts, roll, total }
    }

    #[allow(dead_code)]
    fn weapon_damage(&mut self, weapon: Option<Gear>, penalized: bool) -> i32 {
        self.roll_weapon_damage(weapon, penalized).total
    }

    #[allow(dead_code)]
    fn melee_damage(&mut self) -> i32 {
        self.weapon_damage(self.wielded_weapon(), false)
    }

    fn attack_plan(&self) -> Vec<(Option<Gear>, bool, bool)> {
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

    fn monster_reference(name: &str, proper: bool) -> alloc::string::String {
        if proper {
            alloc::string::String::from(name)
        } else {
            alloc::format!("the {}", name)
        }
    }

    fn monster_subject(name: &str, proper: bool) -> alloc::string::String {
        if proper {
            alloc::string::String::from(name)
        } else {
            alloc::format!("The {}", name)
        }
    }

    fn attack_description(
        &self,
        weapon: Option<Gear>,
        offhand: bool,
        killed: bool,
        monster: &str,
        monster_proper: bool,
    ) -> alloc::string::String {
        let monster_ref = Self::monster_reference(monster, monster_proper);
        match weapon {
            Some(gear) if killed => {
                let mut text = alloc::format!("You slay {} with your ", monster_ref);
                if offhand {
                    text.push_str("offhand ");
                }
                text.push_str(&gear.name());
                text.push('.');
                text
            }
            Some(gear) => {
                let mut text = alloc::string::String::from("Your ");
                if offhand {
                    text.push_str("offhand ");
                }
                text.push_str(&gear.name());
                text.push(' ');
                text.push_str(gear.kind.attack_verb());
                text.push(' ');
                text.push_str(&monster_ref);
                text.push('.');
                text
            }
            None if killed => alloc::format!("You strike down {}.", monster_ref),
            None => alloc::format!("You punch {}.", monster_ref),
        }
    }

    fn attack_misses_description(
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
                text.push_str(&gear.name());
                text.push('.');
                text
            }
            None => alloc::format!("You miss {}.", monster_ref),
        }
    }

    fn player_attack_roll(&mut self, weapon: Option<Gear>) -> (i32, i32, i32) {
        let raw = ((self.rng.next_u32() % 20) + 1) as i32;
        let magic = weapon
            .map(|gear| gear.to_hit_bonus() + gear.blessing_to_hit())
            .unwrap_or(0);
        let mut bless = if self.bless_turns > 0 { 2 } else { 0 };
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

    fn armor_weight_cap(&self) -> i32 {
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
            .any(|gear| gear.kind.is_weapon() && gear.blessing == Some(God::Amaterasu))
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
        ac.max(1)
    }

    fn armor_class(&self) -> i32 {
        self.armor_class_with_modifier(None)
    }

    fn armor_class_vs(&self, damage_type: DamageType) -> i32 {
        self.armor_class_with_modifier(Some(damage_type))
    }

    fn armor_soak_vs(&self, damage_type: DamageType) -> i32 {
        self.equipment
            .iter()
            .flatten()
            .map(|gear| gear.kind.soak_vs(damage_type))
            .sum()
    }

    fn mitigate_incoming(&self, raw: i32, damage_type: DamageType) -> (i32, i32, bool) {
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
        let halved = (self.class == CharacterClass::Paladin && damage_type == DamageType::Holy)
            || (self.class_path == Some(ClassPath::Necromancer)
                && matches!(damage_type, DamageType::Necrotic | DamageType::Poison));
        let final_damage = if halved { after_soak / 2 } else { after_soak };
        (final_damage, soak, halved)
    }

    fn gain_xp(&mut self, amount: i32) {
        self.xp = self.xp.saturating_add(amount.max(0));
        while self.xp >= Self::xp_for_next_level(self.level) {
            self.level += 1;
            let mut msg = alloc::string::String::from("You attain level ");
            msg.push_str(&alloc::format!("{}!", self.level));
            self.set_message(&msg);
            // Levels 3, 5, 7, ... grant one ability point. This happens
            // before the level's HP/mana gain so a primary-stat increase can
            // widen the pool that gain is applied to.
            if self.level >= 3 && self.level % 2 == 1 {
                self.grant_level_ability_increase();
            }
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
        }
        if self.level >= 10 && self.class_path.is_none() && !self.choosing_path {
            self.choosing_path = true;
            self.set_message("Choose your path.");
        }
    }

    /// Choose one ability to raise by one point. Scores below the class's
    /// upper range bound are weighted more heavily: bottom of range 3x,
    /// middle 2x, top (or above) 1x. There is no cap, so every ability can
    /// still be raised once it reaches the top of its range.
    fn grant_level_ability_increase(&mut self) {
        let ranges = CLASS_STAT_RANGES[self.class as usize];
        let stats = [
            self.strength,
            self.dexterity,
            self.constitution,
            self.intelligence,
            self.wisdom,
            self.charisma,
        ];
        let mut weights = [0u32; 6];
        let mut total = 0u32;
        for index in 0..6 {
            let deficit = (ranges[index].1 - stats[index]).clamp(0, 5) as u32;
            weights[index] = deficit + 1;
            total += weights[index];
        }
        let mut roll = self.rng.next_u32() % total;
        let mut chosen = 5usize;
        for (index, weight) in weights.iter().enumerate() {
            if roll < *weight {
                chosen = index;
                break;
            }
            roll -= *weight;
        }
        let new_value = stats[chosen] + 1;
        match chosen {
            0 => self.strength = new_value,
            1 => self.dexterity = new_value,
            2 => self.constitution = new_value,
            3 => self.intelligence = new_value,
            4 => self.wisdom = new_value,
            _ => self.charisma = new_value,
        }
        self.set_message(&alloc::format!(
            "{} increases to {}.",
            ABILITY_NAMES[chosen],
            new_value
        ));
        self.record_debug(alloc::format!(
            "Level-up ability increase: {} {} -> {}.",
            ABILITY_NAMES[chosen],
            stats[chosen],
            new_value
        ));
    }

    fn roll_starting_stats(&mut self) {
        let ranges = CLASS_STAT_RANGES[self.class as usize];
        let mut stats = [0i32; 6];
        for (index, stat) in stats.iter_mut().enumerate() {
            let (low, high) = ranges[index];
            let span = (high - low + 1) as u32;
            *stat = low + (self.rng.next_u32() % span) as i32;
        }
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
        self.choosing_class = false;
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
        let msg = alloc::format!("You become a {}!", path.label());
        self.replace_message(&msg);
        self.record_debug(alloc::format!("Player chose the {} path.", path.label()));
    }

    fn hp_color(&self) -> u8 {
        let max = self.max_hp().max(1);
        let hp = self.hit_points.clamp(0, max);
        if hp * 4 <= max {
            91 // red at 25% or below
        } else if hp * 2 <= max {
            93 // yellow at 50% or below
        } else {
            96 // normal cyan
        }
    }

    fn format_hud_parts(&self) -> (alloc::string::String, alloc::string::String, alloc::string::String) {
        let hp = compact_count(self.hit_points.max(0) as u64);
        let max_hp = compact_count(self.max_hp() as u64);
        let ac = compact_count(self.armor_class().max(0) as u64);
        let strength = compact_count(self.strength.max(0) as u64);
        let dex = compact_count(self.dexterity.max(0) as u64);
        let con = compact_count(self.constitution.max(0) as u64);
        let int = compact_count(self.intelligence.max(0) as u64);
        let wis = compact_count(self.wisdom.max(0) as u64);
        let cha = compact_count(self.charisma.max(0) as u64);
        let xp = compact_count(self.xp.max(0) as u64);
        let next = compact_count(Self::xp_for_next_level(self.level).max(0) as u64);
        let level = compact_count(self.level as u64);
        let depth = compact_count(self.depth as u64);
        let turn = compact_count(self.turn);
        let gold = compact_count(self.money as u64);
        let potions = compact_count(self.total_potions() as u64);
        let class = self.class_short_title();

        let hp_part = if matches!(
            self.class,
            CharacterClass::Wizard
                | CharacterClass::Paladin
                | CharacterClass::Cleric
                | CharacterClass::Bard
                | CharacterClass::Druid
        ) {
            let mana = compact_count(self.mana.max(0) as u64);
            let max_mana = compact_count(self.max_mana() as u64);
            alloc::format!(" HP {}/{} MP {}/{}", hp, max_hp, mana, max_mana)
        } else {
            alloc::format!(" HP {}/{}", hp, max_hp)
        };
        let roomy_rest = alloc::format!(
            " | AC {} | {} L{} | XP {}/{} | D{} T{} ${} P{}",
            ac,
            self.class_title(),
            level,
            xp,
            next,
            depth,
            turn,
            gold,
            potions
        );
        let rest_part = if hp_part.len() + roomy_rest.len() <= 79 {
            roomy_rest
        } else {
            let medium_rest = alloc::format!(
                " AC{} {} L{} XP {}/{} | D{} T{} ${} P{}",
                ac,
                class,
                level,
                xp,
                next,
                depth,
                turn,
                gold,
                potions
            );
            if hp_part.len() + medium_rest.len() <= 79 {
                medium_rest
            } else {
                alloc::format!(
                    " AC{} {}L{} XP{}/{} D{} T{} ${} P{}",
                    ac,
                    class,
                    level,
                    xp,
                    next,
                    depth,
                    turn,
                    gold,
                    potions
                )
            }
        };
        let ability_line = alloc::format!(
            " STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {}",
            strength, dex, con, int, wis, cha
        );
        (hp_part, rest_part, ability_line)
    }

    #[allow(dead_code)]
    fn format_hud(&self) -> alloc::string::String {
        let (hp, rest, abilities) = self.format_hud_parts();
        alloc::format!("{}{}\n{}", hp, rest, abilities)
    }

    pub(crate) fn hunger_stage(&self) -> HungerStage {
        if self.satiety > HUNGER_WELL_FED_ABOVE {
            HungerStage::WellFed
        } else if self.satiety > HUNGER_HUNGRY_AT {
            HungerStage::Normal
        } else if self.satiety > HUNGER_VERY_HUNGRY_AT {
            HungerStage::Hungry
        } else if self.satiety > 0 {
            HungerStage::VeryHungry
        } else {
            HungerStage::Starving
        }
    }

    fn hunger_status_text(&self) -> Option<&'static str> {
        match self.hunger_stage() {
            HungerStage::Hungry => Some("Hungry"),
            HungerStage::VeryHungry => Some("Very Hungry"),
            HungerStage::Starving => Some("Starving"),
            HungerStage::WellFed | HungerStage::Normal => None,
        }
    }

    fn condition_status(&self) -> Option<alloc::string::String> {
        let overweight = self.is_overweight();
        let hunger = self.hunger_status_text();
        if self.poisoned_turns == 0 && !self.diseased && !overweight && hunger.is_none() {
            return None;
        }
        let mut text = alloc::string::String::from(" Status:");
        let mut any = false;
        if overweight {
            text.push_str(" Overweight");
            any = true;
        }
        if self.poisoned_turns > 0 {
            if any {
                text.push(',');
            }
            if self.poisoned_turns == 1 {
                text.push_str(" Poisoned (1 turn)");
            } else {
                text.push_str(&alloc::format!(
                    " Poisoned ({} turns)",
                    self.poisoned_turns
                ));
            }
            any = true;
        }
        if self.diseased {
            if any {
                text.push(',');
            }
            text.push_str(" Diseased");
            any = true;
        }
        if let Some(hunger) = hunger {
            if any {
                text.push(',');
            }
            text.push(' ');
            text.push_str(hunger);
        }
        Some(text)
    }

    fn render<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>, visibility: &[bool]) {
        ctx.cls();
        // Leave the top row blank so text stays clear of rounded/scaled
        // display corners, then draw a fixed-height message panel: three
        // message rows plus one prompt row. The constant height means the
        // map never shifts as messages change.
        ctx.put_char(b'\n');
        let (lines, more) = self.wrapped_message_page();
        for row in 0..MESSAGE_LINES {
            if let Some(line) = lines.get(row) {
                ctx.print(&line.text);
            }
            ctx.put_char(b'\n');
        }
        if more {
            ctx.print("--more--");
        }
        ctx.put_char(b'\n');

        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                let explored = self.explored[index];
                let visible = visibility[y * W + x];

                if self.look_cursor == Some((x, y)) {
                    self.draw_tile(ctx, b'X', 93);
                    continue;
                }
                if !explored {
                    self.draw_tile(ctx, b' ', 37);
                    continue;
                }

                if x == self.px && y == self.py {
                    self.draw_tile(ctx, b'@', 97);
                } else if let Some(monster) = self
                    .find_monster_at(x, y)
                    .filter(|_| visible)
                    .map(|index| &self.monsters[index])
                {
                    if let Some(legend) = monster.legend() {
                        self.draw_tile(ctx, legend.glyph, legend.color);
                    } else {
                        let def = monster.kind.def();
                        let color = if monster.name_id > 0 { 93 } else { def.color };
                        self.draw_tile(ctx, def.glyph, color);
                    }
                } else if let Some(item) = self.items.iter().find(|i| i.x == x && i.y == y) {
                    let color = if item.is_myth_food() {
                        33
                    } else if item.unique > 0 || item.myth_id > 0 {
                        93
                    } else if item.bonus > 0 {
                        95
                    } else {
                        item.kind.color()
                    };
                    self.draw_tile(ctx, item.glyph(), color);
                } else if let Some(site) = self.plot_site_at(x, y) {
                    let color = if visible { 93 } else { 90 };
                    self.draw_tile(ctx, site.kind.glyph(), color);
                } else {
                    self.draw_map_tile(ctx, x, y, self.tile(x, y), visible);
                }
            }
            ctx.put_char(b'\n');
        }

        ctx.put_char(b'\n');
        let (hp_part, rest_part, ability_line) = self.format_hud_parts();
        ctx.set_sgr(self.hp_color());
        ctx.print(&hp_part);
        ctx.set_sgr(96);
        ctx.print(&rest_part);
        ctx.put_char(b'\n');
        ctx.set_sgr(97);
        ctx.print(&ability_line);
        ctx.put_char(b'\n');
        if let Some(status) = self.condition_status() {
            ctx.set_sgr(91);
            ctx.print(&status);
            ctx.reset_style();
            ctx.set_sgr(90);
            ctx.print(" | ");
        } else {
            ctx.set_sgr(90);
            ctx.print(" ");
        }
        ctx.print("? Help");
        ctx.put_char(b'\n');
        ctx.reset_style();
    }

    fn render_side_panel<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        // Start far enough left to give the panel 38 columns: the longest
        // line is e.g. "a - Trousers: gauntlets of strength +5".
        const COL: usize = 42;
        let mut row = 5usize;
        let line = |ctx: &mut BTerm<'_, C>, row: usize, sgr: u8, text: &str| {
            ctx.goto(row, COL);
            ctx.set_sgr(sgr);
            ctx.print(text);
            ctx.reset_style();
        };
        let item_line = |ctx: &mut BTerm<'_, C>, row: usize, text: &str, muted: bool| {
            ctx.goto(row, COL);
            if muted {
                ctx.set_sgr(90);
            }
            ctx.print(text);
            if muted {
                ctx.reset_style();
            }
        };
        let muting_eat = matches!(self.item_prompt, Some(ItemPrompt::Eat));
        let muting_food = muting_eat && self.satiety >= EAT_FORBIDDEN_AT_SATIETY;
        let muting_quaff = matches!(self.item_prompt, Some(ItemPrompt::Quaff));
        let muting_equip = matches!(self.item_prompt, Some(ItemPrompt::Equip));
        let muting_drop = matches!(self.item_prompt, Some(ItemPrompt::Drop));

        if self.options.help_open {
            line(ctx, row, 96, "HELP");
            row += 1;
            for text in [
                "Move: hjkl/yubn/arrows/1-9",
                "Run: Shift+arrows",
                "Get: ,    Look: : or /",
                "Search: s   Loot: #loot Enter",
                "Inventory: i",
                "Equip: w then letter",
                "Unequip: T then letter",
                "Eat: e then letter",
                "Fire: f then direction",
                "Drop: d then letter",
                "Quaff: q   Read: r   Wait: .",
                "Cast: c (Wiz/Pal/Clr)",
                "Stairs: > or #down Enter",
                "Save: S   Load: L",
                "Options: O   Help: ?",
                "Debug: D   Examine: #examine",
                "Monster lore: #monster Enter",
                "Pray: #pray Enter",
                "Quit: #quit Enter",
                "Close overlays: Esc",
            ] {
                line(ctx, row, 97, text);
                row += 1;
            }
            row += 1;
            line(ctx, row, 96, "THREADS");
            row += 1;
            let mut any_lead = false;
            for thread in &self.threads {
                if let Some((title, lead)) = thread.lead_text() {
                    line(ctx, row, 93, title);
                    row += 1;
                    line(ctx, row, 97, lead);
                    row += 1;
                    any_lead = true;
                }
            }
            if !any_lead {
                line(ctx, row, 90, "None discovered yet.");
            }
            return;
        }

        if self.monster_list {
            let entries = self.encountered_monsters();
            let pages = (entries.len() + MONSTER_PAGE_SIZE - 1) / MONSTER_PAGE_SIZE;
            let page = self.monster_page.min(pages.saturating_sub(1));
            let title = alloc::format!("MONSTERS {}/{}", page + 1, pages.max(1));
            line(ctx, row, 96, &title);
            row += 1;
            let start = page * MONSTER_PAGE_SIZE;
            let end = (start + MONSTER_PAGE_SIZE).min(entries.len());
            for (offset, entry) in entries[start..end].iter().enumerate() {
                let name = Self::encountered_monster_name(*entry);
                let short: alloc::string::String = name.chars().take(30).collect();
                let text = alloc::format!("{} - {}", (b'a' + offset as u8) as char, short);
                ctx.goto(row, COL);
                ctx.print(&text);
                row += 1;
            }
            line(ctx, row, 93, "Choose [a-r]  < > page");
            return;
        }

        if self.pickup_list {
            line(ctx, row, 96, "ITEMS HERE");
            row += 1;
            let mut letter = b'a';
            for item in self
                .items
                .iter()
                .filter(|item| item.x == self.px && item.y == self.py)
            {
                let text = alloc::format!("{} - {}", letter as char, self.pickup_item_label(item));
                ctx.goto(row, COL);
                ctx.print(&text);
                row += 1;
                letter += 1;
            }
            line(ctx, row, 93, "Pick up which item? [a-z]");
            return;
        }

        if self.options.inventory_open {
            line(ctx, row, 96, "INVENTORY");
            row += 1;
            ctx.goto(row, COL);
            crate::cprint!(ctx.console_mut(), "Gold: {}", self.money);
            row += 1;
            ctx.goto(row, COL);
            crate::cprint!(
                ctx.console_mut(),
                "Weight: {}/{}",
                self.carried_weight(),
                self.max_carry_weight()
            );
            row += 1;
            line(ctx, row, 93, "Carried:");
            row += 1;
            if self.inventory.is_empty()
                && self.potion_stacks.is_empty()
                && self.scroll_stacks.is_empty()
                && self.food_stacks.is_empty()
            {
                line(ctx, row, 90, "  (none)");
                row += 1;
            }
            for letter in b'a'..=b'z' {
                if let Some(stack) = self
                    .potion_stacks
                    .iter()
                    .find(|stack| stack.letter == letter)
                {
                    let text = alloc::format!("{} - {}", letter as char, stack.name());
                    item_line(ctx, row, &text, muting_eat || muting_equip);
                    row += 1;
                }
                if let Some(stack) = self
                    .scroll_stacks
                    .iter()
                    .find(|stack| stack.letter == letter)
                {
                    let text = alloc::format!(
                        "{} - {}",
                        letter as char,
                        self.scroll_stack_name(*stack)
                    );
                    item_line(ctx, row, &text, muting_eat || muting_quaff || muting_equip);
                    row += 1;
                }
                if let Some(stack) = self
                    .food_stacks
                    .iter()
                    .find(|stack| stack.letter == letter)
                {
                    let text = alloc::format!("{} - {}", letter as char, stack.name());
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_food || muting_quaff || muting_equip,
                    );
                    row += 1;
                }
                if let Some(gear) = self.inventory.iter().find(|gear| gear.letter == letter) {
                    let text = alloc::format!("{} - {}", letter as char, gear.name());
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_eat
                            || muting_quaff
                            || (muting_equip && !gear.kind.is_gear()),
                    );
                    row += 1;
                }
            }
            line(ctx, row, 93, "Equipped:");
            row += 1;
            let mut equipped: Vec<(usize, Gear)> = self
                .occupied_slots()
                .into_iter()
                .filter_map(|slot| self.equipment[slot].map(|gear| (slot, gear)))
                .collect();
            equipped.sort_by_key(|(_, gear)| gear.letter);
            if equipped.is_empty() {
                line(ctx, row, 90, "  (none)");
                row += 1;
            }
            for (slot_index, gear) in equipped {
                let label = ALL_SLOTS
                    .iter()
                    .find(|slot| slot.index() == slot_index)
                    .map(|slot| slot.short_label())
                    .unwrap_or("slot");
                let text = alloc::format!("{} - {}: {}", gear.letter as char, label, gear.name());
                item_line(
                    ctx,
                    row,
                    &text,
                    muting_eat || muting_quaff || muting_equip || muting_drop,
                );
                row += 1;
            }
            if let Some(prompt) = self.item_prompt {
                line(
                    ctx,
                    row,
                    93,
                    match prompt {
                        ItemPrompt::Equip => "Equip which item? [a-z]",
                        ItemPrompt::Unequip => "Unequip which? [a-z]",
                        ItemPrompt::Drop => "Drop which item? [a-z]",
                        ItemPrompt::Quaff => "Quaff which potion? [a-z]",
                        ItemPrompt::ReadScroll => "Read which scroll? [a-z]",
                        ItemPrompt::IdentifyTarget => "Identify which item? [a-z]",
                        ItemPrompt::CastSpell => "Cast which spell? [m/i]",
                        ItemPrompt::MagicMissileTarget => "Magic Missile direction?",
                        ItemPrompt::SmiteTarget => "Smite direction?",
                        ItemPrompt::PathDirectionTarget => "Choose a direction?",
                        ItemPrompt::FireboltTarget => "Firebolt direction?",
                        ItemPrompt::SleepTarget => "Sleep direction?",
                        ItemPrompt::BlinkTarget => "Blink direction?",
                        ItemPrompt::DrainLifeTarget => "Drain Life direction?",
                        ItemPrompt::SacredFlameTarget => "Sacred Flame direction?",
                        ItemPrompt::Eat => "Eat which food? [a-z]",
                        ItemPrompt::Examine => "Examine which item? [a-z]",
                        ItemPrompt::Pickup => "Pick up which item? [a-z]",
                        ItemPrompt::Monster => "Which monster? [a-r] < >",
                        ItemPrompt::SurveyCairn => "Survey cairn: [k]it or [b]earings?",
                        ItemPrompt::TollHouse => "Toll house: [p]ay or [r]efuse?",
                        ItemPrompt::Cellar => "Cellar: [d]rink or [t]ake bottle?",
                    },
                );
                row += 1;
            }
        }

        if self.options.menu_open {
            if row > 5 {
                row += 1;
            }
            line(ctx, row, 96, "OPTIONS");
            row += 1;
            let font = alloc::format!("F Font: {}", self.options.font.short_label());
            line(ctx, row, 97, &font);
            row += 1;
            line(ctx, row, 97, if self.options.graphical_tiles { "G Tiles: on" } else { "G Tiles: off" });
            row += 1;
            line(ctx, row, 97, if self.options.color { "C Color: on" } else { "C Color: off" });
            row += 1;
            let keymap = alloc::format!("K Keymap: {}", self.options.keymap.label());
            line(ctx, row, 97, &keymap);
            row += 1;
            let pickup = match &self.pickup_edit {
                Some(buf) => alloc::format!(
                    "A Pickup: {}_",
                    core::str::from_utf8(buf).unwrap_or("")
                ),
                None => alloc::format!("A Pickup: {}", self.options.autopickup.display()),
            };
            line(ctx, row, 97, &pickup);
            row += 1;
            line(ctx, row, 90, "O Close options");
        }
    }

    fn render_class_select<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        ctx.print(" Choose a character class\n\n");
        ctx.reset_style();
        ctx.set_sgr(93);
        ctx.print("  W - Warrior\n");
        ctx.reset_style();
        ctx.print("      Strength gives extra melee damage.\n\n");
        ctx.set_sgr(92);
        ctx.print("  R - Rogue\n");
        ctx.reset_style();
        ctx.print("      Finesse weapons and Sneak Attack; starts with a dagger.\n\n");
        ctx.set_sgr(95);
        ctx.print("  P - Paladin\n");
        ctx.reset_style();
        ctx.print("      Wisdom adds damage, AC, mana, Heal, and Smite.\n\n");
        ctx.set_sgr(94);
        ctx.print("  C - Cleric\n");
        ctx.reset_style();
        ctx.print("      Wisdom fuels Heal, cures, and Smite.\n\n");
        ctx.set_sgr(96);
        ctx.print("  Z - Wizard\n");
        ctx.reset_style();
        ctx.print("      Intelligence fuels mana for spells.\n\n");
        ctx.set_sgr(92);
        ctx.print("  A - Ranger\n");
        ctx.reset_style();
        ctx.print("      Dexterity sharpens ranged weapons; starts with a short bow.\n\n");
        ctx.set_sgr(95);
        ctx.print("  M - Bard\n");
        ctx.reset_style();
        ctx.print("      Charisma fuels mana for songs and spells.\n\n");
        ctx.set_sgr(93);
        ctx.print("  D - Druid\n");
        ctx.reset_style();
        ctx.print("      Wisdom fuels nature magic and shapeshifting.\n\n");
        ctx.set_sgr(90);
        ctx.print(" Press W, R, P, C, Z, A, M, or D to begin.");
        ctx.reset_style();
    }

    fn render_path_select<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        ctx.print(" Choose your class path\n\n");
        ctx.reset_style();
        let paths = ClassPath::for_class(self.class);
        ctx.set_sgr(93);
        ctx.print(&alloc::format!("  F - {}\n", paths[0].label()));
        ctx.reset_style();
        ctx.print(&alloc::format!("      {}\n\n", paths[0].description()));
        ctx.set_sgr(95);
        ctx.print(&alloc::format!("  G - {}\n", paths[1].label()));
        ctx.reset_style();
        ctx.print(&alloc::format!("      {}\n\n", paths[1].description()));
        ctx.set_sgr(90);
        ctx.print(" Press F or G to choose your path.");
        ctx.reset_style();
    }

    fn render_dead<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        // Keep the top row clear of rounded display corners.
        ctx.put_char(b'\n');
        ctx.set_sgr(91);
        ctx.print(" You are dead.\n\n");
        ctx.reset_style();
        let max_hp = compact_count(self.max_hp().max(0) as u64);
        crate::cprint!(
            ctx.console_mut(),
            " {} level {}   Depth {}   Turns {}\n",
            self.class_title(),
            compact_count(self.level as u64),
            compact_count(self.depth as u64),
            compact_count(self.turn)
        );
        crate::cprint!(
            ctx.console_mut(),
            " HP 0/{}   AC {}   XP {}   Gold {}\n",
            max_hp,
            compact_count(self.armor_class().max(0) as u64),
            compact_count(self.xp.max(0) as u64),
            compact_count(self.money as u64)
        );
        crate::cprint!(
            ctx.console_mut(),
            " STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {}\n\n",
            compact_count(self.strength.max(0) as u64),
            compact_count(self.dexterity.max(0) as u64),
            compact_count(self.constitution.max(0) as u64),
            compact_count(self.intelligence.max(0) as u64),
            compact_count(self.wisdom.max(0) as u64),
            compact_count(self.charisma.max(0) as u64)
        );
        let mut any_thread = false;
        for thread in &self.threads {
            if let Some((title, lead)) = thread.lead_text() {
                if !any_thread {
                    ctx.print(" Threads:\n");
                    any_thread = true;
                }
                crate::cprint!(ctx.console_mut(), "  {} - {}\n", title, lead);
            }
        }
        if any_thread {
            ctx.put_char(b'\n');
        }
        ctx.print(" Press SPACE to leave the game.\n");
    }

    fn draw_map_tile<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>, x: usize, y: usize, tile: u8, visible: bool) {
        if self.options.graphical_tiles {
            match tile {
                TILE_WALL | TILE_HIDDEN_DOOR => self.draw_tile(ctx, self.wall_glyph(x, y), 37),
                TILE_ROOM => {
                    let color = if self.options.color && !visible { 32 } else { 92 };
                    self.draw_tile(ctx, 0xFA, color)
                }
                TILE_DOOR => self.draw_tile(ctx, b'+', 33),
                TILE_DOOR_OPEN => self.draw_tile(ctx, 0xFE, 33),
                TILE_CHEST => self.draw_tile(ctx, b'(', 33),
                TILE_STAIRS => self.draw_tile(ctx, b'>', 97),
                TILE_STATUE => self.draw_tile(ctx, b'&', if visible { 37 } else { 90 }),
                TILE_BONES => self.draw_tile(ctx, b'%', if visible { 37 } else { 90 }),
                TILE_GRAVE => self.draw_tile(ctx, b'|', if visible { 37 } else { 90 }),
                TILE_WEB => self.draw_tile(ctx, b'~', if visible { 97 } else { 90 }),
                TILE_CAMPFIRE => self.draw_tile(ctx, b'^', if visible { 91 } else { 90 }),
                TILE_CORRIDOR => {
                    let glyph = if visible { 0xB1 } else { 0xB0 };
                    self.draw_tile(ctx, glyph, 96)
                }
                TILE_ROCK => self.draw_tile(ctx, b' ', 37),
                _ => self.draw_tile(ctx, tile, 37),
            }
        } else {
            match tile {
                TILE_WALL | TILE_HIDDEN_DOOR => self.draw_tile(ctx, b'#', 37),
                TILE_ROOM => {
                    let color = if self.options.color && !visible { 32 } else { 92 };
                    self.draw_tile(ctx, b'.', color)
                }
                TILE_DOOR => self.draw_tile(ctx, b'+', 33),
                TILE_DOOR_OPEN => self.draw_tile(ctx, b'-', 33),
                TILE_CHEST => self.draw_tile(ctx, b'(', 33),
                TILE_STAIRS => self.draw_tile(ctx, b'>', 97),
                TILE_STATUE => self.draw_tile(ctx, b'&', if visible { 37 } else { 90 }),
                TILE_BONES => self.draw_tile(ctx, b'%', if visible { 37 } else { 90 }),
                TILE_GRAVE => self.draw_tile(ctx, b'|', if visible { 37 } else { 90 }),
                TILE_WEB => self.draw_tile(ctx, b'~', if visible { 97 } else { 90 }),
                TILE_CAMPFIRE => self.draw_tile(ctx, b'^', if visible { 91 } else { 90 }),
                TILE_CORRIDOR => {
                    self.draw_tile(ctx, b',', 96)
                }
                TILE_ROCK => self.draw_tile(ctx, b' ', 37),
                _ => self.draw_tile(ctx, tile, 37),
            }
        }
    }

    fn illuminate_around(
        &self,
        illuminated: &mut [bool],
        cx: i32,
        cy: i32,
        radius: i32,
    ) {
        if radius <= 0 {
            return;
        }
        let x0 = (cx - radius).max(0);
        let x1 = (cx + radius).min(W as i32 - 1);
        let y0 = (cy - radius).max(0);
        let y1 = (cy + radius).min(H as i32 - 1);
        let r2 = radius * radius;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                if self.has_line_of_sight(cx, cy, x, y) {
                    illuminated[(y as usize) * W + x as usize] = true;
                }
            }
        }
    }

    fn item_is_fire_light(item: &Item) -> bool {
        item.gear()
            .map(|gear| gear.kind.is_weapon() && gear.damage_type() == DamageType::Fire)
            .unwrap_or(false)
    }

    fn monster_is_fire_light(monster: &Monster) -> bool {
        monster.is_alive() && monster.kind.damage_type() == DamageType::Fire
    }

    fn compute_visibility(&self) -> Vec<bool> {
        let mut visible = vec![false; W * H];
        let px = self.px as i32;
        let py = self.py as i32;

        // Illumination map: player-held light plus independent flames.
        let mut illuminated = vec![false; W * H];
        let radius = self.light_radius();
        if radius > 0 {
            let r2 = radius * radius;
            let x0 = (px - radius).max(0);
            let x1 = (px + radius).min(W as i32 - 1);
            let y0 = (py - radius).max(0);
            let y1 = (py + radius).min(H as i32 - 1);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let dx = x - px;
                    let dy = y - py;
                    if dx * dx + dy * dy <= r2 {
                        illuminated[(y as usize) * W + x as usize] = true;
                    }
                }
            }
        }
        for y in 0..H {
            for x in 0..W {
                if self.tiles[y * W + x] == TILE_CAMPFIRE {
                    self.illuminate_around(
                        &mut illuminated,
                        x as i32,
                        y as i32,
                        CAMPFIRE_LIGHT_RADIUS,
                    );
                }
            }
        }
        for item in &self.items {
            if Self::item_is_fire_light(item) {
                self.illuminate_around(
                    &mut illuminated,
                    item.x as i32,
                    item.y as i32,
                    FLAME_LIGHT_RADIUS,
                );
            }
        }
        for monster in &self.monsters {
            if Self::monster_is_fire_light(monster) {
                self.illuminate_around(
                    &mut illuminated,
                    monster.x as i32,
                    monster.y as i32,
                    FLAME_LIGHT_RADIUS,
                );
            }
        }

        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                let tile = self.tiles[index];
                let target_visible =
                    !is_opaque(tile) || matches!(tile, TILE_STATUE | TILE_GRAVE);
                if !target_visible {
                    continue;
                }
                // Lit room squares need only line of sight; dark squares need
                // line of sight and illumination from a light source.
                if !(self.lit[index] || illuminated[index]) {
                    continue;
                }
                if self.has_line_of_sight(px, py, x as i32, y as i32) {
                    visible[index] = true;
                }
            }
        }

        visible[self.py * W + self.px] = true;

        // Reveal walls that border a visible open square (floor, corridor,
        // door, or stairs). Never expand from another wall: otherwise a wall
        // at the edge of sight can expose a whole panel of walls with no
        // visible floor or hallway next to it.
        let mut reveal = Vec::new();
        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                if !matches!(
                    self.tiles[index],
                    TILE_WALL | TILE_HIDDEN_DOOR | TILE_DOOR
                ) {
                    continue;
                }
                let mut borders_visible_open = false;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && nx < W as i32 && ny < H as i32 {
                            let neighbour = (ny as usize) * W + nx as usize;
                            if visible[neighbour] && !is_opaque(self.tiles[neighbour]) {
                                borders_visible_open = true;
                            }
                        }
                    }
                }
                if borders_visible_open {
                    reveal.push(index);
                }
            }
        }
        for index in reveal {
            visible[index] = true;
        }
        visible
    }

    fn update_explored(&mut self, visibility: &[bool]) {
        for (index, &is_visible) in visibility.iter().enumerate() {
            if is_visible {
                self.explored[index] = true;
            }
        }
    }

    fn has_line_of_sight(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let points = bresenham_line(x0, y0, x1, y1);
        for (index, &(x, y)) in points.iter().enumerate() {
            if index == 0 {
                continue;
            }
            if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                return false;
            }

            let tile = self.tiles[(y as usize) * W + (x as usize)];
            if is_opaque(tile) {
                // Target opaque tile is still visible; beyond it is not.
                return x == x1 && y == y1;
            }
        }
        true
    }

    fn wall_glyph(&self, x: usize, y: usize) -> u8 {
        let north = self.is_wall(x as i32, y as i32 - 1);
        let south = self.is_wall(x as i32, y as i32 + 1);
        let west = self.is_wall(x as i32 - 1, y as i32);
        let east = self.is_wall(x as i32 + 1, y as i32);

        match (north, south, west, east) {
            (true, true, true, true) => 0xC5,  // ┼
            (true, true, true, false) => 0xB4, // ┤
            (true, true, false, true) => 0xC3, // ├
            (true, false, true, true) => 0xC1, // ┴
            (false, true, true, true) => 0xC2, // ┬
            (true, true, false, false) => 0xB3, // │
            (false, false, true, true) => 0xC4, // ─
            (true, false, false, true) => 0xC0, // └
            (true, false, true, false) => 0xD9, // ┘
            (false, true, false, true) => 0xDA, // ┌
            (false, true, true, false) => 0xBF, // ┐
            (true, false, false, false) | (false, true, false, false) => 0xB3,
            (false, false, true, false) | (false, false, false, true) => 0xC4,
            _ => 0xB1,
        }
    }

    fn is_wall(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            // Out-of-bounds is not a wall: boundary walls should terminate
            // cleanly rather than connect to imaginary neighbours.
            return false;
        }
        matches!(
            self.tiles[(y as usize) * W + (x as usize)],
            TILE_WALL | TILE_DOOR | TILE_DOOR_OPEN | TILE_HIDDEN_DOOR
        )
    }

    fn draw_tile<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>, byte: u8, color_code: u8) {
        if self.options.color {
            ctx.set_sgr(color_code);
            ctx.put_char(byte);
            ctx.reset_style();
        } else {
            ctx.put_char(byte);
        }
    }

    fn apply_options<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) {
        if self.font_dirty {
            ctx.set_font(self.options.font.kernel_index());
            self.font_dirty = false;
        }
        if self.keymap_dirty {
            ctx.set_keymap(self.options.keymap.kernel_index());
            self.keymap_dirty = false;
        }
    }

    fn try_descend(&mut self) {
        if self.stairs_pos() == Some((self.px, self.py)) {
            self.descend();
        } else {
            self.set_message("There are no stairs here.");
        }
    }

    fn perform_search(&mut self, announce_empty: bool) -> (usize, usize) {
        let px = self.px as i32;
        let py = self.py as i32;
        let mut found_items: Vec<alloc::string::String> = Vec::new();
        let mut remaining = Vec::new();
        let hidden_items = core::mem::take(&mut self.hidden_items);
        for item in hidden_items {
            let dx = (item.x as i32 - px).abs();
            let dy = (item.y as i32 - py).abs();
            if dx.max(dy) <= SEARCH_RADIUS {
                found_items.push(self.pickup_item_label(&item));
                self.items.push(item);
            } else {
                remaining.push(item);
            }
        }
        self.hidden_items = remaining;

        let mut found_doors = 0usize;
        let min_x = (px - SEARCH_RADIUS).max(0);
        let max_x = (px + SEARCH_RADIUS).min(W as i32 - 1);
        let min_y = (py - SEARCH_RADIUS).max(0);
        let max_y = (py + SEARCH_RADIUS).min(H as i32 - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let index = (y as usize) * W + x as usize;
                if self.tiles[index] == TILE_HIDDEN_DOOR {
                    self.tiles[index] = TILE_DOOR;
                    self.explored[index] = true;
                    found_doors += 1;
                }
            }
        }

        let found_item_count = found_items.len();
        if announce_empty || found_item_count > 0 || found_doors > 0 {
            let mut msg = alloc::string::String::from("You search the area.");
            if !found_items.is_empty() {
                msg.push_str(&alloc::format!(
                    " You discover {} hidden item{}: ",
                    found_items.len(),
                    if found_items.len() == 1 { "" } else { "s" }
                ));
                for (index, label) in found_items.iter().enumerate() {
                    if index > 0 {
                        msg.push_str(", ");
                    }
                    msg.push_str(label);
                }
                msg.push('.');
            }
            if found_doors > 0 {
                msg.push_str(&alloc::format!(
                    " You discover {} hidden door{}.",
                    found_doors,
                    if found_doors == 1 { "" } else { "s" }
                ));
            }
            if found_items.is_empty() && found_doors == 0 {
                msg.push_str(" You find nothing hidden.");
            }
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Search found {} hidden item(s) and {} hidden door(s).",
                found_item_count,
                found_doors
            ));
        }
        (found_item_count, found_doors)
    }

    fn search(&mut self) {
        let _ = self.perform_search(true);
    }

    fn tick_ring_search(&mut self) {
        let chance = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.search_chance())
            .max()
            .unwrap_or(0);
        if chance > 0 && self.rng.next_u32() % 100 < chance {
            let (items, doors) = self.perform_search(false);
            if items > 0 || doors > 0 {
                self.record_debug(alloc::format!(
                    "Ring of seeking triggered a free search, finding {} item(s) and {} door(s).",
                    items,
                    doors
                ));
            }
        }
    }

    fn loot_chest(&mut self) -> bool {
        let px = self.px as i32;
        let py = self.py as i32;
        let mut best: Option<(usize, i32)> = None;
        for (index, chest) in self.chests.iter().enumerate() {
            let distance = (chest.x as i32 - px)
                .abs()
                .max((chest.y as i32 - py).abs());
            if distance <= 1 && best.map(|(_, d)| distance < d).unwrap_or(true) {
                best = Some((index, distance));
            }
        }
        let Some((index, _)) = best else {
            self.replace_message("There is no chest here to loot.");
            return false;
        };
        let chest = self.chests.remove(index);
        let (cx, cy) = (chest.x, chest.y);
        if self.tiles[cy * W + cx] == TILE_CHEST {
            self.tiles[cy * W + cx] = TILE_ROOM;
        }
        let mut found: Vec<alloc::string::String> = Vec::new();
        for mut item in chest.contents {
            item.x = cx;
            item.y = cy;
            found.push(self.pickup_item_label(&item));
            self.items.push(item);
        }
        if found.is_empty() {
            self.set_message("The chest is empty.");
        } else {
            let mut msg = alloc::string::String::from("You loot the chest and find ");
            for (index, label) in found.iter().enumerate() {
                if index > 0 {
                    msg.push_str(", ");
                }
                msg.push_str(label);
            }
            msg.push('.');
            self.set_message(&msg);
        }
        self.record_debug(alloc::format!(
            "Player looted a chest at ({}, {}) with {} item(s).",
            cx,
            cy,
            found.len()
        ));
        true
    }

    fn biggest_prayer_problem(&self) -> Option<PrayerProblem> {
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
        let before = self.hit_points;
        let max_hp = self.max_hp();
        let amount = ((max_hp * percent) / 100).max(minimum);
        self.hit_points = (self.hit_points + amount).min(max_hp);
        self.hit_points - before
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
                            && gear.blessing.is_none()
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
        self.equipment[slot].as_mut().unwrap().blessing = Some(god);
        self.set_message(&alloc::format!(
            "Your devotion is rewarded: {} is blessed by {}!",
            old_name,
            god.label()
        ));
        self.record_debug(alloc::format!(
            "Prayer to {} blessed the wielded {}.",
            god.label(),
            old_name
        ));
        true
    }

    fn roll_pray_cooldown(&mut self) -> u16 {
        let span = (PRAY_COOLDOWN_JITTER * 2 + 1) as u32;
        let jitter = (self.rng.next_u32() % span) as i32 - PRAY_COOLDOWN_JITTER;
        let wisdom_reduction = self.wisdom.max(0) / 2;
        (PRAY_COOLDOWN_BASE + jitter - wisdom_reduction)
            .clamp(200, u16::MAX as i32) as u16
    }

    fn pray(&mut self) -> bool {
        if self.pray_cooldown > 0 {
            let remaining = self.pray_cooldown;
            self.pray_cooldown = self
                .pray_cooldown
                .saturating_add(PRAY_EARLY_PENALTY_TURNS);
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
        match god {
            God::Dawnmother => {
                let before = self.hit_points;
                let heal = (self.max_hp() / 2).max(12);
                self.hit_points = (self.hit_points + heal).min(self.max_hp());
                let restored = self.hit_points - before;
                let cured = self.poisoned_turns > 0 || self.diseased;
                self.poisoned_turns = 0;
                self.diseased = false;
                self.bless_turns = self.bless_turns.max(5);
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
                self.shield_turns = self.shield_turns.max(6);
                self.bless_turns = self.bless_turns.max(6);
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
        let _ = self.prayer_bless_wielded_weapon();
        true
    }

    fn command_char(key: GameKey) -> Option<u8> {
        match key {
            GameKey::Char(ch) => Some(ch),
            GameKey::Move { dx: -1, dy: 0 } => Some(b'h'),
            GameKey::Move { dx: 1, dy: 0 } => Some(b'l'),
            GameKey::Move { dx: 0, dy: -1 } => Some(b'k'),
            GameKey::Move { dx: 0, dy: 1 } => Some(b'j'),
            GameKey::Move { dx: -1, dy: -1 } => Some(b'y'),
            GameKey::Move { dx: 1, dy: -1 } => Some(b'u'),
            GameKey::Move { dx: -1, dy: 1 } => Some(b'b'),
            GameKey::Move { dx: 1, dy: 1 } => Some(b'n'),
            GameKey::Options => Some(b'O'),
            _ => None,
        }
    }

    fn handle_pickup_edit<C: Console + ?Sized>(&mut self, key: GameKey, ctx: &mut BTerm<'_, C>) {
        let mut buf = self.pickup_edit.take().unwrap_or_default();
        let Some(ch) = Self::command_char(key) else {
            self.replace_message("Cancelled.");
            return;
        };
        if ch == b'\n' || ch == b'\r' {
            let setting = AutoPickup::from_text(&buf);
            self.options.autopickup = setting;
            let bytes = crate::save::encode_options(&self.options);
            let _ = ctx.console_mut().save_options(&bytes);
            let mut msg = alloc::string::String::from("Auto-pickup: ");
            msg.push_str(&setting.display());
            self.replace_message(&msg);
            return;
        }
        if ch == 0x08 {
            buf.pop();
        } else if ch.is_ascii_graphic() && buf.len() < AUTOPICKUP_MAX {
            buf.push(ch);
        }
        let mut prompt = b"Auto-pickup: ".to_vec();
        prompt.extend_from_slice(&buf);
        let text = core::str::from_utf8(&prompt).unwrap_or("Auto-pickup:");
        self.replace_message(text);
        self.pickup_edit = Some(buf);
    }

    fn handle_command_key(&mut self, key: GameKey) {
        self.begin_action();
        const COMMANDS: [&[u8]; 7] = [
            b"#quit",
            b"#down",
            b"#descend",
            b"#examine",
            b"#monster",
            b"#pray",
            b"#loot",
        ];

        let Some(ch) = Self::command_char(key) else {
            self.command_buf.clear();
            self.replace_message("Cancelled.");
            return;
        };

        if ch == b'\n' || ch == b'\r' {
            let command = self.command_buf.clone();
            self.command_buf.clear();
            if command.len() <= 1 {
                self.replace_message("Cancelled.");
                return;
            }
            let mut matched: Option<&[u8]> = None;
            let mut matches = 0usize;
            for candidate in COMMANDS {
                if candidate.starts_with(command.as_slice()) {
                    matches += 1;
                    matched = Some(candidate);
                }
            }
            if matches == 0 {
                self.replace_message("Unknown command.");
            } else if matches > 1 {
                self.replace_message("Ambiguous command.");
            } else if let Some(full) = matched {
                match full {
                    b"#quit" => {
                        self.confirm_quit = true;
                        self.replace_message("Really quit? [yn]");
                    }
                    b"#down" | b"#descend" => {
                        self.begin_action();
                        self.try_descend();
                    }
                    b"#examine" => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Examine);
                        self.replace_message("Examine which item? [a-z]");
                    }
                    b"#monster" => {
                        if self.encountered_monsters().is_empty() {
                            self.replace_message("You have not encountered any monsters yet.");
                        } else {
                            self.options.inventory_open = false;
                            self.options.menu_open = false;
                            self.options.help_open = false;
                            self.monster_list = true;
                            self.monster_page = 0;
                            self.item_prompt = Some(ItemPrompt::Monster);
                            self.replace_message("Which monster? [a-r]  < > change page");
                        }
                    }
                    b"#pray" => {
                        if self.pray() {
                            self.end_turn();
                        }
                    }
                    b"#loot" => {
                        if self.loot_chest() {
                            self.end_turn();
                        }
                    }
                    _ => self.replace_message("Unknown command."),
                }
            }
            return;
        }

        if ch == 0x08 {
            if self.command_buf.len() > 1 {
                self.command_buf.pop();
            } else {
                self.command_buf.clear();
                self.replace_message("Cancelled.");
                return;
            }
        } else if self.command_buf.len() < 16 {
            self.command_buf.push(ch);
        }

        let command = self.command_buf.as_slice();
        if COMMANDS.iter().any(|candidate| candidate.starts_with(command)) {
            let mut prompt = b"Command: ".to_vec();
            prompt.extend_from_slice(command);
            let text = core::str::from_utf8(&prompt).unwrap_or("Command:");
            self.replace_message(text);
        } else {
            self.command_buf.clear();
            self.replace_message("Unknown command.");
        }
    }

    fn render_debug<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        crate::cprint!(
            ctx.console_mut(),
            " DEBUG -- {} level {}\n",
            self.class_title(),
            self.level
        );
        ctx.reset_style();
        crate::cprint!(
            ctx.console_mut(),
            " Patron: {}  Standing: {}  Prayer ready in {} turns\n",
            self.god.label(),
            self.god_standing,
            self.pray_cooldown
        );
        crate::cprint!(
            ctx.console_mut(),
            " Prayer: {}\n",
            self.god.prayer_help()
        );
        crate::cprint!(
            ctx.console_mut(),
            " HP {}/{}  AC {}  XP {}/{}  Gold {}  Depth {}  Turns {}\n",
            self.hit_points,
            self.max_hp(),
            self.armor_class(),
            self.xp,
            Self::xp_for_next_level(self.level),
            self.money,
            self.depth,
            self.turn
        );
        crate::cprint!(
            ctx.console_mut(),
            " STR {} DEX {} CON {} INT {} WIS {} CHA {}\n",
            self.strength,
            self.dexterity,
            self.constitution,
            self.intelligence,
            self.wisdom,
            self.charisma
        );
        let gear_ac: i32 = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.kind.gear_ac() + gear.ac_bonus())
            .sum();
        crate::cprint!(
            ctx.console_mut(),
            " Speed {}.{}  Gear AC +{}  DEX AC cap +{}  Potions {}  Poison {}\n",
            self.effective_speed() / 10,
            self.effective_speed() % 10,
            gear_ac,
            self.armor_weight_cap(),
            self.total_potions(),
            self.poisoned_turns
        );
        crate::cprint!(
            ctx.console_mut(),
            " Status: {}{}\n",
            if self.diseased { "diseased" } else { "healthy" },
            if self.poisoned_turns > 0 { ", poisoned" } else { "" }
        );
        if self.max_mana() > 0 {
            crate::cprint!(
                ctx.console_mut(),
                " Mana {}/{}\n",
                self.mana,
                self.max_mana()
            );
        }
        let mut active_buffs: Vec<alloc::string::String> = Vec::new();
        if self.shield_turns > 0 {
            active_buffs.push(alloc::format!("Shield {}", self.shield_turns));
        }
        if self.divine_ward_turns > 0 {
            active_buffs.push(alloc::format!("Divine Ward {}", self.divine_ward_turns));
        }
        if self.bless_turns > 0 {
            active_buffs.push(alloc::format!("Bless {}", self.bless_turns));
        }
        if self.light_spell_turns > 0 {
            active_buffs.push(alloc::format!("Light {}", self.light_spell_turns));
        }
        if !active_buffs.is_empty() {
            crate::cprint!(
                ctx.console_mut(),
                " Active: {}\n",
                active_buffs.join(", ")
            );
        }
        let base_ac = self.armor_class();
        let mut defense = alloc::string::String::from(" Defense:");
        for damage_type in ALL_DAMAGE_TYPES {
            let delta = self.armor_class_vs(damage_type) - base_ac;
            let soak = self.armor_soak_vs(damage_type);
            if delta != 0 || soak > 0 {
                defense.push_str(&alloc::format!(
                    " {} AC{:+} soak{};",
                    damage_type.short_label(),
                    delta,
                    soak
                ));
            }
        }
        if defense == " Defense:" {
            defense.push_str(" no typed modifiers");
        }
        let mut defense_lines = Vec::new();
        wrap_debug_text(&defense, 78, &mut defense_lines);
        for line in defense_lines {
            ctx.print(&line);
            ctx.put_char(b'\n');
        }

        let plan = self.attack_plan();
        for (weapon, offhand, penalized) in &plan {
            let label = if *offhand { "Offhand" } else { "Main" };
            let weapon_desc = match weapon {
                Some(gear) => gear.name(),
                None => alloc::string::String::from("bare hands"),
            };
            let parts = self.weapon_damage_parts(*weapon, *penalized);
            crate::cprint!(
                ctx.console_mut(),
                " {} {}: to-hit d20 + {} magic + {} bless; AC {} (body {} + bonus {})\n",
                label,
                weapon_desc,
                weapon.map(|gear| gear.to_hit_bonus()).unwrap_or(0),
                parts.bless,
                weapon.map(|gear| gear.kind.gear_ac() + gear.ac_bonus()).unwrap_or(0),
                weapon.map(|gear| gear.kind.gear_ac()).unwrap_or(0),
                weapon.map(|gear| gear.ac_bonus()).unwrap_or(0)
            );
            crate::cprint!(
                ctx.console_mut(),
                "   {} damage {}d{} + {} ({} {} + {} magic + {} bless + {} WIS + {} level) = {}-{}{}\n",
                weapon
                    .map(|gear| gear.damage_type().label())
                    .unwrap_or("bludgeoning"),
                parts.dice.count,
                parts.dice.sides,
                parts.modifier_total(),
                parts.ability,
                parts.ability_name,
                parts.magic,
                parts.bless,
                parts.paladin,
                parts.level,
                parts.min_total(),
                parts.max_total(),
                if parts.penalized { " x3/4" } else { "" }
            );
        }
        if self.equipment.iter().flatten().any(|gear| !gear.kind.is_weapon() && gear.bonus > 0)
            || self.armor_class() > 10
        {
            crate::cprint!(
                ctx.console_mut(),
                " Armor total {} (incl. DEX/Paladin bonuses)\n",
                self.armor_class()
            );
        }
        ctx.set_sgr(93);
        ctx.print(" ACTION LOG (newest last):\n");
        ctx.reset_style();

        let mut wrapped: Vec<alloc::string::String> = Vec::new();
        for entry in &self.debug_log {
            let text = alloc::string::String::from_utf8_lossy(entry);
            wrap_debug_text(&text, 78, &mut wrapped);
        }
        let max_lines = 20usize;
        let start = wrapped.len().saturating_sub(max_lines);
        for line in &wrapped[start..] {
            ctx.print(line);
            ctx.put_char(b'\n');
        }
        ctx.set_sgr(90);
        ctx.print(" D or Esc: close debug");
        ctx.reset_style();
    }

    fn render_current<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) {
        if self.options.debug_open {
            self.render_debug(ctx);
            return;
        }
        let visibility = self.compute_visibility();
        self.update_explored(&visibility);
        self.note_visible_monsters(&visibility);
        self.render(ctx, &visibility);
        if self.options.inventory_open || self.options.menu_open || self.options.help_open || self.pickup_list || self.monster_list {
            self.render_side_panel(ctx);
        }
    }

    pub fn load_persisted_options<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) {
        if let Some(bytes) = ctx.console_mut().load_options() {
            if crate::save::decode_options(&bytes, &mut self.options) {
                self.font_dirty = true;
                self.keymap_dirty = true;
            }
        }
    }

    fn begin_action(&mut self) {
        self.message_shown = self.messages.len();
        self.message_line_offset = 0;
        self.action_serial = self.message_serial;
    }

    fn finish_action(&mut self) {
        if self.message_serial == self.action_serial && !self.messages.is_empty() {
            // Keep a normal most-recent line visible when an action produces
            // no new message. If that message was long enough to page behind
            // --more--, leave it cleared instead of restarting it from the top
            // on every silent move.
            let last = self.messages.len() - 1;
            let text = core::str::from_utf8(&self.messages[last]).unwrap_or("");
            let wrapped = wrap_message_text(text, MESSAGE_WIDTH);
            if wrapped.len() > MESSAGE_LINES {
                self.message_shown = self.messages.len();
            } else {
                self.message_shown = last;
            }
            self.message_line_offset = 0;
        }
    }

    fn close_overlays_for_extended_command(&mut self) {
        self.options.inventory_open = false;
        self.options.menu_open = false;
        self.options.help_open = false;
        self.item_prompt = None;
        self.pickup_list = false;
        self.monster_list = false;
    }

    fn replace_message(&mut self, text: &str) {
        self.message_shown = self.messages.len();
        self.message_line_offset = 0;
        self.set_message(text);
    }

    fn is_dead(&self) -> bool {
        self.hit_points <= 0
    }

    fn apply_damage(&mut self, amount: i32) {
        let remaining = (self.hit_points - amount).max(0);
        if remaining == 0 && self.hit_points > 0 && self.consume_empty_seat_boon() {
            self.hit_points = 1;
            self.set_message("Your seat is still empty. Death will wait.");
            self.record_debug(alloc::string::String::from(
                "The Empty Seat boon kept the player at 1 HP.",
            ));
            return;
        }
        self.hit_points = remaining;
    }

    fn consume_empty_seat_boon(&mut self) -> bool {
        let Some(thread) = self.threads.iter_mut().find(|thread| {
            thread.id == plotlines::EMPTY_SEAT_ID
                && thread.stage == plotlines::STAGE_COMPLETE
                && thread.flags & plotlines::SEAT_BOON_SPENT == 0
        }) else {
            return false;
        };
        thread.flags |= plotlines::SEAT_BOON_SPENT;
        true
    }

    pub(crate) fn max_carry_weight(&self) -> i32 {
        (self.strength.max(0) * 2).max(1)
    }

    pub(crate) fn carried_weight(&self) -> i32 {
        let mut weight = 0i32;
        for gear in self.inventory.iter() {
            weight += gear.kind.weight();
        }
        for gear in self.equipment.iter().flatten() {
            weight += gear.kind.weight();
        }
        for stack in &self.potion_stacks {
            weight += stack.kind.weight() * stack.count as i32;
        }
        for stack in &self.scroll_stacks {
            weight += stack.kind.weight() * stack.count as i32;
        }
        for stack in &self.food_stacks {
            weight += stack.kind.weight() * stack.count as i32;
        }
        let gold_weight = (self.money / 100) + u32::from(self.money % 100 != 0);
        weight + gold_weight as i32
    }

    pub(crate) fn is_overweight(&self) -> bool {
        self.carried_weight() > self.max_carry_weight()
    }

    pub(crate) fn encumbrance_speed_penalty(&self) -> i32 {
        let max = self.max_carry_weight();
        let total = self.carried_weight();
        if total <= max {
            0
        } else {
            (1 + (total - max) / max).clamp(1, 5)
        }
    }

    fn effective_speed(&self) -> u8 {
        let bonus: i32 = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.speed_bonus())
            .sum();
        let penalty = self.encumbrance_speed_penalty();
        let path_bonus = if self.path_buff_turns > 0
            && matches!(
                self.class_path,
                Some(ClassPath::Berserker) | Some(ClassPath::Arcanist)
            )
        {
            2
        } else if self.class_path == Some(ClassPath::Shadowdancer) {
            1
        } else {
            0
        };
        (self.speed as i32 + bonus + path_bonus - penalty).clamp(1, 99) as u8
    }

    fn light_radius(&self) -> i32 {
        let gear_light: i32 = self
            .equipment
            .iter()
            .flatten()
            .map(|gear| gear.light_radius())
            .sum();
        gear_light
            + if self.light_spell_turns > 0 { 5 } else { 0 }
            + if self.class_path == Some(ClassPath::Bishop) {
                2
            } else {
                0
            }
    }

    fn monster_in_sight(&self) -> bool {
        let visibility = self.compute_visibility();
        self.monsters
            .iter()
            .any(|monster| {
                monster.is_alive()
                    && !monster.friendly
                    && visibility[monster.y * W + monster.x]
            })
    }

    fn player_move(&mut self, dx: i32, dy: i32) {
        let nx = self.px as i32 + dx;
        let ny = self.py as i32 + dy;
        if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
            return;
        }
        let nx = nx as usize;
        let ny = ny as usize;
        if let Some(monster_index) = self.find_monster_at(nx, ny) {
            if self.monsters[monster_index].friendly {
                self.set_message("You cannot attack your ally.");
                return;
            }
            self.attack_monster(monster_index);
            self.end_turn();
            return;
        }
        let index = ny * W + nx;
        if self.tiles[index] == TILE_DOOR {
            // Opening a door uses the turn; the player remains in place and
            // can step through on a later turn.
            self.tiles[index] = TILE_DOOR_OPEN;
            self.set_message("You open the door.");
            self.record_debug(alloc::string::String::from("Player opened a door."));
            self.end_turn();
            return;
        }
        if self.is_walkable(nx as i32, ny as i32) {
            self.px = nx;
            self.py = ny;
            let _ = self.auto_pickup_at_player();
            self.trigger_plot_site();
            self.end_turn();
        }
    }

    fn autorun(&mut self, mut dx: i32, mut dy: i32) {
        // Dungeon tunnels are carved orthogonally. Following cardinal exits
        // keeps a run going around corners and through T-junctions without
        // treating a diagonally adjacent side tunnel as a fork.
        const DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        if dx == 0 && dy == 0 {
            return;
        }
        let start = (self.px, self.py);
        self.autorunning = true;
        for _ in 0..256 {
            let nx = self.px as i32 + dx;
            let ny = self.py as i32 + dy;
            if !self.is_walkable(nx, ny)
                || self.find_monster_at(nx as usize, ny as usize).is_some()
                || self.interactive_plot_site_at(nx as usize, ny as usize)
            {
                break;
            }
            let previous_tile = self.tile(self.px, self.py);
            let hunger_before_step = self.hunger_stage();
            self.px = nx as usize;
            self.py = ny as usize;
            let _ = self.auto_pickup_at_player();

            // Reveal what the character passes through during the run, not
            // just the final square when the run finishes.
            let visibility = self.compute_visibility();
            self.update_explored(&visibility);
            self.note_visible_monsters(&visibility);
            self.end_turn();
            if self.is_dead() {
                break;
            }
            // Stop immediately when a new hunger stage is reached during the
            // run; if the player was already at that stage, the stage does not
            // change and the run continues without repeating hunger messages.
            if self.hunger_stage() != hunger_before_step {
                break;
            }
            if (self.px, self.py) == start {
                break;
            }

            let tile = self.tile(self.px, self.py);
            // Arriving at stairs down always ends the run.
            if tile == TILE_STAIRS {
                break;
            }
            // Leaving a room through its door continues into the tunnel
            // beyond. Arriving at a door from a tunnel still stops so the
            // player can decide whether to enter the room.
            if tile == TILE_DOOR_OPEN
                && previous_tile != TILE_ROOM
                && previous_tile != TILE_STAIRS
            {
                break;
            }
            if self.monster_in_sight() {
                break;
            }
            // In a room a run goes straight in the chosen direction until a
            // wall, door, stairs, or tunnel opening. Other room exits do not
            // stop it.
            if is_room_floor(tile) {
                continue;
            }

            // Tunnel behaviour: follow a single continuing cardinal exit and
            // stop as soon as there is more than one onward choice.
            let reverse = (-dx, -dy);
            let mut onward = None;
            let mut choices = 0;
            for (ddx, ddy) in DIRECTIONS {
                if (ddx, ddy) == reverse {
                    continue;
                }
                let tx = self.px as i32 + ddx;
                let ty = self.py as i32 + ddy;
                if self.is_walkable(tx, ty) {
                    choices += 1;
                    onward = Some((ddx, ddy));
                }
            }
            if choices != 1 {
                break;
            }
            let (ndx, ndy) = onward.unwrap();
            dx = ndx;
            dy = ndy;
        }
        self.autorunning = false;
    }

    fn attack_monster(&mut self, monster_index: usize) {
        if monster_index >= self.monsters.len() {
            return;
        }
        let kind = self.monsters[monster_index].kind;
        let (mx, my) = (self.monsters[monster_index].x, self.monsters[monster_index].y);
        let monster_name = self.monsters[monster_index].name();
        let monster_proper = self.monsters[monster_index].has_proper_name();
        let monster_ac = kind.def().ac;
        let plan = self.attack_plan();

        for (weapon, offhand, penalized) in plan {
            if self.monsters[monster_index].hp <= 0 {
                break;
            }
            let (raw_roll, magic_bonus, bless_bonus) = self.player_attack_roll(weapon);
            let to_hit_bonus = magic_bonus + bless_bonus;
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
                let text =
                    self.attack_misses_description(weapon, offhand, monster_name, monster_proper);
                self.set_message(&text);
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
            let normal_damage = resolved.total + sneak;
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
            let damage = base_damage + poison_bonus + curse_bonus + weapon_blessing_damage;
            self.monsters[monster_index].hp -= damage;
            if damage > 0 {
                self.monsters[monster_index].sleep_turns = 0;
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
            let mut text =
                self.attack_description(weapon, offhand, dead, monster_name, monster_proper);
            if sneak > 0 {
                text.push_str(" Sneak attack!");
            }
            if critical {
                text.push_str(" Critical hit!");
            }
            if thunderstruck {
                text.push_str(" Shango's thunder stuns it!");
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
                self.apply_weapon_kill_blessing(weapon);
                self.handle_monster_death(mx, my, kind, monster_name);
                break;
            }
        }
    }

    fn apply_weapon_kill_blessing(&mut self, weapon: Option<Gear>) {
        let Some(gear) = weapon else {
            return;
        };
        let Some(god) = gear.blessing else {
            return;
        };
        match god {
            God::Brigid => {
                let heal = gear.blessing_kill_heal();
                let max_hp = self.max_hp();
                if heal > 0 && self.hit_points > 0 && self.hit_points < max_hp {
                    let before = self.hit_points;
                    self.hit_points = (self.hit_points + heal).min(max_hp);
                    let healed = self.hit_points - before;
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

    fn player_fire(&mut self, dx: i32, dy: i32) -> bool {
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
        let total_roll =
            raw_roll + weapon.to_hit_bonus() + weapon.blessing_to_hit() + range_penalty + ranger_bonus;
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
        let mut base_damage = parts.total_for(roll) + weapon_blessing_damage;
        if self.class == CharacterClass::Ranger {
            base_damage += 2;
        }
        if self.class_path == Some(ClassPath::Hunter) {
            base_damage += 2;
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
            self.monsters[monster_index].sleep_turns = 0;
        }
        let dead = self.monsters[monster_index].hp <= 0;
        let mut text = if dead {
            alloc::format!("You slay {} with your {}.", monster_ref, weapon.name())
        } else {
            alloc::format!(
                "Your {} hits {} for {} damage.",
                weapon.name(),
                monster_ref,
                damage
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
        true
    }

    fn handle_monster_death(
        &mut self,
        mx: usize,
        my: usize,
        kind: MonsterKind,
        monster_name: &str,
    ) {
            let gained = (kind.def().xp * (20 + self.intelligence.max(0) / 2)) / 20;
            self.gain_xp(gained);
            if self.class_path == Some(ClassPath::Berserker) && self.hit_points > 0 {
                let before = self.hit_points;
                let heal = 2 + (self.level / 5) as i32;
                self.hit_points = (self.hit_points + heal).min(self.max_hp());
                if self.hit_points > before {
                    self.record_debug(alloc::format!(
                        "Berserker Bloodlust healed {} hit point(s) ({}/{}).",
                        self.hit_points - before,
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
                    bonus: drop.bonus, bonus_known: drop.bonus_known,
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
                    bonus: drop.bonus, bonus_known: drop.bonus_known,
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
            let unique_chance = (1 + self.depth / 4).min(8);
            if self.depth >= 3 && self.rng.next_u32() % 100 < unique_chance {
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
                        bonus: unique.bonus, bonus_known: monster_drop_is_identified(unique.kind),
                        unique: unique.unique,
                        myth_id: 0,
                        blessing: None,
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
                        bonus: myth.bonus, bonus_known: monster_drop_is_identified(myth.kind),
                        unique: 0,
                        myth_id: myth.myth_id,
                        blessing: None,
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
                    blessing: None,
                });
                self.set_message(&alloc::format!("It drops {}.", label));
                self.record_debug(alloc::format!(
                    "{} dropped {}.",
                    capitalize(monster_name),
                    label
                ));
            }
            if let Some(food) = kind.edible_meat() {
                if self.rng.next_u32() % 100 < 25 {
                    let label = alloc::format!("{} {}", food.article(), food.name());
                    self.items.push(Item {
                        blessing: None,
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
                    blessing: None,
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

    fn monster_turn(&mut self, index: usize) {
        if index >= self.monsters.len() || !self.monsters[index].is_alive() {
            return;
        }
        if self.monsters[index].friendly {
            self.friendly_monster_turn(index);
            return;
        }
        if self.monsters[index].sleep_turns > 0 {
            self.monsters[index].sleep_turns -= 1;
            return;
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
                if kind == MonsterKind::Bat && !self.diseased && self.rng.next_u32() % 100 < 40 {
                    self.diseased = true;
                    self.hit_points = self.hit_points.min(self.max_hp());
                    msg.push_str(" You feel diseased.");
                    self.record_debug(alloc::string::String::from(
                        "Player contracted a disease (-2 CON while diseased).",
                    ));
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
            // raised by a Necromancer.
            let ally = if self.class_path == Some(ClassPath::Beastmaster) {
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

    fn jewelry_hunger_percent(&self) -> u32 {
        self.equipment
            .iter()
            .flatten()
            .map(|gear| gear.hunger_increase_percent())
            .sum()
    }

    fn tick_hunger(&mut self) {
        let before = self.hunger_stage();
        let bonus = self.jewelry_hunger_percent() as u128;
        let scaled = HUNGER_PER_TURN.max(0) as u128 * (100 + bonus);
        let turn = self.turn.max(1) as u128;
        let previous = (turn - 1) * scaled / 100;
        let current = turn * scaled / 100;
        let hunger = (current - previous) as i32;
        self.satiety = self.satiety.saturating_sub(hunger);
        let after = self.hunger_stage();
        if after != before {
            match after {
                HungerStage::Hungry => self.set_message("You are getting hungry."),
                HungerStage::VeryHungry => self.set_message("You are very hungry!"),
                HungerStage::Starving => self.set_message("You are starving!"),
                HungerStage::WellFed | HungerStage::Normal => {}
            }
        }
        if self.satiety <= 0 && self.turn % 2 == 0 {
            self.apply_damage(1);
            self.record_debug(alloc::format!(
                "Starvation dealt 1 damage. Player has {}/{} hit points; satiety {}.",
                self.hit_points,
                self.max_hp(),
                self.satiety
            ));
            if self.is_dead() {
                self.set_message("You starve to death.");
            } else if !self.autorunning {
                self.set_message("Hunger gnaws at you.");
            }
        }
    }

    fn end_turn(&mut self) {
        self.turn += 1;
        if self.pray_cooldown > 0 {
            self.pray_cooldown -= 1;
        }
        let threshold = self.effective_speed() as u16;
        for index in 0..self.monsters.len() {
            if !self.monsters[index].is_alive() {
                continue;
            }
            let monster_speed = self.monsters[index].kind.speed() as u16;
            self.monsters[index].energy = self.monsters[index].energy.saturating_add(monster_speed);
            while self.monsters[index].is_alive()
                && self.monsters[index].energy >= threshold
                && !self.is_dead()
            {
                self.monsters[index].energy -= threshold;
                self.monster_turn(index);
            }
            let (period, alive, hp, max_hp, name) = {
                let monster = &self.monsters[index];
                (
                    monster.kind.regeneration_period(),
                    monster.is_alive(),
                    monster.hp,
                    monster.max_hp,
                    monster.name(),
                )
            };
            if period > 0
                && alive
                && hp < max_hp
                && self.turn % period as u64 == 0
            {
                self.monsters[index].hp = hp + 1;
                self.record_debug(alloc::format!(
                    "{} regenerated 1 hit point ({} / {}).",
                    capitalize(name),
                    hp + 1,
                    max_hp
                ));
            }
            if self.is_dead() {
                self.set_message("You die in the dungeon.");
                break;
            }
        }
        let mut poison_ticked = false;
        if !self.is_dead() && self.poisoned_turns > 0 {
            poison_ticked = true;
            let (poison_damage, poison_soak, _) =
                self.mitigate_incoming(1, DamageType::Poison);
            self.apply_damage(poison_damage);
            self.poisoned_turns -= 1;
            self.record_debug(alloc::format!(
                "Poison dealt {} damage (soak {}). Player has {}/{} hit points; {} poison turn(s) left.",
                poison_damage,
                poison_soak,
                self.hit_points,
                self.max_hp(),
                self.poisoned_turns
            ));
            if self.poisoned_turns == 0 {
                self.set_message("The poison wears off.");
            }
            if self.is_dead() {
                self.set_message("You die in the dungeon.");
            }
        }
        let _ = poison_ticked;
        if !self.is_dead() {
            self.tick_hunger();
        }
        if !self.is_dead() && self.hit_points > 0 && self.hit_points < self.max_hp() {
            let period = self.regeneration_period();
            if period > 0 && self.turn % period as u64 == 0 {
                self.hit_points += 1;
                self.record_debug(alloc::format!(
                    "Natural regeneration (CON {}, every {} turns) restored 1 hit point ({}/{}).",
                    self.constitution,
                    period,
                    self.hit_points,
                    self.max_hp()
                ));
            }
        }
        if !self.is_dead() && self.mana < self.max_mana() {
            let period = self.mana_regeneration_period();
            if period > 0 && self.turn % period as u64 == 0 {
                self.mana += 1;
                self.record_debug(alloc::format!(
                    "Mana regeneration ({} {}, every {} turns) restored 1 mana ({}/{}).",
                    if self.class == CharacterClass::Wizard { "INT" } else { "WIS" },
                    if self.class == CharacterClass::Wizard {
                        self.intelligence
                    } else {
                        self.wisdom
                    },
                    period,
                    self.mana,
                    self.max_mana()
                ));
            }
        }
        if !self.is_dead() {
            self.tick_path_end_of_turn();
            self.tick_timed_buffs();
            self.tick_ring_search();
        }
    }

    fn tick_path_end_of_turn(&mut self) {
        if self.class_path != Some(ClassPath::Crusader) || self.path_buff_turns == 0 {
            return;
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
                    && (monster.x as i32 - px).abs().max((monster.y as i32 - py).abs()) <= 1
            })
            .map(|(index, _)| index)
            .collect();
        if targets.is_empty() {
            return;
        }
        let mut deaths: Vec<(usize, usize, MonsterKind, &'static str)> = Vec::new();
        let mut total_hits = 0usize;
        for monster_index in targets {
            let kind = self.monsters[monster_index].kind;
            let name = self.monsters[monster_index].name();
            let mx = self.monsters[monster_index].x;
            let my = self.monsters[monster_index].y;
            let (damage, multiplier, dead) =
                self.apply_typed_spell_damage(monster_index, DamageType::Holy, 2);
            total_hits += 1;
            self.record_debug(alloc::format!(
                "Consecrate dealt {} holy damage (x{}) to {} (hp {}).",
                damage,
                multiplier,
                name,
                self.monsters[monster_index].hp.max(0)
            ));
            if dead {
                deaths.push((mx, my, kind, name));
            }
        }
        if total_hits > 0 {
            self.set_message("Your consecrated ground sears nearby enemies.");
        }
        for (mx, my, kind, name) in deaths {
            self.handle_monster_death(mx, my, kind, name);
        }
    }

    fn tick_timed_buffs(&mut self) {
        if self.shield_turns > 0 {
            self.shield_turns -= 1;
            if self.shield_turns == 0 {
                self.record_debug(alloc::string::String::from("Shield expired."));
            }
        }
        if self.divine_ward_turns > 0 {
            self.divine_ward_turns -= 1;
            if self.divine_ward_turns == 0 {
                self.record_debug(alloc::string::String::from("Divine Ward expired."));
            }
        }
        if self.bless_turns > 0 {
            self.bless_turns -= 1;
            if self.bless_turns == 0 {
                self.record_debug(alloc::string::String::from("Bless expired."));
            }
        }
        if self.light_spell_turns > 0 {
            self.light_spell_turns -= 1;
            if self.light_spell_turns == 0 {
                self.record_debug(alloc::string::String::from("Light spell expired."));
            }
        }
        if self.path_buff_turns > 0 {
            self.path_buff_turns -= 1;
            if self.path_buff_turns == 0 {
                self.record_debug(alloc::string::String::from("Path effect expired."));
            }
        }
        if self.path_cooldown > 0 {
            self.path_cooldown -= 1;
        }
    }

    fn find_monster_at(&self, x: usize, y: usize) -> Option<usize> {
        self.monsters
            .iter()
            .position(|m| m.x == x && m.y == y && m.is_alive())
    }

    fn on_options_key<C: Console + ?Sized>(&mut self, key: GameKey, ctx: &mut BTerm<'_, C>) -> TickResult {
        match key {
            GameKey::Quit => {
                ctx.print("\nLeaving dungeon...\n");
                TickResult::Quit
            }
            GameKey::Options => {
                self.options.menu_open = false;
                TickResult::Continue
            }
            GameKey::Char(ch) => {
                let mut changed = true;
                match ch {
                    b'f' | b'F' => {
                        self.options.font = self.options.font.next();
                        self.font_dirty = true;
                    }
                    b'g' | b'G' => {
                        self.options.graphical_tiles = !self.options.graphical_tiles;
                    }
                    b'c' | b'C' => {
                        self.options.color = !self.options.color;
                    }
                    b'k' | b'K' => {
                        self.options.keymap = self.options.keymap.next();
                        self.keymap_dirty = true;
                    }
                    b'a' | b'A' => {
                        self.pickup_edit = Some(self.options.autopickup.chars().to_vec());
                        self.replace_message("Auto-pickup: All, off, or symbols; Enter to set");
                        changed = false;
                    }
                    _ => changed = false,
                }
                if changed {
                    let bytes = crate::save::encode_options(&self.options);
                    let _ = ctx.console_mut().save_options(&bytes);
                }
                TickResult::Continue
            }
            _ => TickResult::Continue,
        }
    }
}

impl GameState for DungeonState {
    fn tick<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) -> TickResult {
        self.apply_options(ctx);

        if self.choosing_class {
            self.render_class_select(ctx);
            if let Some(key) = ctx.poll_key() {
                let class = match key {
                    GameKey::Char(b'w') | GameKey::Char(b'W') => Some(CharacterClass::Warrior),
                    GameKey::Char(b'r') | GameKey::Char(b'R') => Some(CharacterClass::Rogue),
                    GameKey::Char(b'p') | GameKey::Char(b'P') => Some(CharacterClass::Paladin),
                    GameKey::Char(b'c') | GameKey::Char(b'C') => Some(CharacterClass::Cleric),
                    GameKey::Char(b'z') | GameKey::Char(b'Z') => Some(CharacterClass::Wizard),
                    GameKey::Char(b'a') | GameKey::Char(b'A') => Some(CharacterClass::Ranger),
                    GameKey::Char(b'm') | GameKey::Char(b'M') => Some(CharacterClass::Bard),
                    GameKey::Char(b'd') | GameKey::Char(b'D') => Some(CharacterClass::Druid),
                    _ => None,
                };
                if let Some(class) = class {
                    self.select_class(class);
                    self.render_current(ctx);
                }
            }
            return TickResult::Continue;
        }

        if self.choosing_path {
            self.render_path_select(ctx);
            if let Some(key) = ctx.poll_key() {
                let paths = ClassPath::for_class(self.class);
                match key {
                    GameKey::Char(b'f') | GameKey::Char(b'F') => {
                        self.select_path(paths[0]);
                        self.render_current(ctx);
                    }
                    GameKey::Char(b'g') | GameKey::Char(b'G') => {
                        self.select_path(paths[1]);
                        self.render_current(ctx);
                    }
                    _ => {}
                }
            }
            return TickResult::Continue;
        }

        if self.is_dead() {
            self.render_dead(ctx);
            return match ctx.poll_key() {
                Some(GameKey::Char(b' ')) => TickResult::Quit,
                _ => TickResult::Continue,
            };
        }

        let key = ctx.poll_key();

        // A full message page waits for acknowledgement before another
        // command can be issued, just like Hack/NetHack's --more-- prompt.
        if self.has_more_messages() {
            if key.is_some() {
                self.acknowledge_messages();
            }
            self.render_current(ctx);
            return TickResult::Continue;
        }

        // Consume and apply input before drawing. The console flushes its
        // framebuffer when the engine goes idle, so drawing before handling
        // the key would leave the result invisible until the next wake-up.
        if let Some(key) = key {
            if matches!(key, GameKey::Char(0x1b)) {
                let cancelling_prompt = self.item_prompt.is_some();
                let cancelling_fire = self.fire_mode;
                self.options.menu_open = false;
                self.options.inventory_open = false;
                self.options.help_open = false;
                self.options.debug_open = false;
                self.item_prompt = None;
                self.pending_path_spell = 0;
                self.pickup_list = false;
                self.monster_list = false;
                self.pickup_edit = None;
                self.command_buf.clear();
                self.confirm_quit = false;
                self.look_cursor = None;
                self.fire_mode = false;
                if cancelling_prompt {
                    self.replace_message("Cancelled.");
                } else if cancelling_fire {
                    self.replace_message("Firing cancelled.");
                }
            } else if self.look_cursor.is_some() {
                self.handle_look_cursor(key);
            } else if self.fire_mode {
                self.fire_mode = false;
                match key {
                    GameKey::Move { dx, dy } | GameKey::Run { dx, dy }
                        if dx != 0 || dy != 0 =>
                    {
                        self.begin_action();
                        if self.player_fire(dx, dy) {
                            self.end_turn();
                        }
                        self.finish_action();
                    }
                    _ => self.replace_message("Firing cancelled."),
                }
            } else if matches!(key, GameKey::Char(b'D'))
                && self.command_buf.is_empty()
                && self.pickup_edit.is_none()
                && self.item_prompt.is_none()
            {
                self.options.debug_open = !self.options.debug_open;
                if self.options.debug_open {
                    self.options.inventory_open = false;
                    self.options.menu_open = false;
                    self.options.help_open = false;
                }
            } else if self.options.debug_open {
                // The full-screen debug view is modal; D or Esc closes it.
            } else if self.pickup_edit.is_some() {
                self.handle_pickup_edit(key, ctx);
            } else if self.confirm_quit {
                match Self::command_char(key) {
                    Some(b'y') | Some(b'Y') => return TickResult::Quit,
                    _ => {
                        self.confirm_quit = false;
                        self.replace_message("Quit cancelled.");
                    }
                }
            } else if matches!(key, GameKey::Char(b'#')) && self.command_buf.is_empty() {
                self.close_overlays_for_extended_command();
                self.handle_command_key(key);
            } else if self.item_prompt.is_some() {
                self.handle_item_prompt(key);
            } else if !self.command_buf.is_empty() || matches!(key, GameKey::Char(b'#')) {
                self.close_overlays_for_extended_command();
                self.handle_command_key(key);
            } else if matches!(key, GameKey::Quit) {
                self.confirm_quit = true;
                self.replace_message("Really quit? [yn]");
            } else if self.options.menu_open {
                if matches!(self.on_options_key(key, ctx), TickResult::Quit) {
                    return TickResult::Quit;
                }
            } else if matches!(key, GameKey::Char(b'i')) {
                // Opening/closing UI overlays must not disturb the visible
                // message page or reset its pagination.
                self.options.inventory_open = !self.options.inventory_open;
                if self.options.inventory_open {
                    self.options.help_open = false;
                } else {
                    self.item_prompt = None;
                }
            } else if matches!(key, GameKey::Char(b'?')) {
                self.options.help_open = !self.options.help_open;
                self.options.inventory_open = false;
                if self.options.help_open {
                    self.options.menu_open = false;
                    self.item_prompt = None;
                }
            } else if matches!(key, GameKey::Options) {
                self.options.menu_open = true;
                self.options.inventory_open = false;
                self.options.help_open = false;
            } else {
                self.begin_action();
                if !matches!(
                    key,
                    GameKey::Char(b'i') | GameKey::Char(b'e') | GameKey::Char(b'T')
                ) {
                    self.options.inventory_open = false;
                }
                let mut reloaded = false;
                match key {
                    GameKey::Quit => {
                        self.confirm_quit = true;
                        self.replace_message("Really quit? [yn]");
                    }
                    GameKey::Move { dx, dy } => {
                        self.player_move(dx, dy);
                    }
                    GameKey::Run { dx, dy } => {
                        self.autorun(dx, dy);
                    }
                    GameKey::Char(b',') => {
                        if self.start_pickup() {
                            self.end_turn();
                        }
                    }
                    GameKey::Char(b':') => {
                        self.describe_current_space();
                    }
                    GameKey::Char(b'/') => {
                        self.start_look_mode();
                    }
                    GameKey::Char(b'e') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Eat);
                        self.replace_message("Eat which food? [a-z]");
                    }
                    GameKey::Char(b'w') | GameKey::Char(b'W') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Equip);
                        self.replace_message("Equip which carried item? [a-z]");
                    }
                    GameKey::Char(b'f') => {
                        if self.equipped_ranged_weapon().is_some() {
                            self.fire_mode = true;
                            self.replace_message("Fire which direction? [move key, Esc cancels]");
                        } else {
                            self.set_message("You have no ranged weapon ready.");
                        }
                    }
                    GameKey::Char(b'T') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Unequip);
                        self.replace_message("Unequip which equipped item? [a-z]");
                    }
                    GameKey::Char(b'q') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Quaff);
                        self.replace_message("Quaff which potion? [a-z]");
                    }
                    GameKey::Char(b'r') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::ReadScroll);
                        self.replace_message("Read which scroll? [a-z]");
                    }
                    GameKey::Char(b'c') => {
                        if matches!(
                            self.class,
                            CharacterClass::Wizard
                                | CharacterClass::Paladin
                                | CharacterClass::Cleric
                                | CharacterClass::Bard
                                | CharacterClass::Druid
                        ) || self.class_path.is_some()
                        {
                            self.item_prompt = Some(ItemPrompt::CastSpell);
                            let prompt = self.cast_prompt_text();
                            self.replace_message(&prompt);
                        } else {
                            self.set_message("You have no magical training.");
                        }
                    }
                    GameKey::Char(b'd') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Drop);
                        self.replace_message("Drop which carried item? [a-z]");
                    }
                    GameKey::Char(b'.') => {
                        self.set_message("You wait.");
                        self.record_debug(alloc::string::String::from("Player waited one turn."));
                        self.end_turn();
                    }
                    GameKey::Char(b's') => {
                        self.search();
                        self.end_turn();
                    }
                    GameKey::Char(b'>') => {
                        self.try_descend();
                    }
                    GameKey::Char(b'S') => {
                        let bytes = crate::save::encode(self);
                        if ctx.console_mut().save_slot(&bytes) {
                            self.set_message("Game saved.");
                        } else {
                            self.set_message("No writable save storage found.");
                        }
                    }
                    GameKey::Char(b'L') => {
                        if let Some(bytes) = ctx.console_mut().load_slot() {
                            match crate::save::decode(&bytes) {
                                Some(loaded) => {
                                    let options = self.options;
                                    let font_dirty = self.font_dirty;
                                    *self = loaded;
                                    self.options = options;
                                    self.font_dirty = font_dirty;
                                    self.set_message("Game loaded.");
                                    reloaded = true;
                                }
                                None if crate::save::is_other_version(&bytes) => self.set_message(
                                    "That save is from another version of the game and cannot be loaded.",
                                ),
                                None => self.set_message("Save data is corrupt."),
                            }
                        } else {
                            self.set_message("No save data found.");
                        }
                    }
                    GameKey::Options | GameKey::Char(_) | GameKey::Unknown => {}
                }
                if !reloaded {
                    self.finish_action();
                }
            }
            // A menu key may have changed the font or tile style.
            self.apply_options(ctx);
        }

        self.render_current(ctx);
        TickResult::Continue
    }

    fn next_deadline(&self, _now_ms: u64) -> Option<u64> {
        None
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DisplayOptions {
    pub(crate) font: FontChoice,
    pub(crate) graphical_tiles: bool,
    pub(crate) color: bool,
    pub(crate) menu_open: bool,
    pub(crate) inventory_open: bool,
    pub(crate) keymap: Keymap,
    pub(crate) autopickup: AutoPickup,
    pub(crate) help_open: bool,
    pub(crate) debug_open: bool,
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            font: FontChoice::Regular8x8,
            graphical_tiles: true,
            color: true,
            menu_open: false,
            inventory_open: false,
            keymap: Keymap::No,
            autopickup: AutoPickup::Off,
            help_open: false,
            debug_open: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FontChoice {
    Regular8x8,
    Bold8x8,
    Regular9x14,
}

impl FontChoice {
    fn next(self) -> Self {
        match self {
            FontChoice::Regular8x8 => FontChoice::Bold8x8,
            FontChoice::Bold8x8 => FontChoice::Regular9x14,
            FontChoice::Regular9x14 => FontChoice::Regular8x8,
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            FontChoice::Regular8x8 => "8x8",
            FontChoice::Bold8x8 => "8x8 bold",
            FontChoice::Regular9x14 => "9x14",
        }
    }

    fn kernel_index(self) -> u8 {
        match self {
            FontChoice::Regular8x8 => 0,
            FontChoice::Bold8x8 => 1,
            FontChoice::Regular9x14 => 2,
        }
    }
}

impl FontChoice {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Regular8x8),
            1 => Some(Self::Bold8x8),
            2 => Some(Self::Regular9x14),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Keymap {
    No,
    En,
}

impl Keymap {
    fn next(self) -> Self {
        match self {
            Keymap::No => Keymap::En,
            Keymap::En => Keymap::No,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Keymap::No => "no",
            Keymap::En => "en",
        }
    }

    fn kernel_index(self) -> u8 {
        match self {
            Keymap::No => 0,
            Keymap::En => 1,
        }
    }

    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::No),
            1 => Some(Self::En),
            _ => None,
        }
    }
}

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

    fn short_label(self) -> &'static str {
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

    fn description(self) -> &'static str {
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

pub(crate) const AUTOPICKUP_MAX: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AutoPickup {
    Off,
    All,
    Chars { chars: [u8; AUTOPICKUP_MAX], len: u8 },
}

impl AutoPickup {
    pub(crate) fn from_text(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return AutoPickup::Off;
        }
        if bytes.eq_ignore_ascii_case(b"all") {
            return AutoPickup::All;
        }
        let mut chars = [0u8; AUTOPICKUP_MAX];
        let mut len = 0usize;
        for &byte in bytes {
            if byte.is_ascii_graphic() && !chars[..len].contains(&byte) && len < AUTOPICKUP_MAX {
                chars[len] = byte;
                len += 1;
            }
        }
        if len == 0 {
            AutoPickup::Off
        } else {
            AutoPickup::Chars { chars, len: len as u8 }
        }
    }

    pub(crate) fn from_parts(mode: u8, bytes: &[u8]) -> Option<Self> {
        match mode {
            0 => Some(AutoPickup::Off),
            1 => Some(AutoPickup::All),
            2 => {
                if bytes.is_empty() || bytes.len() > AUTOPICKUP_MAX {
                    return None;
                }
                let mut chars = [0u8; AUTOPICKUP_MAX];
                chars[..bytes.len()].copy_from_slice(bytes);
                Some(AutoPickup::Chars { chars, len: bytes.len() as u8 })
            }
            _ => None,
        }
    }

    pub(crate) fn mode(self) -> u8 {
        match self {
            AutoPickup::Off => 0,
            AutoPickup::All => 1,
            AutoPickup::Chars { .. } => 2,
        }
    }

    pub(crate) fn chars(&self) -> &[u8] {
        match self {
            AutoPickup::Chars { chars, len } => &chars[..*len as usize],
            _ => &[],
        }
    }

    fn matches(self, glyph: u8) -> bool {
        match self {
            AutoPickup::Off => false,
            AutoPickup::All => true,
            AutoPickup::Chars { chars, len } => chars[..len as usize].contains(&glyph),
        }
    }

    fn display(self) -> alloc::string::String {
        match self {
            AutoPickup::Off => alloc::string::String::from("off"),
            AutoPickup::All => alloc::string::String::from("All"),
            AutoPickup::Chars { .. } => {
                alloc::string::String::from_utf8_lossy(self.chars()).into_owned()
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RoomTheme {
    Ordinary,
    MedusaGallery,
    MinotaurMaze,
    LichCrypt,
    SpiderNest,
    GoblinBurrow,
    DragonRoost,
    WraithCrypt,
    SpiderQueenLair,
    OgrePit,
    FallenChapel,
    InfernalForge,
    FrostCavern,
    ManticoreAerie,
    SphinxSanctum,
    DeathlessTomb,
}

const HIGH_LEVEL_ROOM_THEMES: [RoomTheme; 10] = [
    RoomTheme::DragonRoost,
    RoomTheme::WraithCrypt,
    RoomTheme::SpiderQueenLair,
    RoomTheme::OgrePit,
    RoomTheme::FallenChapel,
    RoomTheme::InfernalForge,
    RoomTheme::FrostCavern,
    RoomTheme::ManticoreAerie,
    RoomTheme::SphinxSanctum,
    RoomTheme::DeathlessTomb,
];

fn room_theme_min_depth(theme: RoomTheme) -> Option<u32> {
    match theme {
        RoomTheme::DragonRoost
        | RoomTheme::WraithCrypt
        | RoomTheme::SpiderQueenLair
        | RoomTheme::OgrePit => Some(8),
        RoomTheme::FallenChapel
        | RoomTheme::InfernalForge
        | RoomTheme::FrostCavern => Some(9),
        RoomTheme::ManticoreAerie
        | RoomTheme::SphinxSanctum
        | RoomTheme::DeathlessTomb => Some(10),
        _ => None,
    }
}

fn room_theme_named_monster_id(theme: RoomTheme) -> Option<u8> {
    match theme {
        RoomTheme::DragonRoost => Some(5),
        RoomTheme::WraithCrypt => Some(6),
        RoomTheme::SpiderQueenLair => Some(7),
        RoomTheme::OgrePit => Some(8),
        RoomTheme::FallenChapel => Some(9),
        RoomTheme::InfernalForge => Some(10),
        RoomTheme::FrostCavern => Some(11),
        RoomTheme::ManticoreAerie => Some(12),
        RoomTheme::SphinxSanctum => Some(13),
        RoomTheme::DeathlessTomb => Some(14),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LevelKind {
    Normal,
    GoblinCamp,
    SpiderHollow,
}

#[derive(Clone, Copy)]
struct Room {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    theme: RoomTheme,
    lit: bool,
}

#[derive(Clone, Copy)]
struct DoorEndpoint {
    wall_x: i32,
    wall_y: i32,
    out_dx: i32,
    out_dy: i32,
}

impl Room {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x1: x,
            y1: y,
            x2: x + w,
            y2: y + h,
            theme: RoomTheme::Ordinary,
            lit: false,
        }
    }

    fn center(&self) -> (i32, i32) {
        ((self.x1 + self.x2) / 2, (self.y1 + self.y2) / 2)
    }

    fn intersects_with_gap(&self, other: &Room, gap: i32) -> bool {
        self.x1 <= (other.x2 + gap)
            && self.x2 >= (other.x1 - gap)
            && self.y1 <= (other.y2 + gap)
            && self.y2 >= (other.y1 - gap)
    }

    fn random_door_towards<R: RngCore>(&self, target: &Room, rng: &mut R) -> DoorEndpoint {
        let (sx, sy) = self.center();
        let (tx, ty) = target.center();
        let dx = tx - sx;
        let dy = ty - sy;

        if dx.abs() >= dy.abs() {
            let y = rand_range_i32(rng, self.y1 + 1, self.y2);
            if dx >= 0 {
                DoorEndpoint {
                    wall_x: self.x2,
                    wall_y: y,
                    out_dx: 1,
                    out_dy: 0,
                }
            } else {
                DoorEndpoint {
                    wall_x: self.x1,
                    wall_y: y,
                    out_dx: -1,
                    out_dy: 0,
                }
            }
        } else {
            let x = rand_range_i32(rng, self.x1 + 1, self.x2);
            if dy >= 0 {
                DoorEndpoint {
                    wall_x: x,
                    wall_y: self.y2,
                    out_dx: 0,
                    out_dy: 1,
                }
            } else {
                DoorEndpoint {
                    wall_x: x,
                    wall_y: self.y1,
                    out_dx: 0,
                    out_dy: -1,
                }
            }
        }
    }
}

/// Layouts to try before accepting an unfinishable one. Fewer than one layout
/// in a thousand is rejected, so this bound is never reached in practice.
const MAX_LEVEL_ATTEMPTS: u64 = 32;

/// The run seed is advanced before every descent, so the seed that generates
/// floor `depth` depends on all preceding floors.
fn level_seed_at_depth(mut seed: u64, depth: u32) -> u64 {
    for next_depth in 2..=depth {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(next_depth as u64);
    }
    seed
}

fn level_kind_at_depth(seed: u64, depth: u32) -> LevelKind {
    level_kind_for(level_seed_at_depth(seed, depth), depth)
}

fn level_kind_for(seed: u64, depth: u32) -> LevelKind {
    let mut rng = GameRng::new(seed ^ ((depth as u64) << 32));
    let special_roll = rng.next_u32() % 100;
    if depth >= 2 && depth <= 8 && special_roll < 18 {
        LevelKind::GoblinCamp
    } else if depth >= 3 && depth <= 7 && special_roll < 30 {
        LevelKind::SpiderHollow
    } else {
        LevelKind::Normal
    }
}

/// Generate a level whose stairs can be reached from the first room. Layouts
/// that fail the check are replaced by another one derived from the same seed,
/// so the result is still fully determined by `seed` and `depth`.
fn generate_level(
    seed: u64,
    depth: u32,
) -> (Vec<u8>, Vec<Room>, (usize, usize), LevelKind, Vec<bool>) {
    let mut level = generate_level_layout(seed, depth);
    for attempt in 1..MAX_LEVEL_ATTEMPTS {
        if stairs_reachable(&level.0, &level.1) {
            break;
        }
        let retry_seed = seed ^ attempt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        level = generate_level_layout(retry_seed, depth);
    }
    level
}

/// Whether the player can walk from the first room to the stairs, opening
/// doors and finding hidden ones along the way.
fn stairs_reachable(tiles: &[u8], rooms: &[Room]) -> bool {
    let Some((x, y)) = rooms.first().map(Room::center) else {
        return false;
    };
    let mut visited = vec![false; W * H];
    let start = y as usize * W + x as usize;
    visited[start] = true;
    let mut stack = vec![start];
    while let Some(index) = stack.pop() {
        if tiles[index] == TILE_STAIRS {
            return true;
        }
        let (x, y) = (index % W, index / W);
        for ny in y.saturating_sub(1)..=(y + 1).min(H - 1) {
            for nx in x.saturating_sub(1)..=(x + 1).min(W - 1) {
                let next = ny * W + nx;
                let passable = is_walkable_tile(tiles[next])
                    || matches!(tiles[next], TILE_DOOR | TILE_HIDDEN_DOOR);
                if passable && !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }
    }
    false
}

fn generate_level_layout(
    seed: u64,
    depth: u32,
) -> (Vec<u8>, Vec<Room>, (usize, usize), LevelKind, Vec<bool>) {
    let mut tiles = vec![TILE_ROCK; W * H];
    let mut rng = GameRng::new(seed ^ ((depth as u64) << 32));
    let _ = rng.next_u32();
    let level_kind = level_kind_for(seed, depth);
    let rooms = match level_kind {
        LevelKind::Normal => generate_nethackish_rooms(&mut tiles, depth, &mut rng),
        LevelKind::GoblinCamp => generate_goblin_camp(&mut tiles, &mut rng),
        LevelKind::SpiderHollow => generate_spider_hollow(&mut tiles, &mut rng),
    };
    add_walls_around_open_tiles(&mut tiles);
    let (sx, sy) = stairs_location(&rooms, &tiles);
    if rooms.len() > 1 {
        tiles[sy * W + sx] = TILE_STAIRS;
    }
    let lit = build_lit_map(&tiles, &rooms);
    (tiles, rooms, (sx, sy), level_kind, lit)
}

fn build_lit_map(tiles: &[u8], rooms: &[Room]) -> Vec<bool> {
    let mut lit = vec![false; W * H];
    for room in rooms {
        if !room.lit || room.x2 <= room.x1 + 1 || room.y2 <= room.y1 + 1 {
            continue;
        }
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                let index = (y as usize) * W + x as usize;
                if !matches!(tiles[index], TILE_WALL | TILE_ROCK) {
                    lit[index] = true;
                }
            }
        }
    }
    lit
}

fn stairs_location(rooms: &[Room], tiles: &[u8]) -> (usize, usize) {
    let preferred = rooms.last().map(Room::center).unwrap_or((2, 2));
    let px = preferred.0.clamp(1, W as i32 - 2) as usize;
    let py = preferred.1.clamp(1, H as i32 - 2) as usize;
    if rooms.is_empty() || is_room_floor(tiles[py * W + px]) {
        return (px, py);
    }
    if let Some(room) = rooms.last() {
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                if is_room_floor(tiles[(y as usize) * W + x as usize]) {
                    return (x as usize, y as usize);
                }
            }
        }
    }
    (px, py)
}

fn carve_ellipse(
    tiles: &mut [u8],
    bounds: &Room,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
) {
    if rx <= 0 || ry <= 0 {
        return;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    for y in (bounds.y1 + 1)..bounds.y2 {
        for x in (bounds.x1 + 1)..bounds.x2 {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                tiles[(y as usize) * W + x as usize] = TILE_ROOM;
            }
        }
    }
}

fn carve_circle(tiles: &mut [u8], bounds: &Room, cx: i32, cy: i32, radius: i32) {
    if radius <= 0 {
        return;
    }
    let r2 = radius * radius;
    for y in (bounds.y1 + 1)..bounds.y2 {
        for x in (bounds.x1 + 1)..bounds.x2 {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r2 {
                tiles[(y as usize) * W + x as usize] = TILE_ROOM;
            }
        }
    }
}

fn generate_cavern_base<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let mut entrance = Room::new(4, 11, 10, 8);
    let mut camp = Room::new(18, 4, 38, 23);
    entrance.lit = true;
    camp.lit = false;
    carve_room(tiles, &entrance);

    // Carve a large irregular cavern rather than a rectangular room.
    carve_ellipse(tiles, &camp, 37, 15, 14, 8);
    carve_circle(tiles, &camp, 29, 11, 4);
    carve_circle(tiles, &camp, 45, 11, 5);
    carve_circle(tiles, &camp, 31, 20, 4);
    carve_circle(tiles, &camp, 45, 20, 4);

    // A few natural stone pillars break up the cavern floor.
    for &(px, py) in &[(30, 14), (44, 14), (36, 21), (41, 8)] {
        let index = (py as usize) * W + px as usize;
        if tiles[index] == TILE_ROOM {
            tiles[index] = TILE_ROCK;
        }
    }

    // Connect the entrance chamber to the cavern with a doorway and tunnel.
    set_door_tile(tiles, 14, 15, rng);
    carve_h_tunnel(tiles, 15, 23, 15);
    vec![entrance, camp]
}

fn generate_goblin_camp<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let rooms = generate_cavern_base(tiles, rng);
    let camp = rooms[1];
    for &(fx, fy) in &[(30, 11), (44, 19), (36, 22)] {
        let index = (fy as usize) * W + fx as usize;
        if tiles[index] == TILE_ROOM {
            tiles[index] = TILE_CAMPFIRE;
        }
    }
    for y in (camp.y1 + 1)..camp.y2 {
        for x in (camp.x1 + 1)..camp.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 22 {
                tiles[index] = TILE_BONES;
            }
        }
    }
    rooms
}

fn generate_spider_hollow<R: RngCore>(tiles: &mut [u8], rng: &mut R) -> Vec<Room> {
    let rooms = generate_cavern_base(tiles, rng);
    let camp = rooms[1];
    for y in (camp.y1 + 1)..camp.y2 {
        for x in (camp.x1 + 1)..camp.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM {
                let roll = rng.next_u32() % 100;
                if roll < 14 {
                    tiles[index] = TILE_BONES;
                } else if roll < 68 {
                    tiles[index] = TILE_WEB;
                }
            }
        }
    }
    rooms
}
const MYTHIC_MONSTERS: [(MonsterKind, u32); 16] = [
    (MonsterKind::Sphinx, 4),
    (MonsterKind::Griffin, 4),
    (MonsterKind::Kitsune, 4),
    (MonsterKind::Banshee, 4),
    (MonsterKind::Bunyip, 4),
    (MonsterKind::Rusalka, 4),
    (MonsterKind::Jiangshi, 6),
    (MonsterKind::Rakshasa, 6),
    (MonsterKind::Oni, 6),
    (MonsterKind::Dullahan, 6),
    (MonsterKind::Wendigo, 6),
    (MonsterKind::Draugr, 6),
    (MonsterKind::Manticore, 6),
    (MonsterKind::FeatheredSerpent, 8),
    (MonsterKind::Taniwha, 8),
    (MonsterKind::Ifrit, 8),
];

fn choose_mythic_monster<R: RngCore>(depth: u32, rng: &mut R) -> Option<MonsterKind> {
    let mut candidates = [MonsterKind::Rat; MYTHIC_MONSTERS.len()];
    let mut count = 0usize;
    for &(kind, min_depth) in MYTHIC_MONSTERS.iter() {
        if depth >= min_depth {
            candidates[count] = kind;
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    Some(candidates[(rng.next_u32() as usize) % count])
}

fn choose_monster_kind<R: RngCore>(depth: u32, rng: &mut R) -> MonsterKind {
    if depth >= 4 && rng.next_u32() % 100 < (depth * 4).min(35) {
        if let Some(kind) = choose_mythic_monster(depth, rng) {
            return kind;
        }
    }
    let roll = rng.next_u32() % 100;
    match depth {
        1 => {
            if roll < 48 { MonsterKind::Rat }
            else if roll < 78 { MonsterKind::Goblin }
            else if roll < 90 { MonsterKind::GoblinArcher }
            else if roll < 96 { MonsterKind::Bat }
            else { MonsterKind::Wolf }
        }
        2 => {
            if roll < 18 { MonsterKind::Rat }
            else if roll < 42 { MonsterKind::Goblin }
            else if roll < 58 { MonsterKind::GoblinArcher }
            else if roll < 72 { MonsterKind::Hobgoblin }
            else if roll < 84 { MonsterKind::Orc }
            else if roll < 92 { MonsterKind::Bat }
            else if roll < 97 { MonsterKind::Snake }
            else { MonsterKind::Wolf }
        }
        3 => {
            if roll < 6 { MonsterKind::Rat }
            else if roll < 22 { MonsterKind::Goblin }
            else if roll < 36 { MonsterKind::GoblinArcher }
            else if roll < 51 { MonsterKind::Hobgoblin }
            else if roll < 66 { MonsterKind::Orc }
            else if roll < 76 { MonsterKind::OrcArcher }
            else if roll < 84 { MonsterKind::Bat }
            else if roll < 90 { MonsterKind::Snake }
            else if roll < 95 { MonsterKind::GiantSpider }
            else { MonsterKind::Skeleton }
        }
        4 => {
            if roll < 8 { MonsterKind::Goblin }
            else if roll < 18 { MonsterKind::GoblinArcher }
            else if roll < 30 { MonsterKind::Hobgoblin }
            else if roll < 43 { MonsterKind::Orc }
            else if roll < 54 { MonsterKind::OrcArcher }
            else if roll < 65 { MonsterKind::Bugbear }
            else if roll < 73 { MonsterKind::Snake }
            else if roll < 80 { MonsterKind::Skeleton }
            else if roll < 86 { MonsterKind::Ogre }
            else if roll < 91 { MonsterKind::Wolf }
            else if roll < 95 { MonsterKind::Minotaur }
            else { MonsterKind::Troll }
        }
        5..=6 => {
            if roll < 5 { MonsterKind::Goblin }
            else if roll < 10 { MonsterKind::GoblinArcher }
            else if roll < 16 { MonsterKind::Hobgoblin }
            else if roll < 24 { MonsterKind::Orc }
            else if roll < 31 { MonsterKind::OrcArcher }
            else if roll < 38 { MonsterKind::Bugbear }
            else if roll < 48 { MonsterKind::Ogre }
            else if roll < 57 { MonsterKind::Skeleton }
            else if roll < 65 { MonsterKind::Troll }
            else if roll < 72 { MonsterKind::Wraith }
            else if roll < 78 { MonsterKind::FrostTroll }
            else if roll < 83 { MonsterKind::FireImp }
            else if roll < 89 { MonsterKind::Zealot }
            else if roll < 95 { MonsterKind::Minotaur }
            else { MonsterKind::GiantSpider }
        }
        7..=8 => {
            if roll < 3 { MonsterKind::Goblin }
            else if roll < 6 { MonsterKind::GoblinArcher }
            else if roll < 10 { MonsterKind::Hobgoblin }
            else if roll < 15 { MonsterKind::Orc }
            else if roll < 19 { MonsterKind::OrcArcher }
            else if roll < 24 { MonsterKind::Bugbear }
            else if roll < 32 { MonsterKind::Ogre }
            else if roll < 40 { MonsterKind::Skeleton }
            else if roll < 48 { MonsterKind::Troll }
            else if roll < 57 { MonsterKind::Wraith }
            else if roll < 65 { MonsterKind::FrostTroll }
            else if roll < 70 { MonsterKind::FireImp }
            else if roll < 78 { MonsterKind::Zealot }
            else if roll < 84 { MonsterKind::Minotaur }
            else if roll < 90 { MonsterKind::DragonWhelp }
            else if roll < 95 { MonsterKind::Lich }
            else { MonsterKind::GiantSpider }
        }
        _ => {
            if roll < 1 { MonsterKind::Goblin }
            else if roll < 2 { MonsterKind::GoblinArcher }
            else if roll < 4 { MonsterKind::Hobgoblin }
            else if roll < 7 { MonsterKind::Orc }
            else if roll < 9 { MonsterKind::OrcArcher }
            else if roll < 12 { MonsterKind::Bugbear }
            else if roll < 20 { MonsterKind::Ogre }
            else if roll < 30 { MonsterKind::Skeleton }
            else if roll < 39 { MonsterKind::Troll }
            else if roll < 50 { MonsterKind::Wraith }
            else if roll < 60 { MonsterKind::FrostTroll }
            else if roll < 67 { MonsterKind::FireImp }
            else if roll < 77 { MonsterKind::Zealot }
            else if roll < 84 { MonsterKind::Minotaur }
            else if roll < 91 { MonsterKind::DragonWhelp }
            else if roll < 98 { MonsterKind::Lich }
            else { MonsterKind::GiantSpider }
        }
    }
}

fn room_open_cell(tiles: &[u8], x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && x < W as i32
        && y < H as i32
        && is_room_floor(tiles[(y as usize) * W + x as usize])
}

fn find_monster_spot<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    rng: &mut R,
    monsters: &[Monster],
    avoid: Option<(i32, i32)>,
) -> Option<(usize, usize)> {
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2);
        let y = rand_range_i32(rng, room.y1 + 1, room.y2);
        if !room_open_cell(tiles, x, y) {
            continue;
        }
        let (ux, uy) = (x as usize, y as usize);
        if avoid == Some((x, y)) || monsters.iter().any(|m| m.x == ux && m.y == uy) {
            continue;
        }
        return Some((ux, uy));
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            if !room_open_cell(tiles, x, y)
                || avoid == Some((x, y))
                || monsters.iter().any(|m| m.x == x as usize && m.y == y as usize)
            {
                continue;
            }
            return Some((x as usize, y as usize));
        }
    }
    None
}

fn place_monster_in_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    mut monster: Monster,
) -> bool {
    if let Some((x, y)) = find_monster_spot(tiles, room, rng, monsters, avoid) {
        monster.x = x;
        monster.y = y;
        monsters.push(monster);
        true
    } else {
        false
    }
}

fn spawn_named_monster_in_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    named_mask: &mut u16,
    id: u8,
) -> bool {
    let bit = 1u16 << (id - 1);
    if *named_mask & bit != 0 {
        return false;
    }
    if let Some(def) = named_def(id) {
        let mut monster = Monster::new(def.kind, 0, 0, depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.id;
        if place_monster_in_room(tiles, room, rng, monsters, avoid, monster) {
            *named_mask |= bit;
            return true;
        }
    }
    false
}

fn spawn_themed_room<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
    avoid: Option<(i32, i32)>,
    named_mask: &mut u16,
) -> bool {
    match room.theme {
        RoomTheme::MedusaGallery => {
            if let Some(monster) = legendary_id_by_name("Medusa")
                .and_then(|id| Monster::new_legend(id, 0, 0, depth))
            {
                place_monster_in_room(tiles, room, rng, monsters, avoid, monster);
            }
            false
        }
        RoomTheme::MinotaurMaze => {
            place_monster_in_room(
                tiles,
                room,
                rng,
                monsters,
                avoid,
                Monster::new(MonsterKind::Minotaur, 0, 0, depth),
            );
            false
        }
        RoomTheme::LichCrypt => {
            place_monster_in_room(
                tiles,
                room,
                rng,
                monsters,
                avoid,
                Monster::new(MonsterKind::Lich, 0, 0, depth),
            );
            false
        }
        RoomTheme::SpiderNest => {
            let count = if depth >= 6 { 3 } else { 2 };
            for _ in 0..count {
                place_monster_in_room(
                    tiles,
                    room,
                    rng,
                    monsters,
                    avoid,
                    Monster::new(MonsterKind::GiantSpider, 0, 0, depth),
                );
            }
            false
        }
        RoomTheme::GoblinBurrow => {
            let choices: &[MonsterKind] = if depth >= 4 {
                &[
                    MonsterKind::Goblin,
                    MonsterKind::GoblinArcher,
                    MonsterKind::Hobgoblin,
                    MonsterKind::Orc,
                    MonsterKind::Bugbear,
                ]
            } else {
                &[
                    MonsterKind::Goblin,
                    MonsterKind::Goblin,
                    MonsterKind::GoblinArcher,
                    MonsterKind::Hobgoblin,
                ]
            };
            let count = (3 + depth / 2).min(5) as usize;
            for _ in 0..count {
                let kind = choices[(rng.next_u32() as usize) % choices.len()];
                place_monster_in_room(
                    tiles,
                    room,
                    rng,
                    monsters,
                    avoid,
                    Monster::new(kind, 0, 0, depth),
                );
            }
            false
        }
        RoomTheme::DragonRoost
        | RoomTheme::WraithCrypt
        | RoomTheme::SpiderQueenLair
        | RoomTheme::OgrePit
        | RoomTheme::FallenChapel
        | RoomTheme::InfernalForge
        | RoomTheme::FrostCavern
        | RoomTheme::ManticoreAerie
        | RoomTheme::SphinxSanctum
        | RoomTheme::DeathlessTomb => {
            let spawned_boss = if let Some(id) = room_theme_named_monster_id(room.theme) {
                spawn_named_monster_in_room(
                    tiles, room, depth, rng, monsters, avoid, named_mask, id
                )
            } else {
                false
            };
            if !spawned_boss {
                // The boss has already been defeated this run; keep the theme
                // threatening with a pair of elite guards instead of an empty room.
                if let Some(def) =
                    room_theme_named_monster_id(room.theme).and_then(named_def)
                {
                    for _ in 0..2 {
                        place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            monsters,
                            avoid,
                            Monster::new(def.kind, 0, 0, depth),
                        );
                    }
                }
            }
            spawned_boss
        }
        RoomTheme::Ordinary => false,
    }
}

fn spawn_spider_hollow<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    monsters: &mut Vec<Monster>,
) {
    let Some(hollow) = rooms.last() else { return; };
    let count = (4 + depth).min(12) as usize;
    for _ in 0..count {
        if !place_monster_in_room(
            tiles,
            hollow,
            rng,
            monsters,
            None,
            Monster::new(MonsterKind::GiantSpider, 0, 0, depth),
        ) {
            break;
        }
    }
}

fn spawn_goblin_camp<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    named_mask: &mut u16,
    monsters: &mut Vec<Monster>,
) {
    let Some(camp) = rooms.last() else { return; };
    let choices: &[MonsterKind] = if depth >= 4 {
        &[
            MonsterKind::Goblin,
            MonsterKind::Goblin,
            MonsterKind::GoblinArcher,
            MonsterKind::Hobgoblin,
            MonsterKind::Orc,
            MonsterKind::OrcArcher,
            MonsterKind::Bugbear,
        ]
    } else {
        &[
            MonsterKind::Goblin,
            MonsterKind::Goblin,
            MonsterKind::GoblinArcher,
            MonsterKind::Hobgoblin,
        ]
    };
    let count = (8 + depth * 2).min(18) as usize;
    for _ in 0..count {
        let kind = choices[(rng.next_u32() as usize) % choices.len()];
        if !place_monster_in_room(
            tiles,
            camp,
            rng,
            monsters,
            None,
            Monster::new(kind, 0, 0, depth),
        ) {
            break;
        }
    }
    // Camps at depth 3+ have their bugbear leader if Gorgor is still available.
    if depth >= 3 && (*named_mask & (1 << 1)) == 0 {
        if let Some(def) = named_def(2) {
            let mut leader = Monster::new(def.kind, 0, 0, depth);
            leader.hp += def.hp_bonus;
            leader.max_hp += def.hp_bonus;
            leader.attack += def.attack_bonus;
            leader.name_id = def.id;
            if place_monster_in_room(tiles, camp, rng, monsters, None, leader) {
                *named_mask |= 1 << 1;
            }
        }
    }
}

fn spawn_monsters<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    level_kind: LevelKind,
    depth: u32,
    rng: &mut R,
    named_mask: &mut u16,
) -> Vec<Monster> {
    let mut monsters: Vec<Monster> = Vec::new();
    if level_kind == LevelKind::GoblinCamp {
        spawn_goblin_camp(tiles, rooms, depth, rng, named_mask, &mut monsters);
        return monsters;
    }
    if level_kind == LevelKind::SpiderHollow {
        spawn_spider_hollow(tiles, rooms, depth, rng, &mut monsters);
        return monsters;
    }
    let spawn = rooms.first().map(Room::center).unwrap_or((2, 2));
    let mut named_spawned = false;
    for (room_index, room) in rooms.iter().enumerate() {
        if room_index == 0 {
            continue;
        }
        if room.theme != RoomTheme::Ordinary {
            if spawn_themed_room(
                tiles,
                room,
                depth,
                rng,
                &mut monsters,
                Some(spawn),
                named_mask,
            ) {
                named_spawned = true;
            }
            continue;
        }
        let room_monster_chance = (55 + depth * 3).min(85);
        if rng.next_u32() % 100 >= room_monster_chance {
            continue;
        }
        let kind = choose_monster_kind(depth, rng);
        let mut count = 1usize;
        if kind.is_goblinoid() {
            // Goblinoid warbands grow more common and larger deeper down.
            let group_chance = (35 + depth * 5).min(85);
            if rng.next_u32() % 100 < group_chance {
                let max_extra = (1 + (depth / 2).min(3)) as usize;
                count = 2 + (rng.next_u32() as usize % max_extra);
            }
        } else if kind == MonsterKind::Bat && rng.next_u32() % 100 < 40 {
            count = 2 + (rng.next_u32() as usize % 2);
        }

        for _ in 0..count {
            place_monster_in_room(
                tiles,
                room,
                rng,
                &mut monsters,
                Some(spawn),
                Monster::new(kind, 0, 0, depth),
            );
        }
    }
    if rooms.len() > 1 && depth >= 2 && !named_spawned {
        let named_chance = (25 + depth * 4).min(60);
        if rng.next_u32() % 100 < named_chance {
            let mut candidates = [0u8; NAMED_MONSTERS.len()];
            let mut count = 0usize;
            for def in NAMED_MONSTERS {
                let bit = 1u16 << (def.id - 1);
                if def.min_depth <= depth && *named_mask & bit == 0 {
                    candidates[count] = def.id;
                    count += 1;
                }
            }
            if count > 0 {
                let id = candidates[(rng.next_u32() as usize) % count];
                *named_mask |= 1u16 << (id - 1);
                if let Some(def) = named_def(id) {
                    let room_count = rooms.len() - 1;
                    let start = (rng.next_u32() as usize) % room_count;
                    'place: for offset in 0..room_count {
                        let room = &rooms[1 + (start + offset) % room_count];
                        let mut monster = Monster::new(def.kind, 0, 0, depth);
                        monster.hp += def.hp_bonus;
                        monster.max_hp += def.hp_bonus;
                        monster.attack += def.attack_bonus;
                        monster.name_id = def.id;
                        if place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            &mut monsters,
                            Some(spawn),
                            monster,
                        ) {
                            break 'place;
                        }
                    }
                }
            }
        }
    }
    if rooms.len() > 1 && depth >= 3 {
        let legend_chance = (10 + depth * 3).min(35);
        if rng.next_u32() % 100 < legend_chance {
            let mut candidates: Vec<u16> = Vec::new();
            for (index, def) in LEGENDS.iter().enumerate() {
                if def.min_depth <= depth {
                    let id = index as u16 + 1;
                    if !monsters.iter().any(|m| m.legend_id == id) {
                        candidates.push(id);
                    }
                }
            }
            if !candidates.is_empty() {
                let id = candidates[(rng.next_u32() as usize) % candidates.len()];
                if let Some(monster) = Monster::new_legend(id, 0, 0, depth) {
                    let room_count = rooms.len() - 1;
                    let start = (rng.next_u32() as usize) % room_count;
                    'legend_place: for offset in 0..room_count {
                        let room = &rooms[1 + (start + offset) % room_count];
                        if place_monster_in_room(
                            tiles,
                            room,
                            rng,
                            &mut monsters,
                            Some(spawn),
                            monster,
                        ) {
                            break 'legend_place;
                        }
                    }
                }
            }
        }
    }
    monsters
}

fn place_item<R: RngCore>(
    tiles: &[u8],
    items: &mut Vec<Item>,
    room: &Room,
    rng: &mut R,
    kind: ItemKind,
    bonus: u8,
    unique: u8,
    amount: u16,
    myth_id: u16,
    blessing: Option<God>,
) -> bool {
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2) as usize;
        let y = rand_range_i32(rng, room.y1 + 1, room.y2) as usize;
        if !is_room_floor(tiles[y * W + x]) {
            continue;
        }
        if !items.iter().any(|i| i.x == x && i.y == y) {
            items.push(Item {
                x,
                y,
                kind,
                amount,
                bonus,
                unique,
                myth_id,
                blessing,
                bonus_known: false,
            });
            return true;
        }
    }
    // Fallback scan for a free floor tile (maze rooms can have many walls).
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            if is_room_floor(tiles[(y as usize) * W + x as usize])
                && !items.iter().any(|i| i.x == x as usize && i.y == y as usize)
            {
                items.push(Item {
                    x: x as usize,
                    y: y as usize,
                    kind,
                    amount,
                    bonus,
                    unique,
                    myth_id,
                    blessing,
                    bonus_known: false,
                });
                return true;
            }
        }
    }
    false
}

fn find_free_floor_spot<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    occupied: &[(usize, usize)],
    rng: &mut R,
) -> Option<(usize, usize)> {
    let blocked = |x: usize, y: usize| occupied.iter().any(|&(ox, oy)| ox == x && oy == y);
    for _ in 0..16 {
        let x = rand_range_i32(rng, room.x1 + 1, room.x2);
        let y = rand_range_i32(rng, room.y1 + 1, room.y2);
        if x < 0 || y < 0 {
            continue;
        }
        let (x, y) = (x as usize, y as usize);
        if is_room_floor(tiles[y * W + x]) && !blocked(x, y) {
            return Some((x, y));
        }
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let (x, y) = (x as usize, y as usize);
            if is_room_floor(tiles[y * W + x]) && !blocked(x, y) {
                return Some((x, y));
            }
        }
    }
    None
}

fn place_blocked_item<R: RngCore>(
    tiles: &[u8],
    room: &Room,
    occupied: &[(usize, usize)],
    rng: &mut R,
    mut item: Item,
) -> Option<Item> {
    let (x, y) = find_free_floor_spot(tiles, room, occupied, rng)?;
    item.x = x;
    item.y = y;
    Some(item)
}

fn random_loot_item<R: RngCore>(depth: u32, rng: &mut R) -> Item {
    let roll = rng.next_u32() % 100;
    let (kind, amount, bonus, blessing, bonus_known) = if roll < 40 {
        let gear = random_magic_gear(depth, rng);
        (gear.kind, 0, gear.bonus, gear.blessing, gear.bonus_known)
    } else if roll < 65 {
        let amount = (3 + rng.next_u32() % (15 + depth * 5)) as u16;
        (ItemKind::Gold, amount, 0, None, false)
    } else if roll < 80 {
        (random_potion_kind(depth, rng), 0, 0, None, false)
    } else if roll < 92 {
        (random_food_kind(rng), 0, 0, None, false)
    } else {
        let kind = scroll_kind_for_roll(rng.next_u32() % 100).unwrap_or(ItemKind::Potion);
        (kind, 0, 0, None, false)
    };
    Item {
        x: 0,
        y: 0,
        kind,
        amount,
        bonus,
        unique: 0,
        myth_id: 0,
        blessing,
        bonus_known,
    }
}

fn spawn_hidden_items<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) -> Vec<Item> {
    let mut hidden = Vec::new();
    if rooms.len() <= 1 {
        return hidden;
    }
    let count = 1 + (rng.next_u32() % 2) as usize;
    for _ in 0..count {
        let room = &rooms[1 + (rng.next_u32() as usize) % (rooms.len() - 1)];
        let item = random_loot_item(depth, rng);
        if let Some(placed) = place_blocked_item(tiles, room, occupied, rng, item) {
            hidden.push(placed);
        }
    }
    hidden
}

fn spawn_chests<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    occupied: &[(usize, usize)],
) -> Vec<Chest> {
    let mut chests = Vec::new();
    if rooms.len() <= 1 {
        return chests;
    }
    let room_count = rooms.len() - 1;
    let start = (rng.next_u32() as usize) % room_count;
    for offset in 0..room_count {
        let room = &rooms[1 + (start + offset) % room_count];
        let Some((x, y)) = find_free_floor_spot(tiles, room, occupied, rng) else {
            continue;
        };
        let count = 1 + (rng.next_u32() % 3) as usize;
        let mut contents = Vec::with_capacity(count);
        for _ in 0..count {
            contents.push(random_loot_item(depth, rng));
        }
        tiles[y * W + x] = TILE_CHEST;
        chests.push(Chest { x, y, contents });
        break;
    }
    chests
}

const GEAR_LOOT: [ItemKind; 71] = [
    ItemKind::RustyDagger,
    ItemKind::Rapier,
    ItemKind::ShortSword,
    ItemKind::IronLongsword,
    ItemKind::SteelLongsword,
    ItemKind::SilveredSword,
    ItemKind::RunedSword,
    ItemKind::FlamingLongsword,
    ItemKind::FrostLongsword,
    ItemKind::Warhammer,
    ItemKind::RadiantMace,
    ItemKind::HolyBlade,
    ItemKind::UnholyBlade,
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
    ItemKind::Scythe,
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
    ItemKind::EarringOfLight,
    ItemKind::RingOfWisdom,
    ItemKind::RingOfPresence,
    ItemKind::RingOfLight,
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
    ItemKind::ShortBow,
    ItemKind::Bow,
    ItemKind::Longbow,
    ItemKind::Crossbow,
    ItemKind::SiegeBallista,
];

/// Pick level-appropriate loot. Deeper levels unlock stronger base items and
/// weight jewelry and magic items much more heavily than ordinary gear.
pub(crate) fn random_gear_loot<R: RngCore>(depth: u32, rng: &mut R) -> ItemKind {
    if depth >= 6 && rng.next_u32() % 100 < 4 {
        if depth >= 7 && rng.next_u32() % 2 == 0 {
            return ItemKind::RingOfHaste;
        }
        return ItemKind::BootsOfSwiftness;
    }
    loop {
        let kind = GEAR_LOOT[(rng.next_u64() as usize) % GEAR_LOOT.len()];
        if kind.min_depth() > depth + 1 {
            continue;
        }
        let weight = if kind.min_depth() > depth {
            1
        } else if kind.is_magic() || kind.is_jewelry() {
            5 + depth / 2
        } else {
            4
        };
        if (rng.next_u32() % 12) < weight.min(11) {
            return kind;
        }
    }
}

/// Give a piece of gear a level-appropriate magical enhancement (+1..+5).
/// Deeper levels make magic more likely and allow larger bonuses.
pub(crate) fn roll_magic_bonus<R: RngCore>(kind: ItemKind, depth: u32, rng: &mut R) -> Gear {
    let chance = (5 + depth * 4).min(55);
    let mut gear = if kind.is_gear() && !kind.is_jewelry() {
        let roll = rng.next_u32();
        let mut gear = if roll % 100 < chance {
            let max_bonus = (1 + depth / 2).clamp(1, 5) as u32;
            let bonus = 1 + (rng.next_u32() % max_bonus) as u8;
            Gear::with_bonus(kind, bonus)
        } else {
            Gear::new(kind)
        };
        if kind.is_weapon()
            && !kind.is_ranged_weapon()
            && (roll >> 16) % 100 < WEAPON_BLESSING_CHANCE
        {
            let god = God::ALL[((roll >> 8) as usize) % God::ALL.len()];
            gear.blessing = Some(god);
        }
        gear
    } else {
        Gear::new(kind)
    };
    gear.bonus_known = false;
    gear
}

fn random_magic_gear<R: RngCore>(depth: u32, rng: &mut R) -> Gear {
    let kind = random_gear_loot(depth, rng);
    roll_magic_bonus(kind, depth, rng)
}

fn wrap_message_text(text: &str, width: usize) -> Vec<alloc::string::String> {
    let mut lines: Vec<alloc::string::String> = Vec::new();
    let mut current = alloc::string::String::new();
    for word in text.split_whitespace() {
        if word.len() > width {
            if !current.is_empty() {
                lines.push(core::mem::take(&mut current));
            }
            let mut chunk = alloc::string::String::new();
            for ch in word.chars() {
                if chunk.len() + ch.len_utf8() > width {
                    lines.push(core::mem::take(&mut chunk));
                }
                chunk.push(ch);
            }
            if !chunk.is_empty() {
                lines.push(chunk);
            }
            continue;
        }
        if !current.is_empty() && current.len() + 1 + word.len() > width {
            lines.push(core::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn wrap_debug_text(text: &str, width: usize, out: &mut Vec<alloc::string::String>) {
    let mut line = alloc::string::String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push(core::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
}

fn join_prose_clauses(sentences: &[alloc::string::String]) -> alloc::string::String {
    let mut clauses: Vec<alloc::string::String> = Vec::new();
    for (index, sentence) in sentences.iter().enumerate() {
        let trimmed = sentence.trim_end_matches('.');
        if index == 0 {
            clauses.push(alloc::string::String::from(trimmed));
        } else {
            let lower = lowercase_first(trimmed);
            if let Some(rest) = lower.strip_prefix("it ") {
                clauses.push(alloc::string::String::from(rest));
            } else {
                clauses.push(lower);
            }
        }
    }
    let mut out = alloc::string::String::new();
    match clauses.len() {
        0 => {}
        1 => {
            out.push_str(&clauses[0]);
            out.push('.');
        }
        2 => {
            out.push_str(&clauses[0]);
            out.push_str(", and ");
            out.push_str(&clauses[1]);
            out.push('.');
        }
        _ => {
            for (index, clause) in clauses.iter().enumerate() {
                if index == 0 {
                    out.push_str(clause);
                } else if index + 1 == clauses.len() {
                    out.push_str(", and ");
                    out.push_str(clause);
                } else {
                    out.push_str(", ");
                    out.push_str(clause);
                }
            }
            out.push('.');
        }
    }
    out
}

fn lowercase_first(text: &str) -> alloc::string::String {
    let mut out = alloc::string::String::from(text);
    if let Some(first) = out.as_bytes().first().copied() {
        if first.is_ascii_uppercase() {
            unsafe {
                out.as_bytes_mut()[0] = first.to_ascii_lowercase();
            }
        }
    }
    out
}

fn join_prose_list(items: &[&str]) -> alloc::string::String {
    match items.len() {
        0 => alloc::string::String::new(),
        1 => alloc::string::String::from(items[0]),
        2 => alloc::format!("{} and {}", items[0], items[1]),
        _ => {
            let mut out = alloc::string::String::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    if index + 1 == items.len() {
                        out.push_str(", and ");
                    } else {
                        out.push_str(", ");
                    }
                }
                out.push_str(item);
            }
            out
        }
    }
}

fn capitalize(name: &str) -> alloc::string::String {
    let mut text = alloc::string::String::from(name);
    if let Some(first) = text.as_bytes().first().copied() {
        if first.is_ascii_lowercase() {
            unsafe {
                text.as_bytes_mut()[0] = first.to_ascii_uppercase();
            }
        }
    }
    text
}

/// Format non-negative counts compactly: 999, 1k (1000-1999), 2k, ...,
/// 1M (1,000,000-1,999,999), and so on through B, T, and E.
pub(crate) fn compact_count(value: u64) -> alloc::string::String {
    const UNITS: [(u64, &str); 5] = [
        (1_000_000_000_000_000_000, "E"),
        (1_000_000_000_000_000, "P"),
        (1_000_000_000_000, "T"),
        (1_000_000_000, "B"),
        (1_000_000, "M"),
    ];
    if value < 1000 {
        return alloc::format!("{}", value);
    }
    for &(divisor, suffix) in &UNITS {
        if value >= divisor {
            return alloc::format!("{}{}", value / divisor, suffix);
        }
    }
    alloc::format!("{}k", value / 1000)
}

fn random_potion_kind<R: RngCore>(depth: u32, rng: &mut R) -> ItemKind {
    let roll = rng.next_u32() % 100;
    if depth >= 3 && roll < 25 {
        ItemKind::CureDiseasePotion
    } else if depth >= 2 && roll < 50 {
        ItemKind::CurePoisonPotion
    } else {
        ItemKind::Potion
    }
}

fn take_random_unique<R: RngCore>(depth: u32, rng: &mut R, mask: &mut u32) -> Option<Gear> {
    let mut candidates = [0u8; UNIQUE_ITEMS.len()];
    let mut count = 0usize;
    for def in UNIQUE_ITEMS {
        let bit = 1u32 << (def.id - 1);
        if def.min_depth <= depth && *mask & bit == 0 {
            candidates[count] = def.id;
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    let id = candidates[(rng.next_u32() as usize) % count];
    *mask |= 1u32 << (id - 1);
    Gear::unique_gear(id)
}

fn roll_unique_for_level<R: RngCore>(depth: u32, rng: &mut R, mask: &mut u32) -> Option<Gear> {
    if depth >= 3 && rng.next_u32() % 100 < 30 {
        take_random_unique(depth, rng, mask)
    } else {
        None
    }
}

fn myth_name_conflicts_with_unique(def: &MythItemDef) -> bool {
    UNIQUE_ITEMS
        .iter()
        .any(|unique| unique.name.eq_ignore_ascii_case(def.name))
}

fn take_random_myth<R: RngCore>(depth: u32, rng: &mut R, mask: &mut [u64]) -> Option<Gear> {
    let mut candidates: Vec<u16> = Vec::new();
    for (index, def) in MYTH_ITEMS.iter().enumerate() {
        let word = index / 64;
        let bit = 1u64 << (index % 64);
        if def.min_depth <= depth
            && word < mask.len()
            && mask[word] & bit == 0
            && !myth_name_conflicts_with_unique(def)
        {
            candidates.push(index as u16 + 1);
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let id = candidates[(rng.next_u32() as usize) % candidates.len()];
    let index = id as usize - 1;
    mask[index / 64] |= 1u64 << (index % 64);
    Gear::myth_gear(id)
}

fn roll_myth_for_level<R: RngCore>(depth: u32, rng: &mut R, mask: &mut [u64]) -> Option<Gear> {
    if depth >= 2 && rng.next_u32() % 100 < (10 + depth * 2).min(30) {
        take_random_myth(depth, rng, mask)
    } else {
        None
    }
}

fn randomize_scroll_labels<R: RngCore>(rng: &mut R) -> [u8; 5] {
    let count = SCROLL_LABELS.len();
    let mut labels = [0u8; 5];
    let mut selected = 0usize;
    while selected < labels.len() {
        let candidate = (rng.next_u32() as usize % count) as u8;
        if labels[..selected].contains(&candidate) {
            continue;
        }
        labels[selected] = candidate;
        selected += 1;
    }
    labels
}

fn random_food_kind<R: RngCore>(rng: &mut R) -> ItemKind {
    match rng.next_u32() % 5 {
        0 => ItemKind::FoodRation,
        1 => ItemKind::FoodBread,
        2 => ItemKind::FoodCheese,
        3 => ItemKind::FoodApple,
        _ => ItemKind::FoodJerky,
    }
}

fn random_meal_kind<R: RngCore>(rng: &mut R) -> ItemKind {
    match rng.next_u32() % 4 {
        0 => ItemKind::FoodRation,
        1 => ItemKind::FoodBread,
        2 => ItemKind::FoodCheese,
        _ => ItemKind::FoodJerky,
    }
}

fn monster_drop_is_identified(kind: ItemKind) -> bool {
    kind.is_weapon() || kind.can_be_enchanted_armor()
}

fn scroll_kind_for_roll(roll: u32) -> Option<ItemKind> {
    if roll < 8 {
        Some(ItemKind::ScrollIdentify)
    } else if roll < 13 {
        Some(ItemKind::ScrollEnchantArmor)
    } else if roll < 15 {
        Some(ItemKind::ScrollDestroyArmor)
    } else if roll < 20 {
        Some(ItemKind::ScrollEnchantWeapon)
    } else if roll < 22 {
        Some(ItemKind::ScrollDestroyWeapon)
    } else {
        None
    }
}

fn monster_scroll_kind_for_roll(roll: u32) -> ItemKind {
    if roll < 35 {
        ItemKind::ScrollIdentify
    } else if roll < 58 {
        ItemKind::ScrollEnchantArmor
    } else if roll < 65 {
        ItemKind::ScrollDestroyArmor
    } else if roll < 93 {
        ItemKind::ScrollEnchantWeapon
    } else {
        ItemKind::ScrollDestroyWeapon
    }
}

fn spawn_items<R: RngCore>(
    tiles: &[u8],
    rooms: &[Room],
    depth: u32,
    rng: &mut R,
    unique_mask: &mut u32,
    mythic_mask: &mut [u64],
) -> Vec<Item> {
    let mut items = Vec::new();
    for (index, room) in rooms.iter().enumerate() {
        if index == 0 {
            continue;
        }
        if rng.next_u32() % 100 < 35 {
            let kind = random_potion_kind(depth, rng);
            place_item(tiles, &mut items, room, rng, kind, 0, 0, 0, 0, None);
        }
        if rng.next_u32() % 100 < 40 {
            let amount = (3 + rng.next_u32() % (20 + depth * 5)) as u16;
            place_item(tiles, &mut items, room, rng, ItemKind::Gold, 0, 0, amount, 0, None);
        }
        if rng.next_u32() % 100 < 25 {
            let food = random_food_kind(rng);
            place_item(tiles, &mut items, room, rng, food, 0, 0, 0, 0, None);
        }
        if rng.next_u32() % 100 < 45 {
            let gear = random_magic_gear(depth, rng);
            place_item(
                tiles,
                &mut items,
                room,
                rng,
                gear.kind,
                gear.bonus,
                0,
                0,
                0,
                gear.blessing,
            );
        }
    }
    if rooms.len() > 1 {
        // Guarantee at least one piece of gear on every level.
        let room = &rooms[1];
        let gear = random_magic_gear(depth, rng);
        place_item(
            tiles,
            &mut items,
            room,
            rng,
            gear.kind,
            gear.bonus,
            0,
            0,
            0,
            gear.blessing,
        );
    }
    if rooms.len() > 1 {
        if let Some(kind) = scroll_kind_for_roll(rng.next_u32() % 100) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(tiles, &mut items, room, rng, kind, 0, 0, 0, 0, None) {
                    break;
                }
            }
        }
    }
    if rooms.len() > 1 {
        if let Some(unique) = roll_unique_for_level(depth, rng, unique_mask) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(
                    tiles,
                    &mut items,
                    room,
                    rng,
                    unique.kind,
                    unique.bonus,
                    unique.unique,
                    0,
                    0,
                    unique.blessing,
                ) {
                    break;
                }
            }
        }
    }
    if rooms.len() > 1 {
        if let Some(myth) = roll_myth_for_level(depth, rng, mythic_mask) {
            let room_count = rooms.len() - 1;
            let start = (rng.next_u32() as usize) % room_count;
            for offset in 0..room_count {
                let room = &rooms[1 + (start + offset) % room_count];
                if place_item(
                    tiles,
                    &mut items,
                    room,
                    rng,
                    myth.kind,
                    myth.bonus,
                    0,
                    0,
                    myth.myth_id,
                    myth.blessing,
                ) {
                    break;
                }
            }
        }
    }
    items
}

fn generate_nethackish_rooms<R: RngCore>(
    tiles: &mut [u8],
    depth: u32,
    rng: &mut R,
) -> Vec<Room> {
    let mut rooms: Vec<Room> = Vec::new();
    let mut grid_slots: [Option<usize>; GRID_W * GRID_H] = [None; GRID_W * GRID_H];

    let cell_w = W as i32 / GRID_W as i32;
    let cell_h = H as i32 / GRID_H as i32;

    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            // NetHack-like: some rooms missing.
            if (rng.next_u32() % 100) < 28 {
                continue;
            }

            let region_x0 = gx as i32 * cell_w + 1;
            let region_y0 = gy as i32 * cell_h + 1;
            let region_x1 = if gx == GRID_W - 1 {
                W as i32 - 2
            } else {
                (gx as i32 + 1) * cell_w - 2
            };
            let region_y1 = if gy == GRID_H - 1 {
                H as i32 - 2
            } else {
                (gy as i32 + 1) * cell_h - 2
            };

            let max_w = (region_x1 - region_x0 - 1).max(MIN_ROOM_W);
            let max_h = (region_y1 - region_y0 - 1).max(MIN_ROOM_H);
            if max_w < MIN_ROOM_W || max_h < MIN_ROOM_H {
                continue;
            }

            let room_w = rand_range_i32(rng, MIN_ROOM_W, max_w + 1);
            let room_h = rand_range_i32(rng, MIN_ROOM_H, max_h + 1);
            let room_x = rand_range_i32(rng, region_x0, region_x1 - room_w + 2);
            let room_y = rand_range_i32(rng, region_y0, region_y1 - room_h + 2);

            let mut room = Room::new(room_x, room_y, room_w, room_h);
            // The starting room is always lit; other rooms are a mix of lit
            // and dark so both light sources and darkvision matter.
            room.lit = rooms.is_empty() || rng.next_u32() % 2 == 0;

            // Hard guarantee: rooms are never adjacent (at least one tile gap).
            if rooms.iter().any(|other| room.intersects_with_gap(other, 1)) {
                continue;
            }

            carve_room(tiles, &room);
            let room_index = rooms.len();
            rooms.push(room);
            grid_slots[gy * GRID_W + gx] = Some(room_index);
        }
    }

    // Ensure at least one room exists.
    if rooms.is_empty() {
        let mut fallback = Room::new((W as i32 / 2) - 4, (H as i32 / 2) - 3, 8, 6);
        fallback.lit = true;
        carve_room(tiles, &fallback);
        rooms.push(fallback);
        return rooms;
    }

    connect_room_grid(tiles, &rooms, &grid_slots, rng);
    assign_special_rooms(tiles, &mut rooms, depth, rng);
    rooms
}

fn assign_special_rooms<R: RngCore>(
    tiles: &mut [u8],
    rooms: &mut [Room],
    depth: u32,
    rng: &mut R,
) {
    if rooms.len() < 3 {
        return;
    }
    let high_level = depth >= 8;
    let chance = if high_level {
        100
    } else {
        (20 + depth * 3).min(55)
    };
    if rng.next_u32() % 100 >= chance {
        return;
    }

    let mut themes: Vec<RoomTheme> = Vec::new();
    if high_level {
        for theme in HIGH_LEVEL_ROOM_THEMES {
            if room_theme_min_depth(theme).map(|min| depth >= min).unwrap_or(false) {
                themes.push(theme);
            }
        }
    } else {
        if depth >= 2 {
            themes.push(RoomTheme::GoblinBurrow);
        }
        if depth >= 3 {
            themes.push(RoomTheme::SpiderNest);
        }
        if depth >= 4 {
            if legendary_id_by_name("Medusa").is_some() {
                themes.push(RoomTheme::MedusaGallery);
            }
            themes.push(RoomTheme::MinotaurMaze);
        }
        if depth >= 6 {
            themes.push(RoomTheme::LichCrypt);
        }
    }
    if themes.is_empty() {
        return;
    }

    let start_theme = (rng.next_u32() as usize) % themes.len();
    for offset in 0..themes.len() {
        let theme = themes[(start_theme + offset) % themes.len()];
        let (min_width, min_height) = match theme {
            RoomTheme::MedusaGallery => (7, 5),
            RoomTheme::MinotaurMaze => (8, 5),
            RoomTheme::LichCrypt => (7, 5),
            RoomTheme::SpiderNest => (6, 4),
            RoomTheme::GoblinBurrow => (7, 5),
            RoomTheme::DragonRoost => (8, 6),
            RoomTheme::WraithCrypt => (7, 5),
            RoomTheme::SpiderQueenLair => (7, 5),
            RoomTheme::OgrePit => (7, 5),
            RoomTheme::FallenChapel => (7, 5),
            RoomTheme::InfernalForge => (7, 5),
            RoomTheme::FrostCavern => (8, 5),
            RoomTheme::ManticoreAerie => (7, 5),
            RoomTheme::SphinxSanctum => (7, 5),
            RoomTheme::DeathlessTomb => (7, 5),
            RoomTheme::Ordinary => (0, 0),
        };
        let mut candidates: Vec<usize> = Vec::new();
        for index in 1..rooms.len().saturating_sub(1) {
            let room = &rooms[index];
            if room.x2 - room.x1 >= min_width
                && room.y2 - room.y1 >= min_height
                && room.theme == RoomTheme::Ordinary
            {
                candidates.push(index);
            }
        }
        if candidates.is_empty() {
            continue;
        }
        let index = candidates[(rng.next_u32() as usize) % candidates.len()];
        rooms[index].theme = theme;
        match theme {
            RoomTheme::MedusaGallery => decorate_medusa_gallery(tiles, &rooms[index]),
            RoomTheme::MinotaurMaze => decorate_minotaur_maze(tiles, &rooms[index], rng),
            RoomTheme::LichCrypt => decorate_lich_crypt(tiles, &rooms[index], rng),
            RoomTheme::SpiderNest => decorate_spider_nest(tiles, &rooms[index], rng),
            RoomTheme::GoblinBurrow => decorate_goblin_burrow(tiles, &rooms[index], rng),
            RoomTheme::DragonRoost => decorate_dragon_roost(tiles, &rooms[index], rng),
            RoomTheme::WraithCrypt | RoomTheme::DeathlessTomb => {
                decorate_lich_crypt(tiles, &rooms[index], rng)
            }
            RoomTheme::SpiderQueenLair => decorate_spider_nest(tiles, &rooms[index], rng),
            RoomTheme::OgrePit => decorate_scatter(tiles, &rooms[index], rng, 35, TILE_BONES),
            RoomTheme::FallenChapel | RoomTheme::SphinxSanctum => {
                decorate_medusa_gallery(tiles, &rooms[index]);
                decorate_scatter(tiles, &rooms[index], rng, 15, TILE_BONES);
            }
            RoomTheme::InfernalForge => decorate_infernal_forge(tiles, &rooms[index], rng),
            RoomTheme::FrostCavern => {
                decorate_scatter(tiles, &rooms[index], rng, 35, TILE_WEB);
                decorate_scatter(tiles, &rooms[index], rng, 15, TILE_BONES);
            }
            RoomTheme::ManticoreAerie => {
                decorate_scatter(tiles, &rooms[index], rng, 30, TILE_BONES);
                decorate_scatter(tiles, &rooms[index], rng, 20, TILE_WEB);
            }
            RoomTheme::Ordinary => {}
        }
        return;
    }
}

fn legendary_id_by_name(name: &str) -> Option<u16> {
    LEGENDS
        .iter()
        .position(|def| def.name.eq_ignore_ascii_case(name))
        .map(|index| index as u16 + 1)
}

fn decorate_medusa_gallery(tiles: &mut [u8], room: &Room) {
    // Keep the outer interior ring clear so every door remains reachable,
    // then arrange statues in a spaced grid through the middle of the room.
    let x_start = room.x1 + 2;
    let x_end = room.x2 - 1;
    let y_start = room.y1 + 2;
    let y_end = room.y2 - 1;
    for y in y_start..y_end {
        for x in x_start..x_end {
            if (x - x_start) % 2 == 0 && (y - y_start) % 2 == 0 {
                let index = (y as usize) * W + x as usize;
                if tiles[index] == TILE_ROOM {
                    tiles[index] = TILE_STATUE;
                }
            }
        }
    }
}

fn decorate_lich_crypt<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    // A bone-strewn floor with a grid of gravestones in the inner chamber.
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 32 {
                tiles[index] = TILE_BONES;
            }
        }
    }
    let x_start = room.x1 + 2;
    let x_end = room.x2 - 1;
    let y_start = room.y1 + 2;
    let y_end = room.y2 - 1;
    for y in y_start..y_end {
        for x in x_start..x_end {
            if (x - x_start) % 2 == 0 && (y - y_start) % 2 == 0 {
                let index = (y as usize) * W + x as usize;
                if is_room_floor(tiles[index]) {
                    tiles[index] = TILE_GRAVE;
                }
            }
        }
    }
}

fn decorate_spider_nest<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 62 {
                tiles[index] = TILE_WEB;
            }
        }
    }
}

fn decorate_goblin_burrow<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    let (cx, cy) = room.center();
    let fire_index = (cy as usize) * W + cx as usize;
    if cx > room.x1 && cx < room.x2 && cy > room.y1 && cy < room.y2 {
        tiles[fire_index] = TILE_CAMPFIRE;
        if cx + 2 < room.x2 {
            let second = (cy as usize) * W + (cx + 2) as usize;
            if tiles[second] == TILE_ROOM {
                tiles[second] = TILE_CAMPFIRE;
            }
        }
    }
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < 28 {
                tiles[index] = TILE_BONES;
            }
        }
    }
}

fn decorate_scatter<R: RngCore>(
    tiles: &mut [u8],
    room: &Room,
    rng: &mut R,
    chance: u32,
    tile_kind: u8,
) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROOM && rng.next_u32() % 100 < chance {
                tiles[index] = tile_kind;
            }
        }
    }
}

fn decorate_dragon_roost<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    decorate_goblin_burrow(tiles, room, rng);
    decorate_scatter(tiles, room, rng, 25, TILE_BONES);
}

fn decorate_infernal_forge<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    decorate_goblin_burrow(tiles, room, rng);
    let (cx, cy) = room.center();
    for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        let x = cx + dx;
        let y = cy + dy;
        if x > room.x1 && x < room.x2 && y > room.y1 && y < room.y2 {
            let index = (y as usize) * W + x as usize;
            if is_room_floor(tiles[index]) {
                tiles[index] = TILE_CAMPFIRE;
            }
        }
    }
}

fn decorate_minotaur_maze<R: RngCore>(tiles: &mut [u8], room: &Room, rng: &mut R) {
    // Fill the interior with wall, then carve a randomized depth-first maze
    // on an odd-spaced grid. The room boundary remains intact (and doors are
    // preserved) so the maze reads as a distinct room.
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            tiles[(y as usize) * W + x as usize] = TILE_WALL;
        }
    }

    let interior_w = (room.x2 - room.x1 - 1) as usize;
    let interior_h = (room.y2 - room.y1 - 1) as usize;
    let cols = (interior_w + 1) / 2;
    let rows = (interior_h + 1) / 2;
    let mut visited = vec![false; cols * rows];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let start = (
        (rng.next_u32() as usize) % cols,
        (rng.next_u32() as usize) % rows,
    );
    let cell_x = |cx: usize| room.x1 + 1 + 2 * cx as i32;
    let cell_y = |cy: usize| room.y1 + 1 + 2 * cy as i32;
    let carve = |tiles: &mut [u8], x: i32, y: i32| {
        tiles[(y as usize) * W + x as usize] = TILE_ROOM;
    };
    visited[start.1 * cols + start.0] = true;
    carve(tiles, cell_x(start.0), cell_y(start.1));
    stack.push(start);

    let mut dirs = [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)];
    while let Some(&(cx, cy)) = stack.last() {
        for i in (1..dirs.len()).rev() {
            let j = (rng.next_u32() as usize) % (i + 1);
            dirs.swap(i, j);
        }
        let mut advanced = false;
        for (dx, dy) in dirs {
            let nx = cx as i32 + dx;
            let ny = cy as i32 + dy;
            if nx < 0 || ny < 0 || nx >= cols as i32 || ny >= rows as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if visited[ny * cols + nx] {
                continue;
            }
            let x = cell_x(cx);
            let y = cell_y(cy);
            carve(tiles, x + dx, y + dy);
            carve(tiles, cell_x(nx), cell_y(ny));
            visited[ny * cols + nx] = true;
            stack.push((nx, ny));
            advanced = true;
            break;
        }
        if !advanced {
            stack.pop();
        }
    }

    // Make sure the room's boundary is solid wall except for its doors. This
    // also covers boundary tiles that were not adjacent to a carved cell.
    for x in room.x1..=room.x2 {
        for y in [room.y1, room.y2] {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROCK {
                tiles[index] = TILE_WALL;
            }
        }
    }
    for y in room.y1..=room.y2 {
        for x in [room.x1, room.x2] {
            let index = (y as usize) * W + x as usize;
            if tiles[index] == TILE_ROCK {
                tiles[index] = TILE_WALL;
            }
        }
    }

    // Every door needs a route into the maze; carve the shortest path from the
    // door's inner neighbour to the nearest existing maze corridor.
    for y in room.y1..=room.y2 {
        for x in room.x1..=room.x2 {
            if x != room.x1 && x != room.x2 && y != room.y1 && y != room.y2 {
                continue;
            }
            let index = (y as usize) * W + x as usize;
            if !matches!(tiles[index], TILE_DOOR | TILE_DOOR_OPEN | TILE_HIDDEN_DOOR) {
                continue;
            }
            let (ix, iy) = if x == room.x1 {
                (x + 1, y)
            } else if x == room.x2 {
                (x - 1, y)
            } else if y == room.y1 {
                (x, y + 1)
            } else {
                (x, y - 1)
            };
            connect_maze_entrance(tiles, room, ix, iy);
        }
    }
}

fn connect_maze_entrance(tiles: &mut [u8], room: &Room, ix: i32, iy: i32) {
    let interior_x0 = room.x1 + 1;
    let interior_y0 = room.y1 + 1;
    let interior_w = (room.x2 - room.x1 - 1) as usize;
    let interior_h = (room.y2 - room.y1 - 1) as usize;
    if interior_w == 0 || interior_h == 0 {
        return;
    }
    let local = |x: i32, y: i32| {
        ((y - interior_y0) as usize) * interior_w + (x - interior_x0) as usize
    };
    if tiles[(iy as usize) * W + ix as usize] == TILE_ROOM {
        return;
    }
    let mut previous: Vec<Option<(i32, i32)>> = vec![None; interior_w * interior_h];
    let mut queue: Vec<(i32, i32)> = Vec::new();
    queue.push((ix, iy));
    previous[local(ix, iy)] = Some((ix, iy));
    let mut head = 0usize;
    let mut target: Option<(i32, i32)> = None;
    while head < queue.len() {
        let (cx, cy) = queue[head];
        head += 1;
        if (cx, cy) != (ix, iy)
            && tiles[(cy as usize) * W + cx as usize] == TILE_ROOM
        {
            target = Some((cx, cy));
            break;
        }
        for (dx, dy) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
            let nx = cx + dx;
            let ny = cy + dy;
            if nx < interior_x0
                || ny < interior_y0
                || nx >= interior_x0 + interior_w as i32
                || ny >= interior_y0 + interior_h as i32
            {
                continue;
            }
            let slot = &mut previous[local(nx, ny)];
            if slot.is_none() {
                *slot = Some((cx, cy));
                queue.push((nx, ny));
            }
        }
    }
    if let Some((mut tx, mut ty)) = target {
        loop {
            tiles[(ty as usize) * W + tx as usize] = TILE_ROOM;
            if (tx, ty) == (ix, iy) {
                break;
            }
            match previous[local(tx, ty)] {
                Some((px, py)) => {
                    tx = px;
                    ty = py;
                }
                None => break,
            }
        }
    } else {
        // Defensive fallback: at least connect the door to the room center.
        let (cx, cy) = room.center();
        tiles[(iy as usize) * W + ix as usize] = TILE_ROOM;
        tiles[(cy as usize) * W + cx as usize] = TILE_ROOM;
    }
}

fn connect_room_grid<R: RngCore>(
    tiles: &mut [u8],
    rooms: &[Room],
    grid_slots: &[Option<usize>; GRID_W * GRID_H],
    rng: &mut R,
) {
    let mut edges: Vec<(usize, usize)> = Vec::new();

    for gy in 0..GRID_H {
        for gx in 0..GRID_W {
            let idx = gy * GRID_W + gx;
            let Some(a) = grid_slots[idx] else { continue };

            if gx + 1 < GRID_W {
                if let Some(b) = grid_slots[gy * GRID_W + (gx + 1)] {
                    edges.push((a, b));
                }
            }
            if gy + 1 < GRID_H {
                if let Some(b) = grid_slots[(gy + 1) * GRID_W + gx] {
                    edges.push((a, b));
                }
            }
        }
    }

    shuffle_edges(&mut edges, rng);

    // Spanning connectivity first.
    let mut uf = UnionFind::new(rooms.len());
    let mut used: Vec<(usize, usize)> = Vec::new();
    for &(a, b) in &edges {
        if uf.union(a, b) {
            used.push((a, b));
        }
    }

    // Hard guarantee: if the grid graph ended up split, bridge the
    // remaining components by linking nearest room pairs.
    while !all_rooms_connected(&mut uf, rooms.len()) {
        let mut best_pair: Option<(usize, usize, i32)> = None;

        for a in 0..rooms.len() {
            for b in (a + 1)..rooms.len() {
                if uf.find(a) == uf.find(b) {
                    continue;
                }
                let distance = room_center_distance(&rooms[a], &rooms[b]);
                match best_pair {
                    Some((_, _, best_distance)) if distance >= best_distance => {}
                    _ => best_pair = Some((a, b, distance)),
                }
            }
        }

        let Some((a, b, _)) = best_pair else { break };
        if uf.union(a, b) {
            used.push((a, b));
        }
    }

    // Add a few extra links for loops (NetHack-ish feel).
    for &(a, b) in &edges {
        if used.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a)) {
            continue;
        }
        if (rng.next_u32() % 100) < 30 {
            used.push((a, b));
        }
    }

    for (a, b) in used {
        carve_room_link(tiles, &rooms[a], &rooms[b], rng);
    }
}

fn all_rooms_connected(uf: &mut UnionFind, room_count: usize) -> bool {
    if room_count <= 1 {
        return true;
    }
    let root0 = uf.find(0);
    for index in 1..room_count {
        if uf.find(index) != root0 {
            return false;
        }
    }
    true
}

fn room_center_distance(a: &Room, b: &Room) -> i32 {
    let (ax, ay) = a.center();
    let (bx, by) = b.center();
    (ax - bx).abs() + (ay - by).abs()
}

fn carve_room_link<R: RngCore>(tiles: &mut [u8], a: &Room, b: &Room, rng: &mut R) {
    let a_door = a.random_door_towards(b, rng);
    let b_door = b.random_door_towards(a, rng);

    set_door_tile(tiles, a_door.wall_x, a_door.wall_y, rng);
    set_door_tile(tiles, b_door.wall_x, b_door.wall_y, rng);

    // Corridor starts just outside each room wall (single contact with room),
    // then moves outward before turning to avoid wall-hugging runs.
    let mut x1 = a_door.wall_x + a_door.out_dx;
    let mut y1 = a_door.wall_y + a_door.out_dy;
    let mut x2 = b_door.wall_x + b_door.out_dx;
    let mut y2 = b_door.wall_y + b_door.out_dy;

    set_corridor_floor(tiles, x1, y1);
    set_corridor_floor(tiles, x2, y2);

    // One extra step away from each wall before the long run. A door can face
    // the map edge, so stay inside it: squares outside are silently skipped,
    // which would leave a gap in the corridor.
    x1 = (x1 + a_door.out_dx).clamp(1, W as i32 - 2);
    y1 = (y1 + a_door.out_dy).clamp(1, H as i32 - 2);
    x2 = (x2 + b_door.out_dx).clamp(1, W as i32 - 2);
    y2 = (y2 + b_door.out_dy).clamp(1, H as i32 - 2);

    set_corridor_floor(tiles, x1, y1);
    set_corridor_floor(tiles, x2, y2);

    if (rng.next_u32() & 1) == 0 {
        carve_h_tunnel(tiles, x1, x2, y1);
        carve_v_tunnel(tiles, y1, y2, x2);
    } else {
        carve_v_tunnel(tiles, y1, y2, x1);
        carve_h_tunnel(tiles, x1, x2, y2);
    }
}

fn shuffle_edges<R: RngCore>(edges: &mut [(usize, usize)], rng: &mut R) {
    let len = edges.len();
    for i in (1..len).rev() {
        let j = (rng.next_u32() as usize) % (i + 1);
        edges.swap(i, j);
    }
}

struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        let mut parent = Vec::with_capacity(size);
        for index in 0..size {
            parent.push(index);
        }
        Self {
            parent,
            rank: vec![0; size],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let p = self.parent[x];
        if p != x {
            let root = self.find(p);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }

        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else if self.rank[ra] > self.rank[rb] {
            self.parent[rb] = ra;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] = self.rank[ra].saturating_add(1);
        }
        true
    }
}

fn carve_room(tiles: &mut [u8], room: &Room) {
    for y in (room.y1 + 1)..room.y2 {
        for x in (room.x1 + 1)..room.x2 {
            set_room_floor(tiles, x, y);
        }
    }
}

fn carve_h_tunnel(tiles: &mut [u8], x1: i32, x2: i32, y: i32) {
    let min_x = x1.min(x2);
    let max_x = x1.max(x2);
    for x in min_x..=max_x {
        set_corridor_floor(tiles, x, y);
    }
}

fn carve_v_tunnel(tiles: &mut [u8], y1: i32, y2: i32, x: i32) {
    let min_y = y1.min(y2);
    let max_y = y1.max(y2);
    for y in min_y..=max_y {
        set_corridor_floor(tiles, x, y);
    }
}

fn set_room_floor(tiles: &mut [u8], x: i32, y: i32) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    tiles[(y as usize) * W + (x as usize)] = TILE_ROOM;
}

fn set_corridor_floor(tiles: &mut [u8], x: i32, y: i32) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    let index = (y as usize) * W + (x as usize);
    if tiles[index] == TILE_ROCK {
        tiles[index] = TILE_CORRIDOR;
    }
}

fn set_door_tile<R: RngCore>(tiles: &mut [u8], x: i32, y: i32, rng: &mut R) {
    if x <= 0 || y <= 0 || x >= (W as i32 - 1) || y >= (H as i32 - 1) {
        return;
    }
    let index = (y as usize) * W + (x as usize);
    if tiles[index] == TILE_ROCK || tiles[index] == TILE_WALL {
        let hidden = rng.next_u32() % 10 == 0;
        let open = rng.next_u32() % 2 == 0;
        tiles[index] = if hidden {
            TILE_HIDDEN_DOOR
        } else if open {
            TILE_DOOR_OPEN
        } else {
            TILE_DOOR
        };
    }
}

fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points: Vec<(i32, i32)> = Vec::new();

    let mut x = x0;
    let mut y = y0;

    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        points.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = err * 2;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }

    points
}

fn is_opaque(tile: u8) -> bool {
    matches!(
        tile,
        TILE_WALL | TILE_HIDDEN_DOOR | TILE_ROCK | TILE_DOOR | TILE_STATUE | TILE_GRAVE
    )
}

fn is_walkable_tile(tile: u8) -> bool {
    is_room_floor(tile) || matches!(tile, TILE_CORRIDOR | TILE_DOOR_OPEN | TILE_STAIRS)
}

fn is_room_floor(tile: u8) -> bool {
    matches!(tile, TILE_ROOM | TILE_BONES | TILE_WEB)
}

fn add_walls_around_open_tiles(tiles: &mut [u8]) {
    let mut to_wall: Vec<usize> = Vec::new();

    for y in 1..(H - 1) {
        for x in 1..(W - 1) {
            let index = y * W + x;
            if !is_room_floor(tiles[index]) {
                continue;
            }

            for ny in (y - 1)..=(y + 1) {
                for nx in (x - 1)..=(x + 1) {
                    let nindex = ny * W + nx;
                    if tiles[nindex] == TILE_ROCK {
                        to_wall.push(nindex);
                    }
                }
            }
        }
    }

    for index in to_wall {
        tiles[index] = TILE_WALL;
    }
}

fn rand_range_i32<R: RngCore>(rng: &mut R, min: i32, max: i32) -> i32 {
    let span = (max - min) as u32;
    min + (rng.next_u32() % span) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Find a deterministic RNG state whose next d20 rolls meet the given
    /// minimums, so combat-damage tests are not at the mercy of hit rolls.
    fn rng_with_hit_rolls(minimums: &[u32]) -> GameRng {
        for seed in 0..10_000u64 {
            let mut rng = GameRng::new(seed);
            if minimums.iter().all(|minimum| {
                let roll = rng.next_u32() % 20 + 1;
                roll >= *minimum && roll <= 18
            }) {
                return GameRng::new(seed);
            }
        }
        panic!("could not find deterministic hit rolls");
    }

    /// Find an RNG state whose values at selected call indices meet minimums.
    fn rng_with_requirements(requirements: &[(usize, u32, u32)]) -> GameRng {
        let max_index = requirements.iter().map(|(index, _, _)| *index).max().unwrap_or(0);
        for seed in 0..100_000u64 {
            let mut rng = GameRng::new(seed);
            let mut ok = true;
            for index in 0..=max_index {
                let value = rng.next_u32();
                for (wanted, modulus, minimum) in requirements {
                    if *wanted == index {
                        let roll = (value % modulus) + 1;
                        if roll < *minimum || (*modulus == 20 && roll > 18) {
                            ok = false;
                        }
                    }
                }
            }
            if ok {
                return GameRng::new(seed);
            }
        }
        panic!("could not find deterministic rolls");
    }

    fn rng_with_first_d20(target: u32) -> GameRng {
        for seed in 0..10_000u64 {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 20 + 1 == target {
                return GameRng::new(seed);
            }
        }
        panic!("could not find natural {target}");
    }

    #[test]
    fn generation_is_deterministic_and_has_stairs() {
        let a = DungeonState::new_with_seed(42);
        let b = DungeonState::new_with_seed(42);
        assert_eq!(a.tiles, b.tiles);
        assert_eq!(a.monsters.len(), b.monsters.len());
        assert!(a.tiles.contains(&TILE_STAIRS));
        assert!(a.is_walkable(a.px as i32, a.py as i32));
        assert!(a.monsters.iter().all(|m| m.x < W && m.y < H));
    }

    #[test]
    fn stairs_are_reachable_on_every_level() {
        for n in 0..4000u64 {
            let seed = GameRng::new(n).next_u64();
            let depth = 1 + (n % 12) as u32;
            let (tiles, rooms, _, _, _) = generate_level(seed, depth);
            assert!(
                stairs_reachable(&tiles, &rooms),
                "seed {seed} depth {depth} cannot be finished"
            );
        }
    }

    /// An open, lit 60x30 room with the player at (5, 15) and nothing else.
    fn open_room(class: CharacterClass) -> DungeonState {
        let mut state = DungeonState::new_with_seed(1);
        state.select_class(class);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.hidden_items.clear();
        state.chests.clear();
        state.px = 5;
        state.py = 15;
        state
    }

    #[test]
    fn arrows_and_magic_missile_pass_allies() {
        let mut state = open_room(CharacterClass::Ranger);
        push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 5);
        state.monsters[0].friendly = true;
        for _ in 0..50 {
            state.player_fire(1, 0);
        }
        assert_eq!(state.monsters[0].hp, 5);
        push_test_monster(&mut state, 9, 15, MonsterKind::Rat, 5);
        for _ in 0..50 {
            state.player_fire(1, 0);
        }
        assert_eq!(state.monsters[0].hp, 5);
        assert!(!state.monsters[1].is_alive());

        let mut state = open_room(CharacterClass::Wizard);
        state.mana = 50;
        push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 1);
        state.monsters[0].friendly = true;
        assert!(!state.cast_magic_missile(1, 0));
        push_test_monster(&mut state, 9, 15, MonsterKind::Rat, 1);
        assert!(state.cast_magic_missile(1, 0));
        assert!(state.monsters[0].is_alive());
        assert!(!state.monsters[1].is_alive());
    }

    #[test]
    fn monsters_out_of_sight_are_not_drawn() {
        let mut state = open_room(CharacterClass::Warrior);
        state.options.color = false;
        state.explored = vec![true; W * H];
        push_test_monster(&mut state, 50, 25, MonsterKind::Orc, 5);
        let glyph = MonsterKind::Orc.def().glyph;
        let drawn = |state: &mut DungeonState| {
            let mut console = CaptureConsole { out: Vec::new() };
            state.render_current(&mut BTerm::new(&mut console));
            // Five rows of messages come before the map.
            let row = console.out.split(|&b| b == b'\n').nth(5 + 25).unwrap();
            row[50] == glyph
        };
        assert!(drawn(&mut state));
        state.lit = vec![false; W * H];
        assert!(!drawn(&mut state));
    }

    #[test]
    fn autorun_in_a_room_stops_when_a_monster_is_in_view() {
        let mut state = open_room(CharacterClass::Warrior);
        state.lit = vec![false; W * H];
        for y in 0..H {
            state.lit[y * W + 40] = true;
            // A wall hides the lit column until the player passes x = 20.
            if y != 15 {
                state.tiles[y * W + 20] = TILE_WALL;
            }
        }
        push_test_monster(&mut state, 40, 3, MonsterKind::Rat, 5);
        state.autorun(1, 0);
        assert!((20..40).contains(&state.px), "stopped at {}", state.px);
        assert!(state.monster_in_sight());
    }

    #[test]
    fn animate_dead_skips_occupied_squares() {
        let mut state = open_room(CharacterClass::Wizard);
        state.class_path = Some(ClassPath::Necromancer);
        state.mana = 50;
        push_test_monster(&mut state, 7, 15, MonsterKind::Orc, 10);
        push_test_monster(&mut state, 5, 15, MonsterKind::Orc, 10);
        state.monsters[0].hp = 0;
        state.monsters[1].hp = 0;
        push_test_monster(&mut state, 7, 15, MonsterKind::Rat, 5);
        assert!(!state.cast_animate_dead());
        assert_eq!(state.mana, 50);
        state.monsters[2].x = 8;
        assert!(state.cast_animate_dead());
        assert!(state.monsters[0].is_alive());
    }

    #[test]
    fn a_wolf_companion_is_not_called_undead() {
        let mut state = open_room(CharacterClass::Ranger);
        state.class_path = Some(ClassPath::Beastmaster);
        push_test_monster(&mut state, 8, 15, MonsterKind::Wolf, 10);
        state.monsters[0].friendly = true;
        push_test_monster(&mut state, 9, 15, MonsterKind::Ogre, 100);
        state.monster_turn(0);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.starts_with("Your wolf strikes the ogre"), "{msg}");
    }

    #[test]
    fn unfinishable_layouts_are_replaced() {
        // The first layout has a single room and no stairs; the corridor to
        // the stairs is blocked in the second.
        for (seed, depth) in [(1002036849063315980, 1), (5570724929741484614, 5)] {
            let (tiles, rooms, _, _, _) = generate_level_layout(seed, depth);
            assert!(!stairs_reachable(&tiles, &rooms));
            let (tiles, rooms, _, _, _) = generate_level(seed, depth);
            assert!(stairs_reachable(&tiles, &rooms));
        }
    }

    #[test]
    fn adjacent_monster_attacks_and_turn_advances() {
        let mut state = DungeonState::new_with_seed(7);
        state.px = 10;
        state.py = 10;
        state.monsters.clear();
        state.items.clear();
        state.monsters.push(Monster { x: 11, y: 10, hp: 4, max_hp: 4, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0, attack: 20, kind: MonsterKind::Goblin });
        let hp = state.hit_points;
        state.dexterity = 0;
        state.end_turn();
        assert_eq!(state.turn, 1);
        assert_eq!(state.hit_points, hp - 20);
    }

    #[test]
    fn descending_preserves_player_stats() {
        let mut state = DungeonState::new_with_seed(3);
        state.hit_points = 11;
        state.strength = 14;
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 2,
            letter: b'a', myth_id: 0 ,
        });
        state.descend();
        assert_eq!(state.depth, 2);
        assert_eq!(state.hit_points, 11);
        assert_eq!(state.strength, 14);
        assert_eq!(state.total_potions(), 2);
    }
    #[test]
    fn long_message_batches_page_with_more() {
        let mut state = DungeonState::new_with_seed(1);
        state.messages.clear();
        state.message_shown = 0;
        for i in 0..5 {
            let mut msg = alloc::string::String::from("a message long enough to occupy its own display line ");
            msg.push_str(&alloc::format!("{}", i));
            state.set_message(&msg);
        }
        assert!(state.has_more_messages());
        let (first_page, more) = state.wrapped_message_page();
        assert!(more);
        assert_eq!(first_page.len(), 4);
        state.acknowledge_messages();
        assert!(!state.has_more_messages());
        let (last_page, more) = state.wrapped_message_page();
        assert!(!more);
        assert!(!last_page.is_empty());
        state.begin_action();
        assert_eq!(state.message_shown, state.messages.len());
        assert_eq!(state.message_line_offset, 0);
    }

    #[test]
    fn sword_is_carried_then_equipped_and_unequipped() {
        let mut state = DungeonState::new_with_seed(11);
        state.items.clear();
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
        let strength = state.strength;
        assert!(state.pick_item_at_player());
        assert_eq!(state.strength, strength);
        assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
        assert!(state.items.is_empty());
        let index = state.inventory.iter().position(|k| k.kind == ItemKind::IronLongsword).unwrap();
        let unarmed = state.weapon_damage_parts(None, false);
        assert!(state.equip_carried(index));
        assert_eq!(state.strength, strength);
        let armed = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
        assert_eq!(armed.dice, Dice::new(1, 8));
        assert!(armed.max_total() > unarmed.max_total());
        assert_eq!(state.equipment[GearSlot::RightHand.index()].unwrap().kind, ItemKind::IronLongsword);
        assert!(state.inventory.is_empty());
        assert!(state.unequip_slot(GearSlot::RightHand.index()));
        assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
        assert!(state.inventory.iter().any(|gear| gear.kind == ItemKind::IronLongsword));
    }

    #[test]
    fn gold_is_picked_up_into_money_not_inventory() {
        let mut state = DungeonState::new_with_seed(12);
        state.items.clear();
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 17, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
        state.inventory.clear();
        state.money = 3;
        assert!(state.pick_item_at_player());
        assert_eq!(state.money, 20);
        assert!(state.inventory.is_empty());
    }

    #[test]
    fn levels_contain_gold_and_gear_for_every_slot() {
        let mut seen = alloc::collections::BTreeSet::new();
        for seed in 0..80u64 {
            let state = DungeonState::new_with_seed(seed);
            for item in &state.items {
                seen.insert(item.kind as u8);
            }
        }
        assert!(seen.contains(&(ItemKind::Gold as u8)));
        for kind in ITEM_KINDS {
            if kind.is_gear() {
                assert!(!kind.slots().is_empty());
                assert!(!kind.name().is_empty());
            }
        }
        for slot in ALL_SLOTS {
            assert!(
                GEAR_LOOT.iter().any(|kind| kind.slots().contains(&slot)),
                "no loot exists for {}",
                slot.label()
            );
        }
        assert!(ItemKind::RingOfPower.min_depth() > ItemKind::CopperRing.min_depth());
        assert_eq!(GEAR_LOOT.len(), 71);
    }

    #[test]
    fn corner_walls_border_visible_floor_are_revealed() {
        let mut state = DungeonState::new_with_seed(5);
        state.tiles = vec![TILE_ROCK; W * H];
        // A short corridor with a wall diagonally above its far end.
        state.px = 5;
        state.py = 5;
        state.tiles[5 * W + 5] = TILE_ROOM;
        state.tiles[5 * W + 6] = TILE_ROOM;
        state.tiles[5 * W + 7] = TILE_ROOM;
        state.tiles[4 * W + 7] = TILE_WALL;
        state.monsters.clear();
        let visible = state.compute_visibility();
        assert!(visible[5 * W + 7]);
        assert!(visible[4 * W + 7], "corner wall should be visible with the floor beside it");
    }

    #[test]
    fn hidden_doors_reveal_like_walls_beside_visible_floor() {
        let mut state = DungeonState::new_with_seed(6);
        state.tiles = vec![TILE_ROCK; W * H];
        state.px = 5;
        state.py = 5;
        state.tiles[5 * W + 5] = TILE_ROOM;
        state.tiles[5 * W + 6] = TILE_ROOM;
        state.tiles[5 * W + 7] = TILE_HIDDEN_DOOR;
        state.monsters.clear();
        let visible = state.compute_visibility();
        assert!(
            visible[5 * W + 7],
            "hidden door beside visible floor is visible as a wall"
        );
        state.update_explored(&visible);
        assert!(state.explored[5 * W + 7]);
        assert_eq!(
            DungeonState::terrain_look_text(TILE_HIDDEN_DOOR),
            "A rough stone wall."
        );
    }

    #[test]
    fn walls_do_not_reveal_further_walls_without_visible_open_square() {
        let mut state = DungeonState::new_with_seed(6);
        state.tiles = vec![TILE_ROCK; W * H];
        state.px = 5;
        state.py = 5;
        state.tiles[5 * W + 5] = TILE_ROOM;
        state.tiles[5 * W + 6] = TILE_ROOM;
        state.tiles[5 * W + 7] = TILE_WALL;
        state.tiles[5 * W + 8] = TILE_WALL;
        state.monsters.clear();
        let visible = state.compute_visibility();
        assert!(visible[5 * W + 7], "wall beside visible floor is visible");
        assert!(!visible[5 * W + 8], "wall behind that wall must stay hidden");
    }

    #[test]
    fn extended_commands_run_on_enter_and_accept_unique_prefixes() {
        let mut state = DungeonState::new_with_seed(2);
        for ch in b"#qu" {
            state.handle_command_key(GameKey::Char(*ch));
        }
        assert!(!state.confirm_quit, "must not execute before Enter");
        state.handle_command_key(GameKey::Char(b'\n'));
        assert!(state.confirm_quit, "#qu<return> uniquely selects #quit");

        let mut state = DungeonState::new_with_seed(2);
        for ch in b"#d" {
            state.handle_command_key(GameKey::Char(*ch));
        }
        state.handle_command_key(GameKey::Char(b'\n'));
        let last = state.messages.last().unwrap();
        assert_eq!(last.as_slice(), b"Ambiguous command.");
        assert!(!state.confirm_quit);
    }

    #[test]
    fn gods_prayer_help_and_long_cooldown_work() {
        let mut seen = [false; God::ALL.len()];
        for seed in 0..256u64 {
            let state = DungeonState::new_with_seed(seed);
            assert_eq!(state.pray_cooldown, 0);
            assert_eq!(state.god_standing, GOD_STANDING_START);
            seen[state.god as usize] = true;
        }
        assert!(seen.iter().all(|&found| found), "{seen:?}");
        for god in God::ALL {
            assert_eq!(God::from_u8(god as u8), Some(god));
            assert!(!god.label().is_empty());
            assert!(!god.prayer_help().is_empty());
        }

        let mut fail_seed = 0u64;
        for seed in 0..1000u64 {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 100 >= PRAY_PROBLEM_HELP_CHANCE {
                fail_seed = seed;
                break;
            }
        }
        let mut state = DungeonState::new_with_seed(1);
        state.god = God::Dawnmother;
        state.rng = GameRng::new(fail_seed);
        state.hit_points = 1;
        state.poisoned_turns = 4;
        state.diseased = true;
        state.bless_turns = 0;
        assert!(state.pray());
        let expected_hp = (1 + (state.max_hp() / 2).max(12)).min(state.max_hp());
        assert_eq!(state.hit_points, expected_hp);
        assert_eq!(state.poisoned_turns, 0);
        assert!(!state.diseased);
        assert_eq!(state.bless_turns, 5);
        let wis_reduction = state.wisdom.max(0) / 2;
        let min_cooldown = (PRAY_COOLDOWN_BASE - PRAY_COOLDOWN_JITTER - wis_reduction).max(200) as u16;
        let max_cooldown = (PRAY_COOLDOWN_BASE + PRAY_COOLDOWN_JITTER - wis_reduction) as u16;
        assert!(
            (min_cooldown..=max_cooldown).contains(&state.pray_cooldown),
            "cooldown {} outside {}..={}",
            state.pray_cooldown,
            min_cooldown,
            max_cooldown
        );
        assert!(state.pray_cooldown >= 300);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Dawnmother"), "{msg}");
        assert!(msg.contains("blessed"), "{msg}");

        state.hit_points = 1;
        assert_eq!(state.god_standing, GOD_STANDING_START);
        let cooldown_before = state.pray_cooldown;
        assert!(!state.pray());
        assert_eq!(state.hit_points, 1);
        assert_eq!(
            state.pray_cooldown,
            cooldown_before + PRAY_EARLY_PENALTY_TURNS
        );
        assert_eq!(
            state.god_standing,
            GOD_STANDING_START - PRAY_EARLY_STANDING_PENALTY
        );
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("silent") && msg.contains("turns remaining"), "{msg}");
        assert!(msg.contains("penance"), "{msg}");
        assert!(msg.contains("standing"), "{msg}");

        // Cooldown rolls vary randomly and Wisdom shaves a small amount off.
        let mut roller = DungeonState::new_with_seed(3);
        let mut min_roll = u16::MAX;
        let mut max_roll = 0u16;
        roller.wisdom = 10;
        for seed in 0..64u64 {
            roller.rng = GameRng::new(seed);
            let roll = roller.roll_pray_cooldown();
            min_roll = min_roll.min(roll);
            max_roll = max_roll.max(roll);
        }
        assert!(max_roll > min_roll, "cooldown should vary randomly");
        assert!(min_roll >= 345 && max_roll <= 645);
        roller.wisdom = 10;
        roller.rng = GameRng::new(42);
        let low_wisdom = roller.roll_pray_cooldown();
        roller.wisdom = 20;
        roller.rng = GameRng::new(42);
        let high_wisdom = roller.roll_pray_cooldown();
        assert_eq!(low_wisdom - high_wisdom, 5);

        state.monsters.clear();
        state.pray_cooldown = 3;
        state.end_turn();
        assert_eq!(state.pray_cooldown, 2);
        state.end_turn();
        state.end_turn();
        assert_eq!(state.pray_cooldown, 0);

        let mut dusk = DungeonState::new_with_seed(2);
        dusk.god = God::Duskfather;
        dusk.monsters.clear();
        dusk.shield_turns = 0;
        dusk.bless_turns = 0;
        dusk.turn = 0;
        for ch in b"#pray" {
            dusk.handle_command_key(GameKey::Char(*ch));
        }
        dusk.handle_command_key(GameKey::Char(b'\n'));
        assert_eq!(dusk.turn, 1);
        assert_eq!(dusk.shield_turns, 5);
        assert_eq!(dusk.bless_turns, 5);
        assert!((300..=700).contains(&dusk.pray_cooldown));
        let msg = core::str::from_utf8(dusk.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Duskfather"), "{msg}");
    }

    #[test]
    fn prayer_may_help_with_the_biggest_problem() {
        let mut success_seed = None;
        let mut fail_seed = None;
        for seed in 0..1000u64 {
            let mut rng = GameRng::new(seed);
            let roll = rng.next_u32() % 100;
            if roll < PRAY_PROBLEM_HELP_CHANCE {
                if success_seed.is_none() {
                    success_seed = Some(seed);
                }
            } else if fail_seed.is_none() {
                fail_seed = Some(seed);
            }
            if success_seed.is_some() && fail_seed.is_some() {
                break;
            }
        }
        let success_seed = success_seed.unwrap();
        let fail_seed = fail_seed.unwrap();

        // A failed chance roll leaves the problem in place.
        let mut failed = DungeonState::new_with_seed(10);
        failed.god = God::Duskfather;
        failed.monsters.clear();
        failed.hit_points = failed.max_hp();
        failed.poisoned_turns = 0;
        failed.diseased = false;
        failed.satiety = 50;
        failed.rng = GameRng::new(fail_seed);
        assert_eq!(failed.biggest_prayer_problem(), Some(PrayerProblem::Hunger));
        assert!(failed.pray());
        assert_eq!(failed.satiety, 50);

        // Hunger: a successful roll grants a sustaining boon.
        let mut hungry = failed;
        hungry.pray_cooldown = 0;
        hungry.rng = GameRng::new(success_seed);
        assert!(hungry.pray());
        assert_eq!(hungry.satiety, MAX_SATIETY);
        let msg = core::str::from_utf8(hungry.messages.last().unwrap()).unwrap();
        assert!(msg.contains("sustaining boon"), "{msg}");

        // Low health: heals fully after the normal prayer effect.
        let mut hurt = DungeonState::new_with_seed(11);
        hurt.god = God::Duskfather;
        hurt.monsters.clear();
        hurt.hit_points = 1;
        hurt.poisoned_turns = 0;
        hurt.diseased = false;
        hurt.satiety = MAX_SATIETY;
        hurt.rng = GameRng::new(success_seed);
        assert_eq!(hurt.biggest_prayer_problem(), Some(PrayerProblem::LowHealth));
        assert!(hurt.pray());
        assert_eq!(hurt.hit_points, hurt.max_hp());
        let msg = core::str::from_utf8(hurt.messages.last().unwrap()).unwrap();
        assert!(msg.contains("wounds"), "{msg}");

        // Poison: purged.
        let mut poisoned = DungeonState::new_with_seed(12);
        poisoned.god = God::Duskfather;
        poisoned.monsters.clear();
        poisoned.hit_points = poisoned.max_hp();
        poisoned.poisoned_turns = 5;
        poisoned.diseased = false;
        poisoned.satiety = MAX_SATIETY;
        poisoned.rng = GameRng::new(success_seed);
        assert_eq!(
            poisoned.biggest_prayer_problem(),
            Some(PrayerProblem::Poison)
        );
        assert!(poisoned.pray());
        assert_eq!(poisoned.poisoned_turns, 0);
        let msg = core::str::from_utf8(poisoned.messages.last().unwrap()).unwrap();
        assert!(msg.contains("poison"), "{msg}");

        // Disease: cleansed.
        let mut diseased = DungeonState::new_with_seed(13);
        diseased.god = God::Duskfather;
        diseased.monsters.clear();
        diseased.hit_points = diseased.max_hp();
        diseased.poisoned_turns = 0;
        diseased.diseased = true;
        diseased.satiety = MAX_SATIETY;
        diseased.rng = GameRng::new(success_seed);
        assert_eq!(
            diseased.biggest_prayer_problem(),
            Some(PrayerProblem::Disease)
        );
        assert!(diseased.pray());
        assert!(!diseased.diseased);
        let msg = core::str::from_utf8(diseased.messages.last().unwrap()).unwrap();
        assert!(msg.contains("disease"), "{msg}");
    }

    #[test]
    fn mythology_gods_grant_their_prayer_boons() {
        fn last_msg(state: &DungeonState) -> &str {
            core::str::from_utf8(state.messages.last().unwrap()).unwrap()
        }
        let mut fail_seed = 0u64;
        for seed in 0..1000u64 {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 100 >= PRAY_PROBLEM_HELP_CHANCE {
                fail_seed = seed;
                break;
            }
        }
        let make = |god: God| {
            let mut state = DungeonState::new_with_seed(20);
            state.god = god;
            state.monsters.clear();
            state.rng = GameRng::new(fail_seed);
            state.tiles = vec![TILE_ROOM; W * H];
            state.px = 10;
            state.py = 10;
            state.pray_cooldown = 0;
            state
        };

        let mut zeus = make(God::Zeus);
        zeus.level = 5;
        let mut foe = Monster::new(MonsterKind::Goblin, 12, 10, 1);
        foe.hp = 200;
        foe.max_hp = 200;
        zeus.monsters.push(foe);
        assert!(zeus.pray());
        assert!(zeus.monsters[0].hp < 200);
        assert!(last_msg(&zeus).contains("Zeus"));

        let mut odin = make(God::Odin);
        odin.select_class(CharacterClass::Wizard);
        odin.rng = GameRng::new(fail_seed);
        odin.mana = 0;
        odin.light_spell_turns = 0;
        odin.bless_turns = 0;
        let max_mana = odin.max_mana();
        assert!(max_mana > 0);
        assert!(odin.pray());
        assert_eq!(odin.mana, max_mana);
        assert_eq!(odin.light_spell_turns, 20);
        assert_eq!(odin.bless_turns, 6);

        let mut ra = make(God::Ra);
        ra.hit_points = 1;
        ra.poisoned_turns = 4;
        ra.diseased = true;
        ra.light_spell_turns = 0;
        let max_hp = ra.max_hp();
        assert!(ra.pray());
        assert_eq!(ra.hit_points, (1 + ((max_hp * 30) / 100).max(8)).min(max_hp));
        assert_eq!(ra.poisoned_turns, 0);
        assert!(!ra.diseased);
        assert_eq!(ra.light_spell_turns, 20);

        let mut ishtar = make(God::Ishtar);
        let mut foe = Monster::new(MonsterKind::Goblin, 11, 10, 1);
        foe.sleep_turns = 0;
        ishtar.monsters.push(foe);
        ishtar.bless_turns = 0;
        assert!(ishtar.pray());
        assert_eq!(ishtar.monsters[0].sleep_turns, 2);
        assert_eq!(ishtar.bless_turns, 5);

        let mut hanuman = make(God::Hanuman);
        hanuman.bless_turns = 0;
        hanuman.shield_turns = 0;
        assert!(hanuman.pray());
        assert_eq!(hanuman.bless_turns, 10);
        assert_eq!(hanuman.shield_turns, 6);

        let mut amaterasu = make(God::Amaterasu);
        amaterasu.hit_points = 1;
        amaterasu.light_spell_turns = 0;
        amaterasu.bless_turns = 0;
        let max_hp = amaterasu.max_hp();
        assert!(amaterasu.pray());
        assert_eq!(
            amaterasu.hit_points,
            (1 + ((max_hp * 25) / 100).max(8)).min(max_hp)
        );
        assert_eq!(amaterasu.light_spell_turns, 30);
        assert_eq!(amaterasu.bless_turns, 6);

        let mut quetzalcoatl = make(God::Quetzalcoatl);
        quetzalcoatl.select_class(CharacterClass::Wizard);
        quetzalcoatl.rng = GameRng::new(fail_seed);
        quetzalcoatl.hit_points = 1;
        quetzalcoatl.poisoned_turns = 3;
        quetzalcoatl.diseased = true;
        quetzalcoatl.mana = 0;
        let max_hp = quetzalcoatl.max_hp();
        let max_mana = quetzalcoatl.max_mana();
        assert!(max_mana > 0);
        assert!(quetzalcoatl.pray());
        assert_eq!(
            quetzalcoatl.hit_points,
            (1 + ((max_hp * 25) / 100).max(8)).min(max_hp)
        );
        assert_eq!(quetzalcoatl.poisoned_turns, 0);
        assert!(!quetzalcoatl.diseased);
        assert_eq!(quetzalcoatl.mana, max_mana);

        let mut shango = make(God::Shango);
        let mut foe = Monster::new(MonsterKind::Goblin, 11, 10, 1);
        foe.hp = 200;
        foe.max_hp = 200;
        foe.sleep_turns = 0;
        shango.monsters.push(foe);
        shango.bless_turns = 0;
        assert!(shango.pray());
        assert!(shango.monsters[0].hp < 200);
        assert!(shango.monsters[0].sleep_turns >= 1);
        assert_eq!(shango.bless_turns, 5);

        let mut brigid = make(God::Brigid);
        brigid.hit_points = 1;
        brigid.poisoned_turns = 3;
        brigid.diseased = true;
        brigid.satiety = 10;
        let max_hp = brigid.max_hp();
        assert!(brigid.pray());
        assert_eq!(
            brigid.hit_points,
            (1 + ((max_hp * 30) / 100).max(10)).min(max_hp)
        );
        assert_eq!(brigid.poisoned_turns, 0);
        assert!(!brigid.diseased);
        assert_eq!(brigid.satiety, MAX_SATIETY);

        let mut maui = make(God::Maui);
        maui.hit_points = 1;
        maui.satiety = 10;
        maui.bless_turns = 0;
        let max_hp = maui.max_hp();
        assert!(maui.pray());
        assert_eq!(maui.hit_points, (1 + ((max_hp * 20) / 100).max(8)).min(max_hp));
        assert_eq!(maui.satiety, MAX_SATIETY);
        assert_eq!(maui.bless_turns, 6);
    }

    #[test]
    fn weapon_blessings_have_deity_specific_advantages() {
        let blessed = |god: God| {
            let mut gear = Gear::new(ItemKind::IronLongsword);
            gear.blessing = Some(god);
            gear
        };
        assert_eq!(blessed(God::Zeus).blessing_to_hit(), 1);
        assert_eq!(blessed(God::Odin).blessing_to_hit(), 0);
        assert_eq!(blessed(God::Odin).blessing_crit_bonus(), 3);
        assert!(blessed(God::Shango).blessing_stuns_on_crit());
        assert!(!blessed(God::Odin).blessing_stuns_on_crit());
        assert_eq!(
            blessed(God::Dawnmother).blessing_extra_damage(
                MonsterKind::Skeleton,
                false,
                true,
                false
            ),
            2
        );
        assert_eq!(
            blessed(God::Dawnmother).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                true,
                false
            ),
            0
        );
        assert_eq!(
            blessed(God::Duskfather).blessing_extra_damage(
                MonsterKind::Rat,
                true,
                false,
                false
            ),
            2
        );
        assert_eq!(
            blessed(God::Duskfather).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                true,
                false
            ),
            0
        );
        assert_eq!(
            blessed(God::Ishtar).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                true,
                false
            ),
            2
        );
        assert_eq!(
            blessed(God::Ishtar).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                false,
                false
            ),
            0
        );
        assert_eq!(
            blessed(God::Hanuman).blessing_extra_damage(
                MonsterKind::Ogre,
                false,
                false,
                false
            ),
            2
        );
        assert_eq!(
            blessed(God::Hanuman).blessing_extra_damage(
                MonsterKind::Troll,
                false,
                false,
                false
            ),
            2
        );
        assert_eq!(
            blessed(God::Hanuman).blessing_extra_damage(
                MonsterKind::Goblin,
                false,
                false,
                false
            ),
            0
        );
        assert_eq!(
            blessed(God::Maui).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                false,
                true
            ),
            2
        );
        assert_eq!(
            blessed(God::Maui).blessing_extra_damage(
                MonsterKind::Rat,
                false,
                false,
                false
            ),
            0
        );
        assert_eq!(blessed(God::Ra).light_radius(), 2);
        assert_eq!(Gear::new(ItemKind::IronLongsword).light_radius(), 0);
        assert_eq!(blessed(God::Brigid).blessing_kill_heal(), 2);
        assert_eq!(blessed(God::Quetzalcoatl).blessing_kill_mana(), 1);

        let mut state = DungeonState::new_with_seed(1);
        state.monsters.clear();
        let slot = GearSlot::RightHand.index();
        state.equipment[slot] = Some(Gear::new(ItemKind::IronLongsword));
        let base_ac = state.armor_class();
        state.equipment[slot] = Some(blessed(God::Amaterasu));
        assert_eq!(state.armor_class(), base_ac + 1);

        state.select_class(CharacterClass::Wizard);
        state.hit_points = 1;
        state.mana = 0;
        assert!(state.max_mana() > 0);
        state.apply_weapon_kill_blessing(Some(blessed(God::Brigid)));
        assert_eq!(state.hit_points, 3);
        state.apply_weapon_kill_blessing(Some(blessed(God::Quetzalcoatl)));
        assert_eq!(state.mana, 1);
    }

    #[test]
    fn weapon_blessings_generate_rarely_and_prayer_can_grant_one() {
        let mut blessed_count = 0usize;
        for seed in 0..2000u64 {
            let mut rng = GameRng::new(seed);
            let gear = roll_magic_bonus(ItemKind::IronLongsword, 3, &mut rng);
            if gear.blessing.is_some() {
                blessed_count += 1;
            }
        }
        assert!(blessed_count > 0);
        assert!(
            blessed_count < 500,
            "blessings should be rare, got {}",
            blessed_count
        );
        for seed in 0..500u64 {
            let mut rng = GameRng::new(seed);
            assert!(roll_magic_bonus(ItemKind::Bow, 5, &mut rng)
                .blessing
                .is_none());
            let mut rng = GameRng::new(seed);
            assert!(roll_magic_bonus(ItemKind::LeatherArmor, 5, &mut rng)
                .blessing
                .is_none());
        }

        let mut success_seed = None;
        for seed in 0..1000u64 {
            let mut rng = GameRng::new(seed);
            let _ = rng.next_u32();
            if rng.next_u32() % 100 < PRAYER_WEAPON_BLESSING_CHANCE {
                success_seed = Some(seed);
                break;
            }
        }
        let success_seed = success_seed.unwrap();
        let mut state = DungeonState::new_with_seed(7);
        state.monsters.clear();
        state.god = God::Odin;
        state.select_class(CharacterClass::Wizard);
        state.rng = GameRng::new(success_seed);
        state.hit_points = state.max_hp();
        state.satiety = MAX_SATIETY;
        state.pray_cooldown = 0;
        let slot = GearSlot::RightHand.index();
        state.equipment[slot] = Some(Gear::new(ItemKind::IronLongsword));
        assert!(state.pray());
        assert_eq!(state.equipment[slot].unwrap().blessing, Some(God::Odin));
        assert!(state.equipment[slot].unwrap().name().contains("Odin"));
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("blessed by Odin"), "{msg}");
    }

    #[test]
    fn looking_at_current_square_does_not_take_a_turn() {
        let mut state = DungeonState::new_with_seed(21);
        state.items.clear();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::Gold,
            amount: 9,
            bonus: 0, bonus_known: false,
                unique: 0,
            myth_id: 0,
        });
        state.turn = 4;
        state.describe_current_space();
        assert_eq!(state.turn, 4);
        let last = state.messages.last().unwrap();
        assert!(core::str::from_utf8(last).unwrap().contains("9 gold"));
    }

    #[test]
    fn hud_numbers_use_compact_units_and_never_wrap() {
        assert_eq!(compact_count(0), "0");
        assert_eq!(compact_count(999), "999");
        assert_eq!(compact_count(1000), "1k");
        assert_eq!(compact_count(1999), "1k");
        assert_eq!(compact_count(2000), "2k");
        assert_eq!(compact_count(999_999), "999k");
        assert_eq!(compact_count(1_000_000), "1M");
        assert_eq!(compact_count(1_999_999), "1M");
        assert_eq!(compact_count(2_000_000), "2M");
        assert_eq!(compact_count(1_234_567_890), "1B");

        let mut state = DungeonState::new_with_seed(31);
        state.turn = 123_456;
        state.money = 1_500_000;
        state.xp = 2500;
        let hud = state.format_hud();
        assert!(hud.contains("1M"), "{hud}");
        assert!(hud.contains("123k"), "{hud}");
        assert!(hud.contains("2k"), "{hud}");
        assert!(
            hud.lines().all(|line| line.len() <= 79),
            "HUD overflowed: {hud}"
        );
        assert!(hud.lines().any(|line| line.contains("STR 10  DEX 10  CON 10  INT 10  WIS 10  CHA 10")), "{hud}");

        state.turn = u64::MAX;
        state.money = u32::MAX;
        state.xp = i32::MAX;
        state.hit_points = i32::MAX;
        state.strength = i32::MAX;
        state.depth = u32::MAX;
        let hud = state.format_hud();
        assert!(
            hud.lines().all(|line| line.len() <= 79),
            "extreme HUD overflowed: {hud}"
        );
    }

    #[test]
    fn autorun_follows_corridors_and_stops_at_intersections_and_doors() {
        let mut state = DungeonState::new_with_seed(41);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 5;
        for x in 5..=10 {
            state.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (10, 5));
        assert_eq!(state.turn, 5);

        // An open side branch stops the run at the junction.
        let mut state = DungeonState::new_with_seed(41);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 5;
        for x in 5..=10 {
            state.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        state.tiles[4 * W + 8] = TILE_CORRIDOR;
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (8, 5));

        // A corner redirects a run instead of ending it.
        let mut state = DungeonState::new_with_seed(41);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 5;
        for x in 5..=8 {
            state.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        for y in 6..=8 {
            state.tiles[y * W + 8] = TILE_CORRIDOR;
        }
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (8, 8));

        // Entering a door ends the run on the door square.
        let mut state = DungeonState::new_with_seed(41);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 5;
        for x in 5..=9 {
            state.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (6, 5));
        assert_eq!(state.turn, 1);
    }

    #[test]
    fn autorun_aborts_when_hunger_stage_changes_but_not_when_already_hungry() {
        // Becoming Hungry during a run aborts it immediately with one notice.
        let mut state = DungeonState::new_with_seed(42);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 5;
        for x in 5..=15 {
            state.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        state.satiety = HUNGER_HUNGRY_AT + 2; // Normal; crosses into Hungry in 2 turns
        state.messages.clear();
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (7, 5));
        assert_eq!(state.turn, 2);
        assert_eq!(state.hunger_stage(), HungerStage::Hungry);
        let notices = state
            .messages
            .iter()
            .filter(|message| {
                core::str::from_utf8(message)
                    .map(|text| text.contains("getting hungry"))
                    .unwrap_or(false)
            })
            .count();
        assert_eq!(notices, 1, "should announce hunger exactly once");
        assert!(!state.autorunning);

        // Already Hungry when the run starts: the run continues normally and
        // does not emit repeated hunger messages.
        let mut hungry = DungeonState::new_with_seed(42);
        hungry.tiles = vec![TILE_ROCK; W * H];
        hungry.monsters.clear();
        hungry.items.clear();
        hungry.px = 5;
        hungry.py = 5;
        for x in 5..=15 {
            hungry.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        hungry.satiety = HUNGER_HUNGRY_AT - 10; // already Hungry
        hungry.messages.clear();
        hungry.autorun(1, 0);
        assert_eq!((hungry.px, hungry.py), (15, 5));
        assert_eq!(hungry.turn, 10);
        assert_eq!(hungry.hunger_stage(), HungerStage::Hungry);
        assert!(
            hungry.messages.iter().all(|message| {
                core::str::from_utf8(message)
                    .map(|text| !text.contains("hungry") && !text.contains("Hunger"))
                    .unwrap_or(true)
            }),
            "already-hungry autorun should not add hunger messages"
        );

        // Starving already: starvation still ticks, but its recurring message
        // is suppressed while autorunning.
        let mut starving = DungeonState::new_with_seed(42);
        starving.tiles = vec![TILE_ROCK; W * H];
        starving.monsters.clear();
        starving.items.clear();
        starving.px = 5;
        starving.py = 5;
        for x in 5..=15 {
            starving.tiles[5 * W + x] = TILE_CORRIDOR;
        }
        starving.satiety = 0;
        starving.messages.clear();
        starving.autorun(1, 0);
        assert_eq!((starving.px, starving.py), (15, 5));
        let gnaws = starving
            .messages
            .iter()
            .filter(|message| {
                core::str::from_utf8(message)
                    .map(|text| text.contains("Hunger gnaws"))
                    .unwrap_or(false)
            })
            .count();
        assert_eq!(gnaws, 0, "repeated starvation messages should not spam during autorun");
    }

    #[test]
    fn autorun_crosses_rooms_straight_and_reveals_fog_along_the_way() {
        let mut state = DungeonState::new_with_seed(43);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 6;
        for y in 5..=9 {
            for x in 5..=12 {
                state.tiles[y * W + x] = TILE_ROOM;
            }
        }
        state.explored = vec![false; W * H];
        state.autorun(1, 0);
        // Straight across the room until the wall, despite many side exits.
        assert_eq!((state.px, state.py), (12, 6));
        assert_eq!(state.turn, 7);
        // Every square on the path was revealed during the run.
        for x in 5..=12 {
            assert!(state.explored[6 * W + x], "square {x} was not revealed");
        }

        // Leaving a room through its door continues along the tunnel.
        let mut state = DungeonState::new_with_seed(44);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 6;
        for x in 5..=8 {
            state.tiles[6 * W + x] = TILE_ROOM;
        }
        state.tiles[6 * W + 9] = TILE_DOOR_OPEN;
        for x in 10..=13 {
            state.tiles[6 * W + x] = TILE_CORRIDOR;
        }
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (13, 6));
        assert!(state.explored[6 * W + 9]);

        // Arriving at a door from the tunnel side still stops there.
        let mut state = DungeonState::new_with_seed(44);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 6;
        for x in 5..=7 {
            state.tiles[6 * W + x] = TILE_CORRIDOR;
        }
        state.tiles[6 * W + 8] = TILE_DOOR_OPEN;
        for x in 9..=11 {
            state.tiles[6 * W + x] = TILE_ROOM;
        }
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (8, 6));
    }

    #[test]
    fn potions_stack_in_one_slot_and_carried_gear_can_be_dropped() {
        let mut state = DungeonState::new_with_seed(51);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        for _ in 0..3 {
            state.items.push(Item {
                blessing: None,
                x: state.px,
                y: state.py,
                kind: ItemKind::Potion,
                amount: 0,
            bonus: 0, bonus_known: false,
                unique: 0,
            myth_id: 0,
        });
            assert!(state.pick_item_at_player());
        }
        assert_eq!(state.total_potions(), 3);
        assert!(state.inventory.is_empty());
        assert_eq!(state.carried_len(), 1);

        state.inventory.push(Gear::new(ItemKind::SteelLongsword));
        assert!(state.drop_inventory_index(0));
        assert!(state.inventory.is_empty());
        assert!(state
            .items
            .iter()
            .any(|i| i.kind == ItemKind::SteelLongsword && i.x == state.px && i.y == state.py));

        let letter = state.potion_stacks[0].letter;
        assert!(state.drop_one_potion(letter));
        assert_eq!(state.total_potions(), 2);
    }

    #[test]
    fn autopickup_honours_all_and_symbol_sets() {
        let mut state = DungeonState::new_with_seed(61);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.money = 0;
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 7, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::Potion, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 0 , bonus_known: false, unique: 0, myth_id: 0 });

        state.options.autopickup = AutoPickup::from_text(b"$");
        assert!(state.auto_pickup_at_player());
        assert_eq!(state.money, 7);
        assert_eq!(state.total_potions(), 0);
        assert!(state.inventory.is_empty());
        assert_eq!(state.items.len(), 2);

        state.options.autopickup = AutoPickup::from_text(b"all");
        assert!(state.auto_pickup_at_player());
        assert_eq!(state.total_potions(), 1);
        assert_eq!(state.inventory.len(), 1);
        assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
        assert!(state.items.is_empty());
        assert_eq!(AutoPickup::from_text(b""), AutoPickup::Off);
        assert_eq!(AutoPickup::from_text(b"All"), AutoPickup::All);
    }

    #[test]
    fn weapons_use_their_ability_and_armor_caps_dex_ac() {
        let mut state = DungeonState::new_with_seed(71);
        state.strength = 10;
        state.dexterity = 18;
        state.wisdom = 20;
        state.level = 1;
        state.equipment = [None; SLOT_COUNT];

        // Strength weapon and finesse weapon scale from different abilities.
        state.class = CharacterClass::Warrior;
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        let longsword = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
        assert_eq!(longsword.dice, Dice::new(1, 8));
        assert_eq!(longsword.ability, 5); // STR/2
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
        let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        assert_eq!(rapier.dice, Dice::new(1, 6));
        assert_eq!(rapier.ability, 6); // DEX/3

        state.class = CharacterClass::Rogue;
        let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        assert_eq!(rapier.ability, 9); // DEX/2

        state.class = CharacterClass::Paladin;
        let rapier = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        assert_eq!(rapier.ability, 6); // DEX/3
        assert_eq!(rapier.paladin, 2); // WIS/10

        // Base AC: 10 + D&D DEX modifier (18 => +4), capped by armor weight.
        state.equipment = [None; SLOT_COUNT];
        state.class = CharacterClass::Warrior;
        assert_eq!(state.armor_class(), 14); // 10 + 4
        state.class = CharacterClass::Rogue;
        assert_eq!(state.armor_class(), 14); // standard DEX modifier for all classes
        state.class = CharacterClass::Paladin;
        assert_eq!(state.armor_class(), 16); // 10 + 4 + 20/10

        // Heavy armor removes the positive dexterity contribution entirely.
        state.class = CharacterClass::Rogue;
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
        assert_eq!(state.armor_class(), 16); // 10 + 6 plate + 0 dex
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
        assert_eq!(state.armor_class(), 16); // 10 + 4 chain + 2 capped dex
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::LeatherArmor));
        assert_eq!(state.armor_class(), 16); // 10 + 2 leather + 4 dex

        state.class = CharacterClass::Warrior;
        state.equipment = [None; SLOT_COUNT];
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.level = 1;
        state.xp = 0;
        state.hit_points = state.max_hp();
        let hp_before = state.max_hp();
        state.gain_xp(20);
        assert_eq!(state.level, 2);
        assert!(state.max_hp() >= hp_before + 4);
        state.select_class(CharacterClass::Rogue);
        assert!(!state.choosing_class);
        assert_eq!(state.class, CharacterClass::Rogue);
    }

    #[test]
    fn starting_stats_use_the_class_ranges_and_have_equal_expected_totals() {
        for class in [
            CharacterClass::Warrior,
            CharacterClass::Rogue,
            CharacterClass::Paladin,
            CharacterClass::Wizard,
            CharacterClass::Cleric,
            CharacterClass::Ranger,
            CharacterClass::Bard,
            CharacterClass::Druid,
        ] {
            let ranges = CLASS_STAT_RANGES[class as usize];
            // Twice the expected total is the sum of every low+high.
            let twice_expected_total: i32 = ranges.iter().map(|&(lo, hi)| lo + hi).sum();
            assert_eq!(twice_expected_total, 128, "{class:?}");
            let mut seen = [[false; 3]; 6];
            let mut first = None;
            let mut different = false;
            for seed in 0..80u64 {
                let mut state = DungeonState::new_with_seed(seed);
                state.select_class(class);
                let stats = [
                    state.strength,
                    state.dexterity,
                    state.constitution,
                    state.intelligence,
                    state.wisdom,
                    state.charisma,
                ];
                for (index, value) in stats.iter().enumerate() {
                    let (low, high) = ranges[index];
                    assert!(value >= &low && value <= &high, "{class:?} stat {index} = {value}");
                    seen[index][(*value - low) as usize] = true;
                }
                assert_eq!(state.hit_points, state.max_hp());
                if first.is_none() {
                    first = Some(stats);
                } else if first != Some(stats) {
                    different = true;
                }
            }
            assert!(different, "stats should vary between games for {class:?}");
            assert!(seen.iter().all(|values| values.iter().all(|seen| *seen)));
        }
    }

    #[test]
    fn odd_levels_from_three_grant_one_ability_point() {
        let stats = |state: &DungeonState| {
            [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ]
        };
        let mut state = DungeonState::new_with_seed(42);
        state.select_class(CharacterClass::Warrior);
        let start = stats(&state);
        state.gain_xp(20);
        assert_eq!(state.level, 2);
        assert_eq!(stats(&state), start, "level 2 grants no ability point");

        state.gain_xp(60);
        assert_eq!(state.level, 3);
        let level3 = stats(&state);
        let changed: Vec<usize> = (0..6).filter(|&index| level3[index] != start[index]).collect();
        assert_eq!(changed.len(), 1, "level 3 should raise exactly one ability");
        let chosen = changed[0];
        assert_eq!(level3[chosen], start[chosen] + 1);
        for index in 0..6 {
            if index != chosen {
                assert_eq!(level3[index], start[index]);
            }
        }
        assert_eq!(level3.iter().sum::<i32>(), start.iter().sum::<i32>() + 1);
        assert!(last_message(&state).contains("increases to"));

        state.gain_xp(DungeonState::xp_for_next_level(3) - state.xp);
        assert_eq!(state.level, 4);
        assert_eq!(stats(&state), level3, "level 4 grants no ability point");
        state.gain_xp(DungeonState::xp_for_next_level(4) - state.xp);
        assert_eq!(state.level, 5);
        assert_eq!(stats(&state).iter().sum::<i32>(), level3.iter().sum::<i32>() + 1);
    }

    #[test]
    fn lower_abilities_are_more_likely_to_increase_on_level_up() {
        let mut state = DungeonState::new_with_seed(43);
        state.select_class(CharacterClass::Warrior);
        let ranges = CLASS_STAT_RANGES[CharacterClass::Warrior as usize];
        let mut picks = [0u32; 6];
        for seed in 0..1200u64 {
            // STR sits at the bottom of its range (weight 3); every other
            // ability sits at the top (weight 1).
            state.strength = ranges[0].0;
            state.dexterity = ranges[1].1;
            state.constitution = ranges[2].1;
            state.intelligence = ranges[3].1;
            state.wisdom = ranges[4].1;
            state.charisma = ranges[5].1;
            let before = [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ];
            state.rng = GameRng::new(seed ^ 0xA11C_E5);
            state.grant_level_ability_increase();
            let after = [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ];
            let chosen = (0..6).find(|&index| after[index] == before[index] + 1).unwrap();
            picks[chosen] += 1;
        }
        assert!(
            picks[0] > picks[1] * 2,
            "bottom-of-range STR should be much more likely than top-of-range DEX: {picks:?}"
        );

        // At or above the range ceiling every ability still has a chance to
        // rise; there is no hard cap.
        let mut capped_picks = [0u32; 6];
        for seed in 0..600u64 {
            state.strength = ranges[0].1 + 1;
            state.dexterity = ranges[1].1 + 1;
            state.constitution = ranges[2].1 + 1;
            state.intelligence = ranges[3].1 + 1;
            state.wisdom = ranges[4].1 + 1;
            state.charisma = ranges[5].1 + 1;
            let total_before: i32 = [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ]
            .iter()
            .sum();
            state.rng = GameRng::new(seed ^ 0xB0B0);
            state.grant_level_ability_increase();
            let after = [
                state.strength,
                state.dexterity,
                state.constitution,
                state.intelligence,
                state.wisdom,
                state.charisma,
            ];
            assert_eq!(after.iter().sum::<i32>(), total_before + 1);
            capped_picks[(0..6).find(|&index| after[index] > ranges[index].1 + 1).unwrap()] += 1;
        }
        assert!(capped_picks.iter().all(|count| *count > 0), "{capped_picks:?}");
    }

    #[test]
    fn rogue_and_ranger_start_with_class_weapons() {
        let mut rogue = DungeonState::new_with_seed(160);
        rogue.select_class(CharacterClass::Rogue);
        assert_eq!(
            rogue.equipment[GearSlot::RightHand.index()].unwrap().kind,
            ItemKind::RustyDagger
        );
        assert_eq!(
            rogue.equipment[GearSlot::LeftHand.index()].unwrap().kind,
            ItemKind::Lantern
        );
        assert_ne!(
            rogue.equipment[GearSlot::RightHand.index()].unwrap().letter,
            rogue.equipment[GearSlot::LeftHand.index()].unwrap().letter
        );

        let mut ranger = DungeonState::new_with_seed(161);
        ranger.select_class(CharacterClass::Ranger);
        assert_eq!(
            ranger.equipment[GearSlot::RightHand.index()].unwrap().kind,
            ItemKind::ShortBow
        );
        assert_eq!(
            ranger.equipment[GearSlot::LeftHand.index()].unwrap().kind,
            ItemKind::Lantern
        );

        let mut warrior = DungeonState::new_with_seed(162);
        warrior.select_class(CharacterClass::Warrior);
        assert!(warrior.equipment[GearSlot::RightHand.index()].is_none());
    }

    #[test]
    fn wizard_intelligence_controls_mana_pool_and_scales_with_level() {
        let mut state = DungeonState::new_with_seed(270);
        state.select_class(CharacterClass::Wizard);
        assert_eq!(state.class.label(), "Wizard");
        assert_eq!(state.class.short_label(), "WIZ");
        assert_eq!(CharacterClass::from_u8(3), Some(CharacterClass::Wizard));
        assert!((15..=17).contains(&state.intelligence));
        assert_eq!(state.max_mana(), state.intelligence * 2);
        assert_eq!(state.mana, state.max_mana());
        let hud = state.format_hud();
        assert!(hud.contains(&alloc::format!(
            "MP {}/{}",
            state.mana, state.max_mana()
        )), "{hud}");
        assert!(hud.contains("Wizard"), "{hud}");
        assert!(hud.contains(&alloc::format!(
            "STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {}",
            state.strength,
            state.dexterity,
            state.constitution,
            state.intelligence,
            state.wisdom,
            state.charisma
        )), "{hud}");

        let base_mana = state.max_mana();
        state.intelligence += 2;
        assert_eq!(state.max_mana(), base_mana + 4);

        let mut level_state = DungeonState::new_with_seed(271);
        level_state.select_class(CharacterClass::Wizard);
        let base = level_state.max_mana();
        level_state.gain_xp(20);
        assert_eq!(level_state.level, 2);
        assert_eq!(level_state.max_mana(), base + 4);
        assert_eq!(level_state.mana, base + 4);
        level_state.mana = level_state.max_mana() - 10;
        let before = level_state.mana;
        level_state.gain_xp(60);
        assert_eq!(level_state.level, 3);
        assert_eq!(level_state.mana, before + 4);

        let mut warrior = DungeonState::new_with_seed(272);
        warrior.select_class(CharacterClass::Warrior);
        assert_eq!(warrior.max_mana(), 0);
        assert_eq!(warrior.mana, 0);
        assert!(!warrior.format_hud().contains("MP "));

        let mut picking = DungeonState::new_with_seed(273);
        assert!(picking.choosing_class);
        tick_keys(&mut picking, b"z");
        assert!(!picking.choosing_class);
        assert_eq!(picking.class, CharacterClass::Wizard);
        assert_eq!(picking.mana, picking.max_mana());
    }

    #[test]
    fn paladin_has_a_small_mana_pool_and_healing_spell() {
        let mut state = DungeonState::new_with_seed(280);
        state.select_class(CharacterClass::Paladin);
        assert!((12..=15).contains(&state.wisdom));
        assert_eq!(state.max_mana(), state.wisdom);
        assert_eq!(state.mana, state.max_mana());
        let hud = state.format_hud();
        assert!(hud.contains("MP "), "{hud}");
        assert!(hud.contains("Paladin"), "{hud}");
        assert!(hud.contains(&alloc::format!(
            "MP {}/{}",
            state.mana, state.max_mana()
        )), "{hud}");

        let base_mana = state.max_mana();
        state.gain_xp(20);
        assert_eq!(state.level, 2);
        assert_eq!(state.max_mana(), base_mana + 2);
        assert_eq!(state.mana, base_mana + 2);

        let mut heal_state = DungeonState::new_with_seed(281);
        heal_state.select_class(CharacterClass::Paladin);
        heal_state.monsters.clear();
        heal_state.items.clear();
        heal_state.equipment = [None; SLOT_COUNT];
        heal_state.hit_points = 1;
        heal_state.mana = heal_state.max_mana();
        let wisdom = heal_state.wisdom;
        let mana_before = heal_state.mana;
        let turn_before = heal_state.turn;
        tick_keys(&mut heal_state, b"c");
        assert!(matches!(heal_state.item_prompt, Some(ItemPrompt::CastSpell)));
        let (lines, _) = heal_state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("h Heal")));
        tick_keys(&mut heal_state, b"h");
        assert!(heal_state.item_prompt.is_none());
        assert_eq!(heal_state.mana, mana_before - HEAL_SPELL_COST);
        assert_eq!(heal_state.hit_points, 1 + 8 + wisdom / 2);
        assert_eq!(heal_state.turn, turn_before + 1);
        let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("healing spell restores"), "{msg}");

        // Full health refuses the spell without spending mana or a turn.
        heal_state.hit_points = heal_state.max_hp();
        let mana_before = heal_state.mana;
        let turn_before = heal_state.turn;
        assert!(!heal_state.cast_heal_spell());
        assert_eq!(heal_state.mana, mana_before);
        assert_eq!(heal_state.turn, turn_before);
        let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("full health"), "{msg}");

        // Low mana refuses the spell.
        heal_state.hit_points = 1;
        heal_state.mana = HEAL_SPELL_COST - 1;
        assert!(!heal_state.cast_heal_spell());
        assert_eq!(heal_state.hit_points, 1);
        assert_eq!(heal_state.mana, HEAL_SPELL_COST - 1);
        let msg = core::str::from_utf8(heal_state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Not enough mana"), "{msg}");

        let mut wizard = DungeonState::new_with_seed(282);
        wizard.select_class(CharacterClass::Wizard);
        wizard.hit_points = 1;
        wizard.mana = wizard.max_mana();
        let mana_before = wizard.mana;
        let turn_before = wizard.turn;
        tick_keys(&mut wizard, b"c");
        tick_keys(&mut wizard, b"h");
        assert_eq!(wizard.hit_points, 1);
        assert_eq!(wizard.mana, mana_before);
        assert_eq!(wizard.turn, turn_before);
        let msg = core::str::from_utf8(wizard.messages.last().unwrap()).unwrap();
        assert!(msg.contains("do not know"), "{msg}");

        let mut paladin = DungeonState::new_with_seed(283);
        paladin.select_class(CharacterClass::Paladin);
        paladin.tiles = vec![TILE_ROOM; W * H];
        paladin.lit = vec![true; W * H];
        paladin.monsters.clear();
        paladin.px = 10;
        paladin.py = 10;
        paladin.monsters.push(Monster {
            x: 13,
            y: 10,
            hp: 10,
            max_hp: 10,
            attack: 0,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Skeleton,
        });
        let mana_before = paladin.mana;
        tick_keys(&mut paladin, b"c");
        tick_keys(&mut paladin, b"m");
        assert_eq!(paladin.mana, mana_before);
        let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
        assert!(msg.contains("do not know"), "{msg}");
    }

    #[test]
    fn wizard_and_paladin_regenerate_mana_from_their_casting_stat() {
        let mut wizard = DungeonState::new_with_seed(284);
        wizard.select_class(CharacterClass::Wizard);
        wizard.monsters.clear();
        wizard.intelligence = 12;
        let period_int_12 = wizard.mana_regeneration_period();
        wizard.intelligence = 24;
        let period_int_24 = wizard.mana_regeneration_period();
        assert!(period_int_24 < period_int_12);
        assert!(period_int_12 >= 2);
        let period = wizard.mana_regeneration_period() as u64;
        wizard.mana = wizard.max_mana() - 5;
        let before = wizard.mana;
        wizard.turn = period - 1;
        wizard.end_turn();
        assert_eq!(wizard.mana, before + 1);
        wizard.mana = wizard.max_mana();
        wizard.turn = period - 1;
        wizard.end_turn();
        assert_eq!(wizard.mana, wizard.max_mana());

        let mut paladin = DungeonState::new_with_seed(285);
        paladin.select_class(CharacterClass::Paladin);
        paladin.monsters.clear();
        paladin.wisdom = 10;
        let period_wis_10 = paladin.mana_regeneration_period();
        paladin.wisdom = 20;
        let period_wis_20 = paladin.mana_regeneration_period();
        assert!(period_wis_20 < period_wis_10);
        assert!(period_wis_20 >= 3);
        let period = paladin.mana_regeneration_period() as u64;
        paladin.mana = paladin.max_mana() - 5;
        let before = paladin.mana;
        paladin.turn = period - 1;
        paladin.end_turn();
        assert_eq!(paladin.mana, before + 1);

        let mut cleric = DungeonState::new_with_seed(287);
        cleric.select_class(CharacterClass::Cleric);
        cleric.monsters.clear();
        cleric.wisdom = 12;
        let period_wis_12 = cleric.mana_regeneration_period();
        cleric.wisdom = 24;
        let period_wis_24 = cleric.mana_regeneration_period();
        assert!(period_wis_24 < period_wis_12);
        let period = cleric.mana_regeneration_period() as u64;
        cleric.mana = cleric.max_mana() - 5;
        let before = cleric.mana;
        cleric.turn = period - 1;
        cleric.end_turn();
        assert_eq!(cleric.mana, before + 1);

        let mut warrior = DungeonState::new_with_seed(286);
        warrior.select_class(CharacterClass::Warrior);
        warrior.monsters.clear();
        assert_eq!(warrior.mana_regeneration_period(), 0);
        warrior.turn = 9;
        warrior.end_turn();
        assert_eq!(warrior.mana, 0);
    }

    #[test]
    fn wizard_magic_missile_spends_mana_and_grows_with_level() {
        let mut state = DungeonState::new_with_seed(274);
        state.select_class(CharacterClass::Wizard);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 10;
        state.py = 10;
        state.level = 1;
        state.mana = state.max_mana();
        state.monsters.push(Monster {
            x: 13,
            y: 10,
            hp: 100,
            max_hp: 100,
            attack: 0,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Skeleton,
        });

        tick_keys(&mut state, b"c");
        assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
        let (lines, _) = state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("Cast which spell")));
        tick_keys(&mut state, b"m");
        assert!(matches!(state.item_prompt, Some(ItemPrompt::MagicMissileTarget)));
        let mana_before = state.mana;
        let hp_before = state.monsters[0].hp;
        let turn_before = state.turn;
        tick_keys(&mut state, b"l");
        assert!(state.item_prompt.is_none());
        assert_eq!(state.mana, mana_before - MAGIC_MISSILE_COST);
        let damage = hp_before - state.monsters[0].hp;
        let int_bonus = state.intelligence.max(0) / 4;
        assert!(
            (2 + int_bonus..=5 + int_bonus).contains(&damage),
            "level 1 magic missile dealt {damage}"
        );
        assert_eq!(state.turn, turn_before + 1);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("magic missile hits the skeleton"), "{msg}");

        // Missing in a direction costs no mana and takes no turn.
        let mana_before = state.mana;
        let hp_before = state.monsters[0].hp;
        let turn_before = state.turn;
        tick_keys(&mut state, b"c");
        tick_keys(&mut state, b"m");
        tick_keys(&mut state, b"h");
        assert_eq!(state.mana, mana_before);
        assert_eq!(state.monsters[0].hp, hp_before);
        assert_eq!(state.turn, turn_before);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no visible target"), "{msg}");

        // A wall between wizard and monster blocks the spell.
        state.tiles[10 * W + 12] = TILE_WALL;
        let mana_before = state.mana;
        assert!(!state.cast_magic_missile(1, 0));
        assert_eq!(state.mana, mana_before);
        state.tiles[10 * W + 12] = TILE_ROOM;

        // Damage grows with wizard level.
        state.level = 5;
        state.mana = state.max_mana();
        let hp_before = state.monsters[0].hp;
        assert!(state.cast_magic_missile(1, 0));
        let damage = hp_before - state.monsters[0].hp;
        let int_bonus = state.intelligence.max(0) / 4;
        assert!(
            (6 + int_bonus..=9 + int_bonus).contains(&damage),
            "level 5 magic missile dealt {damage}"
        );

        // Low mana refuses the spell.
        state.mana = MAGIC_MISSILE_COST - 1;
        let hp_before = state.monsters[0].hp;
        assert!(!state.cast_magic_missile(1, 0));
        assert_eq!(state.monsters[0].hp, hp_before);
        assert_eq!(state.mana, MAGIC_MISSILE_COST - 1);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Not enough mana"), "{msg}");

        // A killing magic missile follows the normal death/loot path.
        state.monsters[0].hp = 1;
        state.mana = state.max_mana();
        let xp_before = state.xp;
        assert!(state.cast_magic_missile(1, 0));
        assert!(!state.monsters[0].is_alive());
        assert!(state.xp > xp_before);

        let mut warrior = DungeonState::new_with_seed(275);
        warrior.select_class(CharacterClass::Warrior);
        warrior.tiles = vec![TILE_ROOM; W * H];
        warrior.lit = vec![true; W * H];
        warrior.monsters.clear();
        warrior.px = 10;
        warrior.py = 10;
        warrior.mana = 10;
        warrior.monsters.push(Monster {
            x: 13,
            y: 10,
            hp: 10,
            max_hp: 10,
            attack: 0,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Skeleton,
        });
        assert!(!warrior.cast_magic_missile(1, 0));
        assert_eq!(warrior.mana, 10);
        let msg = core::str::from_utf8(warrior.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Only wizards"), "{msg}");
    }

    #[test]
    fn cleric_has_wisdom_mana_and_heal_cure_spells() {
        let mut picked = DungeonState::new_with_seed(290);
        tick_keys(&mut picked, b"c");
        assert!(!picked.choosing_class);
        assert_eq!(picked.class, CharacterClass::Cleric);

        let mut state = DungeonState::new_with_seed(291);
        state.select_class(CharacterClass::Cleric);
        assert_eq!(state.class.label(), "Cleric");
        assert_eq!(state.class.short_label(), "CLR");
        assert_eq!(CharacterClass::from_u8(4), Some(CharacterClass::Cleric));
        assert!((12..=15).contains(&state.wisdom));
        assert_eq!(state.max_mana(), state.wisdom * 2);
        assert_eq!(state.mana, state.max_mana());
        let base_mana = state.max_mana();
        state.wisdom += 1;
        assert_eq!(state.max_mana(), base_mana + 2);
        state.wisdom -= 1;
        let hud = state.format_hud();
        assert!(hud.contains("Cleric"), "{hud}");
        assert!(hud.contains("MP "), "{hud}");

        let base_mana = state.max_mana();
        state.gain_xp(20);
        assert_eq!(state.level, 2);
        assert_eq!(state.max_mana(), base_mana + 4);
        assert_eq!(state.mana, base_mana + 4);

        let mut heal = DungeonState::new_with_seed(292);
        heal.select_class(CharacterClass::Cleric);
        heal.monsters.clear();
        heal.items.clear();
        heal.equipment = [None; SLOT_COUNT];
        heal.hit_points = 1;
        heal.mana = heal.max_mana();
        let wisdom = heal.wisdom;
        let mana_before = heal.mana;
        tick_keys(&mut heal, b"c");
        tick_keys(&mut heal, b"h");
        assert_eq!(heal.mana, mana_before - HEAL_SPELL_COST);
        assert_eq!(heal.hit_points, 1 + 8 + wisdom / 2);
        let msg = core::str::from_utf8(heal.messages.last().unwrap()).unwrap();
        assert!(msg.contains("healing spell restores"), "{msg}");

        let mut cures = DungeonState::new_with_seed(293);
        cures.select_class(CharacterClass::Cleric);
        cures.monsters.clear();
        cures.items.clear();
        cures.diseased = true;
        let mana_before = cures.mana;
        let turn_before = cures.turn;
        tick_keys(&mut cures, b"c");
        tick_keys(&mut cures, b"d");
        assert!(!cures.diseased);
        assert_eq!(cures.mana, mana_before - CURE_DISEASE_COST);
        assert_eq!(cures.turn, turn_before + 1);
        let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
        assert!(msg.contains("disease is cured"), "{msg}");

        // Cure Disease does nothing when healthy.
        let mana_before = cures.mana;
        let turn_before = cures.turn;
        tick_keys(&mut cures, b"c");
        tick_keys(&mut cures, b"d");
        assert_eq!(cures.mana, mana_before);
        assert_eq!(cures.turn, turn_before);
        let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
        assert!(msg.contains("not diseased"), "{msg}");

        cures.poisoned_turns = 4;
        let mana_before = cures.mana;
        let turn_before = cures.turn;
        tick_keys(&mut cures, b"c");
        tick_keys(&mut cures, b"p");
        assert_eq!(cures.poisoned_turns, 0);
        assert_eq!(cures.mana, mana_before - CURE_POISON_COST);
        assert_eq!(cures.turn, turn_before + 1);
        let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
        assert!(msg.contains("poison leaves your body"), "{msg}");

        // Cure Poison does nothing when not poisoned.
        let mana_before = cures.mana;
        let turn_before = cures.turn;
        tick_keys(&mut cures, b"c");
        tick_keys(&mut cures, b"p");
        assert_eq!(cures.mana, mana_before);
        assert_eq!(cures.turn, turn_before);

        // Low mana refuses Cure Disease.
        cures.diseased = true;
        cures.mana = CURE_DISEASE_COST - 1;
        tick_keys(&mut cures, b"c");
        tick_keys(&mut cures, b"d");
        assert!(cures.diseased);
        assert_eq!(cures.mana, CURE_DISEASE_COST - 1);
        let msg = core::str::from_utf8(cures.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Not enough mana"), "{msg}");

        // A Paladin knows neither cure spell.
        let mut paladin = DungeonState::new_with_seed(294);
        paladin.select_class(CharacterClass::Paladin);
        paladin.monsters.clear();
        paladin.diseased = true;
        paladin.poisoned_turns = 3;
        let mana_before = paladin.mana;
        tick_keys(&mut paladin, b"c");
        tick_keys(&mut paladin, b"d");
        assert!(paladin.diseased);
        assert_eq!(paladin.mana, mana_before);
        let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
        assert!(msg.contains("do not know"), "{msg}");
    }

    #[test]
    fn smite_unlocks_for_clerics_at_3_and_paladins_at_5_with_less_paladin_damage() {
        let setup = |class: CharacterClass, level: u32, seed: u64| {
            let mut state = DungeonState::new_with_seed(seed);
            state.select_class(class);
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.monsters.clear();
            state.items.clear();
            state.equipment = [None; SLOT_COUNT];
            state.px = 10;
            state.py = 10;
            state.level = level;
            state.mana = state.max_mana();
            state.monsters.push(Monster {
                x: 11,
                y: 10,
                hp: 100,
                max_hp: 100,
                attack: 0,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
                name_id: 0,
                legend_id: 0,
                kind: MonsterKind::Ogre,
            });
            state
        };

        let mut cleric2 = setup(CharacterClass::Cleric, 2, 295);
        assert!(!cleric2.has_smite());
        tick_keys(&mut cleric2, b"c");
        let raw = core::str::from_utf8(cleric2.messages.last().unwrap()).unwrap();
        assert!(!raw.contains("Smite"), "{raw}");
        let mana_before = cleric2.mana;
        tick_keys(&mut cleric2, b"s");
        assert_eq!(cleric2.mana, mana_before);
        let msg = core::str::from_utf8(cleric2.messages.last().unwrap()).unwrap();
        assert!(msg.contains("not learned Smite"), "{msg}");

        let mut cleric3 = setup(CharacterClass::Cleric, 3, 296);
        assert!(cleric3.has_smite());
        tick_keys(&mut cleric3, b"c");
        let raw = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
        assert!(raw.contains("Smite"), "{raw}");
        tick_keys(&mut cleric3, b"s");
        assert!(matches!(cleric3.item_prompt, Some(ItemPrompt::SmiteTarget)));
        let mana_before = cleric3.mana;
        let turn_before = cleric3.turn;
        tick_keys(&mut cleric3, b"l");
        assert_eq!(cleric3.turn, turn_before + 1);
        assert_eq!(cleric3.mana, mana_before - SMITE_SPELL_COST);
        let cleric_damage = 100 - cleric3.monsters[0].hp;
        assert!(
            (5..=15).contains(&cleric_damage),
            "cleric level 3 smite damage {cleric_damage}"
        );
        let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
        assert!(msg.contains("holy damage"), "{msg}");

        // Smite needs an adjacent target and does not spend mana or a turn
        // when aimed at empty space.
        let mana_before = cleric3.mana;
        let turn_before = cleric3.turn;
        tick_keys(&mut cleric3, b"c");
        tick_keys(&mut cleric3, b"s");
        tick_keys(&mut cleric3, b"h");
        assert_eq!(cleric3.mana, mana_before);
        assert_eq!(cleric3.turn, turn_before);
        let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no adjacent enemy"), "{msg}");

        // Skeleton vulnerability to holy doubles Smite damage.
        cleric3.monsters[0].kind = MonsterKind::Skeleton;
        cleric3.monsters[0].hp = 100;
        cleric3.mana = cleric3.max_mana();
        assert!(cleric3.cast_smite(1, 0));
        let skeleton_damage = 100 - cleric3.monsters[0].hp;
        assert!(
            (10..=30).contains(&skeleton_damage) && skeleton_damage % 2 == 0,
            "skeleton smite damage {skeleton_damage}"
        );
        let msg = core::str::from_utf8(cleric3.messages.last().unwrap()).unwrap();
        assert!(msg.contains("vulnerable to holy damage"), "{msg}");

        let mut paladin4 = setup(CharacterClass::Paladin, 4, 297);
        assert!(!paladin4.has_smite());
        tick_keys(&mut paladin4, b"c");
        let raw = core::str::from_utf8(paladin4.messages.last().unwrap()).unwrap();
        assert!(!raw.contains("Smite"), "{raw}");
        tick_keys(&mut paladin4, b"s");
        let msg = core::str::from_utf8(paladin4.messages.last().unwrap()).unwrap();
        assert!(msg.contains("level 5"), "{msg}");

        let mut paladin5 = setup(CharacterClass::Paladin, 5, 298);
        assert!(paladin5.has_smite());
        tick_keys(&mut paladin5, b"c");
        let raw = core::str::from_utf8(paladin5.messages.last().unwrap()).unwrap();
        assert!(raw.contains("Smite"), "{raw}");
        tick_keys(&mut paladin5, b"s");
        let mana_before = paladin5.mana;
        tick_keys(&mut paladin5, b"l");
        assert_eq!(paladin5.mana, mana_before - SMITE_SPELL_COST);
        let paladin_damage = 100 - paladin5.monsters[0].hp;
        assert!(
            (3..=8).contains(&paladin_damage),
            "paladin level 5 smite damage {paladin_damage}"
        );
        assert!(
            paladin_damage <= 8 && cleric_damage >= 5 && paladin_damage < 15,
            "paladin smite should be weaker than cleric smite ({paladin_damage} vs {cleric_damage})"
        );
    }

    fn spell_combat_state(seed: u64, class: CharacterClass, level: u32) -> DungeonState {
        let mut state = DungeonState::new_with_seed(seed);
        state.select_class(class);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 10;
        state.py = 10;
        state.level = level;
        state.mana = state.max_mana();
        state
    }

    fn push_test_monster(state: &mut DungeonState, x: usize, y: usize, kind: MonsterKind, hp: i32) {
        state.monsters.push(Monster {
            x,
            y,
            hp,
            max_hp: hp,
            attack: 4,
            energy: 0,
            sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind,
        });
    }

    #[test]
    fn wizard_firebolt_respects_fire_immunity_and_targeting() {
        let mut state = spell_combat_state(300, CharacterClass::Wizard, 1);
        push_test_monster(&mut state, 14, 10, MonsterKind::Ogre, 100);
        let mana_before = state.mana;
        assert!(state.cast_firebolt(1, 0));
        assert_eq!(state.mana, mana_before - FIREBOLT_COST);
        let damage = 100 - state.monsters[0].hp;
        let int_bonus = state.intelligence.max(0) / 3;
        assert!(
            (1 + int_bonus..=6 + int_bonus).contains(&damage),
            "level 1 firebolt dealt {damage}"
        );
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("firebolt hits the ogre"), "{msg}");
        assert!(msg.contains("fire damage"), "{msg}");

        let mana_before = state.mana;
        let hp_before = state.monsters[0].hp;
        assert!(!state.cast_firebolt(-1, 0));
        assert_eq!(state.mana, mana_before);
        assert_eq!(state.monsters[0].hp, hp_before);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no visible target"), "{msg}");

        state.monsters[0].kind = MonsterKind::FireImp;
        state.monsters[0].hp = 100;
        state.mana = state.max_mana();
        let mana_before = state.mana;
        assert!(state.cast_firebolt(1, 0));
        assert_eq!(state.monsters[0].hp, 100);
        assert_eq!(state.mana, mana_before - FIREBOLT_COST);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("immune to fire damage"), "{msg}");

        state.monsters[0].kind = MonsterKind::FrostTroll;
        state.mana = state.max_mana();
        assert!(state.cast_firebolt(1, 0));
        let damage = 100 - state.monsters[0].hp;
        let int_bonus = state.intelligence.max(0) / 3;
        assert!(
            ((1 + int_bonus) * 2..=(6 + int_bonus) * 2).contains(&damage) && damage % 2 == 0,
            "fire-vulnerable firebolt dealt {damage}"
        );
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("vulnerable to fire damage"), "{msg}");
    }

    #[test]
    fn wizard_shield_sleep_blink_and_drain_life_work() {
        // Shield: +4 AC for 4 turns.
        let mut state = spell_combat_state(301, CharacterClass::Wizard, 2);
        let base_ac = state.armor_class();
        let mana_before = state.mana;
        assert!(state.cast_shield_spell());
        assert_eq!(state.mana, mana_before - SHIELD_COST);
        assert_eq!(state.shield_turns, SHIELD_DURATION);
        assert_eq!(state.armor_class(), base_ac + 4);
        for _ in 0..SHIELD_DURATION {
            state.end_turn();
        }
        assert_eq!(state.shield_turns, 0);
        assert_eq!(state.armor_class(), base_ac);

        // Sleep: target falls asleep, skips turns, and wakes when damaged.
        let mut sleep = spell_combat_state(302, CharacterClass::Wizard, 3);
        push_test_monster(&mut sleep, 14, 10, MonsterKind::Ogre, 100);
        let mana_before = sleep.mana;
        assert!(sleep.cast_sleep(1, 0));
        assert_eq!(sleep.mana, mana_before - SLEEP_COST);
        assert_eq!(sleep.monsters[0].sleep_turns, 3 + 3 / 2);
        let msg = core::str::from_utf8(sleep.messages.last().unwrap()).unwrap();
        assert!(msg.contains("falls asleep"), "{msg}");
        sleep.hit_points = 100;
        sleep.monsters[0].x = 11;
        sleep.monster_turn(0);
        assert_eq!(sleep.hit_points, 100, "sleeping monster must skip its action");
        assert_eq!(sleep.monsters[0].sleep_turns, 3 + 3 / 2 - 1);
        sleep.monsters[0].x = 14;
        sleep.mana = sleep.max_mana();
        sleep.rng = rng_with_first_d20(20);
        assert!(sleep.cast_firebolt(1, 0));
        assert_eq!(sleep.monsters[0].sleep_turns, 0, "damage should wake the monster");

        // Blink: moves up to 6 spaces, stops before walls/monsters, and
        // fizzles for free when blocked.
        let mut blink = spell_combat_state(303, CharacterClass::Wizard, 4);
        let mana_before = blink.mana;
        assert!(blink.cast_blink(1, 0));
        assert_eq!((blink.px, blink.py), (16, 10));
        assert_eq!(blink.mana, mana_before - BLINK_COST);
        blink.px = 10;
        blink.py = 10;
        blink.mana = blink.max_mana();
        push_test_monster(&mut blink, 13, 10, MonsterKind::Ogre, 100);
        assert!(blink.cast_blink(1, 0));
        assert_eq!((blink.px, blink.py), (12, 10));
        blink.monsters.clear();
        blink.px = 10;
        blink.py = 10;
        blink.tiles[10 * W + 11] = TILE_WALL;
        let mana_before = blink.mana;
        assert!(!blink.cast_blink(1, 0));
        assert_eq!((blink.px, blink.py), (10, 10));
        assert_eq!(blink.mana, mana_before);
        let msg = core::str::from_utf8(blink.messages.last().unwrap()).unwrap();
        assert!(msg.contains("fizzles"), "{msg}");

        // Drain Life: necrotic damage heals half the actual damage dealt.
        let mut drain = spell_combat_state(304, CharacterClass::Wizard, 5);
        push_test_monster(&mut drain, 11, 10, MonsterKind::Ogre, 100);
        drain.hit_points = 1;
        let max_hp = drain.max_hp();
        let mana_before = drain.mana;
        assert!(drain.cast_drain_life(1, 0));
        assert_eq!(drain.mana, mana_before - DRAIN_LIFE_COST);
        let damage = 100 - drain.monsters[0].hp;
        assert!((7..=17).contains(&damage), "level 5 drain life dealt {damage}");
        let expected_heal = (damage / 2).max(1).min(max_hp - 1);
        assert_eq!(drain.hit_points, 1 + expected_heal);
        let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
        assert!(msg.contains("drain life hits the ogre"), "{msg}");
        assert!(msg.contains("restoring"), "{msg}");

        drain.monsters[0].kind = MonsterKind::Wraith;
        drain.monsters[0].hp = 100;
        drain.hit_points = 1;
        drain.mana = drain.max_mana();
        assert!(drain.cast_drain_life(1, 0));
        assert_eq!(drain.monsters[0].hp, 100);
        assert_eq!(drain.hit_points, 1);
        let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
        assert!(msg.contains("immune to necrotic damage"), "{msg}");

        drain.monsters.clear();
        drain.mana = drain.max_mana();
        let mana_before = drain.mana;
        assert!(!drain.cast_drain_life(1, 0));
        assert_eq!(drain.mana, mana_before);
        let msg = core::str::from_utf8(drain.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no adjacent enemy"), "{msg}");
    }

    #[test]
    fn cleric_sacred_flame_light_and_turn_undead_work() {
        let mut flame = spell_combat_state(305, CharacterClass::Cleric, 1);
        push_test_monster(&mut flame, 14, 10, MonsterKind::Ogre, 100);
        let mana_before = flame.mana;
        assert!(flame.cast_sacred_flame(1, 0));
        assert_eq!(flame.mana, mana_before - SACRED_FLAME_COST);
        let damage = 100 - flame.monsters[0].hp;
        let wis_bonus = flame.wisdom.max(0) / 2;
        assert!(
            (1 + wis_bonus..=6 + wis_bonus).contains(&damage),
            "sacred flame dealt {damage}"
        );
        let msg = core::str::from_utf8(flame.messages.last().unwrap()).unwrap();
        assert!(msg.contains("sacred flame hits the ogre"), "{msg}");
        assert!(msg.contains("radiant damage"), "{msg}");

        flame.monsters[0].kind = MonsterKind::Skeleton;
        flame.monsters[0].hp = 100;
        flame.mana = flame.max_mana();
        assert!(flame.cast_sacred_flame(1, 0));
        let damage = 100 - flame.monsters[0].hp;
        let wis_bonus = flame.wisdom.max(0) / 2;
        assert!(
            ((1 + wis_bonus) * 2..=(6 + wis_bonus) * 2).contains(&damage) && damage % 2 == 0,
            "skeleton sacred flame damage {damage}"
        );
        let msg = core::str::from_utf8(flame.messages.last().unwrap()).unwrap();
        assert!(msg.contains("vulnerable to radiant damage"), "{msg}");

        // Light: temporary +5 light radius reveals dark squares.
        let mut light = spell_combat_state(306, CharacterClass::Cleric, 2);
        light.lit = vec![false; W * H];
        let base_radius = light.light_radius();
        let mana_before = light.mana;
        assert!(light.cast_light_spell());
        assert_eq!(light.mana, mana_before - LIGHT_SPELL_COST);
        assert_eq!(light.light_spell_turns, LIGHT_SPELL_DURATION);
        assert_eq!(light.light_radius(), base_radius + 5);
        let visibility = light.compute_visibility();
        assert!(visibility[10 * W + 14], "light spell should reveal nearby dark squares");
        for _ in 0..LIGHT_SPELL_DURATION {
            light.end_turn();
        }
        assert_eq!(light.light_spell_turns, 0);
        assert_eq!(light.light_radius(), base_radius);

        // Turn Undead: nearby undead take doubled holy damage and lose their
        // next action; non-undead and distant monsters are unaffected.
        let mut turn = spell_combat_state(307, CharacterClass::Cleric, 3);
        push_test_monster(&mut turn, 12, 10, MonsterKind::Skeleton, 100);
        push_test_monster(&mut turn, 13, 10, MonsterKind::Wraith, 100);
        push_test_monster(&mut turn, 11, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut turn, 20, 10, MonsterKind::Skeleton, 100);
        let mana_before = turn.mana;
        assert!(turn.cast_turn_undead());
        assert_eq!(turn.mana, mana_before - TURN_UNDEAD_COST);
        let skeleton_damage = 100 - turn.monsters[0].hp;
        assert_eq!(100 - turn.monsters[1].hp, skeleton_damage);
        assert!(
            (4..=24).contains(&skeleton_damage) && skeleton_damage % 2 == 0,
            "turn undead damage {skeleton_damage}"
        );
        assert_eq!(turn.monsters[2].hp, 100);
        assert_eq!(turn.monsters[3].hp, 100);
        assert_eq!(turn.monsters[0].sleep_turns, 1);
        assert_eq!(turn.monsters[1].sleep_turns, 1);
        assert_eq!(turn.monsters[2].sleep_turns, 0);
        let msg = core::str::from_utf8(turn.messages.last().unwrap()).unwrap();
        assert!(msg.contains("turn undead sears 2 undead"), "{msg}");
        assert!(msg.contains("holy damage"), "{msg}");

        turn.monsters[0].x = 11;
        turn.monsters[0].y = 10;
        turn.monsters[1].x = 30;
        turn.monsters[2].x = 30;
        turn.monsters[2].y = 30;
        turn.monsters[3].x = 30;
        turn.monsters[3].y = 30;
        turn.hit_points = 100;
        turn.monster_turn(0);
        assert_eq!(turn.hit_points, 100, "turned undead should lose its next action");
        assert_eq!(turn.monsters[0].sleep_turns, 0);
        turn.rng = rng_with_first_d20(20);
        turn.monster_turn(0);
        assert!(turn.hit_points < 100, "undead should act again after losing one action");

        turn.monsters.clear();
        turn.mana = turn.max_mana();
        let mana_before = turn.mana;
        assert!(!turn.cast_turn_undead());
        assert_eq!(turn.mana, mana_before);
        let msg = core::str::from_utf8(turn.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no undead within 3 squares"), "{msg}");
    }

    #[test]
    fn bless_and_divine_ward_buff_attacks_and_ac() {
        let mut paladin = spell_combat_state(308, CharacterClass::Paladin, 3);
        let mana_before = paladin.mana;
        assert!(paladin.cast_bless_spell());
        assert_eq!(paladin.mana, mana_before - BLESS_COST);
        assert_eq!(paladin.bless_turns, BLESS_DURATION);
        let weapon = Gear::new(ItemKind::IronLongsword);
        let parts = paladin.weapon_damage_parts(Some(weapon), false);
        assert_eq!(parts.bless, 2);
        paladin.rng = rng_with_first_d20(10);
        let (raw, magic, bless) = paladin.player_attack_roll(Some(weapon));
        assert_eq!(raw, 10);
        assert_eq!(magic, 0);
        assert_eq!(bless, 2);
        for _ in 0..BLESS_DURATION {
            paladin.end_turn();
        }
        assert_eq!(paladin.bless_turns, 0);

        let mut ward = spell_combat_state(309, CharacterClass::Paladin, 2);
        let base_ac = ward.armor_class();
        let mana_before = ward.mana;
        assert!(ward.cast_divine_ward());
        assert_eq!(ward.mana, mana_before - DIVINE_WARD_COST);
        assert_eq!(ward.divine_ward_turns, DIVINE_WARD_DURATION);
        assert_eq!(ward.armor_class(), base_ac + 3);
        for _ in 0..DIVINE_WARD_DURATION {
            ward.end_turn();
        }
        assert_eq!(ward.divine_ward_turns, 0);
        assert_eq!(ward.armor_class(), base_ac);
    }

    #[test]
    fn new_spells_unlock_at_the_appropriate_class_levels() {
        let mut wizard = DungeonState::new_with_seed(310);
        wizard.select_class(CharacterClass::Wizard);
        let prompt = wizard.cast_prompt_text();
        assert!(prompt.contains("Firebolt"), "{prompt}");
        for spell in ["Shield", "Sleep", "Blink", "Drain Life"] {
            assert!(!prompt.contains(spell), "level 1 wizard prompt: {prompt}");
        }
        wizard.level = 2;
        assert!(wizard.cast_prompt_text().contains("Shield"));
        wizard.level = 3;
        assert!(wizard.cast_prompt_text().contains("Sleep"));
        wizard.level = 4;
        assert!(wizard.cast_prompt_text().contains("Blink"));
        wizard.level = 5;
        assert!(wizard.cast_prompt_text().contains("Drain Life"));

        let mut cleric = DungeonState::new_with_seed(311);
        cleric.select_class(CharacterClass::Cleric);
        let prompt = cleric.cast_prompt_text();
        assert!(prompt.contains("Sacred Flame"), "{prompt}");
        for spell in ["Light", "Smite", "Turn Undead", "Bless"] {
            assert!(!prompt.contains(spell), "level 1 cleric prompt: {prompt}");
        }
        cleric.level = 2;
        assert!(cleric.cast_prompt_text().contains("Light"));
        cleric.level = 3;
        let prompt = cleric.cast_prompt_text();
        assert!(prompt.contains("Smite"), "{prompt}");
        assert!(prompt.contains("Turn Undead"), "{prompt}");
        cleric.level = 4;
        assert!(cleric.cast_prompt_text().contains("Bless"));

        let mut paladin = DungeonState::new_with_seed(312);
        paladin.select_class(CharacterClass::Paladin);
        let prompt = paladin.cast_prompt_text();
        for spell in ["Divine Ward", "Bless", "Smite"] {
            assert!(!prompt.contains(spell), "level 1 paladin prompt: {prompt}");
        }
        paladin.level = 2;
        assert!(paladin.cast_prompt_text().contains("Divine Ward"));
        paladin.level = 3;
        assert!(paladin.cast_prompt_text().contains("Bless"));
        paladin.level = 5;
        assert!(paladin.cast_prompt_text().contains("Smite"));

        // Using an unlearned spell through the prompt costs nothing.
        let mut low = DungeonState::new_with_seed(313);
        low.select_class(CharacterClass::Wizard);
        low.monsters.clear();
        low.mana = low.max_mana();
        let mana_before = low.mana;
        tick_keys(&mut low, b"c");
        tick_keys(&mut low, b"s");
        assert_eq!(low.mana, mana_before);
        assert!(low.item_prompt.is_none());
        let msg = core::str::from_utf8(low.messages.last().unwrap()).unwrap();
        assert!(msg.contains("not learned Shield"), "{msg}");
    }

    #[test]
    fn level_ten_prompts_for_a_path_and_changes_the_class_title() {
        let mut state = DungeonState::new_with_seed(320);
        state.select_class(CharacterClass::Warrior);
        state.gain_xp(DungeonState::xp_for_next_level(9));
        assert_eq!(state.level, 10);
        assert!(state.choosing_path);
        assert_eq!(state.class_title(), "Warrior");
        tick_keys(&mut state, b"f");
        assert!(!state.choosing_path);
        assert_eq!(state.class_path, Some(ClassPath::Berserker));
        assert_eq!(state.class_title(), "Berserker");
        assert_eq!(state.class_short_title(), "BER");
        assert!(state.format_hud().contains("Berserker"));

        let mut paladin = DungeonState::new_with_seed(321);
        paladin.select_class(CharacterClass::Paladin);
        paladin.gain_xp(DungeonState::xp_for_next_level(9));
        assert!(paladin.choosing_path);
        tick_keys(&mut paladin, b"g");
        assert_eq!(paladin.class_path, Some(ClassPath::Warden));
        assert_eq!(paladin.class_title(), "Warden");
        assert_eq!(paladin.class_short_title(), "WRD");

        for class in [
            CharacterClass::Warrior,
            CharacterClass::Rogue,
            CharacterClass::Paladin,
            CharacterClass::Wizard,
            CharacterClass::Cleric,
        ] {
            let paths = ClassPath::for_class(class);
            assert_eq!(paths.len(), 2);
            assert_eq!(paths[0].class(), class);
            assert_eq!(paths[1].class(), class);
        }
    }

    #[test]
    fn warrior_paths_berserker_and_bulwark_work() {
        let mut berserker = spell_combat_state(322, CharacterClass::Warrior, 10);
        berserker.select_path(ClassPath::Berserker);
        berserker.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        berserker.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelLongsword));
        let plan = berserker.attack_plan();
        assert!(plan.iter().all(|(_, _, penalized)| !*penalized));
        berserker.hit_points = 1;
        let parts = berserker.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), false);
        assert_eq!(parts.bless, 2);
        berserker.hit_points = berserker.max_hp();
        let speed_before = berserker.effective_speed();
        assert!(berserker.cast_rage());
        assert_eq!(berserker.path_buff_turns, 5);
        assert_eq!(berserker.path_cooldown, 6);
        assert_eq!(berserker.effective_speed(), speed_before + 2);
        assert!(!berserker.cast_rage());
        berserker.hit_points = berserker.max_hp() - 5;
        let hp_before = berserker.hit_points;
        berserker.monsters.clear();
        berserker.handle_monster_death(2, 2, MonsterKind::Rat, "rat");
        assert!(berserker.hit_points > hp_before);

        let mut bulwark = spell_combat_state(323, CharacterClass::Warrior, 10);
        bulwark.select_path(ClassPath::Bulwark);
        bulwark.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelShield));
        let saved_path = bulwark.class_path;
        bulwark.class_path = None;
        let without_path_ac = bulwark.armor_class();
        bulwark.class_path = saved_path;
        assert_eq!(bulwark.armor_class(), without_path_ac + 2);
        let after_soak = (5 - bulwark.armor_soak_vs(DamageType::Bludgeoning)).max(0);
        let (dealt, _, _) = bulwark.mitigate_incoming(5, DamageType::Bludgeoning);
        assert_eq!(dealt, after_soak.saturating_sub(1));
        let ac_before_stance = bulwark.armor_class();
        assert!(bulwark.cast_bulwark_stance());
        assert_eq!(bulwark.path_buff_turns, 5);
        assert_eq!(bulwark.armor_class(), ac_before_stance + 3);
        bulwark.path_cooldown = 0;
        bulwark.monsters.clear();
        push_test_monster(&mut bulwark, 11, 10, MonsterKind::Ogre, 100);
        let strength = bulwark.strength.max(0) / 2;
        assert!(bulwark.cast_shield_bash(1, 0));
        let damage = 100 - bulwark.monsters[0].hp;
        assert!((1 + strength..=4 + strength).contains(&damage));
        assert_eq!(bulwark.monsters[0].sleep_turns, 1);
        assert_eq!(bulwark.path_cooldown, 4);
        let msg = core::str::from_utf8(bulwark.messages.last().unwrap()).unwrap();
        assert!(msg.contains("shield bash") && msg.contains("stuns"), "{msg}");
    }

    #[test]
    fn rogue_paths_assassin_and_shadowdancer_work() {
        let make_attacker = |seed: u64, path: Option<ClassPath>| {
            let mut state = spell_combat_state(seed, CharacterClass::Rogue, 10);
            state.strength = 10;
            state.dexterity = 10;
            if let Some(path) = path {
                state.select_path(path);
            }
            state.equipment[GearSlot::RightHand.index()] =
                Some(Gear::new(ItemKind::IronLongsword));
            push_test_monster(&mut state, 11, 10, MonsterKind::Ogre, 100);
            state.rng = rng_with_first_d20(20);
            state
        };
        let mut normal = make_attacker(324, None);
        normal.attack_monster(0);
        let normal_damage = 100 - normal.monsters[0].hp;
        let normal_msg = core::str::from_utf8(normal.messages.last().unwrap()).unwrap();
        assert!(normal_msg.contains("Sneak attack!"), "{normal_msg}");
        let mut assassin = make_attacker(325, Some(ClassPath::Assassin));
        assassin.attack_monster(0);
        let assassin_damage = 100 - assassin.monsters[0].hp;
        assert!(
            assassin_damage >= normal_damage + 5,
            "assassin {assassin_damage} vs normal {normal_damage}"
        );
        let msg = core::str::from_utf8(assassin.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Sneak attack!"), "{msg}");
        // Assassin upgrades Sneak Attack so it also applies to wounded targets.
        assassin.rng = rng_with_first_d20(20);
        assassin.attack_monster(0);
        let msg = core::str::from_utf8(assassin.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Sneak attack!"), "{msg}");

        let mut shadow = spell_combat_state(326, CharacterClass::Rogue, 10);
        shadow.select_path(ClassPath::Assassin);
        shadow.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::IronLongsword));
        push_test_monster(&mut shadow, 13, 10, MonsterKind::Ogre, 100);
        assert!(shadow.cast_shadow_strike(1, 0));
        assert_eq!((shadow.px, shadow.py), (12, 10));
        assert_eq!(shadow.path_cooldown, 4);
        assert!(shadow.monsters[0].hp < 100);
        let msg = core::str::from_utf8(shadow.messages.last().unwrap()).unwrap();
        assert!(msg.contains("shadow strike"), "{msg}");

        shadow.monsters.clear();
        shadow.path_cooldown = 0;
        push_test_monster(&mut shadow, 13, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut shadow, 14, 10, MonsterKind::Ogre, 100);
        assert!(shadow.cast_venom_cloud(1, 0));
        assert!(shadow.monsters[0].hp < 100);
        assert!(shadow.monsters[1].hp < 100);
        assert_eq!(shadow.path_cooldown, 4);
        let msg = core::str::from_utf8(shadow.messages.last().unwrap()).unwrap();
        assert!(msg.contains("venom cloud"), "{msg}");

        let mut dancer = spell_combat_state(327, CharacterClass::Rogue, 10);
        dancer.select_path(ClassPath::Shadowdancer);
        let saved_path = dancer.class_path;
        dancer.class_path = None;
        let base_speed = dancer.effective_speed();
        dancer.class_path = saved_path;
        assert_eq!(dancer.effective_speed(), base_speed + 1);
        let (dealt, _, _) = dancer.mitigate_incoming(3, DamageType::Slashing);
        assert!(dealt < 3, "Shadowdancer evasion should reduce damage");
        push_test_monster(&mut dancer, 12, 10, MonsterKind::Ogre, 100);
        assert!(dancer.cast_smoke_bomb());
        assert!(dancer.monsters[0].sleep_turns >= 1);
        assert_eq!(dancer.path_cooldown, 4);
        let msg = core::str::from_utf8(dancer.messages.last().unwrap()).unwrap();
        assert!(msg.contains("smoke"), "{msg}");
        dancer.path_cooldown = 0;
        let base_ac = dancer.armor_class();
        assert!(dancer.cast_mirror_image());
        assert_eq!(dancer.path_buff_turns, 5);
        assert_eq!(dancer.armor_class(), base_ac + 4);
    }

    #[test]
    fn paladin_paths_crusader_and_warden_work() {
        let mut crusader = spell_combat_state(328, CharacterClass::Paladin, 10);
        crusader.select_path(ClassPath::Crusader);
        assert_eq!(crusader.spell_cost(b's'), Some(3));
        push_test_monster(&mut crusader, 11, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut crusader, 12, 10, MonsterKind::Ogre, 100);
        let mana_before = crusader.mana;
        assert!(crusader.cast_smite(1, 0));
        assert_eq!(crusader.mana, mana_before - 3);
        assert!(crusader.monsters[0].hp < 100);
        assert!(crusader.monsters[1].hp < 100);
        let msg = core::str::from_utf8(crusader.messages.last().unwrap()).unwrap();
        assert!(msg.contains("splashes"), "{msg}");

        crusader.monsters.clear();
        push_test_monster(&mut crusader, 11, 10, MonsterKind::Ogre, 100);
        crusader.mana = crusader.max_mana();
        assert!(crusader.cast_consecrate());
        assert_eq!(crusader.path_buff_turns, 5);
        crusader.end_turn();
        assert_eq!(crusader.monsters[0].hp, 98);
        assert_eq!(crusader.path_buff_turns, 4);
        let msg = core::str::from_utf8(crusader.messages.last().unwrap()).unwrap();
        assert!(msg.contains("consecrated ground"), "{msg}");

        let mut warden = spell_combat_state(329, CharacterClass::Paladin, 10);
        warden.select_path(ClassPath::Warden);
        warden.monsters.clear();
        warden.equipment = [None; SLOT_COUNT];
        warden.hit_points = 1;
        let max_hp = warden.max_hp();
        let wisdom = warden.wisdom;
        let mana_before = warden.mana;
        assert!(warden.cast_heal_spell());
        assert_eq!(warden.mana, mana_before - HEAL_SPELL_COST);
        assert_eq!(
            warden.hit_points,
            (1 + 8 + wisdom / 2 + 4).min(max_hp)
        );
        warden.mana = warden.max_mana();
        let base_ac = warden.armor_class();
        assert!(warden.cast_divine_ward());
        assert_eq!(warden.divine_ward_turns, DIVINE_WARD_DURATION + 2);
        assert_eq!(warden.armor_class(), base_ac + 5);
        warden.divine_ward_turns = 0;
        warden.mana = warden.max_mana();
        let base_ac = warden.armor_class();
        assert!(warden.cast_warden_aegis());
        assert_eq!(warden.shield_turns, 5);
        assert_eq!(warden.armor_class(), base_ac + 4);
        warden.shield_turns = 0;
        warden.mana = warden.max_mana();
        let base_ac = warden.armor_class();
        assert!(warden.cast_warden_sanctuary());
        assert_eq!(warden.path_buff_turns, 5);
        assert_eq!(warden.armor_class(), base_ac + 2);
    }

    #[test]
    fn wizard_paths_arcanist_and_necromancer_work() {
        let mut arcanist = spell_combat_state(330, CharacterClass::Wizard, 10);
        arcanist.select_path(ClassPath::Arcanist);
        push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
        arcanist.mana = arcanist.max_mana();
        let mana_before = arcanist.mana;
        assert!(arcanist.cast_firebolt(1, 0));
        let damage = 100 - arcanist.monsters[0].hp;
        let int_bonus = arcanist.intelligence.max(0) / 3;
        assert!(
            (3 + int_bonus..=8 + int_bonus).contains(&damage),
            "arcanist firebolt {damage}"
        );
        assert_eq!(arcanist.mana, mana_before - FIREBOLT_COST);

        arcanist.monsters[0].hp = 100;
        arcanist.mana = arcanist.max_mana();
        assert!(arcanist.cast_magic_missile(1, 0));
        let damage = 100 - arcanist.monsters[0].hp;
        let int_bonus = arcanist.intelligence.max(0) / 4;
        assert!(
            (13 + int_bonus..=16 + int_bonus).contains(&damage),
            "arcanist magic missile {damage}"
        );

        arcanist.monsters.clear();
        push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut arcanist, 14, 10, MonsterKind::Ogre, 100);
        arcanist.mana = arcanist.max_mana();
        let mana_before = arcanist.mana;
        assert!(arcanist.cast_fireball(1, 0));
        assert_eq!(arcanist.mana, mana_before - 6);
        assert!(arcanist.monsters[0].hp < 100 && arcanist.monsters[1].hp < 100);
        let msg = core::str::from_utf8(arcanist.messages.last().unwrap()).unwrap();
        assert!(msg.contains("fireball explodes"), "{msg}");

        arcanist.monsters.clear();
        push_test_monster(&mut arcanist, 13, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut arcanist, 14, 10, MonsterKind::Ogre, 100);
        arcanist.mana = arcanist.max_mana();
        assert!(arcanist.cast_chain_lightning(1, 0));
        assert!(arcanist.monsters[0].hp < 100 && arcanist.monsters[1].hp < 100);
        let msg = core::str::from_utf8(arcanist.messages.last().unwrap()).unwrap();
        assert!(msg.contains("chain lightning"), "{msg}");

        arcanist.mana = arcanist.max_mana();
        assert!(arcanist.cast_greater_shield());
        assert_eq!(arcanist.shield_turns, 6);
        assert_eq!(arcanist.divine_ward_turns, 6);
        arcanist.path_buff_turns = 0;
        arcanist.mana = arcanist.max_mana();
        let base_speed = arcanist.effective_speed();
        assert!(arcanist.cast_haste());
        assert_eq!(arcanist.path_buff_turns, 5);
        assert_eq!(arcanist.effective_speed(), base_speed + 2);

        let mut necro = spell_combat_state(331, CharacterClass::Wizard, 10);
        necro.select_path(ClassPath::Necromancer);
        let (dealt, _, halved) = necro.mitigate_incoming(6, DamageType::Necrotic);
        assert!(halved);
        assert_eq!(dealt, 3);
        let (dealt, _, halved) = necro.mitigate_incoming(6, DamageType::Poison);
        assert!(halved);
        assert_eq!(dealt, 3);

        necro.monsters.clear();
        necro.mana = necro.max_mana() - 5;
        let mana_before = necro.mana;
        necro.handle_monster_death(2, 2, MonsterKind::Rat, "rat");
        assert_eq!(necro.mana, mana_before + 1);

        necro.monsters.clear();
        push_test_monster(&mut necro, 13, 10, MonsterKind::Ogre, 100);
        necro.mana = necro.max_mana();
        let mana_before = necro.mana;
        assert!(necro.cast_curse(1, 0));
        assert_eq!(necro.mana, mana_before - 4);
        assert!(necro.monsters[0].curse_turns > 0);
        let msg = core::str::from_utf8(necro.messages.last().unwrap()).unwrap();
        assert!(msg.contains("cursed"), "{msg}");

        necro.monsters.clear();
        let base_ac = necro.armor_class();
        necro.mana = necro.max_mana();
        assert!(necro.cast_bone_armor());
        assert_eq!(necro.path_buff_turns, 6);
        assert_eq!(necro.armor_class(), base_ac + 3);

        necro.monsters.clear();
        push_test_monster(&mut necro, 12, 10, MonsterKind::Rat, 10);
        necro.monsters[0].hp = 0;
        necro.mana = necro.max_mana();
        let mana_before = necro.mana;
        assert!(necro.cast_animate_dead());
        assert_eq!(necro.mana, mana_before - 6);
        assert!(necro.monsters[0].friendly);
        assert_eq!(necro.monsters[0].hp, 5);
        push_test_monster(&mut necro, 13, 10, MonsterKind::Ogre, 100);
        necro.monster_turn(0);
        assert!(necro.monsters[1].hp < 100);
        let msg = core::str::from_utf8(necro.messages.last().unwrap()).unwrap();
        assert!(msg.contains("undead ally"), "{msg}");
    }

    #[test]
    fn cleric_paths_bishop_and_exorcist_work() {
        let mut bishop = spell_combat_state(332, CharacterClass::Cleric, 10);
        bishop.select_path(ClassPath::Bishop);
        assert_eq!(bishop.spell_cost(b'h'), Some(3));
        let saved_path = bishop.class_path;
        bishop.class_path = None;
        let base_light = bishop.light_radius();
        bishop.class_path = saved_path;
        assert_eq!(bishop.light_radius(), base_light + 2);
        bishop.monsters.clear();
        bishop.equipment = [None; SLOT_COUNT];
        bishop.hit_points = 1;
        bishop.poisoned_turns = 2;
        bishop.diseased = true;
        let max_hp = bishop.max_hp();
        let wisdom = bishop.wisdom;
        let mana_before = bishop.mana;
        assert!(bishop.cast_heal_spell());
        assert_eq!(bishop.mana, mana_before - 3);
        assert_eq!(bishop.hit_points, (1 + 8 + wisdom / 2 + 4).min(max_hp));
        assert_eq!(bishop.poisoned_turns, 0);
        assert!(!bishop.diseased);

        bishop.hit_points = 1;
        bishop.poisoned_turns = 2;
        bishop.diseased = true;
        bishop.mana = bishop.max_mana();
        let mana_before = bishop.mana;
        assert!(bishop.cast_mass_heal());
        assert_eq!(bishop.mana, mana_before - 7);
        assert_eq!(bishop.hit_points, (1 + 20 + wisdom / 2).min(bishop.max_hp()));
        assert_eq!(bishop.poisoned_turns, 0);
        assert!(!bishop.diseased);

        bishop.mana = bishop.max_mana();
        let base_ac = bishop.armor_class();
        assert!(bishop.cast_bishop_sanctuary());
        assert_eq!(bishop.path_buff_turns, 5);
        assert_eq!(bishop.armor_class(), base_ac + 2);

        let mut exorcist = spell_combat_state(333, CharacterClass::Cleric, 10);
        exorcist.select_path(ClassPath::Exorcist);
        push_test_monster(&mut exorcist, 13, 10, MonsterKind::Skeleton, 200);
        exorcist.mana = exorcist.max_mana();
        let mana_before = exorcist.mana;
        assert!(exorcist.cast_sacred_flame(1, 0));
        let damage = 200 - exorcist.monsters[0].hp;
        let wis_bonus = exorcist.wisdom.max(0) / 2;
        assert!(
            ((5 + wis_bonus) * 2..=(10 + wis_bonus) * 2).contains(&damage) && damage % 2 == 0,
            "exorcist sacred flame vs undead {damage}"
        );
        assert_eq!(exorcist.mana, mana_before - SACRED_FLAME_COST);

        exorcist.monsters.clear();
        push_test_monster(&mut exorcist, 12, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut exorcist, 13, 10, MonsterKind::Ogre, 100);
        exorcist.mana = exorcist.max_mana();
        let mana_before = exorcist.mana;
        assert!(exorcist.cast_holy_fire(1, 0));
        assert_eq!(exorcist.mana, mana_before - 5);
        assert!(exorcist.monsters[0].hp < 100 && exorcist.monsters[1].hp < 100);
        let msg = core::str::from_utf8(exorcist.messages.last().unwrap()).unwrap();
        assert!(msg.contains("holy fire scorches 2 enemies"), "{msg}");

        exorcist.monsters.clear();
        push_test_monster(&mut exorcist, 13, 10, MonsterKind::Skeleton, 200);
        exorcist.mana = exorcist.max_mana();
        let mana_before = exorcist.mana;
        assert!(exorcist.cast_banish(1, 0));
        let damage = 200 - exorcist.monsters[0].hp;
        assert!(
            (32..=78).contains(&damage) && damage % 2 == 0,
            "exorcist banish vs undead {damage}"
        );
        assert_eq!(exorcist.mana, mana_before - 6);
        let msg = core::str::from_utf8(exorcist.messages.last().unwrap()).unwrap();
        assert!(msg.contains("banishment"), "{msg}");
    }

    #[test]
    fn new_classes_have_their_primary_stats_mana_and_paths() {
        let mut ranger = DungeonState::new_with_seed(340);
        tick_keys(&mut ranger, b"a");
        assert_eq!(ranger.class, CharacterClass::Ranger);
        assert!((15..=17).contains(&ranger.dexterity));
        assert_eq!(ranger.max_mana(), 0);
        let bow_parts = ranger.weapon_damage_parts(Some(Gear::new(ItemKind::Bow)), false);
        assert_eq!(bow_parts.ability, ranger.dexterity / 2);

        let mut bard = DungeonState::new_with_seed(341);
        tick_keys(&mut bard, b"m");
        assert_eq!(bard.class, CharacterClass::Bard);
        assert!((14..=16).contains(&bard.charisma));
        assert_eq!(bard.max_mana(), bard.charisma * 2);
        assert_eq!(bard.mana, bard.max_mana());
        let bard_hud = bard.format_hud();
        assert!(bard_hud.contains("Bard") && bard_hud.contains("MP "), "{bard_hud}");
        let base_bard = bard.max_mana();
        bard.gain_xp(20);
        assert_eq!(bard.max_mana(), base_bard + 4);

        let mut druid = DungeonState::new_with_seed(342);
        tick_keys(&mut druid, b"d");
        assert_eq!(druid.class, CharacterClass::Druid);
        assert!((14..=16).contains(&druid.wisdom));
        assert_eq!(druid.max_mana(), druid.wisdom * 2);
        assert_eq!(druid.mana, druid.max_mana());
        let druid_hud = druid.format_hud();
        assert!(druid_hud.contains("Druid") && druid_hud.contains("MP "), "{druid_hud}");

        assert_eq!(CharacterClass::from_u8(5), Some(CharacterClass::Ranger));
        assert_eq!(CharacterClass::from_u8(6), Some(CharacterClass::Bard));
        assert_eq!(CharacterClass::from_u8(7), Some(CharacterClass::Druid));
        assert_eq!(ClassPath::for_class(CharacterClass::Ranger), [ClassPath::Hunter, ClassPath::Beastmaster]);
        assert_eq!(ClassPath::for_class(CharacterClass::Bard), [ClassPath::Minstrel, ClassPath::Swordsinger]);
        assert_eq!(ClassPath::for_class(CharacterClass::Druid), [ClassPath::Shapeshifter, ClassPath::GroveWarden]);
    }

    #[test]
    fn ranger_paths_hunter_and_beastmaster_work() {
        let mut hunter = spell_combat_state(343, CharacterClass::Ranger, 10);
        hunter.select_path(ClassPath::Hunter);
        hunter.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
        push_test_monster(&mut hunter, 13, 10, MonsterKind::Ogre, 100);
        assert!(hunter.cast_hunters_mark(1, 0));
        assert!(hunter.monsters[0].curse_turns > 0);
        assert_eq!(hunter.path_cooldown, 4);
        let msg = core::str::from_utf8(hunter.messages.last().unwrap()).unwrap();
        assert!(msg.contains("quarry"), "{msg}");
        hunter.path_cooldown = 0;
        let dex = hunter.dexterity.max(0) / 2;
        assert!(hunter.cast_aimed_shot(1, 0));
        let damage = 100 - hunter.monsters[0].hp;
        assert!(
            (1 + dex + 5 + 2..=10 + dex + 5 + 2).contains(&damage),
            "aimed shot damage {damage}"
        );
        assert_eq!(hunter.path_cooldown, 4);

        let mut beast = spell_combat_state(344, CharacterClass::Ranger, 10);
        beast.select_path(ClassPath::Beastmaster);
        assert!(beast.cast_call_companion());
        assert_eq!(beast.path_cooldown, 10);
        assert!(beast
            .monsters
            .iter()
            .any(|monster| monster.friendly && monster.kind == MonsterKind::Wolf));
        let companion_index = beast
            .monsters
            .iter()
            .position(|monster| monster.friendly)
            .unwrap();
        beast.monsters[companion_index].hp -= 5;
        let hp_before = beast.monsters[companion_index].hp;
        beast.path_cooldown = 0;
        assert!(beast.cast_mend_beast());
        assert!(beast.monsters[companion_index].hp > hp_before);
        assert_eq!(beast.path_cooldown, 5);
        let msg = core::str::from_utf8(beast.messages.last().unwrap()).unwrap();
        assert!(msg.contains("companion recovers"), "{msg}");
    }

    #[test]
    fn bard_spells_and_paths_work() {
        let mut bard = spell_combat_state(345, CharacterClass::Bard, 10);
        push_test_monster(&mut bard, 13, 10, MonsterKind::Ogre, 100);
        let cha = bard.charisma.max(0) / 2;
        let mana_before = bard.mana;
        assert!(bard.cast_dissonant_whisper(1, 0));
        assert_eq!(bard.mana, mana_before - 3);
        let damage = 100 - bard.monsters[0].hp;
        assert!((1 + cha..=6 + cha).contains(&damage), "whisper damage {damage}");
        let msg = core::str::from_utf8(bard.messages.last().unwrap()).unwrap();
        assert!(msg.contains("dissonant whisper"), "{msg}");
        bard.mana = bard.max_mana();
        assert!(bard.cast_inspire());
        assert_eq!(bard.bless_turns, BLESS_DURATION);

        let mut minstrel = spell_combat_state(346, CharacterClass::Bard, 10);
        minstrel.select_path(ClassPath::Minstrel);
        minstrel.monsters.clear();
        minstrel.equipment = [None; SLOT_COUNT];
        minstrel.mana = minstrel.max_mana();
        assert!(minstrel.cast_inspire());
        assert_eq!(minstrel.bless_turns, BLESS_DURATION + 2);
        minstrel.hit_points = 1;
        minstrel.mana = minstrel.max_mana();
        let cha = minstrel.charisma.max(0) / 2;
        let max_hp = minstrel.max_hp();
        assert!(minstrel.cast_soothing_song());
        assert_eq!(minstrel.hit_points, (1 + 8 + cha).min(max_hp));
        push_test_monster(&mut minstrel, 13, 10, MonsterKind::Ogre, 100);
        minstrel.mana = minstrel.max_mana();
        let mana_before = minstrel.mana;
        assert!(minstrel.cast_lullaby(1, 0));
        assert_eq!(minstrel.mana, mana_before - 5);
        assert!(minstrel.monsters[0].sleep_turns >= 1);
        let msg = core::str::from_utf8(minstrel.messages.last().unwrap()).unwrap();
        assert!(msg.contains("lullaby"), "{msg}");

        let mut singer = spell_combat_state(347, CharacterClass::Bard, 10);
        singer.select_path(ClassPath::Swordsinger);
        singer.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
        let parts = singer.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        assert_eq!(parts.bless, 2);
        push_test_monster(&mut singer, 11, 10, MonsterKind::Ogre, 100);
        let mana_before = singer.mana;
        assert!(singer.cast_blade_flourish(1, 0));
        assert_eq!(singer.mana, mana_before - 3);
        assert!(singer.monsters[0].hp < 100);
        let msg = core::str::from_utf8(singer.messages.last().unwrap()).unwrap();
        assert!(msg.contains("blade flourish"), "{msg}");
        singer.monsters.clear();
        push_test_monster(&mut singer, 13, 10, MonsterKind::Ogre, 100);
        singer.mana = singer.max_mana();
        let cha = singer.charisma.max(0) / 2;
        let mana_before = singer.mana;
        assert!(singer.cast_sonic_slash(1, 0));
        assert_eq!(singer.mana, mana_before - 4);
        let damage = 100 - singer.monsters[0].hp;
        assert!(
            (2 + cha..=12 + cha).contains(&damage),
            "sonic slash damage {damage}"
        );
    }

    #[test]
    fn druid_spells_and_paths_work() {
        let mut druid = spell_combat_state(348, CharacterClass::Druid, 10);
        let wis = druid.wisdom.max(0) / 2;
        push_test_monster(&mut druid, 13, 10, MonsterKind::Ogre, 100);
        let mana_before = druid.mana;
        assert!(druid.cast_thorn_bolt(1, 0));
        assert_eq!(druid.mana, mana_before - 3);
        let damage = 100 - druid.monsters[0].hp;
        assert!((1 + wis..=8 + wis).contains(&damage), "thorn bolt damage {damage}");
        druid.mana = druid.max_mana();
        assert!(druid.cast_entangle(1, 0));
        assert_eq!(druid.monsters[0].sleep_turns, (2 + 10 / 5) as u8);
        let msg = core::str::from_utf8(druid.messages.last().unwrap()).unwrap();
        assert!(msg.contains("entangle"), "{msg}");

        let mut shifter = spell_combat_state(349, CharacterClass::Druid, 10);
        shifter.select_path(ClassPath::Shapeshifter);
        let base_ac = shifter.armor_class();
        let mana_before = shifter.mana;
        assert!(shifter.cast_wild_shape());
        assert_eq!(shifter.mana, mana_before - 4);
        assert_eq!(shifter.path_buff_turns, 8);
        assert_eq!(shifter.armor_class(), base_ac + 2);
        push_test_monster(&mut shifter, 11, 10, MonsterKind::Ogre, 100);
        shifter.mana = shifter.max_mana();
        let wis = shifter.wisdom.max(0) / 2;
        assert!(shifter.cast_rend(1, 0));
        let damage = 100 - shifter.monsters[0].hp;
        assert!((2 + wis..=12 + wis).contains(&damage), "rend damage {damage}");

        let mut grove = spell_combat_state(350, CharacterClass::Druid, 10);
        grove.select_path(ClassPath::GroveWarden);
        let saved_path = grove.class_path;
        grove.class_path = None;
        let without_path = grove.armor_class();
        grove.class_path = saved_path;
        assert_eq!(grove.armor_class(), without_path + 1);
        grove.mana = grove.max_mana();
        let base_ac = grove.armor_class();
        assert!(grove.cast_barkskin());
        assert_eq!(grove.path_buff_turns, 6);
        assert_eq!(grove.armor_class(), base_ac + 4);
        grove.monsters.clear();
        push_test_monster(&mut grove, 13, 10, MonsterKind::Ogre, 100);
        push_test_monster(&mut grove, 14, 10, MonsterKind::Ogre, 100);
        grove.mana = grove.max_mana();
        let mana_before = grove.mana;
        assert!(grove.cast_call_lightning(1, 0));
        assert_eq!(grove.mana, mana_before - 5);
        assert!(grove.monsters[0].hp < 100 && grove.monsters[1].hp < 100);
        let msg = core::str::from_utf8(grove.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Call Lightning"), "{msg}");
    }

    #[test]
    fn high_level_named_monsters_spawn_in_their_custom_rooms() {
        let mut seen_themes = [false; 10];
        for seed in 0..400u64 {
            let (tiles, rooms, _, _, _) = generate_level(seed, 10);
            let mut rng = GameRng::new(seed ^ 0x7a11);
            let mut mask = 0u16;
            let monsters =
                spawn_monsters(&tiles, &rooms, LevelKind::Normal, 10, &mut rng, &mut mask);
            for room in &rooms {
                let Some(id) = room_theme_named_monster_id(room.theme) else {
                    continue;
                };
                let theme_index = HIGH_LEVEL_ROOM_THEMES
                    .iter()
                    .position(|theme| *theme == room.theme)
                    .unwrap();
                let boss = monsters
                    .iter()
                    .find(|monster| monster.name_id == id)
                    .unwrap_or_else(|| panic!("room theme {:?} spawned no boss", room.theme));
                assert!(
                    (boss.x as i32) > room.x1
                        && (boss.x as i32) < room.x2
                        && (boss.y as i32) > room.y1
                        && (boss.y as i32) < room.y2,
                    "boss should be inside its themed room"
                );
                seen_themes[theme_index] = true;
            }
            if seen_themes.iter().all(|seen| *seen) {
                break;
            }
        }
        assert!(
            seen_themes.iter().all(|seen| *seen),
            "missing high-level room themes: {:?}",
            seen_themes
        );
        let high_level_names = [
            "Vaelthorn, the Ashen Wyrm",
            "Morvath the Soul Drinker",
            "Queen Arachnia",
            "Thromgar the Bonebreaker",
            "Seraphine the Fallen",
            "Bael the Infernal",
            "Korrath the Frostbound",
            "Nyx the Nightmare",
            "Aurelius the Sunward",
            "Malakar the Deathless",
        ];
        for name in high_level_names {
            assert!(
                NAMED_MONSTERS.iter().any(|def| def.name == name),
                "missing named monster {name}"
            );
        }
    }

    #[test]
    fn high_level_unique_items_exist_and_are_powerful() {
        assert_eq!(UNIQUE_ITEMS.len(), 26);
        let mut mask = 0u32;
        let mut rng = GameRng::new(4242);
        let mut seen = [false; UNIQUE_ITEMS.len()];
        for _ in 0..300 {
            if let Some(gear) = take_random_unique(10, &mut rng, &mut mask) {
                seen[gear.unique as usize - 1] = true;
            }
        }
        assert!(seen.iter().all(|seen| *seen));
        assert_eq!(mask, (1u32 << UNIQUE_ITEMS.len()) - 1);
        for id in 17..=26u8 {
            let gear = Gear::unique_gear(id).unwrap();
            assert!(gear.bonus >= 4, "{} should be at least +4", gear.name());
            assert!(gear.name().len() > 3);
        }
        let voidcaller = Gear::unique_gear(17).unwrap();
        assert_eq!(voidcaller.name(), "Voidcaller");
        assert_eq!(voidcaller.damage_type(), DamageType::Necrotic);
        let thunderchild = Gear::unique_gear(18).unwrap();
        assert_eq!(thunderchild.damage_type(), DamageType::Lightning);
        let sylvan = Gear::unique_gear(19).unwrap();
        assert_eq!(sylvan.kind, ItemKind::Longbow);
        let mirrorwall = Gear::unique_gear(24).unwrap();
        assert_eq!(mirrorwall.kind, ItemKind::TowerShield);
        assert_eq!(mirrorwall.ac_bonus(), 4);
    }

    #[test]
    fn high_level_spells_are_learned_and_effective() {
        // Wizard: Disintegrate and Meteor Swarm.
        let mut wizard = spell_combat_state(351, CharacterClass::Wizard, 9);
        push_test_monster(&mut wizard, 13, 10, MonsterKind::Ogre, 200);
        wizard.mana = wizard.max_mana();
        let mana_before = wizard.mana;
        assert!(wizard.cast_disintegrate(1, 0));
        assert_eq!(wizard.mana, mana_before - 8);
        let damage = 200 - wizard.monsters[0].hp;
        assert!((10..=31).contains(&damage), "disintegrate damage {damage}");
        wizard.monsters.clear();
        push_test_monster(&mut wizard, 13, 10, MonsterKind::Ogre, 200);
        push_test_monster(&mut wizard, 14, 10, MonsterKind::Ogre, 200);
        wizard.mana = wizard.max_mana();
        assert!(wizard.cast_meteor_swarm(1, 0));
        assert!(wizard.monsters[0].hp < 200 && wizard.monsters[1].hp < 200);
        let msg = core::str::from_utf8(wizard.messages.last().unwrap()).unwrap();
        assert!(msg.contains("meteor swarm"), "{msg}");

        // Cleric: Celestial Shield and Divine Word.
        let mut cleric = spell_combat_state(352, CharacterClass::Cleric, 8);
        cleric.mana = cleric.max_mana();
        let mana_before = cleric.mana;
        assert!(cleric.cast_celestial_shield());
        assert_eq!(cleric.mana, mana_before - 6);
        assert_eq!(cleric.shield_turns, 8);
        assert_eq!(cleric.divine_ward_turns, 8);
        push_test_monster(&mut cleric, 11, 10, MonsterKind::Ogre, 200);
        push_test_monster(&mut cleric, 12, 10, MonsterKind::Ogre, 200);
        cleric.mana = cleric.max_mana();
        assert!(cleric.cast_divine_word());
        assert!(cleric.monsters[0].hp < 200 && cleric.monsters[1].hp < 200);
        assert!(cleric.monsters[0].sleep_turns >= 1);

        // Druid: Regrowth and Sunbeam.
        let mut druid = spell_combat_state(353, CharacterClass::Druid, 8);
        druid.monsters.clear();
        druid.equipment = [None; SLOT_COUNT];
        druid.hit_points = 1;
        druid.poisoned_turns = 2;
        let max_hp = druid.max_hp();
        let wisdom = druid.wisdom;
        druid.mana = druid.max_mana();
        let mana_before = druid.mana;
        assert!(druid.cast_regrowth());
        assert_eq!(druid.mana, mana_before - 5);
        assert_eq!(druid.hit_points, (1 + 15 + wisdom / 2).min(max_hp));
        assert_eq!(druid.poisoned_turns, 0);
        push_test_monster(&mut druid, 12, 10, MonsterKind::Ogre, 200);
        push_test_monster(&mut druid, 13, 10, MonsterKind::Ogre, 200);
        druid.mana = druid.max_mana();
        assert!(druid.cast_sunbeam(1, 0));
        assert!(druid.monsters[0].hp < 200 && druid.monsters[1].hp < 200);
        let msg = core::str::from_utf8(druid.messages.last().unwrap()).unwrap();
        assert!(msg.contains("sunbeam"), "{msg}");

        // Bard: Heroic Ballad and Cacophony.
        let mut bard = spell_combat_state(354, CharacterClass::Bard, 8);
        bard.monsters.clear();
        bard.mana = bard.max_mana();
        assert!(bard.cast_heroic_ballad());
        assert!(bard.bless_turns >= 8);
        assert!(bard.shield_turns >= 6);
        push_test_monster(&mut bard, 11, 10, MonsterKind::Ogre, 200);
        push_test_monster(&mut bard, 12, 10, MonsterKind::Ogre, 200);
        bard.mana = bard.max_mana();
        assert!(bard.cast_cacophony());
        assert!(bard.monsters[0].hp < 200 && bard.monsters[1].hp < 200);
        assert!(bard.monsters[0].sleep_turns >= 1);
        let msg = core::str::from_utf8(bard.messages.last().unwrap()).unwrap();
        assert!(msg.contains("cacophony"), "{msg}");

        // Paladin: Hammer of Justice and Divine Retribution.
        let mut paladin = spell_combat_state(355, CharacterClass::Paladin, 9);
        push_test_monster(&mut paladin, 13, 10, MonsterKind::Ogre, 200);
        paladin.mana = paladin.max_mana();
        let mana_before = paladin.mana;
        assert!(paladin.cast_hammer_of_justice(1, 0));
        assert_eq!(paladin.mana, mana_before - 7);
        let damage = 200 - paladin.monsters[0].hp;
        assert!((9..=25).contains(&damage), "hammer damage {damage}");
        paladin.monsters.clear();
        push_test_monster(&mut paladin, 11, 10, MonsterKind::Ogre, 200);
        push_test_monster(&mut paladin, 12, 10, MonsterKind::Ogre, 200);
        paladin.hit_points = 1;
        paladin.mana = paladin.max_mana();
        assert!(paladin.cast_divine_retribution());
        assert!(paladin.monsters[0].hp < 200 && paladin.monsters[1].hp < 200);
        assert!(paladin.hit_points > 1);
        let msg = core::str::from_utf8(paladin.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Divine retribution"), "{msg}");

        // Spells only appear in the cast prompt at their unlock level.
        let mut low_wizard = DungeonState::new_with_seed(356);
        low_wizard.select_class(CharacterClass::Wizard);
        low_wizard.level = 7;
        let prompt = low_wizard.cast_prompt_text();
        assert!(!prompt.contains("Disintegrate") && !prompt.contains("Meteor Swarm"));
        low_wizard.level = 9;
        let prompt = low_wizard.cast_prompt_text();
        assert!(prompt.contains("Disintegrate") && prompt.contains("Meteor Swarm"));
    }

    #[test]
    fn escape_cancels_the_cast_prompt_message() {
        let mut state = DungeonState::new_with_seed(357);
        state.select_class(CharacterClass::Druid);
        state.monsters.clear();
        state.items.clear();
        tick_keys(&mut state, b"c");
        assert!(matches!(state.item_prompt, Some(ItemPrompt::CastSpell)));
        let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(last.contains("Cast which spell"), "{last}");
        tick_keys(&mut state, &[0x1b]);
        assert!(state.item_prompt.is_none());
        assert!(!state.options.inventory_open);
        let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(last, "Cancelled.");

        // Escaping a direction prompt also clears the prompt text.
        tick_keys(&mut state, b"c");
        tick_keys(&mut state, b"f");
        assert!(matches!(state.item_prompt, Some(ItemPrompt::PathDirectionTarget)));
        tick_keys(&mut state, &[0x1b]);
        assert!(state.item_prompt.is_none());
        assert_eq!(state.pending_path_spell, 0);
        let last = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(last, "Cancelled.");
    }

    #[test]
    fn wizard_identify_spell_uses_mana_and_the_shared_target_prompt() {
        let mut state = DungeonState::new_with_seed(276);
        state.select_class(CharacterClass::Wizard);
        state.inventory.clear();
        state.scroll_stacks.clear();
        state.equipment = [None; SLOT_COUNT];

        let mana_before = state.mana;
        assert!(!state.cast_identify_spell());
        assert_eq!(state.mana, mana_before);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no unidentified items"), "{msg}");

        let mut sword = Gear::new(ItemKind::IronLongsword);
        assert!(!sword.bonus_known);
        sword.letter = b'c';
        state.inventory.push(sword);
        tick_keys(&mut state, b"c");
        tick_keys(&mut state, b"i");
        assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
        assert!(state.options.inventory_open);
        assert_eq!(state.mana, mana_before - IDENTIFY_SPELL_COST);
        let turn_before = state.turn;
        state.handle_item_prompt(GameKey::Char(b'c'));
        assert!(state.inventory[0].bonus_known);
        assert_eq!(state.inventory[0].name(), "iron longsword +0");
        assert_eq!(state.turn, turn_before + 1);

        let mut second = Gear::new(ItemKind::SteelLongsword);
        second.letter = b'd';
        state.inventory.push(second);
        state.mana = IDENTIFY_SPELL_COST - 1;
        tick_keys(&mut state, b"c");
        tick_keys(&mut state, b"i");
        assert!(state.item_prompt.is_none());
        assert_eq!(state.mana, IDENTIFY_SPELL_COST - 1);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Not enough mana"), "{msg}");

        let mut warrior = DungeonState::new_with_seed(277);
        warrior.select_class(CharacterClass::Warrior);
        warrior.inventory.clear();
        warrior.scroll_stacks.clear();
        warrior.equipment = [None; SLOT_COUNT];
        let mut sword = Gear::new(ItemKind::IronLongsword);
        sword.letter = b'a';
        warrior.inventory.push(sword);
        warrior.mana = 10;
        assert!(!warrior.cast_identify_spell());
        assert_eq!(warrior.mana, 10);
        let msg = core::str::from_utf8(warrior.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Only wizards"), "{msg}");
    }

    #[test]
    fn jewelry_has_exactly_one_fixed_effect_and_no_random_plus() {
        for kind in ITEM_KINDS {
            if !kind.is_jewelry() {
                continue;
            }
            let stat_effect = kind.attribute_bonuses().iter().any(|bonus| *bonus != 0);
            let ac_effect = kind.gear_ac() > 0;
            let sight_effect = kind.sight_bonus() > 0;
            let speed_effect = kind.speed_bonus() > 0;
            let search_effect = kind.search_chance() > 0;
            let effects = usize::from(stat_effect)
                + usize::from(ac_effect)
                + usize::from(sight_effect)
                + usize::from(speed_effect)
                + usize::from(search_effect);
            assert_eq!(effects, 1, "{} must have exactly one effect", kind.name());
            assert_eq!(Gear::with_bonus(kind, 5).bonus, 0, "{} may not have +N", kind.name());
        }

        let mut state = DungeonState::new_with_seed(82);
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        state.dexterity = 10;
        state.strength = 10;

        state.inventory.push(Gear::new(ItemKind::SilverRing));
        assert!(state.equip_carried(0));
        assert_eq!(state.dexterity, 11);
        assert!(state.unequip_slot(GearSlot::LeftRing.index()));
        assert_eq!(state.dexterity, 10);

        // Ring of strength: +2 STR and -1 DEX as its single composite effect.
        state.inventory.clear();
        state.inventory.push(Gear::new(ItemKind::RingOfPower));
        let max_hp = state.max_hp();
        assert!(state.equip_carried(0));
        assert_eq!(state.strength, 12);
        assert_eq!(state.dexterity, 9);
        assert_eq!(state.constitution, 10);
        assert_eq!(state.max_hp(), max_hp);

        // A protection ring gives +1 AC, and never receives a random bonus.
        let mut rng = GameRng::new(9);
        for _ in 0..50 {
            assert_eq!(roll_magic_bonus(ItemKind::CopperRing, 10, &mut rng).bonus, 0);
        }
        state.equipment = [None; SLOT_COUNT];
        let ac_before = state.armor_class();
        state.equipment[GearSlot::LeftRing.index()] =
            Some(Gear::with_bonus(ItemKind::CopperRing, 3));
        assert_eq!(state.armor_class(), ac_before + 1);

        // A light ring extends the light radius.
        state.equipment = [None; SLOT_COUNT];
        let base_sight = state.light_radius();
        state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfLight));
        assert_eq!(state.light_radius(), base_sight + 3);

        // Expanded earring and ring roster covers all six attributes plus
        // deeper AC options and modest trade-off pieces.
        state.equipment = [None; SLOT_COUNT];
        state.inventory.clear();
        state.inventory.push(Gear::new(ItemKind::EarringOfFortitude));
        let hp_before = state.max_hp();
        assert!(state.equip_carried(0));
        assert_eq!(state.constitution, 11);
        assert_eq!(state.max_hp(), hp_before + 2);
        assert_eq!(GearSlot::LeftEarring.label(), "left earring");

        let effect_cases = [
            (ItemKind::EarringOfInsight, [0, 0, 0, 1, 0, 0]),
            (ItemKind::EarringOfWisdom, [0, 0, 0, 0, 1, 0]),
            (ItemKind::EarringOfStrength, [1, 0, 0, 0, 0, 0]),
            (ItemKind::RingOfFocus, [0, 0, 0, 1, 0, 0]),
            (ItemKind::RingOfTheSage, [-1, 0, 0, 1, 1, 0]),
            (ItemKind::RingOfVigor, [1, -1, 1, 0, 0, 0]),
        ];
        for (kind, expected) in effect_cases {
            assert_eq!(kind.attribute_bonuses(), expected, "{}", kind.name());
            assert_eq!(Gear::with_bonus(kind, 4).bonus, 0, "{}", kind.name());
        }
        assert_eq!(ItemKind::EarringOfWarding.gear_ac(), 2);
        assert_eq!(ItemKind::RingOfWarding.gear_ac(), 2);
        assert_eq!(ItemKind::EarringOfWarding.min_depth(), 5);
        assert_eq!(ItemKind::RingOfWarding.min_depth(), 5);
        assert_eq!(ItemKind::EarringOfInsight.article(), "an");
        assert_eq!(ItemKind::RingOfTheSage.article(), "a");
        assert!(GEAR_LOOT.contains(&ItemKind::EarringOfFortitude));
        assert!(GEAR_LOOT.contains(&ItemKind::RingOfVigor));
    }
    #[test]
    fn dual_wielding_attacks_twice_with_penalty_unless_both_light() {
        let mut state = DungeonState::new_with_seed(83);
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.equipment = [None; SLOT_COUNT];
        state.messages.clear();
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 100,
            max_hp: 100, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 0,
            kind: MonsterKind::Rat,
        });

        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelLongsword));
        state.rng = rng_with_requirements(&[(0, 20, 9), (2, 20, 9)]);
        let mut sim = state.rng;
        let _hit1 = sim.next_u32();
        let roll1 = (sim.next_u32() % 8 + 1) as i32;
        let _hit2 = sim.next_u32();
        let roll2 = (sim.next_u32() % 10 + 1) as i32;
        let parts1 = state.weapon_damage_parts(Some(Gear::new(ItemKind::IronLongsword)), true);
        let parts2 = state.weapon_damage_parts(Some(Gear::new(ItemKind::SteelLongsword)), true);
        assert!(parts1.penalized && parts2.penalized);
        let expected = parts1.total_for(roll1) + parts2.total_for(roll2);
        assert!(expected < parts1.total_for(roll1 + 1) + parts2.total_for(roll2 + 1) + 10);
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100 - expected);
        let text: Vec<alloc::string::String> = state
            .messages
            .iter()
            .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
            .collect();
        assert!(text.iter().any(|m| m.contains("Your iron longsword slashes")));
        assert!(text.iter().any(|m| m.contains("Your offhand steel longsword slashes")));

        state.monsters[0].hp = 100;
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
        state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::RustyDagger));
        state.messages.clear();
        state.rng = rng_with_requirements(&[(0, 20, 9), (2, 20, 9)]);
        let mut sim = state.rng;
        let _hit1 = sim.next_u32();
        let roll1 = (sim.next_u32() % 6 + 1) as i32;
        let _hit2 = sim.next_u32();
        let roll2 = (sim.next_u32() % 4 + 1) as i32;
        let parts1 = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        let parts2 = state.weapon_damage_parts(Some(Gear::new(ItemKind::RustyDagger)), false);
        assert!(!parts1.penalized && !parts2.penalized);
        let expected = parts1.total_for(roll1) + parts2.total_for(roll2);
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100 - expected);
        let text: Vec<alloc::string::String> = state
            .messages
            .iter()
            .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
            .collect();
        assert!(text.iter().any(|m| m.contains("Your rapier pierces")));
        assert!(text.iter().any(|m| m.contains("Your offhand rusty dagger stabs")));
    }

    #[test]
    fn pickup_messages_use_natural_articles() {
        let mut state = DungeonState::new_with_seed(91);
        state.items.clear();
        state.inventory.clear();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::ClothGloves,
            amount: 0,
            bonus: 0, bonus_known: false,
                unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
        assert_eq!(state.messages.last().unwrap().as_slice(), b"You pick up a pair of cloth gloves.");

        state.inventory.clear();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::LeatherArmor,
            amount: 0,
            bonus: 0, bonus_known: false,
                unique: 0,
            myth_id: 0,
        });
        assert!(state.pick_item_at_player());
        assert_eq!(state.messages.last().unwrap().as_slice(), b"You pick up a suit of leather armor.");

        state.inventory.clear();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::IronBoots,
            amount: 0,
            bonus: 0, bonus_known: false,
                unique: 0,
            myth_id: 0,
        });
        state.describe_current_space();
        assert_eq!(
            state.messages.last().unwrap().as_slice(),
            b"On the ground here: a pair of iron boots."
        );
    }

    #[test]
    fn autorun_stops_on_stairs_down() {
        let mut state = DungeonState::new_with_seed(45);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 5;
        state.py = 6;
        for x in 5..=12 {
            state.tiles[6 * W + x] = TILE_ROOM;
        }
        state.tiles[6 * W + 8] = TILE_STAIRS;
        state.autorun(1, 0);
        assert_eq!((state.px, state.py), (8, 6));
        assert_eq!(state.turn, 3);
    }

    #[test]
    fn equipping_with_full_message_history_does_not_report_cancelled() {
        let mut state = DungeonState::new_with_seed(92);
        state.monsters.clear();
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let mut sword = Gear::new(ItemKind::IronLongsword);
        sword.letter = b'a';
        state.inventory.push(sword);
        for _ in 0..MESSAGE_HISTORY {
            state.set_message("old message");
        }
        state.item_prompt = Some(ItemPrompt::Equip);
        state.handle_item_prompt(GameKey::Char(b'a'));
        let last = state.messages.last().unwrap();
        let text = core::str::from_utf8(last).unwrap();
        assert!(text.contains("You equip the iron longsword"), "{text}");
        assert!(!text.contains("Cancelled"), "{text}");
    }

    #[test]
    fn wearing_and_removing_armor_takes_two_turns() {
        let mut state = DungeonState::new_with_seed(93);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let mut armor = Gear::new(ItemKind::LeatherArmor);
        armor.letter = b'a';
        state.inventory.push(armor);
        let before = state.turn;
        state.item_prompt = Some(ItemPrompt::Equip);
        state.handle_item_prompt(GameKey::Char(b'a'));
        assert_eq!(state.turn, before + 2);
        assert_eq!(
            state.equipment[GearSlot::Armor.index()].unwrap().kind,
            ItemKind::LeatherArmor
        );
        let before = state.turn;
        state.item_prompt = Some(ItemPrompt::Unequip);
        state.handle_item_prompt(GameKey::Char(b'a'));
        assert_eq!(state.turn, before + 2);
        assert_eq!(state.inventory[0].kind, ItemKind::LeatherArmor);

        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let mut sword = Gear::new(ItemKind::IronLongsword);
        sword.letter = b'a';
        state.inventory.push(sword);
        let before = state.turn;
        state.item_prompt = Some(ItemPrompt::Equip);
        state.handle_item_prompt(GameKey::Char(b'a'));
        assert_eq!(state.turn, before + 1);

        let mut ring = Gear::new(ItemKind::RingOfPower);
        ring.letter = b'b';
        state.inventory.push(ring);
        let before = state.turn;
        state.item_prompt = Some(ItemPrompt::Equip);
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert_eq!(state.turn, before + 1);
        assert_eq!(
            state.equipment[GearSlot::LeftRing.index()].unwrap().kind,
            ItemKind::RingOfPower
        );
    }

    #[test]
    fn killing_blows_name_weapon_in_a_natural_sentence() {
        let mut state = DungeonState::new_with_seed(93);
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::RustyDagger));
        state.messages.clear();
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 1,
            max_hp: 1, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 0,
            kind: MonsterKind::Rat,
        });
        state.rng = rng_with_hit_rolls(&[9]);
        state.attack_monster(0);
        let text: Vec<alloc::string::String> = state
            .messages
            .iter()
            .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
            .collect();
        assert!(
            text.iter().any(|m| m == "You slay the rat with your rusty dagger."),
            "{text:?}"
        );
        assert!(!text.iter().any(|m| m.contains("dagger slays")), "{text:?}");
    }

    struct CaptureConsole {
        out: Vec<u8>,
    }

    impl Console for CaptureConsole {
        fn write_byte(&mut self, byte: u8) {
            self.out.push(byte);
        }
        fn poll_byte(&mut self) -> Option<u8> {
            None
        }
    }

    #[test]
    fn death_screen_shows_zero_over_max_hp_and_character_stats() {
        let mut state = DungeonState::new_with_seed(94);
        state.select_class(CharacterClass::Warrior);
        state.hit_points = 0;
        state.money = 17;
        state.xp = 9;
        let mut console = CaptureConsole { out: Vec::new() };
        {
            let mut ctx = BTerm::new(&mut console);
            state.render_dead(&mut ctx);
        }
        let text = alloc::string::String::from_utf8_lossy(&console.out).into_owned();
        let max_hp = state.max_hp();
        assert!(text.contains(&alloc::format!("HP 0/{}", max_hp)), "{text}");
        assert!(text.contains("Warrior level 1"), "{text}");
        assert!(text.contains("AC "), "{text}");
        assert!(text.contains("XP 9"), "{text}");
        assert!(text.contains("Gold 17"), "{text}");
        assert!(text.contains("STR "), "{text}");
        assert!(text.contains("CHA "), "{text}");
    }

    #[test]
    fn armor_pieces_advance_with_tier_and_accessories_are_reduced() {
        for kind in ITEM_KINDS {
            if kind.is_gear()
                && !kind.is_weapon()
                && !kind.is_jewelry()
                && kind != ItemKind::Lantern
            {
                assert!(kind.gear_ac() >= 0, "{} has negative AC", kind.name());
            }
        }
        assert!(ItemKind::PaddedArmor.gear_ac() < ItemKind::LeatherArmor.gear_ac());
        assert!(ItemKind::LeatherArmor.gear_ac() < ItemKind::ChainMail.gear_ac());
        assert!(ItemKind::ChainMail.gear_ac() < ItemKind::PlateArmor.gear_ac());
        assert!(ItemKind::PlateArmor.gear_ac() < ItemKind::RunicArmor.gear_ac());

        // Hats, gloves, boots, and trousers lost 1 base AC, never below 0.
        for kind in [
            ItemKind::LeatherCap,
            ItemKind::ClothGloves,
            ItemKind::LeatherGloves,
            ItemKind::ClothTrousers,
            ItemKind::LeatherTrousers,
            ItemKind::SoftBoots,
            ItemKind::LeatherBoots,
            ItemKind::ElvenBoots,
            ItemKind::BootsOfSwiftness,
        ] {
            assert_eq!(kind.gear_ac(), 0, "{} should floor at 0 AC", kind.name());
        }
        assert_eq!(ItemKind::IronHelmet.gear_ac(), 1);
        assert_eq!(ItemKind::HelmOfInsight.gear_ac(), 1);
        assert_eq!(ItemKind::GreatHelm.gear_ac(), 2);
        assert_eq!(ItemKind::GauntletsOfStrength.gear_ac(), 1);
        assert_eq!(ItemKind::StuddedTrousers.gear_ac(), 1);
        assert_eq!(ItemKind::IronBoots.gear_ac(), 1);
    }

    #[test]
    fn magic_weapons_add_to_hit_and_damage_and_magic_armor_adds_ac() {
        let mut state = DungeonState::new_with_seed(95);
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.equipment = [None; SLOT_COUNT];

        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::with_bonus(ItemKind::IronLongsword, 3));
        let parts = state.weapon_damage_parts(Some(Gear::with_bonus(ItemKind::IronLongsword, 3)), false);
        assert_eq!(parts.dice, Dice::new(1, 8));
        assert_eq!(parts.magic, 3);
        assert_eq!(parts.ability, 5);
        assert_eq!(parts.min_total(), 1 + 5 + 3);
        assert_eq!(parts.max_total(), 8 + 5 + 3);
        assert_eq!(
            state.equipment[GearSlot::RightHand.index()].unwrap().to_hit_bonus(),
            3
        );
        state.equipment[GearSlot::RightHand.index()] = None;

        let plain_ac = state.armor_class();
        state.equipment[GearSlot::Armor.index()] =
            Some(Gear::with_bonus(ItemKind::LeatherArmor, 2));
        assert_eq!(state.armor_class(), plain_ac + 2 + 2);

        let mut rng = GameRng::new(7);
        let mut saw_bonus = false;
        for _ in 0..200 {
            let gear = roll_magic_bonus(ItemKind::LeatherArmor, 8, &mut rng);
            assert!(gear.bonus <= 5);
            if gear.bonus > 0 {
                saw_bonus = true;
            }
        }
        assert!(saw_bonus);
    }

    #[test]
    fn debug_log_records_attack_rolls_damage_and_monster_attacks() {
        let mut state = DungeonState::new_with_seed(96);
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::with_bonus(ItemKind::SilveredSword, 1));
        state.px = 10;
        state.py = 10;
        state.messages.clear();
        state.debug_log.clear();
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 40,
            max_hp: 40, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 2,
            kind: MonsterKind::Rat,
        });
        state.rng = rng_with_hit_rolls(&[9, 9]);
        state.attack_monster(0);
        let log = alloc::string::String::from_utf8_lossy(&state.debug_log[0]).into_owned();
        assert!(log.contains("rolled"), "{log}");
        assert!(log.contains("to hit plus 1 magic"), "{log}");
        assert!(log.contains("hit AC 9"), "{log}");
        assert!(log.contains("Player did"), "{log}");
        assert!(log.contains("silvered sword +1"), "{log}");
        assert!(log.contains("still has"), "{log}");

        state.dexterity = 0;
        state.equipment = [None; SLOT_COUNT];
        state.turn = 1;
        state.end_turn();
        let log = state
            .debug_log
            .iter()
            .rev()
            .find(|entry| core::str::from_utf8(entry).unwrap().contains("attacked player"))
            .map(|entry| alloc::string::String::from_utf8_lossy(entry).into_owned())
            .unwrap();
        assert!(log.contains("attacked player"), "{log}");
        assert!(log.contains("against AC"), "{log}");
        assert!(log.contains("rolled"), "{log}");
    }

    #[test]
    fn debug_overlay_renders_stats_to_hit_damage_and_action_log() {
        let mut state = DungeonState::new_with_seed(97);
        state.options.debug_open = true;
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        state.record_debug(alloc::string::String::from(
            "Player attacked a rat with iron longsword, rolled 14 to hit plus 0 magic = 14, hit AC 9.",
        ));
        let mut console = CaptureConsole { out: Vec::new() };
        {
            let mut ctx = BTerm::new(&mut console);
            state.render_debug(&mut ctx);
        }
        let text = alloc::string::String::from_utf8_lossy(&console.out).into_owned();
        assert!(text.contains("DEBUG"), "{text}");
        assert!(text.contains("to-hit d20 + 0 magic"), "{text}");
        assert!(text.contains("damage"), "{text}");
        assert!(text.contains("ACTION LOG"), "{text}");
        assert!(text.contains("Player attacked a rat"), "{text}");
    }

    #[test]
    fn player_and_monster_messages_both_remain_visible_with_full_history() {
        let mut state = DungeonState::new_with_seed(98);
        state.class = CharacterClass::Warrior;
        state.px = 10;
        state.py = 10;
        state.dexterity = 0;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 40,
            max_hp: 40, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 2,
            kind: MonsterKind::Rat,
        });
        for _ in 0..MESSAGE_HISTORY {
            state.set_message("old message");
        }
        state.begin_action();
        state.rng = rng_with_hit_rolls(&[9, 10]);
        state.attack_monster(0);
        state.end_turn();
        state.finish_action();

        let visible: Vec<alloc::string::String> = state.messages[state.message_shown.min(state.messages.len())..]
            .iter()
            .map(|m| alloc::string::String::from_utf8_lossy(m).into_owned())
            .collect();
        assert!(visible.iter().any(|m| m.contains("iron longsword")), "{visible:?}");
        assert!(
            visible.iter().any(|m| m.contains("rat bites you") || m.contains("rat misses you")),
            "{visible:?}"
        );
    }

    #[test]
    fn headwear_does_not_use_the_trap_symbol() {
        for kind in [ItemKind::LeatherCap, ItemKind::IronHelmet, ItemKind::HelmOfInsight] {
            assert_eq!(kind.glyph(), b'[');
            assert_ne!(kind.glyph(), b'^');
        }
    }

    #[test]
    fn short_messages_share_a_display_line() {
        let mut state = DungeonState::new_with_seed(99);
        state.messages.clear();
        state.message_shown = 0;
        state.set_message("You miss the rat.");
        state.set_message("The rat hits you.");
        let (lines, more) = state.wrapped_message_page();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "You miss the rat. The rat hits you.");
        assert!(!more);
    }

    #[test]
    fn hp_colour_turns_yellow_then_red_as_it_drops() {
        let mut state = DungeonState::new_with_seed(100);
        state.constitution = 10;
        state.level = 1;
        state.depth = 1;
        state.hit_points = 24;
        assert_eq!(state.hp_color(), 96);
        state.hit_points = 13;
        assert_eq!(state.hp_color(), 96);
        state.hit_points = 12;
        assert_eq!(state.hp_color(), 93);
        state.hit_points = 7;
        assert_eq!(state.hp_color(), 93);
        state.hit_points = 6;
        assert_eq!(state.hp_color(), 91);
        state.hit_points = 1;
        assert_eq!(state.hp_color(), 91);
    }

    #[test]
    fn gear_letters_stay_sticky_until_dropped() {
        let mut state = DungeonState::new_with_seed(101);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.equipment = [None; SLOT_COUNT];

        let place = |state: &mut DungeonState, kind: ItemKind| {
            state.items.push(Item {
                blessing: None,
                x: state.px,
                y: state.py,
                kind,
                amount: 0,
                bonus: 0, bonus_known: false,
                unique: 0,
                myth_id: 0,
            });
            assert!(state.pick_item_at_player());
        };
        place(&mut state, ItemKind::IronLongsword);
        place(&mut state, ItemKind::LeatherArmor);
        assert_eq!(state.inventory[0].letter, b'a');
        assert_eq!(state.inventory[1].letter, b'b');

        // Dropping the first item frees 'a'; the remaining gear keeps 'b'.
        assert!(state.drop_inventory_index(0));
        assert_eq!(state.inventory.len(), 1);
        assert_eq!(state.inventory[0].letter, b'b');
        state.items.clear();

        // New loot takes the lowest free letter without disturbing existing gear.
        place(&mut state, ItemKind::Rapier);
        assert_eq!(state.inventory.len(), 2);
        assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::Rapier).unwrap().letter, b'a');
        assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::LeatherArmor).unwrap().letter, b'b');

        // Equipping and unequipping preserves the item's letter.
        let armor_index = state.inventory.iter().position(|g| g.kind == ItemKind::LeatherArmor).unwrap();
        assert!(state.equip_carried(armor_index));
        assert_eq!(state.equipment[GearSlot::Armor.index()].unwrap().letter, b'b');
        assert_eq!(state.slot_for_letter(b'b'), Some(GearSlot::Armor.index()));
        assert!(state.unequip_slot(GearSlot::Armor.index()));
        assert_eq!(state.inventory.iter().find(|g| g.kind == ItemKind::LeatherArmor).unwrap().letter, b'b');
        assert_eq!(state.carried_index_for_letter(b'b'), Some(1));

        // A potion stack also keeps its assigned letter while it exists.
        place(&mut state, ItemKind::Potion);
        let potion_letter = state.potion_stacks[0].letter;
        assert!(potion_letter >= b'c');
        place(&mut state, ItemKind::IronHelmet);
        assert_eq!(state.potion_stacks[0].letter, potion_letter);
    }

    #[test]
    fn weapon_miss_messages_put_the_monster_before_the_weapon() {
        let state = DungeonState::new_with_seed(102);
        assert_eq!(
            state.attack_misses_description(Some(Gear::new(ItemKind::SilveredSword)), false, "orc", false),
            "You miss the orc with your silvered sword."
        );
        assert_eq!(
            state.attack_misses_description(Some(Gear::new(ItemKind::RustyDagger)), true, "rat", false),
            "You miss the rat with your offhand rusty dagger."
        );
        assert_eq!(state.attack_misses_description(None, false, "rat", false), "You miss the rat.");
    }

    #[test]
    fn looking_at_gear_on_stairs_mentions_both() {
        let mut state = DungeonState::new_with_seed(103);
        state.items.clear();
        state.tiles[state.py * W + state.px] = TILE_STAIRS;
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::IronHelmet,
            amount: 0,
            bonus: 1, bonus_known: true,
                unique: 0,
            myth_id: 0,
        });
        state.describe_current_space();
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("iron helmet +1"), "{text}");
        assert!(text.contains("staircase leads down"), "{text}");
    }

    #[test]
    fn weapon_dice_follow_weapon_type() {
        assert_eq!(ItemKind::RustyDagger.weapon_dice(), Dice::new(1, 4));
        assert_eq!(ItemKind::ShortSword.weapon_dice(), Dice::new(1, 6));
        assert_eq!(ItemKind::IronLongsword.weapon_dice(), Dice::new(1, 8));
        assert_eq!(ItemKind::RunedSword.weapon_dice(), Dice::new(1, 12));
    }

    #[test]
    fn natural_one_always_misses_and_natural_twenty_always_hits() {
        // Player natural 1 misses even against a rat's low AC.
        let mut state = DungeonState::new_with_seed(104);
        state.class = CharacterClass::Warrior;
        state.px = 10;
        state.py = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::IronLongsword));
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 40,
            max_hp: 40, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 0,
            kind: MonsterKind::Rat,
        });
        state.rng = rng_with_first_d20(1);
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 40);

        // Monster natural 1 misses even with an overwhelming attack bonus.
        state.dexterity = 0;
        state.monsters[0].attack = 100;
        state.rng = rng_with_first_d20(1);
        let hp = state.hit_points;
        state.monster_turn(0);
        assert_eq!(state.hit_points, hp);

        // Monster natural 20 hits regardless of the player's AC.
        state.hit_points = 24;
        state.monsters[0].attack = 0;
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
        state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::SteelShield));
        state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::IronHelmet));
        state.equipment[GearSlot::Gloves.index()] = Some(Gear::new(ItemKind::GauntletsOfStrength));
        state.equipment[GearSlot::Trousers.index()] = Some(Gear::new(ItemKind::StuddedTrousers));
        state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::IronBoots));
        state.dexterity = 0;
        assert!(state.monsters[0].attack < state.armor_class());
        state.rng = rng_with_first_d20(20);
        state.monster_turn(0);
        assert_eq!(state.hit_points, 24); // attack is 0, but the hit landed

        // Player natural 20 against a target whose AC exceeds the normal total.
        state.monsters[0].kind = MonsterKind::Troll; // AC 14
        state.monsters[0].hp = 100;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Rapier));
        state.rng = rng_with_first_d20(20);
        let mut sim = state.rng;
        let _natural = sim.next_u32();
        let roll = (sim.next_u32() % 6 + 1) as i32;
        let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Rapier)), false);
        // 20 vs AC 14 is an automatic hit but only +6 over AC, not a critical.
        let expected = parts.total_for(roll);
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100 - expected);
        assert!(!state
            .messages
            .last()
            .map(|m| core::str::from_utf8(m).unwrap().contains("Critical hit!"))
            .unwrap_or(false));
    }

    #[test]
    fn rolling_ten_over_ac_deals_critical_damage_with_weapon_multiplier() {
        assert_eq!(ItemKind::Rapier.critical_multiplier(), 2);
        assert_eq!(ItemKind::Scythe.critical_multiplier(), 3);
        assert_eq!(ItemKind::IronLongsword.critical_multiplier(), 2);

        let mut state = DungeonState::new_with_seed(105);
        state.class = CharacterClass::Warrior;
        state.px = 10;
        state.py = 10;
        state.level = 1;
        state.strength = 10;
        state.dexterity = 10;
        state.wisdom = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Scythe));
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 100,
            max_hp: 100, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 0,
            kind: MonsterKind::Rat, // AC 9
        });
        // Roll 19 + 0 >= AC 9 + 10 -> critical with a scythe (x3).
        state.rng = rng_with_first_d20(19);
        let mut sim = state.rng;
        let _natural = sim.next_u32();
        let roll = (sim.next_u32() % 10 + 1) as i32;
        let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Scythe)), false);
        let expected = parts.total_for(roll) * 3;
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100 - expected);
    }

    #[test]
    fn trolls_regenerate_and_goblinoids_spawn_in_groups() {
        let mut state = DungeonState::new_with_seed(106);
        state.px = 10;
        state.py = 10;
        state.monsters.clear();
        state.debug_log.clear();
        state.monsters.push(Monster {
            x: 0,
            y: 0,
            hp: 5,
            max_hp: 20, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 0,
            kind: MonsterKind::Troll,
        });
        state.end_turn(); // turn 1: troll regeneration period is 2, so no heal yet
        assert_eq!(state.monsters[0].hp, 5);
        state.end_turn(); // turn 2: heals 1
        assert_eq!(state.monsters[0].hp, 6);
        let log = alloc::string::String::from_utf8_lossy(state.debug_log.last().unwrap()).into_owned();
        assert!(log.contains("regenerated 1"), "{log}");

        let mut saw_group = false;
        for seed in 0..100u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, 4);
            let mut rng = GameRng::new(seed ^ 0xabcd);
            let mut named_mask = 0u16;
            let monsters =
                spawn_monsters(&tiles, &rooms, level_kind, 4, &mut rng, &mut named_mask);
            for kind in [
                MonsterKind::Goblin,
                MonsterKind::GoblinArcher,
                MonsterKind::Hobgoblin,
                MonsterKind::Orc,
                MonsterKind::OrcArcher,
                MonsterKind::Bugbear,
            ] {
                if monsters.iter().filter(|m| m.kind == kind).count() >= 2 {
                    saw_group = true;
                }
            }
        }
        assert!(saw_group, "expected goblinoid warbands at depth 4");
    }

    #[test]
    fn goblin_archers_shoot_from_range_without_moving() {
        let mut state = DungeonState::new_with_seed(107);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.monsters.clear();
        state.messages.clear();
        state.debug_log.clear();
        state.monsters.push(Monster {
            x: 14,
            y: 10,
            hp: 6,
            max_hp: 6, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 2,
            kind: MonsterKind::GoblinArcher,
        });
        state.rng = rng_with_first_d20(20);
        let mut sim = state.rng;
        let _hit = sim.next_u32();
        let damage = (sim.next_u32() % 6 + 1) as i32;
        let hp = state.hit_points;
        state.end_turn();
        assert_eq!(state.hit_points, hp - damage);
        assert_eq!((state.monsters[0].x, state.monsters[0].y), (14, 10));
        let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(message.contains("goblin archer shoots you"), "{message}");
        let log = state
            .debug_log
            .iter()
            .rev()
            .find(|entry| core::str::from_utf8(entry).unwrap().contains("shot player"))
            .map(|entry| alloc::string::String::from_utf8_lossy(entry).into_owned())
            .unwrap();
        assert!(log.contains("shot player"), "{log}");
        assert!(log.contains("1d6"), "{log}");
    }

    #[test]
    fn potion_types_stack_separately_and_cure_poison_and_disease() {
        let mut state = DungeonState::new_with_seed(108);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.constitution = 10;
        state.level = 1;
        state.depth = 1;
        let healthy_max = state.max_hp();
        for kind in [
            ItemKind::CurePoisonPotion,
            ItemKind::CurePoisonPotion,
            ItemKind::CureDiseasePotion,
            ItemKind::Potion,
            ItemKind::Potion,
        ] {
            state.items.push(Item {
                blessing: None,
                x: state.px,
                y: state.py,
                kind,
                amount: 0,
                bonus: 0, bonus_known: false,
                unique: 0,
                myth_id: 0,
            });
            assert!(state.pick_item_at_player());
        }
        assert_eq!(state.potion_stacks.len(), 3);
        assert_eq!(state.total_potions(), 5);
        assert_eq!(state.carried_len(), 3);

        state.poisoned_turns = 4;
        state.diseased = true;
        assert_eq!(state.max_hp(), healthy_max - 4);
        let poison_letter = state
            .potion_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::CurePoisonPotion)
            .unwrap()
            .letter;
        let disease_letter = state
            .potion_stacks
            .iter()
            .find(|stack| stack.kind == ItemKind::CureDiseasePotion)
            .unwrap()
            .letter;
        assert!(state.quaff_potion(poison_letter));
        assert_eq!(state.poisoned_turns, 0);
        assert!(state.quaff_potion(disease_letter));
        assert!(!state.diseased);
        assert_eq!(state.max_hp(), healthy_max);
    }

    #[test]
    fn snakes_poison_and_the_poison_ticks_each_turn_until_cured() {
        let mut state = DungeonState::new_with_seed(109);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.dexterity = 0;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 8,
            max_hp: 8, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 2,
            kind: MonsterKind::Snake,
        });
        state.rng = rng_with_first_d20(20);
        let hp = state.hit_points;
        state.end_turn();
        // 2 bite + 2 venom, then 1 poison tick; poison has 5 turns left.
        assert_eq!(state.hit_points, hp - 5);
        assert_eq!(state.poisoned_turns, 5);
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::CurePoisonPotion,
            count: 1,
            letter: b'a', myth_id: 0 ,
        });
        assert!(state.quaff_potion(b'a'));
        assert_eq!(state.poisoned_turns, 0);
    }

    #[test]
    fn bats_can_disease_the_player_and_cure_disease_restores_max_hp() {
        let mut state = DungeonState::new_with_seed(110);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.dexterity = 0;
        state.constitution = 10;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 5,
            max_hp: 5, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            attack: 1,
            kind: MonsterKind::Bat,
        });
        // Find a seed where the bat hits naturally and its disease roll succeeds.
        let mut chosen = None;
        for seed in 0..10_000u64 {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 20 + 1 == 20 && rng.next_u32() % 100 < 40 {
                chosen = Some(GameRng::new(seed));
                break;
            }
        }
        state.rng = chosen.unwrap();
        let max_before = state.max_hp();
        state.end_turn();
        assert!(state.diseased);
        assert_eq!(state.max_hp(), max_before - 4);
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::CureDiseasePotion,
            count: 1,
            letter: b'a', myth_id: 0 ,
        });
        assert!(state.quaff_potion(b'a'));
        assert!(!state.diseased);
        assert_eq!(state.max_hp(), max_before);
    }

    #[test]
    fn relative_speed_grants_extra_monster_actions() {
        let mut state = DungeonState::new_with_seed(111);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.speed = 10;
        state.hit_points = 1000;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 1000,
            max_hp: 1000,
            attack: 0,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            kind: MonsterKind::Rat, // speed 1.2
        });
        state.debug_log.clear();
        for _ in 0..4 {
            state.end_turn();
        }
        let count_actions = |state: &DungeonState| {
            state
                .debug_log
                .iter()
                .filter(|entry| {
                    core::str::from_utf8(entry)
                        .map(|text| text.contains("attacked player"))
                        .unwrap_or(false)
                })
                .count()
        };
        assert_eq!(count_actions(&state), 4);
        state.end_turn();
        // Fifth round: 4 * 0.2 remainder reaches 1.0 -> two actions.
        assert_eq!(count_actions(&state), 6);

        // Equipping +0.2 speed makes the player equally fast, so no double action.
        state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::BootsOfSwiftness));
        state.monsters[0].energy = 0;
        state.debug_log.clear();
        for _ in 0..5 {
            state.end_turn();
        }
        assert_eq!(count_actions(&state), 5);
    }

    #[test]
    fn rare_speed_items_increase_player_speed() {
        let mut state = DungeonState::new_with_seed(112);
        state.equipment = [None; SLOT_COUNT];
        state.speed = 10;
        assert_eq!(state.effective_speed(), 10);
        state.equipment[GearSlot::Boots.index()] = Some(Gear::new(ItemKind::BootsOfSwiftness));
        assert_eq!(state.effective_speed(), 12);
        state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfHaste));
        assert_eq!(state.effective_speed(), 14);

        let mut saw_rare = false;
        let mut rng = GameRng::new(123);
        for _ in 0..2000 {
            let kind = random_gear_loot(8, &mut rng);
            if matches!(kind, ItemKind::BootsOfSwiftness | ItemKind::RingOfHaste) {
                saw_rare = true;
            }
        }
        assert!(saw_rare, "rare speed items should appear on deep levels");
    }

    #[test]
    fn elemental_weapons_trigger_immunities_and_vulnerabilities() {
        assert_eq!(ItemKind::FlamingLongsword.damage_type(), DamageType::Fire);
        assert_eq!(ItemKind::FrostLongsword.damage_type(), DamageType::Cold);
        assert_eq!(ItemKind::IronLongsword.damage_type(), DamageType::Slashing);
        assert_eq!(ItemKind::Rapier.damage_type(), DamageType::Piercing);
        assert_eq!(ItemKind::Warhammer.damage_type(), DamageType::Bludgeoning);
        assert_eq!(ItemKind::FlamingLongsword.damage_type(), DamageType::Fire);
        assert_eq!(ItemKind::FrostLongsword.damage_type(), DamageType::Cold);
        assert_eq!(ItemKind::HolyBlade.damage_type(), DamageType::Holy);
        assert_eq!(ItemKind::UnholyBlade.damage_type(), DamageType::Unholy);
        assert_eq!(ItemKind::RadiantMace.damage_type(), DamageType::Radiant);
        assert_eq!(ItemKind::NecroticScythe.damage_type(), DamageType::Necrotic);
        assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Bludgeoning), 2);
        assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Radiant), 2);
        assert_eq!(MonsterKind::Wraith.damage_multiplier(DamageType::Necrotic), 0);
        assert_eq!(MonsterKind::Wraith.damage_multiplier(DamageType::Radiant), 2);
        assert_eq!(MonsterKind::FrostTroll.damage_multiplier(DamageType::Cold), 0);
        assert_eq!(MonsterKind::FrostTroll.damage_multiplier(DamageType::Fire), 2);
        assert_eq!(MonsterKind::FireImp.damage_multiplier(DamageType::Fire), 0);
        assert_eq!(MonsterKind::FireImp.damage_multiplier(DamageType::Cold), 2);
        assert_eq!(MonsterKind::Skeleton.damage_multiplier(DamageType::Poison), 0);
        assert!(MonsterKind::FrostTroll.regenerates());

        let setup = || {
            let mut state = DungeonState::new_with_seed(113);
            state.tiles = vec![TILE_ROOM; W * H];
            state.class = CharacterClass::Warrior;
            state.level = 1;
            state.strength = 10;
            state.dexterity = 10;
            state.wisdom = 10;
            state.px = 10;
            state.py = 10;
            state.equipment = [None; SLOT_COUNT];
            state.monsters.clear();
            state.monsters.push(Monster {
                x: 11,
                y: 10,
                hp: 100,
                max_hp: 100,
                attack: 0,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
                kind: MonsterKind::FrostTroll,
            });
            state.messages.clear();
            state
        };

        let mut state = setup();
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::FlamingLongsword));
        state.rng = rng_with_hit_rolls(&[14]);
        let mut sim = state.rng;
        let _hit = sim.next_u32();
        let roll = (sim.next_u32() % 8 + 1) as i32;
        let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::FlamingLongsword)), false);
        let expected = parts.total_for(roll) * 2;
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100 - expected);
        let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(message.contains("It is vulnerable to fire damage!"), "{message}");

        let mut killing_state = setup();
        killing_state.monsters[0].hp = 1;
        killing_state.monsters[0].max_hp = 1;
        killing_state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::FlamingLongsword));
        killing_state.rng = rng_with_hit_rolls(&[14]);
        killing_state.attack_monster(0);
        assert!(!killing_state.monsters[0].is_alive());
        let message = killing_state
            .messages
            .iter()
            .rev()
            .filter_map(|m| core::str::from_utf8(m).ok())
            .find(|m| m.contains("You slay"))
            .expect("killing blow message should remain in history");
        assert!(message.contains("It was vulnerable to fire damage!"), "{message}");
        assert!(!message.contains("It is vulnerable"), "{message}");

        let mut state = setup();
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::FrostLongsword));
        state.rng = rng_with_hit_rolls(&[14]);
        state.attack_monster(0);
        assert_eq!(state.monsters[0].hp, 100);
        let message = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(message.contains("immune to cold"), "{message}");
    }

    #[test]
    fn unique_items_are_named_and_spawn_only_once_per_playthrough() {
        let restbringer = Gear::unique_gear(1).unwrap();
        assert_eq!(restbringer.name(), "Restbringer");
        assert_eq!(restbringer.kind, ItemKind::SteelLongsword);
        assert_eq!(restbringer.damage_type(), DamageType::Holy);
        assert_eq!(restbringer.bonus, 2);

        let mut mask = 0u32;
        let mut rng = GameRng::new(777);
        let mut seen = [false; UNIQUE_ITEMS.len()];
        for _ in 0..200 {
            if let Some(gear) = take_random_unique(10, &mut rng, &mut mask) {
                assert!(gear.unique > 0);
                let index = gear.unique as usize - 1;
                assert!(!seen[index], "{} spawned twice", gear.name());
                seen[index] = true;
            }
        }
        assert!(seen.iter().all(|seen| *seen));
        assert_eq!(mask, (1u32 << UNIQUE_ITEMS.len()) - 1);
        assert!(take_random_unique(10, &mut rng, &mut mask).is_none());
    }

    #[test]
    fn gear_modifies_ac_and_soaks_specific_damage_types() {
        let mut state = DungeonState::new_with_seed(114);
        state.class = CharacterClass::Warrior;
        state.level = 1;
        state.dexterity = 10;
        state.equipment = [None; SLOT_COUNT];

        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
        let chain_ac = state.armor_class();
        assert_eq!(chain_ac, 14);
        assert_eq!(state.armor_class_vs(DamageType::Slashing), chain_ac + 2);
        assert_eq!(state.armor_class_vs(DamageType::Bludgeoning), chain_ac - 2);
        assert_eq!(state.armor_soak_vs(DamageType::Slashing), 1);
        assert_eq!(state.armor_soak_vs(DamageType::Bludgeoning), 0);

        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::RunicArmor));
        let runic_ac = state.armor_class();
        assert_eq!(runic_ac, 17);
        assert_eq!(state.armor_class_vs(DamageType::Fire), runic_ac + 2);
        assert_eq!(state.armor_class_vs(DamageType::Cold), runic_ac + 2);
        assert_eq!(state.armor_class_vs(DamageType::Unholy), runic_ac - 1);
        assert_eq!(state.armor_soak_vs(DamageType::Fire), 1);
        assert_eq!(state.armor_soak_vs(DamageType::Necrotic), 1);

        // Fire imp hits a runic-armor wearer: 1 point soaked from its 3 damage.
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.dexterity = 0;
        state.hit_points = 100;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 10,
            max_hp: 10,
            attack: 3,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
            kind: MonsterKind::FireImp,
        });
        state.rng = rng_with_first_d20(20);
        state.end_turn();
        assert_eq!(state.hit_points, 98);
    }

    #[test]
    fn paladins_halve_incoming_holy_damage() {
        let make_state = |class: CharacterClass| {
            let mut state = DungeonState::new_with_seed(115);
            state.tiles = vec![TILE_ROOM; W * H];
            state.class = class;
            state.level = 1;
            state.dexterity = 0;
            state.hit_points = 100;
            state.equipment = [None; SLOT_COUNT];
            state.monsters.clear();
            state.monsters.push(Monster {
                x: 11,
                y: 10,
                hp: 12,
                max_hp: 12,
                attack: 10,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0,
                kind: MonsterKind::Zealot,
            });
            state.px = 10;
            state.py = 10;
            state.rng = rng_with_first_d20(20);
            state
        };
        assert_eq!(MonsterKind::Zealot.damage_type(), DamageType::Holy);

        let mut paladin = make_state(CharacterClass::Paladin);
        paladin.end_turn();
        assert_eq!(paladin.hit_points, 95);

        let mut warrior = make_state(CharacterClass::Warrior);
        warrior.end_turn();
        assert_eq!(warrior.hit_points, 90);
    }

    #[test]
    fn named_monsters_spawn_once_with_their_names_and_bonuses() {
        let mut mask = 0u16;
        let mut seen = [false; NAMED_MONSTERS.len()];
        let mut found = 0usize;
        let depth = 10;
        let depth_attack_bonus = (depth as i32 - 1) / 2;
        for seed in 0..500u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, depth);
            let mut rng = GameRng::new(seed ^ 0x55aa);
            let monsters =
                spawn_monsters(&tiles, &rooms, level_kind, depth, &mut rng, &mut mask);
            for monster in monsters.iter().filter(|m| m.name_id > 0) {
                let index = monster.name_id as usize - 1;
                assert!(!seen[index], "{} spawned twice", monster.name());
                seen[index] = true;
                found += 1;
                let def = named_def(monster.name_id).unwrap();
                assert_eq!(monster.name(), def.name);
                assert_eq!(monster.kind, def.kind);
                assert_eq!(
                    monster.attack,
                    monster.kind.def().attack + depth_attack_bonus + def.attack_bonus
                );
            }
        }
        assert!(found >= 2);
        assert_eq!(mask, (1u16 << NAMED_MONSTERS.len()) - 1);
    }

    #[test]
    fn monster_tables_and_mythic_roster_are_depth_banded() {
        let mut rng = GameRng::new(0x1234_5678);
        for _ in 0..5000 {
            let kind = choose_monster_kind(5, &mut rng);
            assert!(
                !matches!(kind, MonsterKind::DragonWhelp | MonsterKind::Lich),
                "depth 5 should not spawn {kind:?}"
            );
        }
        for _ in 0..5000 {
            let kind = choose_monster_kind(4, &mut rng);
            assert!(
                !matches!(
                    kind,
                    MonsterKind::Jiangshi
                        | MonsterKind::Rakshasa
                        | MonsterKind::Oni
                        | MonsterKind::Dullahan
                        | MonsterKind::Wendigo
                        | MonsterKind::Draugr
                        | MonsterKind::Manticore
                        | MonsterKind::FeatheredSerpent
                        | MonsterKind::Taniwha
                        | MonsterKind::Ifrit
                ),
                "depth 4 spawned gated mythic {kind:?}"
            );
        }
        let mut saw_dragon = false;
        let mut saw_lich = false;
        for _ in 0..5000 {
            match choose_monster_kind(7, &mut rng) {
                MonsterKind::DragonWhelp => saw_dragon = true,
                MonsterKind::Lich => saw_lich = true,
                _ => {}
            }
        }
        assert!(saw_dragon && saw_lich, "depth 7 should include dragon whelps and liches");

        let mut saw_late_mythic = false;
        for _ in 0..5000 {
            if matches!(
                choose_monster_kind(8, &mut rng),
                MonsterKind::FeatheredSerpent | MonsterKind::Taniwha | MonsterKind::Ifrit
            ) {
                saw_late_mythic = true;
                break;
            }
        }
        assert!(saw_late_mythic, "depth 8 should unlock late mythic creatures");
    }

    #[test]
    fn named_monsters_are_capped_per_level_and_dead_boss_rooms_get_guards() {
        let mut saw_named = false;
        for seed in 0..200u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, 10);
            let mut rng = GameRng::new(seed ^ 0x77aa);
            let mut mask = 0u16;
            let monsters =
                spawn_monsters(&tiles, &rooms, level_kind, 10, &mut rng, &mut mask);
            let named_count = monsters.iter().filter(|m| m.name_id > 0).count();
            assert!(named_count <= 1, "level {seed} spawned {named_count} named monsters");
            saw_named |= named_count == 1;
        }
        assert!(saw_named, "expected at least one named spawn");

        let mut checked = false;
        for seed in 0..200u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, 10);
            let Some(room) = rooms
                .iter()
                .find(|room| room_theme_named_monster_id(room.theme).is_some())
            else {
                continue;
            };
            let id = room_theme_named_monster_id(room.theme).unwrap();
            let def = named_def(id).unwrap();
            let mut mask = u16::MAX;
            let mut rng = GameRng::new(seed ^ 0xbeef);
            let monsters =
                spawn_monsters(&tiles, &rooms, level_kind, 10, &mut rng, &mut mask);
            assert!(!monsters.iter().any(|m| m.name_id > 0));
            let guards = monsters
                .iter()
                .filter(|m| {
                    m.kind == def.kind
                        && (m.x as i32) > room.x1
                        && (m.x as i32) < room.x2
                        && (m.y as i32) > room.y1
                        && (m.y as i32) < room.y2
                })
                .count();
            assert!(
                guards >= 1,
                "dead boss room for {} should contain guards",
                def.name
            );
            checked = true;
            break;
        }
        assert!(checked, "expected a high-level themed boss room");
    }

    #[test]
    fn examine_command_reports_gear_properties() {
        let mut state = DungeonState::new_with_seed(116);
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let mut restbringer = Gear::unique_gear(1).unwrap();
        restbringer.letter = b'a';
        state.inventory.push(restbringer);
        let mut chain = Gear::with_bonus(ItemKind::ChainMail, 1);
        chain.letter = b'b';
        state.inventory.push(chain);

        let unique_text = state.examine_item(b'a').unwrap();
        assert!(unique_text.contains("Restbringer"), "{unique_text}");
        assert!(unique_text.contains("unique steel longsword +2"), "{unique_text}");
        assert!(unique_text.contains("holy"), "{unique_text}");
        assert!(unique_text.contains("+2 to hit and damage"), "{unique_text}");

        let armor_text = state.examine_item(b'b').unwrap();
        assert!(armor_text.contains("gives 4 base AC plus 1 magical AC (5 total)"), "{armor_text}");
        assert!(armor_text.contains("slashing +2"), "{armor_text}");
        assert!(armor_text.contains("bludgeoning -2"), "{armor_text}");
        assert!(armor_text.contains("slashing 1"), "{armor_text}");

        for ch in b"#ex" {
            state.handle_command_key(GameKey::Char(*ch));
        }
        state.handle_command_key(GameKey::Char(b'\n'));
        assert!(matches!(state.item_prompt, Some(ItemPrompt::Examine)));
    }

    #[test]
    fn closed_doors_block_sight_and_open_when_walked_into() {
        let mut state = DungeonState::new_with_seed(117);
        state.tiles = vec![TILE_ROCK; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 10;
        state.py = 10;
        state.tiles[10 * W + 10] = TILE_ROOM;
        state.tiles[10 * W + 11] = TILE_DOOR;
        state.tiles[10 * W + 12] = TILE_ROOM;
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 11], "closed door next to visible floor should be seen");
        assert!(!visible[10 * W + 12], "closed door should block sight");
        state.player_move(1, 0);
        assert_eq!(state.tiles[10 * W + 11], TILE_DOOR_OPEN);
        assert_eq!((state.px, state.py), (10, 10));
        assert_eq!(state.turn, 1);
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 12], "open door should let sight through");
        // The open doorway can be entered on a later turn.
        state.player_move(1, 0);
        assert_eq!((state.px, state.py), (11, 10));
        assert_eq!(state.turn, 2);

    }


    #[test]
    fn ranged_attackers_advance_when_line_of_sight_is_broken() {
        let mut state = DungeonState::new_with_seed(119);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.tiles[10 * W + 13] = TILE_WALL;
        state.monsters.clear();
        state.messages.clear();
        state.debug_log.clear();
        state.monsters.push(Monster {
            x: 16,
            y: 10,
            hp: 6,
            max_hp: 6,
            attack: 2,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0, legend_id: 0,
            kind: MonsterKind::GoblinArcher,
        });
        state.end_turn();
        assert_eq!(state.monsters[0].x, 15);
        assert_eq!(state.monsters[0].y, 10);
        assert!(!state
            .debug_log
            .iter()
            .any(|entry| core::str::from_utf8(entry).unwrap().contains("shot player")));

        // When the straight path is blocked, it routes around the wall.
        for _ in 0..4 {
            state.end_turn();
        }
        assert!(
            state.monsters[0].x <= 13 && (state.monsters[0].x, state.monsters[0].y) != (14, 10),
            "archer should route around the wall, got ({}, {})",
            state.monsters[0].x,
            state.monsters[0].y
        );
    }

    #[test]
    fn examine_omits_ac_line_for_jewelry_without_ac() {
        let mut state = DungeonState::new_with_seed(120);
        state.inventory.clear();
        let mut haste = Gear::new(ItemKind::RingOfHaste);
        haste.letter = b'a';
        state.inventory.push(haste);
        let mut strength = Gear::new(ItemKind::RingOfPower);
        strength.letter = b'b';
        state.inventory.push(strength);
        let mut protection = Gear::new(ItemKind::CopperRing);
        protection.letter = b'c';
        state.inventory.push(protection);

        let haste_text = state.examine_item(b'a').unwrap();
        assert!(!haste_text.contains("AC"), "{haste_text}");
        assert!(haste_text.contains("speed"), "{haste_text}");

        let strength_text = state.examine_item(b'b').unwrap();
        assert!(!strength_text.contains("AC"), "{strength_text}");
        assert!(strength_text.contains("STR +2"), "{strength_text}");

        let protection_text = state.examine_item(b'c').unwrap();
        assert!(protection_text.contains("1 AC"), "{protection_text}");
    }

    #[test]
    fn multiple_ground_items_prompt_for_pickup_choice() {
        let mut state = DungeonState::new_with_seed(121);
        state.monsters.clear();
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::Gold, amount: 12, bonus: 0, bonus_known: false, unique: 0, myth_id: 0 });
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::IronLongsword, amount: 0, bonus: 1, bonus_known: false, unique: 0, myth_id: 0 });
        state.items.push(Item { blessing: None, x: state.px, y: state.py, kind: ItemKind::Potion, amount: 0, bonus: 0, bonus_known: false, unique: 0, myth_id: 0 });

        assert!(!state.start_pickup());
        assert!(state.pickup_list);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::Pickup)));
        assert_eq!(state.items.len(), 3);
        assert_eq!(state.turn, 0);

        // Letter b selects the second listed item (the sword).
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert!(!state.pickup_list);
        assert_eq!(state.items.len(), 2);
        assert_eq!(state.inventory[0].kind, ItemKind::IronLongsword);
        assert_eq!(state.inventory[0].bonus, 1);
        assert_eq!(state.turn, 1);

        // Two items remain, so another chooser opens; then a single item
        // remaining is picked up immediately without a prompt.
        assert!(!state.start_pickup());
        state.handle_item_prompt(GameKey::Char(b'a'));
        assert_eq!(state.items.len(), 1);
        assert!(state.potion_stacks.is_empty() || state.total_potions() == 0);
        assert!(state.start_pickup());
        assert_eq!(state.total_potions(), 1);
        assert!(state.items.is_empty());
    }

    #[test]
    fn natural_regeneration_is_based_on_constitution() {
        let mut state = DungeonState::new_with_seed(122);
        state.monsters.clear();
        state.constitution = 10;
        assert_eq!(state.regeneration_period(), 5);
        state.hit_points = state.max_hp() - 5;
        let before = state.hit_points;
        for _ in 0..4 {
            state.end_turn();
        }
        assert_eq!(state.hit_points, before, "CON 10 regenerates only every 5 turns");
        state.end_turn();
        assert_eq!(state.hit_points, before + 1);

        state.constitution = 20;
        assert_eq!(state.regeneration_period(), 2);
        state.constitution = 5;
        assert_eq!(state.regeneration_period(), 10);
        state.constitution = 12;
        state.diseased = true; // disease suppresses natural regeneration
        assert_eq!(state.regeneration_period(), 0);
        state.diseased = false;
        state.poisoned_turns = 3;
        assert_eq!(state.regeneration_period(), 0);
        state.poisoned_turns = 0;
        assert_eq!(state.regeneration_period(), 4);

        // Monsters use the same Constitution-based cadence.
        assert_eq!(MonsterKind::Rat.regeneration_period(), 5);
        assert_eq!(MonsterKind::Troll.regeneration_period(), 2);
        assert_eq!(MonsterKind::Lich.regeneration_period(), 0);

        let mut state = DungeonState::new_with_seed(123);
        state.px = 20;
        state.py = 20;
        state.turn = 4;
        state.monsters.clear();
        state.monsters.push(Monster { x: 0, y: 0, hp: 5, max_hp: 10, attack: 0, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0, kind: MonsterKind::Rat });
        state.monsters.push(Monster { x: 1, y: 0, hp: 5, max_hp: 10, attack: 0, energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false, name_id: 0, legend_id: 0, kind: MonsterKind::Skeleton });
        state.end_turn(); // turn 5
        assert_eq!(state.monsters[0].hp, 6);
        assert_eq!(state.monsters[1].hp, 5);
    }

    #[test]
    fn poison_and_disease_suppress_natural_regeneration_until_cured() {
        let mut state = DungeonState::new_with_seed(124);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.items.clear();
        state.constitution = 20; // would normally heal every 2 turns

        state.diseased = true;
        state.hit_points = state.max_hp() - 5;
        let hp = state.hit_points;
        for _ in 0..4 {
            state.end_turn();
        }
        assert_eq!(state.hit_points, hp, "disease should prevent regeneration");
        state.diseased = false;
        state.hit_points = state.max_hp() - 5;
        let hp = state.hit_points;
        state.end_turn();
        state.end_turn();
        assert!(state.hit_points > hp, "regeneration resumes once cured");

        state.poisoned_turns = 4;
        let hp = state.hit_points;
        state.debug_log.clear();
        for _ in 0..3 {
            state.end_turn();
        }
        assert!(state.hit_points <= hp, "poison should prevent regeneration");
        let log = alloc::string::String::from_utf8_lossy(state.debug_log.last().unwrap()).into_owned();
        assert!(!log.contains("Natural regeneration"), "{log}");
        state.poisoned_turns = 0;
        state.hit_points = state.max_hp() - 3;
        let hp = state.hit_points;
        state.end_turn();
        state.end_turn();
        assert_eq!(state.hit_points, hp + 1, "regeneration resumes after poison cures");
    }

    #[test]
    fn monster_lore_tracks_encounters_and_reports_abilities() {
        let mut state = DungeonState::new_with_seed(123);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 12,
            y: 10,
            hp: 10,
            max_hp: 10,
            attack: 3,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0, legend_id: 0,
            kind: MonsterKind::FireImp,
        });
        let visibility = state.compute_visibility();
        state.note_visible_monsters(&visibility);
        let entries = state.encountered_monsters();
        assert!(entries.contains(&EncounteredMonster::Kind(MonsterKind::FireImp)));
        let info = state.monster_info(EncounteredMonster::Kind(MonsterKind::FireImp)).join(" ");
        assert!(info.contains("fire imp"), "{info}");
        assert!(info.contains("immune to flame"), "{info}");
        assert!(info.contains("immune to fire and unholy damage"), "{info}");
        assert!(info.contains("vulnerable to cold and holy damage"), "{info}");
        assert!(!info.contains("HP "), "{info}");
        assert!(!info.contains("AC "), "{info}");
        assert!(!info.contains("XP "), "{info}");
        assert!(!info.contains("Abilities:"), "{info}");

        for ch in b"#monster" {
            state.handle_command_key(GameKey::Char(*ch));
        }
        state.handle_command_key(GameKey::Char(b'\n'));
        assert!(state.monster_list);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::Monster)));

        // Every unique artifact and named monster has a one-sentence description.
        for def in UNIQUE_ITEMS {
            assert!(!def.description.is_empty());
            assert!(def.description.ends_with('.'));
        }
        for def in NAMED_MONSTERS {
            assert!(!def.description.is_empty());
            assert!(def.description.ends_with('.'));
        }
        for def in MONSTERS.iter() {
            assert!(!def.description.is_empty());
        }
        for def in MYTH_ITEMS.iter() {
            assert!(!def.name.is_empty());
            assert!(def.name.is_ascii());
            assert!(!def.description.is_empty());
            assert!(def.description.ends_with('.'));
            assert!(def.description.is_ascii());
        }
    }

    #[test]
    fn vowel_ware_uses_an_article() {
        assert_eq!(ItemKind::CopperEarring.article(), "an");
        assert_eq!(ItemKind::EarringOfLight.article(), "an");
        assert_eq!(ItemKind::IronLongsword.article(), "an");
        assert_eq!(ItemKind::ClothGloves.article(), "a pair of");
    }

    #[test]
    fn generated_doors_begin_both_open_and_closed() {
        let mut open = 0usize;
        let mut closed = 0usize;
        for seed in 0..30u64 {
            let (tiles, _, _, _, _) = generate_level(seed, 1);
            open += tiles.iter().filter(|tile| **tile == TILE_DOOR_OPEN).count();
            closed += tiles.iter().filter(|tile| **tile == TILE_DOOR).count();
        }
        assert!(open > 0, "expected some generated open doors");
        assert!(closed > 0, "expected some generated closed doors");
    }

    #[test]
    fn about_a_tenth_of_generated_doors_are_hidden() {
        let mut open = 0usize;
        let mut closed = 0usize;
        let mut hidden = 0usize;
        for seed in 0..120u64 {
            for depth in 1..=4u32 {
                let (tiles, _, _, _, _) = generate_level(seed, depth);
                open += tiles.iter().filter(|tile| **tile == TILE_DOOR_OPEN).count();
                closed += tiles.iter().filter(|tile| **tile == TILE_DOOR).count();
                hidden += tiles.iter().filter(|tile| **tile == TILE_HIDDEN_DOOR).count();
            }
        }
        let total = open + closed + hidden;
        assert!(hidden > 0, "expected hidden doors to generate");
        assert!(
            hidden * 100 >= total * 5 && hidden * 100 <= total * 16,
            "hidden doors {hidden} should be roughly a tenth of {total} doors"
        );
    }

    #[test]
    fn search_discovers_nearby_hidden_items_and_doors() {
        let mut state = DungeonState::new_with_seed(15);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.items.clear();
        state.chests.clear();
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.explored = vec![true; W * H];
        state.px = 10;
        state.py = 10;
        state.tiles[10 * W + 11] = TILE_HIDDEN_DOOR;
        state.hidden_items = vec![
            Item {
                blessing: None,
                x: 11,
                y: 10,
                kind: ItemKind::Gold,
                amount: 12,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                bonus_known: false,
            },
            Item {
                blessing: None,
                x: 15,
                y: 10,
                kind: ItemKind::Potion,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                bonus_known: false,
            },
        ];
        let turn_before = state.turn;
        tick_keys(&mut state, b"s");
        assert_eq!(state.turn, turn_before + 1);
        assert_eq!(state.tiles[10 * W + 11], TILE_DOOR);
        assert_eq!(state.hidden_items.len(), 1);
        assert!(state
            .items
            .iter()
            .any(|item| item.kind == ItemKind::Gold && item.amount == 12));
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("hidden item"), "{msg}");
        assert!(msg.contains("hidden door"), "{msg}");
    }

    #[test]
    fn ring_of_seeking_can_perform_a_free_search_each_turn() {
        let mut success_seed = None;
        let mut fail_seed = None;
        for seed in 0..1000u64 {
            let mut rng = GameRng::new(seed);
            let roll = rng.next_u32() % 100;
            if roll < RING_OF_SEEKING_SEARCH_CHANCE {
                if success_seed.is_none() {
                    success_seed = Some(seed);
                }
            } else if fail_seed.is_none() {
                fail_seed = Some(seed);
            }
            if success_seed.is_some() && fail_seed.is_some() {
                break;
            }
        }
        let success_seed = success_seed.unwrap();
        let fail_seed = fail_seed.unwrap();

        let setup = |seed: u64| {
            let mut state = DungeonState::new_with_seed(18);
            state.select_class(CharacterClass::Warrior);
            state.monsters.clear();
            state.items.clear();
            state.chests.clear();
            state.hidden_items.clear();
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.explored = vec![true; W * H];
            state.px = 10;
            state.py = 10;
            state.equipment = [None; SLOT_COUNT];
            state.equipment[GearSlot::LeftRing.index()] =
                Some(Gear::new(ItemKind::RingOfSeeking));
            state.tiles[10 * W + 9] = TILE_HIDDEN_DOOR;
            state.hidden_items.push(Item {
                blessing: None,
                x: 11,
                y: 10,
                kind: ItemKind::Gold,
                amount: 9,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                bonus_known: false,
            });
            state.rng = GameRng::new(seed);
            state
        };

        let mut success = setup(success_seed);
        let turn_before = success.turn;
        success.end_turn();
        assert_eq!(success.turn, turn_before + 1);
        assert_eq!(success.tiles[10 * W + 9], TILE_DOOR);
        assert!(success.hidden_items.is_empty());
        assert!(success
            .items
            .iter()
            .any(|item| item.kind == ItemKind::Gold && item.amount == 9));
        let msg = core::str::from_utf8(success.messages.last().unwrap()).unwrap();
        assert!(msg.contains("hidden item") && msg.contains("hidden door"), "{msg}");

        let mut failed = setup(fail_seed);
        let turn_before = failed.turn;
        failed.end_turn();
        assert_eq!(failed.turn, turn_before + 1);
        assert_eq!(failed.tiles[10 * W + 9], TILE_HIDDEN_DOOR);
        assert_eq!(failed.hidden_items.len(), 1);
        assert!(!failed
            .items
            .iter()
            .any(|item| item.kind == ItemKind::Gold));

        let mut ring = Gear::new(ItemKind::RingOfSeeking);
        ring.letter = b'a';
        failed.inventory.clear();
        failed.inventory.push(ring);
        let text = failed.examine_item(b'a').unwrap();
        assert!(text.contains("search") && text.contains("10%"), "{text}");
        assert_eq!(ItemKind::RingOfSeeking.search_chance(), 10);
    }

    #[test]
    fn chests_spawn_with_one_to_three_items_and_can_be_looted() {
        for seed in 0..40u64 {
            let state = DungeonState::new_with_seed(seed);
            assert_eq!(state.chests.len(), 1, "seed {seed}");
            let chest = &state.chests[0];
            assert!((1..=3).contains(&chest.contents.len()));
            assert_eq!(state.tiles[chest.y * W + chest.x], TILE_CHEST);
        }

        let mut state = DungeonState::new_with_seed(16);
        state.select_class(CharacterClass::Warrior);
        state.monsters.clear();
        state.items.clear();
        state.hidden_items.clear();
        state.chests.clear();
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.px = 10;
        state.py = 10;
        let chest_x = 11;
        let chest_y = 10;
        state.tiles[chest_y * W + chest_x] = TILE_CHEST;
        state.chests.push(Chest {
            x: chest_x,
            y: chest_y,
            contents: vec![
                Item {
                    blessing: None,
                    x: 0,
                    y: 0,
                    kind: ItemKind::Gold,
                    amount: 17,
                    bonus: 0,
                    unique: 0,
                    myth_id: 0,
                    bonus_known: false,
                },
                Item {
                    blessing: None,
                    x: 0,
                    y: 0,
                    kind: ItemKind::Potion,
                    amount: 0,
                    bonus: 0,
                    unique: 0,
                    myth_id: 0,
                    bonus_known: false,
                },
            ],
        });
        let turn_before = state.turn;
        for ch in b"#loot" {
            state.handle_command_key(GameKey::Char(*ch));
        }
        state.handle_command_key(GameKey::Char(b'\n'));
        assert_eq!(state.turn, turn_before + 1);
        assert!(state.chests.is_empty());
        assert_eq!(state.tiles[chest_y * W + chest_x], TILE_ROOM);
        assert!(state
            .items
            .iter()
            .any(|item| item.x == chest_x && item.y == chest_y && item.kind == ItemKind::Gold));
        assert!(state
            .items
            .iter()
            .any(|item| item.x == chest_x && item.y == chest_y && item.kind == ItemKind::Potion));
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("loot") && msg.contains("17 gold"), "{msg}");

        // Looting without a nearby chest is refused and does not take a turn.
        let mut empty = DungeonState::new_with_seed(17);
        empty.monsters.clear();
        empty.chests.clear();
        let turn_before = empty.turn;
        assert!(!empty.loot_chest());
        assert_eq!(empty.turn, turn_before);
        let msg = core::str::from_utf8(empty.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no chest"), "{msg}");
    }

    #[test]
    fn unique_artifacts_are_named_without_an_article() {
        let mut state = DungeonState::new_with_seed(124);
        state.items.clear();
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let emberbrand = Gear::unique_gear(3).unwrap();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: emberbrand.kind,
            amount: 0,
            bonus: emberbrand.bonus, bonus_known: false,
            unique: emberbrand.unique,
            myth_id: 0,
        });
        state.describe_current_space();
        assert_eq!(
            state.messages.last().unwrap().as_slice(),
            b"On the ground here: Emberbrand."
        );
        assert!(state.pick_item_at_player());
        assert_eq!(
            state.messages.last().unwrap().as_slice(),
            b"You pick up Emberbrand."
        );
        let index = state.inventory.iter().position(|g| g.unique == 3).unwrap();
        assert!(state.equip_carried(index));
        let equip = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(equip, "You equip Emberbrand (right hand).");
        assert!(state.unequip_slot(GearSlot::RightHand.index()));
        let unequip = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(unequip, "You remove Emberbrand.");
    }

    #[test]
    fn legendary_roster_is_imported_and_encounterable() {
        assert!(LEGENDS.len() > 650, "imported {} legends", LEGENDS.len());
        for def in LEGENDS {
            assert!(!def.name.is_empty());
            assert!(def.name.is_ascii());
            assert!(!def.description.is_empty());
            assert!(def.description.ends_with('.'));
            assert!(def.description.starts_with("A legendary "));
            assert!(!def.description.contains("catalogued"));
            assert!(!def.description.contains("lore"));
            assert!(def.min_depth >= 3 && def.min_depth <= 6);
        }
        let mut found = None;
        for seed in 0..100u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, 6);
            let mut rng = GameRng::new(seed ^ 0x1234);
            let mut named_mask = 0u16;
            let monsters =
                spawn_monsters(&tiles, &rooms, level_kind, 6, &mut rng, &mut named_mask);
            if let Some(monster) = monsters.into_iter().find(|m| m.legend_id > 0) {
                found = Some(monster);
                break;
            }
        }
        let mut monster = found.expect("a legendary creature should spawn at depth 6");
        let def = LEGENDS.get(monster.legend_id as usize - 1).unwrap();
        assert_eq!(monster.name(), def.name);
        assert_eq!(monster.legend().unwrap().glyph, def.glyph);

        let mut state = DungeonState::new_with_seed(125);
        state.tiles = vec![TILE_ROOM; W * H];
        state.px = 10;
        state.py = 10;
        state.monsters.clear();
        monster.x = 12;
        monster.y = 10;
        let id = monster.legend_id;
        state.monsters.push(monster);
        let visibility = state.compute_visibility();
        state.note_visible_monsters(&visibility);
        assert!(state.encountered_legends.contains(&id));
        assert!(state
            .encountered_monsters()
            .contains(&EncounteredMonster::Legend(id)));
        let info = state.monster_info(EncounteredMonster::Legend(id)).join(" ");
        assert!(info.contains(def.name), "{info}");
        assert!(
            info.contains("legendary"),
            "legend prose should include its description: {info}"
        );
        assert!(!info.contains("catalogued"), "{info}");
        let anansi_id = LEGENDS
            .iter()
            .position(|legend| legend.name == "Anansi")
            .unwrap() as u16
            + 1;
        let anansi = state
            .monster_info(EncounteredMonster::Legend(anansi_id))
            .join(" ");
        assert_eq!(
            anansi,
            "Anansi is a legendary spider. It regenerates damage, and its attacks carry venom."
        );
    }

    #[test]
    fn long_messages_word_wrap_and_page_without_mid_word_breaks() {
        let mut state = DungeonState::new_with_seed(126);
        state.messages.clear();
        state.message_shown = 0;
        state.message_line_offset = 0;
        let text = "The mundane battleaxe has a broad hammered iron edge, and does 1d10 of slashing damage, with a potential for x2 critical hits, which makes it a reliable weapon for a careful adventurer exploring the deeper corridors of the dungeon.";
        state.set_message(text);
        let mut collected = alloc::string::String::new();
        let mut pages = 0;
        loop {
            let (lines, more) = state.wrapped_message_page();
            for line in lines.iter().take(MESSAGE_LINES) {
                assert!(line.text.len() <= MESSAGE_WIDTH, "line too long: {}", line.text);
                if !collected.is_empty() {
                    collected.push(' ');
                }
                collected.push_str(&line.text);
            }
            pages += 1;
            if !more {
                break;
            }
            state.acknowledge_messages();
            assert!(pages < 20, "pagination did not advance");
        }
        assert!(pages > 1);
        assert_eq!(collected, text);
    }

    #[test]
    fn mythic_roster_is_complete_and_has_appropriate_base_items() {
        assert!(MYTH_ITEMS.len() > 850, "imported {} mythological objects", MYTH_ITEMS.len());
        let mut names: Vec<&str> = Vec::new();
        for def in MYTH_ITEMS {
            assert!(!names.iter().any(|name| name.eq_ignore_ascii_case(def.name)), "duplicate {}", def.name);
            names.push(def.name);
            assert!(def.base.is_gear() || def.base.is_potion(), "{} has unusable base", def.name);
            assert!(def.bonus <= 5, "{} bonus too high", def.name);
            assert!(def.min_depth >= 2 && def.min_depth <= 8, "{} depth {}", def.name, def.min_depth);
            if def.base.is_potion() {
                assert_eq!(def.bonus, 0);
                assert_eq!(def.attributes, [0; 6]);
            }
        }
        for required in ["Excalibur", "Mjolnir", "Aegis", "Tarnhelm", "Holy Grail", "Yggdrasil", "Tyrfing"] {
            assert!(MYTH_ITEMS.iter().any(|def| def.name == required), "missing {required}");
        }
        let aegis = MYTH_ITEMS.iter().find(|def| def.name == "Aegis").unwrap();
        assert_eq!(aegis.base, ItemKind::TowerShield);
        assert!(aegis.bonus >= 2);
        let tyrfing = MYTH_ITEMS.iter().find(|def| def.name == "Tyrfing").unwrap();
        assert_eq!(tyrfing.damage_type, Some(DamageType::Unholy));
        let mjolnir = MYTH_ITEMS.iter().find(|def| def.name == "Mjolnir").unwrap();
        assert_eq!(mjolnir.damage_type, Some(DamageType::Radiant));
    }

    #[test]
    fn mythic_objects_spawn_at_most_once_per_playthrough() {
        let mut rng = GameRng::new(909);
        let mut mask = vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
        let mut count = 0usize;
        while let Some(gear) = take_random_myth(10, &mut rng, &mut mask) {
            assert!(gear.myth_id > 0);
            let def = gear.myth_def().expect("myth metadata");
            assert_eq!(gear.name(), def.name);
            assert_eq!(gear.kind, def.base);
            assert!(!UNIQUE_ITEMS.iter().any(|unique| unique.name.eq_ignore_ascii_case(def.name)));
            count += 1;
            assert!(count <= MYTH_ITEMS.len());
        }
        assert!(count > 800, "only {count} mythic objects were reachable");
        assert!(take_random_myth(10, &mut rng, &mut mask).is_none());
        assert_eq!(take_random_myth(1, &mut rng, &mut vec![0; (MYTH_ITEMS.len() + 63) / 64]), None);
    }

    #[test]
    fn mythic_gear_keeps_identity_and_attributes_when_equipped_and_examined() {
        let mut state = DungeonState::new_with_seed(131);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        let id = MYTH_ITEMS.iter().position(|def| def.name == "Aegis").unwrap() as u16 + 1;
        let mut aegis = Gear::myth_gear(id).unwrap();
        aegis.letter = b'a';
        state.inventory.push(aegis);
        let text = state.examine_item(b'a').unwrap();
        assert!(text.contains("Aegis"), "{text}");
        assert!(text.contains("legendary tower shield +3"), "{text}");
        assert!(text.contains("ward off every blow"), "{text}");
        assert!(text.contains("CON +1"), "{text}");

        let before = state.constitution;
        assert!(state.equip_carried(0));
        assert_eq!(state.constitution, before + 1);
        let equipped = state.equipment[GearSlot::LeftHand.index()].unwrap();
        assert_eq!(equipped.myth_id, id);
        assert_eq!(equipped.name(), "Aegis");
        assert_eq!(state.messages.last().unwrap().as_slice(), b"You equip Aegis (left hand).");
        assert!(state.unequip_slot(GearSlot::LeftHand.index()));
        assert_eq!(state.constitution, before);

        let index = state.inventory.iter().position(|gear| gear.myth_id == id).unwrap();
        assert!(state.drop_inventory_index(index));
        let dropped = state.items.iter().find(|item| item.myth_id == id).unwrap();
        assert_eq!(state.pickup_item_label(dropped), "Aegis");
        state.items.retain(|item| item.myth_id != id);
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::TowerShield,
            amount: 0,
            bonus: 3, bonus_known: false,
            unique: 0,
            myth_id: id,
        });
        state.describe_current_space();
        assert!(core::str::from_utf8(state.messages.last().unwrap()).unwrap().contains("Aegis"));
        assert!(state.pick_item_at_player());
        assert_eq!(state.inventory.last().unwrap().myth_id, id);
    }

    #[test]
    fn mythic_potions_keep_their_names_and_examine_text() {
        let mut state = DungeonState::new_with_seed(132);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        let id = MYTH_ITEMS.iter().position(|def| def.name == "Aether").unwrap() as u16 + 1;
        let def = myth_def(id).unwrap();
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::Potion,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: id,
        });
        assert!(state.pick_item_at_player());
        assert_eq!(state.potion_stacks.len(), 1);
        assert_eq!(state.potion_stacks[0].myth_id, id);
        assert_eq!(state.potion_stacks[0].name(), def.name);
        let letter = state.potion_stacks[0].letter;
        let text = state.examine_item(letter).unwrap();
        assert!(text.contains(def.name), "{text}");
        assert!(text.contains(def.description.trim_end_matches('.')), "{text}");
        assert!(text.contains("restores"), "{text}");
        assert!(state.quaff_potion(letter));
        assert!(state.potion_stacks.is_empty());
    }

    #[test]
    fn custom_rooms_for_medusa_and_minotaur_generate_with_guardians() {
        let mut saw_statue_room = false;
        let mut saw_maze_room = false;
        for seed in 0..400u64 {
            let (tiles, rooms, _, level_kind, _) = generate_level(seed, 4);
            if level_kind == LevelKind::GoblinCamp {
                continue;
            }
            for (room_index, room) in rooms.iter().enumerate() {
                match room.theme {
                    RoomTheme::MedusaGallery => {
                        let mut statues = 0usize;
                        let mut floor = 0usize;
                        for y in (room.y1 + 1)..room.y2 {
                            for x in (room.x1 + 1)..room.x2 {
                                match tiles[(y as usize) * W + x as usize] {
                                    TILE_STATUE => statues += 1,
                                    TILE_ROOM => floor += 1,
                                    _ => {}
                                }
                            }
                        }
                        assert!(statues >= 2, "Medusa room needs statues, found {statues}");
                        assert!(floor > statues, "Medusa room needs walkable floor");
                        let mut rng = GameRng::new(seed ^ 0x77);
                        let mut mask = 0u16;
                        let monsters =
                            spawn_monsters(&tiles, &rooms, LevelKind::Normal, 4, &mut rng, &mut mask);
                        let medusa = monsters
                            .iter()
                            .find(|m| m.name() == "Medusa")
                            .expect("Medusa should guard her statue gallery");
                        assert!(medusa.legend_id > 0);
                        assert!(
                            (medusa.x as i32) > room.x1
                                && (medusa.x as i32) < room.x2
                                && (medusa.y as i32) > room.y1
                                && (medusa.y as i32) < room.y2,
                            "Medusa spawned outside room {room_index}"
                        );
                        assert_eq!(tiles[medusa.y * W + medusa.x], TILE_ROOM);
                        let mut state = DungeonState::new_with_seed(seed);
                        state.tiles = tiles.clone();
                        let ys = (room.y1 + 1)..room.y2;
                        let xs = (room.x1 + 1)..room.x2;
                        let mut checked = false;
                        'statue_check: for y in ys {
                            for x in xs.clone() {
                                if state.tile(x as usize, y as usize) == TILE_STATUE {
                                    assert!(!state.is_walkable(x, y));
                                    checked = true;
                                    break 'statue_check;
                                }
                            }
                        }
                        assert!(checked);
                        saw_statue_room = true;
                    }
                    RoomTheme::MinotaurMaze => {
                        let interior_w = (room.x2 - room.x1 - 1) as usize;
                        let interior_h = (room.y2 - room.y1 - 1) as usize;
                        let mut walls = 0usize;
                        let mut floors = 0usize;
                        let mut start = None;
                        for y in (room.y1 + 1)..room.y2 {
                            for x in (room.x1 + 1)..room.x2 {
                                match tiles[(y as usize) * W + x as usize] {
                                    TILE_WALL => walls += 1,
                                    TILE_ROOM => {
                                        floors += 1;
                                        if start.is_none() {
                                            start = Some((x, y));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        assert!(walls > 0, "maze room needs interior walls");
                        assert!(floors > 0, "maze room needs a path");
                        // Every floor square must be connected to every other.
                        let mut visited = vec![false; interior_w * interior_h];
                        let mut queue = Vec::new();
                        let start = start.unwrap();
                        let local = |x: i32, y: i32| {
                            ((y - (room.y1 + 1)) as usize) * interior_w
                                + (x - (room.x1 + 1)) as usize
                        };
                        queue.push(start);
                        visited[local(start.0, start.1)] = true;
                        let mut head = 0usize;
                        while head < queue.len() {
                            let (cx, cy) = queue[head];
                            head += 1;
                            for (dx, dy) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
                                let nx = cx + dx;
                                let ny = cy + dy;
                                if nx <= room.x1 || ny <= room.y1 || nx >= room.x2 || ny >= room.y2 {
                                    continue;
                                }
                                let slot = local(nx, ny);
                                if !visited[slot] && tiles[(ny as usize) * W + nx as usize] == TILE_ROOM {
                                    visited[slot] = true;
                                    queue.push((nx, ny));
                                }
                            }
                        }
                        assert_eq!(queue.len(), floors, "maze floor should be fully connected");
                        // Ensure each door has a walkable inner neighbor.
                        for y in room.y1..=room.y2 {
                            for x in room.x1..=room.x2 {
                                if x != room.x1 && x != room.x2 && y != room.y1 && y != room.y2 {
                                    continue;
                                }
                                let tile = tiles[(y as usize) * W + x as usize];
                                if tile != TILE_DOOR && tile != TILE_DOOR_OPEN {
                                    continue;
                                }
                                let (ix, iy) = if x == room.x1 {
                                    (x + 1, y)
                                } else if x == room.x2 {
                                    (x - 1, y)
                                } else if y == room.y1 {
                                    (x, y + 1)
                                } else {
                                    (x, y - 1)
                                };
                                assert_eq!(
                                    tiles[(iy as usize) * W + ix as usize], TILE_ROOM,
                                    "door at ({x},{y}) must open into the maze"
                                );
                            }
                        }
                        let mut rng = GameRng::new(seed ^ 0x99);
                        let mut mask = 0u16;
                        let monsters =
                            spawn_monsters(&tiles, &rooms, LevelKind::Normal, 4, &mut rng, &mut mask);
                        let minotaur = monsters
                            .iter()
                            .find(|m| {
                                m.kind == MonsterKind::Minotaur
                                    && (m.x as i32) > room.x1
                                    && (m.x as i32) < room.x2
                                    && (m.y as i32) > room.y1
                                    && (m.y as i32) < room.y2
                            })
                            .expect("a minotaur should guard the maze");
                        assert_eq!(tiles[minotaur.y * W + minotaur.x], TILE_ROOM);
                        saw_maze_room = true;
                    }
                    _ => {}
                }
            }
            if saw_statue_room && saw_maze_room {
                break;
            }
        }
        assert!(saw_statue_room, "no Medusa statue gallery generated");
        assert!(saw_maze_room, "no Minotaur maze generated");
    }

    #[test]
    fn bottom_status_displays_poison_and_disease() {
        let mut state = DungeonState::new_with_seed(145);
        state.select_class(CharacterClass::Warrior);
        assert_eq!(state.condition_status(), None);
        state.poisoned_turns = 1;
        assert_eq!(state.condition_status().unwrap(), " Status: Poisoned (1 turn)");
        state.poisoned_turns = 4;
        assert_eq!(state.condition_status().unwrap(), " Status: Poisoned (4 turns)");
        state.diseased = true;
        assert_eq!(
            state.condition_status().unwrap(),
            " Status: Poisoned (4 turns), Diseased"
        );
        state.poisoned_turns = 0;
        assert_eq!(state.condition_status().unwrap(), " Status: Diseased");

        state.poisoned_turns = 3;
        state.diseased = true;
        let visibility = vec![false; W * H];
        let mut console = CaptureConsole { out: Vec::new() };
        {
            let mut ctx = BTerm::new(&mut console);
            state.render(&mut ctx, &visibility);
        }
        let text = alloc::string::String::from_utf8_lossy(&console.out).into_owned();
        assert!(text.contains("Status: Poisoned (3 turns), Diseased"), "{text}");
        assert!(text.contains("? Help"), "status line should point to help: {text}");

        state.poisoned_turns = 0;
        state.diseased = false;
        let mut console = CaptureConsole { out: Vec::new() };
        {
            let mut ctx = BTerm::new(&mut console);
            state.render(&mut ctx, &visibility);
        }
        let text = alloc::string::String::from_utf8_lossy(&console.out).into_owned();
        assert!(!text.contains("Status:"), "{text}");
        assert!(text.contains("? Help"), "status line should point to help: {text}");
    }

    #[test]
    fn additional_custom_rooms_generate_with_their_monsters() {
        let mut saw_crypt = false;
        let mut saw_nest = false;
        let mut saw_burrow = false;
        for seed in 0..700u64 {
            for depth in 2..=6u32 {
                let (tiles, rooms, _, level_kind, _) = generate_level(seed, depth);
                if level_kind != LevelKind::Normal {
                    continue;
                }
                for room in &rooms {
                    match room.theme {
                        RoomTheme::LichCrypt => {
                            let (mut bones, mut graves) = (0usize, 0usize);
                            for y in (room.y1 + 1)..room.y2 {
                                for x in (room.x1 + 1)..room.x2 {
                                    match tiles[(y as usize) * W + x as usize] {
                                        TILE_BONES => bones += 1,
                                        TILE_GRAVE => graves += 1,
                                        _ => {}
                                    }
                                }
                            }
                            assert!(bones > 0, "Lich crypt needs bones");
                            assert!(graves >= 2, "Lich crypt needs gravestones");
                            let mut rng = GameRng::new(seed ^ 0x1111);
                            let mut mask = 0u16;
                            let monsters = spawn_monsters(
                                &tiles,
                                &rooms,
                                LevelKind::Normal,
                                depth,
                                &mut rng,
                                &mut mask,
                            );
                            let lich = monsters
                                .iter()
                                .find(|m| {
                                    m.kind == MonsterKind::Lich
                                        && (m.x as i32) > room.x1
                                        && (m.x as i32) < room.x2
                                        && (m.y as i32) > room.y1
                                        && (m.y as i32) < room.y2
                                })
                                .expect("a Lich should guard the crypt");
                            assert!(is_room_floor(tiles[lich.y * W + lich.x]));
                            saw_crypt = true;
                        }
                        RoomTheme::SpiderNest => {
                            let mut webs = 0usize;
                            for y in (room.y1 + 1)..room.y2 {
                                for x in (room.x1 + 1)..room.x2 {
                                    if tiles[(y as usize) * W + x as usize] == TILE_WEB {
                                        webs += 1;
                                    }
                                }
                            }
                            assert!(webs > 0, "spider nest needs webs");
                            let mut rng = GameRng::new(seed ^ 0x2222);
                            let mut mask = 0u16;
                            let monsters = spawn_monsters(
                                &tiles,
                                &rooms,
                                LevelKind::Normal,
                                depth,
                                &mut rng,
                                &mut mask,
                            );
                            let spiders = monsters
                                .iter()
                                .filter(|m| {
                                    m.kind == MonsterKind::GiantSpider
                                        && (m.x as i32) > room.x1
                                        && (m.x as i32) < room.x2
                                        && (m.y as i32) > room.y1
                                        && (m.y as i32) < room.y2
                                })
                                .count();
                            assert!(spiders >= 2, "expected multiple spiders, got {spiders}");
                            saw_nest = true;
                        }
                        RoomTheme::GoblinBurrow => {
                            let (mut fires, mut bones) = (0usize, 0usize);
                            for y in (room.y1 + 1)..room.y2 {
                                for x in (room.x1 + 1)..room.x2 {
                                    match tiles[(y as usize) * W + x as usize] {
                                        TILE_CAMPFIRE => fires += 1,
                                        TILE_BONES => bones += 1,
                                        _ => {}
                                    }
                                }
                            }
                            assert!(fires > 0, "goblin burrow needs a campfire");
                            assert!(bones > 0, "goblin burrow needs refuse/bones");
                            let mut rng = GameRng::new(seed ^ 0x3333);
                            let mut mask = 0u16;
                            let monsters = spawn_monsters(
                                &tiles,
                                &rooms,
                                LevelKind::Normal,
                                depth,
                                &mut rng,
                                &mut mask,
                            );
                            let goblinoids = monsters
                                .iter()
                                .filter(|m| {
                                    m.kind.is_goblinoid()
                                        && (m.x as i32) > room.x1
                                        && (m.x as i32) < room.x2
                                        && (m.y as i32) > room.y1
                                        && (m.y as i32) < room.y2
                                })
                                .count();
                            assert!(goblinoids >= 3, "expected a goblin warband, got {goblinoids}");
                            saw_burrow = true;
                        }
                        _ => {}
                    }
                }
            }
            if saw_crypt && saw_nest && saw_burrow {
                break;
            }
        }
        assert!(saw_crypt, "no Lich crypt generated");
        assert!(saw_nest, "no spider nest generated");
        assert!(saw_burrow, "no goblin burrow generated");
    }

    #[test]
    fn goblin_camp_is_a_large_cavern_full_of_goblinoids() {
        let mut found = None;
        for seed in 0..500u64 {
            let generated = generate_level(seed, 3);
            if generated.3 == LevelKind::GoblinCamp {
                found = Some((seed, generated));
                break;
            }
        }
        let (seed, (tiles, rooms, stairs, kind, _lit)) = found.expect("a goblin camp level should generate");
        assert_eq!(kind, LevelKind::GoblinCamp);
        assert_eq!(rooms.len(), 2);
        let camp = &rooms[1];
        assert!(camp.x2 - camp.x1 >= 30, "camp should be wide");
        assert!(camp.y2 - camp.y1 >= 20, "camp should be tall");
        let mut cave_floor = 0usize;
        let mut campfires = 0usize;
        let mut bones = 0usize;
        for y in (camp.y1 + 1)..camp.y2 {
            for x in (camp.x1 + 1)..camp.x2 {
                match tiles[(y as usize) * W + x as usize] {
                    TILE_ROOM => cave_floor += 1,
                    TILE_BONES => { cave_floor += 1; bones += 1; }
                    TILE_CAMPFIRE => campfires += 1,
                    _ => {}
                }
            }
        }
        assert!(cave_floor > 150, "camp cavern too small: {cave_floor}");
        assert!(
            cave_floor < ((camp.x2 - camp.x1 - 1) * (camp.y2 - camp.y1 - 1)) as usize,
            "camp should be a cavern, not a full rectangle"
        );
        assert!(campfires >= 1, "camp needs fires");
        assert!(bones >= 1, "camp needs bones");
        assert_eq!(tiles[stairs.1 * W + stairs.0], TILE_STAIRS);

        let mut rng = GameRng::new(seed ^ 0x4444);
        let mut mask = 0u16;
        let monsters = spawn_monsters(&tiles, &rooms, kind, 3, &mut rng, &mut mask);
        let goblinoids = monsters.iter().filter(|m| m.kind.is_goblinoid()).count();
        assert!(goblinoids >= 8, "camp should contain lots of goblinoids, got {goblinoids}");
        assert_eq!(goblinoids, monsters.len(), "camp should be goblinoid-specific");
        for monster in &monsters {
            assert!(
                (monster.x as i32) > camp.x1
                    && (monster.x as i32) < camp.x2
                    && (monster.y as i32) > camp.y1
                    && (monster.y as i32) < camp.y2,
                "camp monster spawned outside the cavern"
            );
            assert!(is_room_floor(tiles[monster.y * W + monster.x]));
        }

        let (tiles_again, _, _, kind_again, _) = generate_level(seed, 3);
        assert_eq!(kind_again, LevelKind::GoblinCamp);
        assert_eq!(tiles, tiles_again);
    }

    #[test]
    fn spider_hollow_is_a_webbed_cavern_full_of_giant_spiders() {
        let mut found = None;
        for seed in 0..500u64 {
            let generated = generate_level(seed, 4);
            if generated.3 == LevelKind::SpiderHollow {
                found = Some((seed, generated));
                break;
            }
        }
        let (seed, (tiles, rooms, stairs, kind, _lit)) =
            found.expect("a spider hollow level should generate");
        assert_eq!(kind, LevelKind::SpiderHollow);
        assert_eq!(rooms.len(), 2);
        let hollow = &rooms[1];
        let mut webs = 0usize;
        let mut bones = 0usize;
        for y in (hollow.y1 + 1)..hollow.y2 {
            for x in (hollow.x1 + 1)..hollow.x2 {
                match tiles[(y as usize) * W + x as usize] {
                    TILE_WEB => webs += 1,
                    TILE_BONES => bones += 1,
                    _ => {}
                }
            }
        }
        assert!(webs > 30, "spider hollow should be covered in webs, got {webs}");
        assert!(bones > 0, "spider hollow should have prey remains");
        assert_eq!(tiles[stairs.1 * W + stairs.0], TILE_STAIRS);

        let mut rng = GameRng::new(seed ^ 0x5555);
        let mut mask = 0u16;
        let monsters = spawn_monsters(&tiles, &rooms, kind, 4, &mut rng, &mut mask);
        assert!(monsters.len() >= 8, "expected a large spider brood, got {}", monsters.len());
        assert!(
            monsters.iter().all(|m| m.kind == MonsterKind::GiantSpider),
            "spider hollow should be spider-specific"
        );
        for monster in &monsters {
            assert!(
                (monster.x as i32) > hollow.x1
                    && (monster.x as i32) < hollow.x2
                    && (monster.y as i32) > hollow.y1
                    && (monster.y as i32) < hollow.y2
            );
            assert!(is_room_floor(tiles[monster.y * W + monster.x]));
        }
    }

    #[test]
    fn look_cursor_mode_describes_map_targets_without_taking_turns() {
        let mut state = DungeonState::new_with_seed(150);
        state.tiles = vec![TILE_ROOM; W * H];
        state.explored = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 10;
        state.py = 10;
        state.turn = 7;
        state.items.push(Item {
            blessing: None,
            x: 10,
            y: 10,
            kind: ItemKind::Gold,
            amount: 12,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        state.monsters.push(Monster {
            x: 12,
            y: 10,
            hp: 8,
            max_hp: 8,
            attack: 3,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Goblin,
        });
        state.start_look_mode();
        assert_eq!(state.look_cursor, Some((10, 10)));
        assert_eq!(state.turn, 7);
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("You are here"), "{text}");
        assert!(text.contains("12 gold"), "{text}");

        state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
        assert_eq!(state.look_cursor, Some((11, 10)));
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("open dungeon floor"), "{text}");
        assert_eq!(state.turn, 7);

        state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
        assert_eq!(state.look_cursor, Some((12, 10)));
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("goblin"), "{text}");
        assert!(text.contains("HP 8/8"), "{text}");
        assert_eq!(state.turn, 7);

        // Cursor overlay renders as a yellow X.
        let visibility = vec![true; W * H];
        let mut console = CaptureConsole { out: Vec::new() };
        {
            let mut ctx = BTerm::new(&mut console);
            state.render(&mut ctx, &visibility);
        }
        assert!(console.out.windows(1).any(|window| window == b"X"));

        for _ in 0..3 {
            state.handle_look_cursor(GameKey::Move { dx: 1, dy: 0 });
        }
        assert_eq!(state.look_cursor, Some((15, 10)));
        state.explored[10 * W + 15] = false;
        let text = state.describe_look_at(15, 10);
        assert!(text.contains("Unexplored darkness"), "{text}");
        state.explored[10 * W + 15] = true;
        state.tiles[10 * W + 15] = TILE_STATUE;
        let text = state.describe_look_at(15, 10);
        assert!(text.contains("statue"), "{text}");

        state.handle_look_cursor(GameKey::Char(0x1b));
        assert_eq!(state.look_cursor, None);
        assert_eq!(state.turn, 7);
    }

    #[test]
    fn lantern_must_be_held_in_a_hand_and_gives_the_base_light() {
        let mut state = DungeonState::new_with_seed(160);
        let left = state.equipment[GearSlot::LeftHand.index()].expect("starter lantern");
        assert_eq!(left.kind, ItemKind::Lantern);
        assert_eq!(state.light_radius(), 5);
        let text = state.examine_item(left.letter).unwrap();
        assert!(text.contains("light radius by 5"), "{text}");

        // Moving the lantern into the pack removes its light.
        assert!(state.unequip_slot(GearSlot::LeftHand.index()));
        assert_eq!(state.light_radius(), 0);
        let lantern_index = state
            .inventory
            .iter()
            .position(|gear| gear.kind == ItemKind::Lantern)
            .unwrap();
        assert!(state.inventory[lantern_index].letter == left.letter);
        assert_eq!(state.light_radius(), 0);

        // Equipping a light ring still works, and re-equipping the lantern restores it.
        state.inventory.push(Gear::new(ItemKind::RingOfLight));
        let ring_index = state.inventory.len() - 1;
        assert!(state.equip_carried(ring_index));
        assert_eq!(state.light_radius(), 3);
        let lantern_index = state
            .inventory
            .iter()
            .position(|gear| gear.kind == ItemKind::Lantern)
            .unwrap();
        assert!(state.equip_carried(lantern_index));
        assert_eq!(state.light_radius(), 8);
    }

    #[test]
    fn lit_rooms_reveal_on_line_of_sight_while_dark_rooms_need_light() {
        let mut state = DungeonState::new_with_seed(161);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![false; W * H];
        state.explored = vec![false; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 5;
        state.py = 10;
        // A far-away lit patch is visible without any light if line of sight is clear.
        for x in 20..=23 {
            state.lit[10 * W + x] = true;
        }
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 20], "lit square should reveal through line of sight");
        assert!(visible[10 * W + 23]);
        assert!(!visible[10 * W + 6], "dark square needs light");

        // A wall blocks line of sight even to a lit square behind it.
        state.tiles[10 * W + 15] = TILE_WALL;
        let visible = state.compute_visibility();
        assert!(!visible[10 * W + 20], "lit room should still obey line of sight");
        state.tiles[10 * W + 15] = TILE_ROOM;

        // Holding the lantern reveals nearby dark squares, but not far dark ones.
        let mut lantern = Gear::new(ItemKind::Lantern);
        lantern.letter = b'a';
        state.equipment[GearSlot::LeftHand.index()] = Some(lantern);
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 8], "dark square in lantern range should be visible");
        assert!(!visible[10 * W + 12], "dark square outside lantern range stays hidden");
        assert!(visible[10 * W + 20], "lit square remains visible");
    }

    #[test]
    fn fire_items_monsters_and_campfires_light_their_surroundings() {
        let mut state = DungeonState::new_with_seed(162);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![false; W * H];
        state.explored = vec![false; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 5;
        state.py = 10;

        // A burning sword on the ground illuminates itself and nearby squares.
        state.items.push(Item {
            blessing: None,
            x: 15,
            y: 10,
            kind: ItemKind::FlamingLongsword,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: 0,
        });
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 15], "burning item should glow in the dark");
        assert!(visible[10 * W + 17], "flame light radius should reach two squares");
        assert!(!visible[10 * W + 18], "beyond flame light should stay dark");

        // A fire monster also lights the squares around it.
        state.items.clear();
        state.monsters.push(Monster {
            x: 20,
            y: 10,
            hp: 10,
            max_hp: 10,
            attack: 3,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::FireImp,
        });
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 20], "fire monster should be visible by its own flame");
        assert!(visible[10 * W + 22], "fire monster lights adjacent squares");
        assert!(!visible[10 * W + 23]);

        // An equipped burning weapon gives its bearer a little light.
        state.monsters.clear();
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::FlamingLongsword));
        assert_eq!(state.light_radius(), 2);
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 7]);
        assert!(!visible[10 * W + 8]);

        // Campfires are light sources as well.
        state.equipment = [None; SLOT_COUNT];
        state.tiles[10 * W + 25] = TILE_CAMPFIRE;
        let visible = state.compute_visibility();
        assert!(visible[10 * W + 25]);
        assert!(visible[10 * W + 28], "campfire light should reach three squares");
        assert!(!visible[10 * W + 29]);
    }

    #[test]
    fn generated_levels_include_both_lit_and_dark_rooms() {
        let mut saw_lit_room = false;
        let mut saw_dark_room = false;
        for seed in 0..40u64 {
            let (tiles, rooms, _, _, lit) = generate_level(seed, 1);
            for room in &rooms {
                let mut interior_floor = 0usize;
                let mut interior_lit = 0usize;
                for y in (room.y1 + 1)..room.y2 {
                    for x in (room.x1 + 1)..room.x2 {
                        let index = (y as usize) * W + x as usize;
                        if is_room_floor(tiles[index]) {
                            interior_floor += 1;
                            if lit[index] {
                                interior_lit += 1;
                            }
                        }
                    }
                }
                if interior_floor == 0 {
                    continue;
                }
                if room.lit {
                    saw_lit_room = true;
                    assert_eq!(interior_lit, interior_floor, "lit room should have lit floor");
                } else {
                    saw_dark_room = true;
                    assert_eq!(interior_lit, 0, "dark room should have no lit floor");
                }
            }
        }
        assert!(saw_lit_room, "expected some generated lit rooms");
        assert!(saw_dark_room, "expected some generated dark rooms");
    }

    #[test]
    fn monster_lore_describes_abilities_in_prose_without_stat_blocks() {
        let state = DungeonState::new_with_seed(170);
        let mirefang = state
            .monster_info(EncounteredMonster::Named(1))
            .join(" ");
        assert_eq!(
            mirefang,
            "Mirefang is a diseased dire bat whose bite spreads fever. It moves quickly, and regenerates damage."
        );
        for forbidden in ["HP ", "AC ", "XP ", "attack ", "speed ", "Abilities:", "Immune:", "Vulnerable:"] {
            assert!(!mirefang.contains(forbidden), "unexpected stat text in {mirefang}");
        }

        let skeleton = state
            .monster_info(EncounteredMonster::Kind(MonsterKind::Skeleton))
            .join(" ");
        assert!(skeleton.contains("bones resist blades"), "{skeleton}");
        assert!(skeleton.contains("immune to poison and necrotic damage"), "{skeleton}");
        assert!(skeleton.contains("vulnerable to bludgeoning, holy, and radiant damage"), "{skeleton}");

        let troll = state
            .monster_info(EncounteredMonster::Kind(MonsterKind::Troll))
            .join(" ");
        assert!(!troll.contains("HP "), "{troll}");
        assert!(!troll.contains("Abilities:"), "{troll}");
        assert!(!troll.contains("regenerates damage."), "already described wounds knitting: {troll}");
    }

    struct KeyConsole {
        out: Vec<u8>,
        keys: Vec<u8>,
    }

    impl Console for KeyConsole {
        fn write_byte(&mut self, byte: u8) {
            self.out.push(byte);
        }
        fn poll_byte(&mut self) -> Option<u8> {
            if self.keys.is_empty() {
                None
            } else {
                Some(self.keys.remove(0))
            }
        }
    }

    fn tick_keys(state: &mut DungeonState, keys: &[u8]) {
        let mut console = KeyConsole {
            out: Vec::new(),
            keys: keys.to_vec(),
        };
        let mut ctx = BTerm::new(&mut console);
        let _ = state.tick(&mut ctx);
    }

    #[test]
    fn overlay_toggles_keep_the_current_message_visible() {
        let mut state = DungeonState::new_with_seed(180);
        state.select_class(CharacterClass::Warrior);
        state.messages.clear();
        state.message_serial = 0;
        state.set_message("The rat bites you.");
        state.message_shown = 0;
        state.message_line_offset = 0;

        tick_keys(&mut state, b"i");
        assert!(state.options.inventory_open);
        assert_eq!(state.message_shown, 0);
        let (lines, more) = state.wrapped_message_page();
        assert!(!more);
        assert!(lines.iter().any(|line| line.text.contains("The rat bites you.")));

        tick_keys(&mut state, b"O");
        assert!(state.options.menu_open);
        assert!(!state.options.inventory_open);
        assert_eq!(state.message_shown, 0);
        let (lines, more) = state.wrapped_message_page();
        assert!(!more);
        assert!(lines.iter().any(|line| line.text.contains("The rat bites you.")));
    }

    #[test]
    fn extended_command_removes_inventory_options_and_help_overlays() {
        for overlay in ["inventory", "inventory prompt", "options", "help"] {
            let mut state = DungeonState::new_with_seed(181);
            state.select_class(CharacterClass::Warrior);
            match overlay {
                "inventory" => state.options.inventory_open = true,
                "inventory prompt" => {
                    state.options.inventory_open = true;
                    state.item_prompt = Some(ItemPrompt::Equip);
                }
                "options" => state.options.menu_open = true,
                "help" => state.options.help_open = true,
                _ => {}
            }
            tick_keys(&mut state, b"#");
            assert!(!state.options.inventory_open, "{overlay} should close on #");
            assert!(!state.options.menu_open, "{overlay} should close on #");
            assert!(!state.options.help_open, "{overlay} should close on #");
            assert!(state.item_prompt.is_none(), "{overlay} prompt should close on #");
            assert_eq!(state.command_buf, vec![b'#']);
            let (lines, _) = state.wrapped_message_page();
            assert!(lines.iter().any(|line| line.text.contains("Command: #")));
        }
    }

    #[test]
    fn long_paged_messages_are_not_redisplayed_after_silent_moves() {
        let mut state = DungeonState::new_with_seed(190);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.px = 10;
        state.py = 10;
        state.messages.clear();
        state.message_serial = 0;
        state.message_shown = 0;
        state.message_line_offset = 0;
        let long = "This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely. This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely. This is an exceptionally long message that has to wrap across many lines and therefore requires the more prompt before it can be dismissed completely.";
        state.set_message(long);
        assert!(state.has_more_messages());

        let mut pages = 0;
        while state.has_more_messages() {
            tick_keys(&mut state, b" ");
            pages += 1;
            assert!(pages < 10, "message paging did not finish");
        }
        assert!(pages >= 1);

        // A silent move must clear the paged message rather than restart it.
        tick_keys(&mut state, b"l");
        assert_eq!((state.px, state.py), (11, 10));
        assert_eq!(state.message_shown, state.messages.len());
        let (lines, more) = state.wrapped_message_page();
        assert!(lines.is_empty(), "long message was redisplayed: {:?}", lines.iter().map(|l| &l.text).collect::<Vec<_>>());
        assert!(!more);
    }

    #[test]
    fn radiant_mace_is_intrinsically_magical_and_sheds_one_square_of_light() {
        let mut state = DungeonState::new_with_seed(200);
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        let mut mace = Gear::new(ItemKind::RadiantMace);
        mace.letter = b'a';
        state.inventory.push(mace);
        let text = state.examine_item(b'a').unwrap();
        assert!(text.contains("magical radiant mace"), "{text}");
        assert!(!text.contains("mundane"), "{text}");
        assert!(text.contains("light radius by 1 square"), "{text}");
        assert!(text.contains("radiant"), "{text}");
        assert_eq!(state.light_radius(), 0);
        assert!(state.equip_carried(0));
        assert_eq!(state.light_radius(), 1);
    }

    #[test]
    fn named_monsters_are_never_given_a_leading_the() {
        let mut state = DungeonState::new_with_seed(201);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.equipment = [None; SLOT_COUNT];
        state.px = 10;
        state.py = 10;
        state.dexterity = 0;
        state.hit_points = 100;
        state.monsters.push(Monster {
            x: 11,
            y: 10,
            hp: 200,
            max_hp: 200,
            attack: 3,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 4,
            legend_id: 0,
            kind: MonsterKind::Zealot,
        });
        state.messages.clear();
        state.rng = rng_with_first_d20(1);
        state.attack_monster(0);
        let miss = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(miss, "You miss Saint Pell the Unyielding.");
        assert!(!miss.contains("the Saint"), "{miss}");

        state.messages.clear();
        state.rng = rng_with_first_d20(20);
        state.end_turn();
        let attack = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert_eq!(attack, "Saint Pell the Unyielding smites you.");
        assert!(!attack.contains("The Saint"), "{attack}");

        let basic = Monster::new(MonsterKind::Goblin, 11, 10, 1);
        assert!(!basic.has_proper_name());
        assert!(state.monsters[0].has_proper_name());
        assert_eq!(
            DungeonState::monster_subject(basic.name(), false),
            "The goblin"
        );
    }

    #[test]
    fn rear_monster_detours_diagonally_around_an_ally_blocking_the_line() {
        let mut state = DungeonState::new_with_seed(210);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.px = 10;
        state.py = 10;
        state.hit_points = 100;
        state.monsters.clear();
        state.items.clear();
        state.monsters.push(Monster::new(MonsterKind::Goblin, 11, 10, 1));
        state.monsters.push(Monster::new(MonsterKind::Goblin, 12, 10, 1));
        state.rng = rng_with_first_d20(1);
        state.end_turn();
        assert_eq!((state.monsters[0].x, state.monsters[0].y), (11, 10));
        assert_eq!(state.monsters[1].x, 11);
        assert!(
            state.monsters[1].y == 9 || state.monsters[1].y == 11,
            "rear goblin should step diagonally around its ally, got {:?}",
            (state.monsters[1].x, state.monsters[1].y)
        );
    }

    #[test]
    fn messages_flow_across_sentence_boundaries_without_hard_breaks() {
        let mut state = DungeonState::new_with_seed(211);
        state.messages.clear();
        state.message_shown = 0;
        state.message_line_offset = 0;
        state.set_message("You miss the skeleton with your Emberbrand.");
        state.set_message("Your offhand radiant mace smashes the skeleton. It is vulnerable to radiant damage!");
        state.set_message("The skeleton claws you.");
        let (lines, more) = state.wrapped_message_page();
        assert!(!more);
        assert!(lines.len() >= 2);
        for line in &lines {
            assert!(line.text.len() <= MESSAGE_WIDTH, "line too long: {}", line.text);
        }
        assert!(
            lines[0].text.contains("Your offhand"),
            "next sentence should continue on the first line: {}",
            lines[0].text
        );
        assert!(!lines[0].text.ends_with("Emberbrand."));
        let mut combined = alloc::string::String::new();
        for line in &lines {
            if !combined.is_empty() {
                combined.push(' ');
            }
            combined.push_str(&line.text);
        }
        assert_eq!(
            combined,
            "You miss the skeleton with your Emberbrand. Your offhand radiant mace smashes the skeleton. It is vulnerable to radiant damage! The skeleton claws you."
        );
    }

    #[test]
    fn corner_walls_connect_to_open_and_closed_doors_alike() {
        let mut state = DungeonState::new_with_seed(212);
        state.tiles = vec![TILE_ROCK; W * H];
        // A corner wall with a wall to the south and a doorway to the east.
        state.tiles[5 * W + 5] = TILE_WALL;
        state.tiles[6 * W + 5] = TILE_WALL;
        state.tiles[5 * W + 6] = TILE_DOOR;
        assert_eq!(state.wall_glyph(5, 5), 0xDA, "closed door keeps corner");
        state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
        assert_eq!(state.wall_glyph(5, 5), 0xDA, "open door keeps corner");

        // The same holds for the other corner orientation.
        state.tiles = vec![TILE_ROCK; W * H];
        state.tiles[5 * W + 5] = TILE_WALL;
        state.tiles[4 * W + 5] = TILE_WALL;
        state.tiles[5 * W + 6] = TILE_DOOR_OPEN;
        assert_eq!(state.wall_glyph(5, 5), 0xC0, "north/east corner connects");
    }

    #[test]
    fn every_item_has_weight_and_strength_sets_carrying_capacity() {
        for kind in ITEM_KINDS {
            if kind.is_jewelry() {
                assert_eq!(kind.weight(), 0, "{} should be weightless", kind.name());
            } else {
                assert!(kind.weight() > 0, "{} has no weight", kind.name());
            }
        }
        assert!(ItemKind::PlateArmor.weight() > ItemKind::Potion.weight());
        let mut state = DungeonState::new_with_seed(213);
        state.strength = 10;
        assert_eq!(state.max_carry_weight(), 20);
        state.strength = 15;
        assert_eq!(state.max_carry_weight(), 30);

        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        state.potion_stacks.clear();
        state.money = 0;
        let mut lantern = Gear::new(ItemKind::Lantern);
        lantern.letter = b'a';
        state.equipment[GearSlot::LeftHand.index()] = Some(lantern);
        let mut sword = Gear::new(ItemKind::SteelLongsword);
        sword.letter = b'b';
        state.inventory.push(sword);
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 3,
            letter: b'c',
            myth_id: 0,
        });
        state.money = 250;
        // lantern 2 + sword 3 + 3 potions + 3 weight units of gold
        assert_eq!(state.carried_weight(), 11);
        let mut ring = Gear::new(ItemKind::RingOfPower);
        ring.letter = b'd';
        state.inventory.push(ring);
        assert_eq!(state.carried_weight(), 11, "jewelry should add no weight");
    }

    #[test]
    fn overweight_penalizes_speed_and_shows_in_status_line() {
        let mut state = DungeonState::new_with_seed(214);
        state.inventory.clear();
        state.equipment = [None; SLOT_COUNT];
        state.potion_stacks.clear();
        state.money = 0;
        state.strength = 10;
        state.speed = 10;
        assert!(!state.is_overweight());
        assert_eq!(state.effective_speed(), 10);
        assert_eq!(state.condition_status(), None);

        // Carry 21 weight units against a capacity of 20.
        let mut armor = Gear::new(ItemKind::PlateArmor);
        armor.letter = b'a';
        state.equipment[GearSlot::Armor.index()] = Some(armor);
        let mut shield = Gear::new(ItemKind::TowerShield);
        shield.letter = b'b';
        state.equipment[GearSlot::LeftHand.index()] = Some(shield);
        let mut sword = Gear::new(ItemKind::SteelLongsword);
        sword.letter = b'c';
        state.equipment[GearSlot::RightHand.index()] = Some(sword);
        let mut lantern = Gear::new(ItemKind::Lantern);
        lantern.letter = b'd';
        state.equipment[GearSlot::Head.index()] = Some(lantern);
        // plate 9 + tower shield 5 + sword 3 + lantern 2 = 19; add two potions.
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 2,
            letter: b'e',
            myth_id: 0,
        });
        assert_eq!(state.carried_weight(), 21);
        assert!(state.is_overweight());
        assert_eq!(state.encumbrance_speed_penalty(), 1);
        assert_eq!(state.effective_speed(), 9);
        assert_eq!(state.condition_status().unwrap(), " Status: Overweight");

        state.poisoned_turns = 2;
        state.diseased = true;
        assert_eq!(
            state.condition_status().unwrap(),
            " Status: Overweight, Poisoned (2 turns), Diseased"
        );
    }

    #[test]
    fn dexterity_ac_follows_dnd_modifier_table_and_typed_armor_never_goes_negative() {
        let mut state = DungeonState::new_with_seed(215);
        state.class = CharacterClass::Warrior;
        state.equipment = [None; SLOT_COUNT];
        for (dex, expected_modifier) in [
            (8, -1),
            (9, -1),
            (10, 0),
            (11, 0),
            (12, 1),
            (13, 1),
            (14, 2),
            (15, 2),
            (16, 3),
            (17, 3),
            (18, 4),
            (19, 4),
            (20, 5),
        ] {
            state.dexterity = dex;
            assert_eq!(
                state.armor_class(),
                10 + expected_modifier,
                "DEX {dex} should give {expected_modifier} AC"
            );
        }

        // Light armor caps the positive modifier at +5; medium at +2; heavy at 0.
        state.dexterity = 20;
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::LeatherArmor));
        assert_eq!(state.armor_class(), 10 + 2 + 5);
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));
        assert_eq!(state.armor_class(), 10 + 4 + 2);
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::PlateArmor));
        assert_eq!(state.armor_class(), 10 + 6);

        // A zero-base hat with a type penalty must not reduce AC below base.
        state.dexterity = 10;
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::LeatherCap));
        let leather_cap_base = state.armor_class();
        assert_eq!(leather_cap_base, 10);
        assert_eq!(state.armor_class_vs(DamageType::Fire), leather_cap_base);
        assert_eq!(state.armor_class_vs(DamageType::Cold), leather_cap_base + 1);

        state.equipment[GearSlot::Head.index()] = Some(Gear::new(ItemKind::IronHelmet));
        let iron_helm_base = state.armor_class();
        assert_eq!(iron_helm_base, 11);
        assert_eq!(state.armor_class_vs(DamageType::Bludgeoning), iron_helm_base - 1);
        assert_eq!(state.armor_class_vs(DamageType::Slashing), iron_helm_base + 1);
    }

    #[test]
    fn scrolls_stack_identify_and_enchant_worn_armor() {
        let mut state = DungeonState::new_with_seed(220);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        assert_eq!(ItemKind::ScrollEnchantArmor.glyph(), b'?');
        assert!(ItemKind::ScrollEnchantArmor.is_scroll());
        assert!(!ItemKind::ScrollEnchantArmor.is_potion());

        for _ in 0..2 {
            state.items.push(Item {
                blessing: None,
                x: state.px,
                y: state.py,
                kind: ItemKind::ScrollEnchantArmor,
                amount: 0,
                bonus: 0, bonus_known: false,
                unique: 0,
                myth_id: 0,
            });
            assert!(state.pick_item_at_player());
        }
        assert_eq!(state.scroll_stacks.len(), 1);
        assert_eq!(state.scroll_stacks[0].kind, ItemKind::ScrollEnchantArmor);
        assert_eq!(state.scroll_stacks[0].count, 2);
        let label = state.scroll_label(ItemKind::ScrollEnchantArmor);
        assert!(
            SCROLL_LABELS.contains(&label),
            "label should come from the gibberish pool: {label}"
        );
        assert_eq!(
            state.scroll_stack_name(state.scroll_stacks[0]),
            alloc::format!("2 scrolls labeled {label}")
        );
        assert_eq!(state.carried_weight(), 2);
        let scroll_letter = state.scroll_stacks[0].letter;

        // Unidentified scrolls show their gibberish label when examined.
        let unknown = state.examine_item(scroll_letter).unwrap();
        assert!(unknown.contains(label), "{unknown}");
        assert!(unknown.contains("unknown"), "{unknown}");

        // Only worn armor pieces can be enchanted; weapons, jewelry, and lanterns are skipped.
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::SteelLongsword));
        state.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::CopperRing));
        state.equipment[GearSlot::LeftHand.index()] = Some(Gear::new(ItemKind::Lantern));
        state.equipment[GearSlot::Armor.index()] = Some(Gear::new(ItemKind::ChainMail));

        assert!(state.read_scroll(scroll_letter));
        assert!(state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
        assert_eq!(state.scroll_stacks[0].count, 1);
        assert_eq!(
            state.scroll_stack_name(state.scroll_stacks[0]),
            "scroll of enchant armor"
        );
        assert_eq!(
            state.equipment[GearSlot::Armor.index()].unwrap().bonus,
            1
        );
        assert_eq!(
            state.equipment[GearSlot::RightHand.index()].unwrap().bonus,
            0
        );
        assert_eq!(
            state.equipment[GearSlot::LeftRing.index()].unwrap().bonus,
            0
        );
        let messages = state
            .messages
            .iter()
            .rev()
            .take(3)
            .filter_map(|m| core::str::from_utf8(m).ok())
            .collect::<Vec<_>>();
        assert!(
            messages.iter().any(|m| m.contains("scroll of enchant armor")),
            "{messages:?}"
        );
        assert!(
            messages.iter().any(|m| m.contains("chain mail") && m.contains("+1")),
            "{messages:?}"
        );

        // Once identified, the name remains known and further readings stack correctly.
        assert!(state.read_scroll(scroll_letter));
        assert_eq!(
            state.equipment[GearSlot::Armor.index()].unwrap().bonus,
            2
        );
        assert!(state.scroll_stacks.is_empty());
        let checked = state.examine_item(scroll_letter);
        assert!(checked.is_none());
    }

    #[test]
    fn enchant_armor_can_destroy_armor_above_plus_three() {
        assert_eq!(DungeonState::enchant_destruction_chance(3), 0);
        assert_eq!(DungeonState::enchant_destruction_chance(4), 30);
        assert_eq!(DungeonState::enchant_destruction_chance(5), 60);
        assert_eq!(DungeonState::enchant_destruction_chance(6), 90);
        assert_eq!(DungeonState::enchant_destruction_chance(7), 100);

        let make_state = || {
            let mut state = DungeonState::new_with_seed(221);
            state.select_class(CharacterClass::Warrior);
            state.items.clear();
            state.inventory.clear();
            state.potion_stacks.clear();
            state.scroll_stacks.clear();
            state.equipment = [None; SLOT_COUNT];
            state.equipment[GearSlot::Armor.index()] =
                Some(Gear::with_bonus(ItemKind::ChainMail, 3));
            state.scroll_stacks.push(ScrollStack {
                kind: ItemKind::ScrollEnchantArmor,
                count: 1,
                letter: b'b',
            });
            state
        };

        let mut destroyed = make_state();
        let mut seed = 0u64;
        destroyed.rng = loop {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 100 < 30 {
                break GameRng::new(seed);
            }
            seed += 1;
        };
        assert!(destroyed.read_scroll(b'b'));
        assert!(destroyed.equipment[GearSlot::Armor.index()].is_none());
        let text = core::str::from_utf8(destroyed.messages.last().unwrap()).unwrap();
        assert!(text.contains("destroyed"), "{text}");

        let mut survived = make_state();
        let mut seed = 0u64;
        survived.rng = loop {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 100 >= 30 {
                break GameRng::new(seed);
            }
            seed += 1;
        };
        assert!(survived.read_scroll(b'b'));
        assert_eq!(
            survived.equipment[GearSlot::Armor.index()].unwrap().bonus,
            4
        );
    }

    #[test]
    fn destroy_armor_removes_one_worn_piece_and_reverts_its_bonuses() {
        let mut state = DungeonState::new_with_seed(222);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.strength = 10;
        let mut gloves = Gear::new(ItemKind::GauntletsOfStrength);
        gloves.letter = b'a';
        state.inventory.push(gloves);
        assert!(state.equip_carried(0));
        assert_eq!(state.strength, 12);
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyArmor,
            count: 2,
            letter: b'b',
        });
        assert!(state.read_scroll(b'b'));
        assert!(state.equipment[GearSlot::Gloves.index()].is_none());
        assert_eq!(state.strength, 10);
        assert_eq!(state.scroll_stacks[0].count, 1);
        assert!(state.is_scroll_identified(ItemKind::ScrollDestroyArmor));
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("gauntlets of strength") && text.contains("destroyed"), "{text}");

        // Reading the last scroll with no armor still consumes it.
        assert!(state.read_scroll(b'b'));
        assert!(state.scroll_stacks.is_empty());
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("no worn armor"), "{text}");
    }

    #[test]
    fn reading_scrolls_has_a_command_prompt_and_rarity_ordering() {
        let mut state = DungeonState::new_with_seed(223);
        state.select_class(CharacterClass::Warrior);
        tick_keys(&mut state, b"r");
        assert!(state.options.inventory_open);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::ReadScroll)));
        let (lines, _) = state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("Read which scroll")));

        for roll in 0..8 {
            assert_eq!(
                scroll_kind_for_roll(roll),
                Some(ItemKind::ScrollIdentify)
            );
        }
        for roll in 8..13 {
            assert_eq!(
                scroll_kind_for_roll(roll),
                Some(ItemKind::ScrollEnchantArmor)
            );
        }
        for roll in 13..15 {
            assert_eq!(
                scroll_kind_for_roll(roll),
                Some(ItemKind::ScrollDestroyArmor)
            );
        }
        for roll in 15..20 {
            assert_eq!(
                scroll_kind_for_roll(roll),
                Some(ItemKind::ScrollEnchantWeapon)
            );
        }
        for roll in 20..22 {
            assert_eq!(
                scroll_kind_for_roll(roll),
                Some(ItemKind::ScrollDestroyWeapon)
            );
        }
        assert_eq!(scroll_kind_for_roll(22), None);
        for roll in 0..35 {
            assert_eq!(
                monster_scroll_kind_for_roll(roll),
                ItemKind::ScrollIdentify
            );
        }
        assert_eq!(
            monster_scroll_kind_for_roll(35),
            ItemKind::ScrollEnchantArmor
        );
        assert_eq!(
            monster_scroll_kind_for_roll(92),
            ItemKind::ScrollEnchantWeapon
        );
        assert_eq!(
            monster_scroll_kind_for_roll(93),
            ItemKind::ScrollDestroyWeapon
        );

        let mut identify = 0usize;
        let mut enchant_armor = 0usize;
        let mut destroy_armor = 0usize;
        let mut enchant_weapon = 0usize;
        let mut destroy_weapon = 0usize;
        for seed in 0..500u64 {
            let (tiles, rooms, _, _, _) = generate_level(seed, 4);
            let mut rng = GameRng::new(seed ^ 0xabc);
            let mut unique = 0u32;
            let mut myth = alloc::vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
            let items = spawn_items(
                &tiles,
                &rooms,
                4,
                &mut rng,
                &mut unique,
                &mut myth,
            );
            for item in items {
                match item.kind {
                    ItemKind::ScrollIdentify => identify += 1,
                    ItemKind::ScrollEnchantArmor => enchant_armor += 1,
                    ItemKind::ScrollDestroyArmor => destroy_armor += 1,
                    ItemKind::ScrollEnchantWeapon => enchant_weapon += 1,
                    ItemKind::ScrollDestroyWeapon => destroy_weapon += 1,
                    _ => {}
                }
            }
        }
        assert!(identify > 0);
        assert!(enchant_armor > 0);
        assert!(destroy_armor > 0);
        assert!(enchant_weapon > 0);
        assert!(destroy_weapon > 0);
        assert!(enchant_armor > destroy_armor);
        assert!(enchant_weapon > destroy_weapon);
    }

    #[test]
    fn unidentified_scroll_labels_are_randomized_per_game() {
        let spell_kinds = [
            ItemKind::ScrollEnchantArmor,
            ItemKind::ScrollDestroyArmor,
            ItemKind::ScrollEnchantWeapon,
            ItemKind::ScrollDestroyWeapon,
            ItemKind::ScrollIdentify,
        ];
        let mut seen: Vec<[u8; 5]> = Vec::new();
        for seed in 0..64u64 {
            let state = DungeonState::new_with_seed(seed);
            let labels = state.scroll_labels;
            for index in 0..labels.len() {
                assert!((labels[index] as usize) < SCROLL_LABELS.len());
                for earlier in 0..index {
                    assert_ne!(
                        labels[earlier], labels[index],
                        "each spell needs a distinct alias"
                    );
                }
                assert_eq!(
                    state.scroll_label(spell_kinds[index]),
                    SCROLL_LABELS[labels[index] as usize]
                );
            }
            seen.push(labels);
        }
        assert!(
            seen.iter().any(|labels| *labels != seen[0]),
            "scroll aliases should vary between games"
        );
    }

    #[test]
    fn unidentified_armor_still_gives_its_base_ac() {
        let mut state = DungeonState::new_with_seed(266);
        state.select_class(CharacterClass::Warrior);
        state.dexterity = 10;
        state.equipment = [None; SLOT_COUNT];
        let base_ac = state.armor_class();
        let mut armor = Gear::with_bonus(ItemKind::ChainMail, 2);
        armor.bonus_known = false;
        state.equipment[GearSlot::Armor.index()] = Some(armor);
        // Chain mail has 4 base AC; the hidden +2 must not apply yet.
        assert_eq!(state.armor_class(), base_ac + 4);
        state.equipment[GearSlot::Armor.index()]
            .as_mut()
            .unwrap()
            .bonus_known = true;
        assert_eq!(state.armor_class(), base_ac + 6);

        let mut plate = Gear::with_bonus(ItemKind::PlateArmor, 3);
        plate.bonus_known = false;
        state.equipment[GearSlot::Armor.index()] = Some(plate);
        assert_eq!(state.armor_class(), base_ac + 6);
    }

    #[test]
    fn monster_dropped_weapons_and_armor_are_identified() {
        let mut saw_gear_drop = false;
        for seed in 0..200u64 {
            let mut state = DungeonState::new_with_seed(300);
            state.select_class(CharacterClass::Warrior);
            state.depth = 5;
            state.charisma = 100;
            state.items.clear();
            state.unique_mask = u32::MAX;
            state.mythic_mask = vec![u64::MAX; state.mythic_mask.len()];
            state.rng = GameRng::new(seed);
            state.handle_monster_death(state.px, state.py, MonsterKind::Rat, "rat");
            let gear_items: Vec<_> = state
                .items
                .iter()
                .filter(|item| item.kind.is_weapon() || item.kind.can_be_enchanted_armor())
                .collect();
            if !gear_items.is_empty() {
                for item in gear_items {
                    assert!(
                        item.bonus_known,
                        "monster-dropped {} should be identified",
                        item.kind.name()
                    );
                }
                saw_gear_drop = true;
                break;
            }
        }
        assert!(saw_gear_drop, "expected a monster to drop armor or a weapon");

        let mut saw_goblin_drop = false;
        for seed in 0..200u64 {
            let mut state = DungeonState::new_with_seed(301);
            state.select_class(CharacterClass::Warrior);
            state.depth = 3;
            state.charisma = 100;
            state.items.clear();
            state.unique_mask = u32::MAX;
            state.mythic_mask = vec![u64::MAX; state.mythic_mask.len()];
            state.rng = GameRng::new(seed);
            state.handle_monster_death(state.px, state.py, MonsterKind::Goblin, "goblin");
            for item in &state.items {
                if item.kind == ItemKind::GoblinSword || item.kind == ItemKind::GoblinArmor {
                    assert!(item.bonus_known, "goblinoid drop should be identified");
                    saw_goblin_drop = true;
                }
            }
            if saw_goblin_drop {
                break;
            }
        }
        assert!(saw_goblin_drop, "expected a goblinoid gear drop");

        for seed in 0..200u64 {
            let mut rng = GameRng::new(seed);
            let ground_gear = roll_magic_bonus(ItemKind::IronLongsword, 5, &mut rng);
            assert!(!ground_gear.bonus_known, "ground gear must need identification");
        }
    }

    #[test]
    fn found_gear_hides_bonus_until_identified_per_item() {
        let mut state = DungeonState::new_with_seed(264);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.scroll_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.strength = 10;
        state.dexterity = 10;
        state.level = 1;

        // Loot generation creates unidentified gear; obvious magic names stay.
        let mut rng = GameRng::new(7);
        let mut saw_magic = false;
        for _ in 0..200 {
            let gear = roll_magic_bonus(ItemKind::IronLongsword, 8, &mut rng);
            assert!(!gear.bonus_known);
            if gear.bonus > 0 {
                saw_magic = true;
                if let Some(god) = gear.blessing {
                    assert_eq!(
                        gear.name(),
                        alloc::format!("iron longsword of {}", god.label())
                    );
                } else {
                    assert_eq!(gear.name(), "iron longsword");
                }
                assert_eq!(gear.to_hit_bonus(), 0);
                assert_eq!(gear.damage_bonus(), 0);
            }
        }
        assert!(saw_magic);
        let hidden = Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::IronLongsword,
            amount: 0,
            bonus: 1,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        };
        assert_eq!(state.pickup_item_label(&hidden), "iron longsword");
        let hidden_gear = hidden.gear().unwrap();
        assert_eq!(hidden_gear.name(), "iron longsword");
        let parts = state.weapon_damage_parts(Some(hidden_gear), false);
        assert_eq!(parts.magic, 0);
        let mut known_gear = hidden_gear;
        known_gear.bonus_known = true;
        assert_eq!(known_gear.name(), "iron longsword +1");
        let parts = state.weapon_damage_parts(Some(known_gear), false);
        assert_eq!(parts.magic, 1);

        let obvious_magic = Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ItemKind::FlamingLongsword,
            amount: 0,
            bonus: 1,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        };
        assert_eq!(state.pickup_item_label(&obvious_magic), "flaming longsword");

        // Per-item identification: identifying one longsword does not reveal
        // another unidentified longsword +1.
        let mut sword_a = Gear::with_bonus(ItemKind::IronLongsword, 1);
        sword_a.bonus_known = false;
        sword_a.letter = b'c';
        let mut sword_b = Gear::with_bonus(ItemKind::IronLongsword, 1);
        sword_b.bonus_known = false;
        sword_b.letter = b'd';
        let mut armor = Gear::with_bonus(ItemKind::ChainMail, 2);
        armor.bonus_known = false;
        armor.letter = b'e';
        let mut ring = Gear::new(ItemKind::RingOfPower);
        assert!(!ring.bonus_known);
        ring.letter = b'f';
        state.inventory.push(sword_a);
        state.inventory.push(sword_b);
        state.inventory.push(ring);
        state.equipment[GearSlot::Armor.index()] = Some(armor);
        let examine_before = state.examine_item(b'c').unwrap();
        assert!(examine_before.contains("not been identified"), "{examine_before}");
        assert!(!examine_before.contains("+1"), "{examine_before}");
        assert_eq!(state.inventory[0].to_hit_bonus(), 0);
        // Jewelry works even while unidentified.
        let strength_before = state.strength;
        assert!(state.equip_carried(2));
        let ring_slot = state.slot_for_letter(b'f').unwrap();
        assert!(!state.equipment[ring_slot].unwrap().bonus_known);
        assert_eq!(state.strength, strength_before + 2);
        let ac_before_armor = state.armor_class();

        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollIdentify,
            count: 3,
            letter: b'b',
        });
        state.item_prompt = Some(ItemPrompt::ReadScroll);
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
        state.handle_item_prompt(GameKey::Char(b'c'));
        assert!(state.inventory[0].bonus_known);
        assert_eq!(state.inventory[0].name(), "iron longsword +1");
        assert_eq!(state.inventory[0].to_hit_bonus(), 1);
        assert_eq!(state.inventory[1].name(), "iron longsword");
        assert!(!state.inventory[1].bonus_known);
        assert_eq!(state.inventory[1].to_hit_bonus(), 0);
        let examine_after = state.examine_item(b'c').unwrap();
        assert!(examine_after.contains("iron longsword +1"), "{examine_after}");

        // Identifying worn armor reveals and activates its bonus.
        state.item_prompt = Some(ItemPrompt::ReadScroll);
        state.handle_item_prompt(GameKey::Char(b'b'));
        state.handle_item_prompt(GameKey::Char(b'e'));
        assert_eq!(state.equipment[GearSlot::Armor.index()].unwrap().name(), "chain mail +2");
        assert_eq!(state.armor_class(), ac_before_armor + 2);

        // Identifying equipped jewelry reveals +0 but its effect still works.
        state.item_prompt = Some(ItemPrompt::ReadScroll);
        state.handle_item_prompt(GameKey::Char(b'b'));
        state.handle_item_prompt(GameKey::Char(b'f'));
        assert_eq!(state.equipment[ring_slot].unwrap().name(), "ring of strength +0");
        assert_eq!(state.strength, strength_before + 2);

        // Dropping and picking up an identified item keeps its known bonus.
        assert!(state.drop_inventory_index(0));
        let dropped = state.items.last().unwrap();
        assert!(dropped.bonus_known);
        assert_eq!(state.pickup_item_label(dropped), "iron longsword +1");
        assert!(state.pick_item_at_player());
        assert!(state.inventory.iter().any(|gear| {
            gear.kind == ItemKind::IronLongsword && gear.bonus == 1 && gear.bonus_known
        }));
        let picked = state
            .inventory
            .iter()
            .find(|gear| gear.kind == ItemKind::IronLongsword && gear.bonus == 1 && gear.bonus_known)
            .unwrap();
        assert_eq!(picked.name(), "iron longsword +1");

        // An identified mundane item is shown as +0.
        let mut plain = DungeonState::new_with_seed(265);
        plain.inventory.clear();
        plain.equipment = [None; SLOT_COUNT];
        let mut sword = Gear::new(ItemKind::SteelLongsword);
        sword.letter = b'a';
        plain.inventory.push(sword);
        assert_eq!(plain.inventory[0].name(), "steel longsword");
        assert!(plain.identify_item(b'a'));
        assert_eq!(plain.inventory[0].name(), "steel longsword +0");
        let msg = core::str::from_utf8(plain.messages.last().unwrap()).unwrap();
        assert!(msg.contains("steel longsword +0"), "{msg}");
    }

    #[test]
    fn identify_scroll_reveals_another_unidentified_item() {
        let mut state = DungeonState::new_with_seed(262);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollIdentify,
            count: 2,
            letter: b'b',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantArmor,
            count: 1,
            letter: b'c',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyWeapon,
            count: 1,
            letter: b'd',
        });
        let armor_label = state.scroll_label(ItemKind::ScrollEnchantArmor);
        assert!(!state.is_scroll_identified(ItemKind::ScrollIdentify));
        assert!(!state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
        let turn_before = state.turn;

        // Reading an unidentified identify scroll reveals itself, consumes one
        // copy, and prompts for another unidentified item.
        state.item_prompt = Some(ItemPrompt::ReadScroll);
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert!(state.is_scroll_identified(ItemKind::ScrollIdentify));
        assert_eq!(state.turn, turn_before);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
        assert!(state.options.inventory_open);
        assert_eq!(state.scroll_stacks[0].count, 1);
        assert!(!state.is_scroll_identified(ItemKind::ScrollEnchantArmor));

        // Already-identified targets are refused and the prompt stays open.
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
        assert_eq!(state.turn, turn_before);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("already identified"), "{msg}");

        // Choosing the unidentified armor scroll reveals it and ends the turn.
        state.handle_item_prompt(GameKey::Char(b'c'));
        assert!(state.is_scroll_identified(ItemKind::ScrollEnchantArmor));
        assert!(!state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
        assert_eq!(state.turn, turn_before + 1);
        assert!(state.item_prompt.is_none());
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains(armor_label), "{msg}");
        assert!(msg.contains("scroll of enchant armor"), "{msg}");
        assert_eq!(state.scroll_stacks.len(), 3);
        assert_eq!(state.scroll_stacks[0].kind, ItemKind::ScrollIdentify);
        assert_eq!(state.scroll_stacks[0].count, 1);
        assert_eq!(state.scroll_stacks[1].kind, ItemKind::ScrollEnchantArmor);
        assert_eq!(state.scroll_stacks[1].count, 1);

        // The remaining identified identify scroll can reveal the last scroll.
        state.item_prompt = Some(ItemPrompt::ReadScroll);
        state.handle_item_prompt(GameKey::Char(b'b'));
        assert!(matches!(state.item_prompt, Some(ItemPrompt::IdentifyTarget)));
        state.handle_item_prompt(GameKey::Char(b'd'));
        assert!(state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
        assert_eq!(state.scroll_stacks.len(), 2);
        assert!(!state
            .scroll_stacks
            .iter()
            .any(|stack| stack.kind == ItemKind::ScrollIdentify));
        assert_eq!(state.turn, turn_before + 2);

        // With nothing left to identify, reading identify consumes it cleanly.
        let mut empty = DungeonState::new_with_seed(263);
        empty.select_class(CharacterClass::Warrior);
        empty.scroll_stacks.clear();
        empty.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollIdentify,
            count: 1,
            letter: b'b',
        });
        assert!(empty.read_scroll(b'b'));
        assert!(empty.scroll_stacks.is_empty());
        assert!(empty.item_prompt.is_none());
        let msg = core::str::from_utf8(empty.messages.last().unwrap()).unwrap();
        assert!(msg.contains("no unidentified items"), "{msg}");
    }

    #[test]
    fn weapon_scrolls_enchant_and_destroy_wielded_weapons() {
        let mut state = DungeonState::new_with_seed(260);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::SteelLongsword));
        state.equipment[GearSlot::Armor.index()] =
            Some(Gear::new(ItemKind::ChainMail));
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantWeapon,
            count: 2,
            letter: b'b',
        });
        let label = state.scroll_label(ItemKind::ScrollEnchantWeapon);
        assert!(state.scroll_stack_name(state.scroll_stacks[0]).contains(label));
        assert!(state.read_scroll(b'b'));
        assert!(state.is_scroll_identified(ItemKind::ScrollEnchantWeapon));
        assert_eq!(
            state.equipment[GearSlot::RightHand.index()].unwrap().bonus,
            1
        );
        assert_eq!(
            state.equipment[GearSlot::Armor.index()].unwrap().bonus,
            0
        );
        assert_eq!(state.scroll_stacks[0].count, 1);
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("steel longsword") && text.contains("+1"), "{text}");

        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyWeapon,
            count: 1,
            letter: b'c',
        });
        assert!(state.read_scroll(b'c'));
        assert!(state.is_scroll_identified(ItemKind::ScrollDestroyWeapon));
        assert!(state.equipment[GearSlot::RightHand.index()].is_none());
        assert!(state.equipment[GearSlot::Armor.index()].is_some());
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("steel longsword") && text.contains("destroyed"), "{text}");

        // Weapon scrolls do not touch armor.
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyWeapon,
            count: 1,
            letter: b'd',
        });
        assert!(state.read_scroll(b'd'));
        assert!(state.equipment[GearSlot::Armor.index()].is_some());
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("no wielded weapon"), "{text}");

        // Enchant weapon cannot target armor-only equipment either.
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantWeapon,
            count: 1,
            letter: b'e',
        });
        assert!(state.read_scroll(b'e'));
        assert_eq!(
            state.equipment[GearSlot::Armor.index()].unwrap().bonus,
            0
        );
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("no wielded weapon"), "{text}");
    }

    #[test]
    fn enchant_weapon_can_destroy_a_weapon_above_plus_three() {
        let mut state = DungeonState::new_with_seed(261);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::with_bonus(ItemKind::SteelLongsword, 3));
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantWeapon,
            count: 1,
            letter: b'b',
        });
        let mut seed = 0u64;
        state.rng = loop {
            let mut rng = GameRng::new(seed);
            if rng.next_u32() % 100 < 30 {
                break GameRng::new(seed);
            }
            seed += 1;
        };
        assert!(state.read_scroll(b'b'));
        assert!(state.equipment[GearSlot::RightHand.index()].is_none());
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("destroyed"), "{text}");
    }

    #[test]
    fn food_stacks_eat_and_e_opens_eating_prompt() {
        let mut state = DungeonState::new_with_seed(230);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        for _ in 0..2 {
            state.items.push(Item {
                blessing: None,
                x: state.px,
                y: state.py,
                kind: ItemKind::FoodApple,
                amount: 0,
                bonus: 0, bonus_known: false,
                unique: 0,
                myth_id: 0,
            });
            assert!(state.pick_item_at_player());
        }
        assert_eq!(state.food_stacks.len(), 1);
        assert_eq!(state.food_stacks[0].kind, ItemKind::FoodApple);
        assert_eq!(state.food_stacks[0].count, 2);
        assert_eq!(state.food_stacks[0].name(), "2 red apples");
        assert_eq!(state.carried_weight(), 2);
        let letter = state.food_stacks[0].letter;
        let examined = state.examine_item(letter).unwrap();
        assert!(examined.contains("120 satiety"), "{examined}");

        state.satiety = 150;
        assert_eq!(state.hunger_stage(), HungerStage::Hungry);
        assert!(state.eat_food(letter));
        assert_eq!(state.satiety, 270);
        assert_eq!(state.food_stacks[0].count, 1);
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("red apple"), "{text}");
        assert!(state.eat_food(letter));
        assert_eq!(state.satiety, 390);
        assert!(state.food_stacks.is_empty());

        let mut prompt_state = DungeonState::new_with_seed(231);
        prompt_state.select_class(CharacterClass::Warrior);
        tick_keys(&mut prompt_state, b"e");
        assert!(prompt_state.options.inventory_open);
        assert!(matches!(prompt_state.item_prompt, Some(ItemPrompt::Eat)));
        let (lines, _) = prompt_state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("Eat which food")));
        prompt_state.item_prompt = None;
        tick_keys(&mut prompt_state, b"w");
        assert!(matches!(prompt_state.item_prompt, Some(ItemPrompt::Equip)));
    }

    #[test]
    fn cannot_eat_when_almost_completely_full() {
        let mut state = DungeonState::new_with_seed(233);
        state.select_class(CharacterClass::Warrior);
        state.food_stacks.clear();
        state.food_stacks.push(FoodStack {
            kind: ItemKind::FoodRation,
            count: 1,
            letter: b'a',
            myth_id: 0,
        });
        state.satiety = EAT_FORBIDDEN_AT_SATIETY;
        assert!(!state.eat_food(b'a'));
        assert_eq!(state.food_stacks.len(), 1);
        assert_eq!(state.food_stacks[0].count, 1);
        assert_eq!(state.satiety, EAT_FORBIDDEN_AT_SATIETY);
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("too full"), "{text}");

        state.satiety = EAT_FORBIDDEN_AT_SATIETY - 1;
        assert!(state.eat_food(b'a'));
        assert!(state.food_stacks.is_empty());
        assert_eq!(state.satiety, MAX_SATIETY);
    }

    #[test]
    fn hunger_progresses_status_and_starvation_kills() {
        let mut state = DungeonState::new_with_seed(232);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.monsters.clear();
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT]
        ;
        assert_eq!(state.satiety, MAX_SATIETY);
        assert_eq!(state.hunger_stage(), HungerStage::WellFed);
        assert_eq!(state.condition_status(), None);

        state.satiety = HUNGER_HUNGRY_AT;
        assert_eq!(state.hunger_stage(), HungerStage::Hungry);
        assert_eq!(state.condition_status().unwrap(), " Status: Hungry");

        state.satiety = HUNGER_VERY_HUNGRY_AT;
        state.poisoned_turns = 1;
        state.diseased = true;
        assert_eq!(state.hunger_stage(), HungerStage::VeryHungry);
        assert_eq!(
            state.condition_status().unwrap(),
            " Status: Poisoned (1 turn), Diseased, Very Hungry"
        );

        state.poisoned_turns = 0;
        state.diseased = false;
        state.satiety = 0;
        state.hit_points = 1;
        assert_eq!(state.hunger_stage(), HungerStage::Starving);
        state.end_turn();
        assert!(!state.is_dead());
        state.end_turn();
        assert!(state.is_dead());
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("starve to death"), "{text}");
    }

    #[test]
    fn base_hunger_is_slower_and_jewelry_scales_hunger_with_power() {
        assert_eq!(HUNGER_PER_TURN, 1);
        assert_eq!(ItemKind::CopperRing.hunger_increase_percent(), 5);
        assert_eq!(ItemKind::RingOfWarding.hunger_increase_percent(), 10);
        assert_eq!(ItemKind::RingOfPower.hunger_increase_percent(), 15);
        assert_eq!(ItemKind::RingOfHaste.hunger_increase_percent(), 25);
        assert!(
            ItemKind::CopperRing.hunger_increase_percent()
                < ItemKind::RingOfWarding.hunger_increase_percent()
        );
        assert!(
            ItemKind::RingOfWarding.hunger_increase_percent()
                < ItemKind::RingOfPower.hunger_increase_percent()
        );
        assert!(
            ItemKind::RingOfPower.hunger_increase_percent()
                < ItemKind::RingOfHaste.hunger_increase_percent()
        );

        let make_state = || {
            let mut state = DungeonState::new_with_seed(20);
            state.select_class(CharacterClass::Warrior);
            state.monsters.clear();
            state.items.clear();
            state.hidden_items.clear();
            state.chests.clear();
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.equipment = [None; SLOT_COUNT];
            state.satiety = MAX_SATIETY;
            state
        };
        let mut plain = make_state();
        for _ in 0..10 {
            plain.end_turn();
        }
        assert_eq!(plain.satiety, MAX_SATIETY - 10);

        let mut hasted = make_state();
        hasted.equipment[GearSlot::LeftRing.index()] = Some(Gear::new(ItemKind::RingOfHaste));
        assert_eq!(hasted.jewelry_hunger_percent(), 25);
        for _ in 0..10 {
            hasted.end_turn();
        }
        assert_eq!(hasted.satiety, MAX_SATIETY - 12);
        let mut ring = Gear::new(ItemKind::RingOfHaste);
        ring.letter = b'a';
        hasted.inventory.push(ring);
        let text = hasted.examine_item(b'a').unwrap();
        assert!(text.contains("hunger rate by 25%"), "{text}");

        hasted.equipment[GearSlot::RightRing.index()] = Some(Gear::new(ItemKind::RingOfPower));
        hasted.equipment[GearSlot::LeftEarring.index()] =
            Some(Gear::new(ItemKind::EarringOfFortitude));
        assert_eq!(hasted.jewelry_hunger_percent(), 45);
    }

    #[test]
    fn food_spawns_and_goblinoids_and_edible_monsters_drop_food() {
        let mut food_kinds = alloc::collections::BTreeSet::new();
        for seed in 0..300u64 {
            let (tiles, rooms, _, _, _) = generate_level(seed, 4);
            let mut rng = GameRng::new(seed ^ 0x1a2b);
            let mut unique = 0u32;
            let mut myth = alloc::vec![0u64; (MYTH_ITEMS.len() + 63) / 64];
            let items = spawn_items(
                &tiles,
                &rooms,
                4,
                &mut rng,
                &mut unique,
                &mut myth,
            );
            for item in items {
                if item.kind.is_food() {
                    food_kinds.insert(item.kind as u8);
                }
            }
        }
        assert!(
            food_kinds.len() >= 3,
            "expected various foods on dungeon floors, got {} kinds",
            food_kinds.len()
        );

        assert_eq!(
            MonsterKind::Rat.edible_meat(),
            Some(ItemKind::FoodMeat)
        );
        assert_eq!(MonsterKind::Goblin.edible_meat(), None);

        // Killing an edible animal sometimes leaves raw meat (25% chance).
        let mut meat_drops = 0usize;
        let trials = 400usize;
        let mut kills = 0usize;
        let mut seed = 0u64;
        while kills < trials {
            let mut state = DungeonState::new_with_seed(233 + seed);
            seed += 1;
            state.select_class(CharacterClass::Warrior);
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.items.clear();
            state.monsters.clear();
            state.equipment = [None; SLOT_COUNT];
            state.equipment[GearSlot::RightHand.index()] =
                Some(Gear::with_bonus(ItemKind::SteelLongsword, 5));
            state.monsters.push(Monster {
                x: 11,
                y: 10,
                hp: 1,
                max_hp: 1,
                attack: 0,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
                name_id: 0,
                legend_id: 0,
                kind: MonsterKind::Rat,
            });
            state.rng = GameRng::new(0x9e37_79b9 ^ seed);
            state.attack_monster(0);
            if state.monsters[0].hp <= 0 {
                kills += 1;
                if state.items.iter().any(|item| item.kind == ItemKind::FoodMeat) {
                    meat_drops += 1;
                }
            }
        }
        assert!(
            (60..=140).contains(&meat_drops),
            "expected about 25% meat drops over {trials} kills, got {meat_drops}"
        );

        // Goblinoids sometimes drop a prepared meal when killed.
        let mut meal_dropped = false;
        for seed in 0..300u64 {
            let mut state = DungeonState::new_with_seed(seed);
            state.select_class(CharacterClass::Warrior);
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.items.clear();
            state.monsters.clear();
            state.equipment = [None; SLOT_COUNT];
            state.equipment[GearSlot::RightHand.index()] =
                Some(Gear::with_bonus(ItemKind::SteelLongsword, 5));
            state.monsters.push(Monster {
                x: 11,
                y: 10,
                hp: 1,
                max_hp: 1,
                attack: 0,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
                name_id: 0,
                legend_id: 0,
                kind: MonsterKind::Goblin,
            });
            state.rng = GameRng::new(seed ^ 0xbeef);
            state.attack_monster(0);
            if state.monsters[0].hp <= 0
                && state.items.iter().any(|item| item.kind.is_food())
            {
                meal_dropped = true;
                break;
            }
        }
        assert!(meal_dropped, "goblins should sometimes drop a meal");
    }

    #[test]
    fn eat_quaff_and_equip_prompts_gray_out_inapplicable_inventory_items() {
        let mut state = DungeonState::new_with_seed(287);
        state.select_class(CharacterClass::Warrior);
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 1,
            letter: b'b',
            myth_id: 0,
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollIdentify,
            count: 1,
            letter: b'c',
        });
        state.food_stacks.push(FoodStack {
            kind: ItemKind::FoodRation,
            count: 1,
            letter: b'd',
            myth_id: 0,
        });
        let mut sword = Gear::new(ItemKind::IronLongsword);
        sword.letter = b'e';
        state.inventory.push(sword);
        let mut shield = Gear::new(ItemKind::SteelShield);
        shield.letter = b'f';
        state.equipment[GearSlot::LeftHand.index()] = Some(shield);
        state.options.inventory_open = true;
        state.satiety = 300;

        let render = |state: &DungeonState| {
            let mut console = CaptureConsole { out: Vec::new() };
            {
                let mut ctx = BTerm::new(&mut console);
                state.render_side_panel(&mut ctx);
            }
            alloc::string::String::from_utf8_lossy(&console.out).into_owned()
        };

        state.item_prompt = Some(ItemPrompt::Eat);
        let text = render(&state);
        assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
        assert!(text.contains("\x1b[90mc - "), "{text}");
        assert!(text.contains("d - food ration"), "{text}");
        assert!(!text.contains("\x1b[90md - food ration"), "{text}");
        assert!(text.contains("\x1b[90me - iron longsword"), "{text}");
        assert!(text.contains("\x1b[90mf - LH:"), "{text}");

        // Food is greyed out while almost completely full.
        state.satiety = EAT_FORBIDDEN_AT_SATIETY;
        let text = render(&state);
        assert!(text.contains("\x1b[90md - food ration"), "{text}");
        assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
        state.satiety = 300;

        state.item_prompt = Some(ItemPrompt::Quaff);
        let text = render(&state);
        assert!(text.contains("b - healing potion"), "{text}");
        assert!(!text.contains("\x1b[90mb - healing potion"), "{text}");
        assert!(text.contains("\x1b[90mc - "), "{text}");
        assert!(text.contains("\x1b[90md - food ration"), "{text}");
        assert!(text.contains("\x1b[90me - iron longsword"), "{text}");
        assert!(text.contains("\x1b[90mf - LH:"), "{text}");

        state.item_prompt = Some(ItemPrompt::Equip);
        let text = render(&state);
        assert!(text.contains("\x1b[90mb - healing potion"), "{text}");
        assert!(text.contains("\x1b[90mc - "), "{text}");
        assert!(text.contains("\x1b[90md - food ration"), "{text}");
        assert!(text.contains("e - iron longsword"), "{text}");
        assert!(!text.contains("\x1b[90me - iron longsword"), "{text}");
        assert!(text.contains("\x1b[90mf - LH:"), "{text}");

        state.item_prompt = Some(ItemPrompt::Drop);
        let text = render(&state);
        assert!(text.contains("b - healing potion"), "{text}");
        assert!(!text.contains("\x1b[90mb - healing potion"), "{text}");
        assert!(text.contains("c - "), "{text}");
        assert!(!text.contains("\x1b[90mc - "), "{text}");
        assert!(text.contains("d - food ration"), "{text}");
        assert!(!text.contains("\x1b[90md - food ration"), "{text}");
        assert!(text.contains("e - iron longsword"), "{text}");
        assert!(!text.contains("\x1b[90me - iron longsword"), "{text}");
        assert!(text.contains("\x1b[90mf - LH:"), "{text}");
    }

    #[test]
    fn mythical_foods_are_eaten_with_e_while_drinks_are_quaffed_with_q() {
        let mut state = DungeonState::new_with_seed(240);
        state.select_class(CharacterClass::Warrior);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.equipment = [None; SLOT_COUNT];
        state.satiety = 100;

        let golden_id = MYTH_ITEMS
            .iter()
            .position(|def| def.name == "Golden apple")
            .unwrap() as u16
            + 1;
        let golden = myth_def(golden_id).unwrap();
        assert!(golden.food);
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: golden.base,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: golden_id,
        });
        assert_eq!(state.items[0].glyph(), b'%');
        assert!(state.pick_item_at_player());
        assert_eq!(state.food_stacks.len(), 1);
        assert!(state.potion_stacks.is_empty());
        assert_eq!(state.food_stacks[0].name(), "Golden apple");
        let letter = state.food_stacks[0].letter;
        let examined = state.examine_item(letter).unwrap();
        assert!(examined.contains("Golden apple"), "{examined}");
        assert!(examined.contains("satiety"), "{examined}");
        assert_eq!(state.condition_status(), Some(alloc::string::String::from(" Status: Very Hungry")));

        // q refuses mythical food.
        assert!(!state.quaff_potion(letter));
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("eat it with e"), "{text}");
        assert_eq!(state.food_stacks.len(), 1);

        // e eats it and restores satiety.
        assert!(state.eat_food(letter));
        assert!(state.food_stacks.is_empty());
        assert_eq!(state.satiety, 350);
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("Golden apple"), "{text}");

        // Mythological drinks remain potions used with q.
        let ambrosia_id = MYTH_ITEMS
            .iter()
            .position(|def| def.name == "Ambrosia")
            .unwrap() as u16
            + 1;
        let ambrosia = myth_def(ambrosia_id).unwrap();
        assert!(!ambrosia.food);
        state.items.push(Item {
            blessing: None,
            x: state.px,
            y: state.py,
            kind: ambrosia.base,
            amount: 0,
            bonus: 0, bonus_known: false,
            unique: 0,
            myth_id: ambrosia_id,
        });
        assert!(!state.items[0].is_myth_food());
        assert!(state.pick_item_at_player());
        assert_eq!(state.potion_stacks.len(), 1);
        assert!(state.food_stacks.is_empty());
        let potion_letter = state.potion_stacks[0].letter;
        assert!(!state.eat_food(potion_letter));
        let text = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(text.contains("quaff it with q"), "{text}");
        assert!(state.quaff_potion(potion_letter));
    }

    #[test]
    fn ranged_weapons_have_ideal_poor_and_impossible_ranges() {
        let bow = ItemKind::Bow.ranged_profile().unwrap();
        assert_eq!(bow.band(1), RangeBand::Poor);
        assert_eq!(bow.band(2), RangeBand::Poor);
        assert_eq!(bow.band(3), RangeBand::Ideal);
        assert_eq!(bow.band(5), RangeBand::Ideal);
        assert_eq!(bow.band(6), RangeBand::Poor);
        assert_eq!(bow.band(7), RangeBand::Poor);
        assert_eq!(bow.band(8), RangeBand::Impossible);
        assert_eq!(bow.hit_penalty(4), 0);
        assert_eq!(bow.hit_penalty(2), -2);
        assert_eq!(bow.damage_after_range(10, 4), 10);
        assert_eq!(bow.damage_after_range(10, 2), 5);
        assert_eq!(bow.damage_after_range(10, 8), 0);

        let siege = ItemKind::SiegeBallista.ranged_profile().unwrap();
        assert_eq!(siege.band(1), RangeBand::Impossible);
        assert_eq!(siege.band(2), RangeBand::Impossible);
        assert_eq!(siege.band(3), RangeBand::Poor);
        assert_eq!(siege.band(4), RangeBand::Ideal);
        assert_eq!(siege.band(8), RangeBand::Ideal);
        assert_eq!(siege.band(10), RangeBand::Poor);
        assert_eq!(siege.band(11), RangeBand::Impossible);
        assert!(ItemKind::Bow.is_ranged_weapon());
        assert!(ItemKind::SiegeBallista.is_ranged_weapon());
        assert!(ItemKind::Bow.weapon_uses_dexterity());
        assert!(!ItemKind::IronLongsword.is_ranged_weapon());
    }

    #[test]
    fn ranged_monsters_prefer_ideal_range_and_use_melee_adjacent() {
        let make_state = |archer_x: usize, roll: i32| {
            let mut state = DungeonState::new_with_seed(250);
            state.select_class(CharacterClass::Warrior);
            state.tiles = vec![TILE_ROOM; W * H];
            state.lit = vec![true; W * H];
            state.items.clear();
            state.monsters.clear();
            state.equipment = [None; SLOT_COUNT];
            state.dexterity = 10;
            state.hit_points = 100;
            state.px = 10;
            state.py = 10;
            state.monsters.push(Monster {
                x: archer_x,
                y: 10,
                hp: 20,
                max_hp: 20,
                attack: 2,
                energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
                name_id: 0,
                legend_id: 0,
                kind: MonsterKind::GoblinArcher,
            });
            state.rng = rng_with_first_d20(roll as u32);
            state
        };

        // Ideal range 3-5: attack 2, d20 roll 9 => 11 vs AC 10 hits.
        let mut ideal = make_state(14, 9);
        ideal.end_turn();
        assert!(ideal.hit_points < 100, "ideal-range shot should hit");
        let msg = core::str::from_utf8(ideal.messages.last().unwrap()).unwrap();
        assert!(msg.contains("goblin archer shoots you"), "{msg}");
        assert!(!msg.contains("poorly ranged"), "{msg}");

        // Too close (distance 2): same roll with -2 penalty misses.
        let mut close = make_state(12, 9);
        close.end_turn();
        assert_eq!(close.hit_points, 100);
        let msg = core::str::from_utf8(close.messages.last().unwrap()).unwrap();
        assert!(msg.contains("misses"), "{msg}");
        assert!(msg.contains("poorly ranged"), "{msg}");

        // Too far but still within max range 6: same penalty misses.
        let mut far = make_state(16, 9);
        far.end_turn();
        assert_eq!(far.hit_points, 100);
        let msg = core::str::from_utf8(far.messages.last().unwrap()).unwrap();
        assert!(msg.contains("misses"), "{msg}");
        assert!(msg.contains("poorly ranged"), "{msg}");

        // Beyond max range: it advances instead of firing.
        let mut beyond = make_state(17, 9);
        beyond.end_turn();
        assert_eq!(beyond.hit_points, 100);
        assert_eq!(beyond.monsters[0].x, 16);
        assert_eq!(beyond.monsters[0].y, 10);

        // Adjacent archers switch to melee instead of shooting.
        let mut adjacent = make_state(11, 20);
        adjacent.end_turn();
        let msg = core::str::from_utf8(adjacent.messages.last().unwrap()).unwrap();
        assert!(msg.contains("goblin archer strikes you"), "{msg}");
        assert!(!msg.contains("shoots"), "{msg}");
    }

    #[test]
    fn player_ranged_weapons_apply_range_penalties_and_siege_minimum_range() {
        let mut state = DungeonState::new_with_seed(251);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.items.clear();
        state.monsters.clear();
        state.equipment = [None; SLOT_COUNT];
        state.dexterity = 10;
        state.strength = 10;
        state.level = 1;
        state.px = 10;
        state.py = 10;
        state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
        assert!(state.wielded_weapon().is_none());
        assert!(state.equipped_ranged_weapon().is_some());
        state.monsters.push(Monster {
            x: 14,
            y: 10,
            hp: 100,
            max_hp: 100,
            attack: 0,
            energy: 0, sleep_turns: 0, curse_turns: 0, friendly: false,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Rat,
        });

        let parts = state.weapon_damage_parts(Some(Gear::new(ItemKind::Bow)), false);
        state.rng = rng_with_first_d20(20);
        let mut sim = state.rng;
        let _hit = sim.next_u32();
        let roll = (sim.next_u32() % 8 + 1) as i32;
        let ideal_damage = parts.total_for(roll);
        assert!(state.player_fire(1, 0));
        assert_eq!(state.monsters[0].hp, 100 - ideal_damage);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("Your bow hits"), "{msg}");
        assert!(!msg.contains("poorly ranged"), "{msg}");

        // At distance 2 a normal bow is poorly ranged: half damage.
        state.monsters[0].x = 12;
        state.monsters[0].hp = 100;
        state.rng = rng_with_first_d20(20);
        let mut sim = state.rng;
        let _hit = sim.next_u32();
        let roll = (sim.next_u32() % 8 + 1) as i32;
        let poor_damage = (parts.total_for(roll) / 2).max(1);
        assert!(state.player_fire(1, 0));
        assert_eq!(state.monsters[0].hp, 100 - poor_damage);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("poorly ranged"), "{msg}");

        // A siege ballista cannot be used at 1 or 2 spaces.
        state.equipment[GearSlot::RightHand.index()] =
            Some(Gear::new(ItemKind::SiegeBallista));
        state.monsters[0].x = 12;
        state.monsters[0].hp = 100;
        state.rng = rng_with_first_d20(20);
        assert!(state.player_fire(1, 0));
        assert_eq!(state.monsters[0].hp, 100);
        let msg = core::str::from_utf8(state.messages.last().unwrap()).unwrap();
        assert!(msg.contains("too close"), "{msg}");

        // At ideal distance the siege ballista works and can kill via the ranged path.
        state.monsters[0].x = 14;
        state.monsters[0].hp = 1;
        state.rng = rng_with_first_d20(20);
        let xp_before = state.xp;
        assert!(state.player_fire(1, 0));
        assert!(!state.monsters[0].is_alive());
        assert!(state.xp > xp_before);

        // f enters firing mode and a direction key fires.
        let mut prompt_state = DungeonState::new_with_seed(252);
        prompt_state.select_class(CharacterClass::Warrior);
        prompt_state.equipment = [None; SLOT_COUNT];
        prompt_state.equipment[GearSlot::RightHand.index()] = Some(Gear::new(ItemKind::Bow));
        prompt_state.tiles = vec![TILE_ROOM; W * H];
        prompt_state.lit = vec![true; W * H];
        prompt_state.monsters.clear();
        tick_keys(&mut prompt_state, b"f");
        assert!(prompt_state.fire_mode);
        let (lines, _) = prompt_state.wrapped_message_page();
        assert!(lines.iter().any(|line| line.text.contains("Fire which direction")));
        tick_keys(&mut prompt_state, b"l");
        assert!(!prompt_state.fire_mode);
    }

    fn plot_thread(
        id: u8,
        stage: u8,
        branch: u8,
        flags: u8,
        sites: [u8; 4],
    ) -> plotlines::ThreadSlot {
        plotlines::ThreadSlot {
            id,
            stage,
            branch,
            flags,
            sites,
        }
    }

    fn isolated_plot_state(seed: u64) -> DungeonState {
        let mut state = DungeonState::new_with_seed(seed);
        state.select_class(CharacterClass::Warrior);
        state.tiles = vec![TILE_ROOM; W * H];
        state.lit = vec![true; W * H];
        state.explored = vec![false; W * H];
        state.monsters.clear();
        state.items.clear();
        state.hidden_items.clear();
        state.chests.clear();
        state.plot_sites.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        state.scroll_stacks.clear();
        state.food_stacks.clear();
        state.px = 5;
        state.py = 5;
        state.threads = vec![plot_thread(
            plotlines::LAST_SURVEY_ID,
            0,
            0,
            0,
            [1, 4, 6, 0],
        )];
        state
    }

    fn last_message<'a>(state: &'a DungeonState) -> &'a str {
        core::str::from_utf8(state.messages.last().unwrap()).unwrap()
    }

    #[test]
    fn last_survey_camp_and_cairn_choices_advance_the_thread() {
        let mut camp = isolated_plot_state(1);
        camp.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::SurveyCamp,
        });
        camp.player_move(1, 0);
        assert_eq!(camp.threads[0].stage, plotlines::STAGE_STARTED);
        assert!(camp.plot_sites.is_empty());
        assert!(camp.messages.iter().any(|message| {
            core::str::from_utf8(message)
                .unwrap()
                .contains("unfinished chart")
        }));

        let mut kit = isolated_plot_state(2);
        kit.depth = 4;
        kit.threads[0].stage = plotlines::STAGE_STARTED;
        kit.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::SurveyCairn,
        });
        kit.player_move(1, 0);
        assert!(matches!(kit.item_prompt, Some(ItemPrompt::SurveyCairn)));
        assert_eq!(kit.threads[0].stage, plotlines::STAGE_STARTED);
        assert!(kit.plot_sites.len() == 1);
        kit.handle_item_prompt(GameKey::Char(b'k'));
        assert_eq!(kit.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(kit.threads[0].branch, plotlines::SURVEY_BRANCH_KIT);
        assert!(kit.potion_stacks.iter().any(|stack| stack.kind == ItemKind::Potion));
        assert!(kit.plot_sites.is_empty());
        assert!(last_message(&kit).contains("healing potion"));

        let mut bearings = isolated_plot_state(3);
        bearings.depth = 4;
        bearings.threads[0].stage = plotlines::STAGE_STARTED;
        bearings.tiles[10 * W + 10] = TILE_STAIRS;
        bearings.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::SurveyCairn,
        });
        bearings.player_move(1, 0);
        bearings.handle_item_prompt(GameKey::Char(b'b'));
        assert_eq!(bearings.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(bearings.threads[0].branch, plotlines::SURVEY_BRANCH_BEARINGS);
        assert!(bearings.explored[10 * W + 10]);
        assert!(!bearings.explored[0]);
        assert!(last_message(&bearings).contains("stairs on this floor"));
    }

    #[test]
    fn last_survey_cancelling_the_cairn_prompt_leaves_the_choice_available() {
        let mut state = isolated_plot_state(4);
        state.depth = 4;
        state.threads[0].stage = plotlines::STAGE_STARTED;
        state.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::SurveyCairn,
        });
        state.player_move(1, 0);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::SurveyCairn)));
        state.item_prompt = None;
        assert_eq!(state.threads[0].stage, plotlines::STAGE_STARTED);
        assert_eq!(state.plot_sites.len(), 1);
        state.item_prompt = Some(ItemPrompt::SurveyCairn);
        state.handle_item_prompt(GameKey::Char(b'k'));
        assert_eq!(state.threads[0].stage, plotlines::STAGE_MIDDLE);
    }

    #[test]
    fn last_survey_opponent_completion_unlocks_the_chart_boon() {
        let mut state = isolated_plot_state(5);
        state.depth = 6;
        state.threads[0].stage = plotlines::STAGE_MIDDLE;
        state.threads[0].branch = plotlines::SURVEY_BRANCH_BEARINGS;
        state.plot_sites.push(plotlines::PlotSite {
            x: 10,
            y: 10,
            kind: plotlines::PlotSiteKind::BlankSpot,
        });
        state.handle_monster_death(10, 10, MonsterKind::Rakshasa, "The Unmapped");
        assert_eq!(state.threads[0].stage, plotlines::STAGE_COMPLETE);
        assert!(state.plot_sites.is_empty());
        assert!(state.messages.iter().any(|message| {
            core::str::from_utf8(message)
                .unwrap()
                .starts_with("Thread complete: The Last Survey")
        }));

        // A normal kill does not touch the thread.
        let mut ordinary = isolated_plot_state(6);
        ordinary.threads[0].stage = plotlines::STAGE_MIDDLE;
        ordinary.threads[0].branch = plotlines::SURVEY_BRANCH_KIT;
        ordinary.handle_monster_death(5, 5, MonsterKind::Goblin, "goblin");
        assert_eq!(ordinary.threads[0].stage, plotlines::STAGE_MIDDLE);

        // The real melee path passes the monster's proper name through to
        // death handling, which must complete the thread too.
        let mut melee = isolated_plot_state(7);
        melee.threads[0].stage = plotlines::STAGE_MIDDLE;
        melee.threads[0].branch = plotlines::SURVEY_BRANCH_KIT;
        melee.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::BlankSpot,
        });
        let def = plotlines::opponent_by_name_id(plotlines::UNMAPPED_NAME_ID).unwrap();
        let mut opponent = Monster::new(def.kind, 6, 5, 6);
        opponent.hp = 1;
        opponent.max_hp = 1;
        opponent.name_id = def.name_id;
        melee.monsters.push(opponent);
        melee.rng = rng_with_first_d20(20);
        melee.attack_monster(0);
        assert_eq!(melee.threads[0].stage, plotlines::STAGE_COMPLETE);
        assert!(melee.plot_sites.is_empty());

        state.depth = 7;
        state.descend();
        let (sx, sy) = state.stairs_pos().expect("new level has stairs");
        assert!(state.explored[sy * W + sx]);
    }

    #[test]
    fn unpaid_toll_paid_and_refused_branches() {
        let toll = plot_thread(
            plotlines::UNPAID_TOLL_ID,
            0,
            0,
            0,
            [2, 5, 7, 0],
        );
        let mut paid = isolated_plot_state(20);
        paid.threads = vec![toll];
        paid.depth = 2;
        paid.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::WreckedWagon,
        });
        paid.player_move(1, 0);
        assert_eq!(paid.threads[0].stage, plotlines::STAGE_STARTED);
        assert!(paid.plot_sites.is_empty());

        paid.depth = 5;
        paid.px = 5;
        paid.py = 5;
        paid.money = 100;
        paid.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::TollHouse,
        });
        paid.player_move(1, 0);
        assert!(matches!(paid.item_prompt, Some(ItemPrompt::TollHouse)));
        paid.handle_item_prompt(GameKey::Char(b'p'));
        assert_eq!(paid.money, 40);
        assert_eq!(paid.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(paid.threads[0].branch, plotlines::TOLL_BRANCH_PAID);
        assert!(paid.plot_sites.is_empty());
        assert!(paid.monsters.is_empty());

        paid.depth = 7;
        paid.plot_sites.push(plotlines::PlotSite {
            x: 8,
            y: 8,
            kind: plotlines::PlotSiteKind::CountingHouse,
        });
        paid.handle_monster_death(8, 8, MonsterKind::Bugbear, "Nib the Tallyman");
        assert_eq!(paid.threads[0].stage, plotlines::STAGE_COMPLETE);
        assert!(paid.plot_sites.is_empty());
        assert!(paid.messages.iter().any(|message| {
            core::str::from_utf8(message)
                .unwrap()
                .starts_with("Thread complete: The Unpaid Toll")
        }));
        paid.items.push(Item {
            x: paid.px,
            y: paid.py,
            kind: ItemKind::Gold,
            amount: 20,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            blessing: None,
            bonus_known: false,
        });
        let index = paid
            .items
            .iter()
            .position(|item| item.kind == ItemKind::Gold)
            .unwrap();
        assert!(paid.pick_item_at(index));
        assert_eq!(paid.money, 64);
        assert!(last_message(&paid).contains("24 gold"));

        let mut refused = isolated_plot_state(21);
        refused.threads = vec![plot_thread(
            plotlines::UNPAID_TOLL_ID,
            plotlines::STAGE_STARTED,
            0,
            0,
            [2, 5, 7, 0],
        )];
        refused.depth = 5;
        refused.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::TollHouse,
        });
        refused.player_move(1, 0);
        refused.money = 10;
        refused.handle_item_prompt(GameKey::Char(b'p'));
        assert!(matches!(refused.item_prompt, Some(ItemPrompt::TollHouse)));
        assert_eq!(refused.threads[0].stage, plotlines::STAGE_STARTED);
        assert!(refused.monsters.is_empty());
        refused.handle_item_prompt(GameKey::Char(b'r'));
        assert_eq!(refused.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(refused.threads[0].branch, plotlines::TOLL_BRANCH_REFUSED);
        assert_eq!(refused.monsters.len(), 2);
        assert!(refused
            .monsters
            .iter()
            .all(|monster| monster.kind == MonsterKind::Hobgoblin));
    }

    #[test]
    fn empty_seat_proofs_and_one_time_death_save() {
        let mut state = isolated_plot_state(30);
        state.threads = vec![plot_thread(
            plotlines::EMPTY_SEAT_ID,
            0,
            0,
            0,
            [4, 5, 6, 9],
        )];
        state.depth = 4;
        state.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::LaidTable,
        });
        state.player_move(1, 0);
        assert_eq!(state.threads[0].stage, plotlines::STAGE_STARTED);
        assert_eq!(state.threads[0].seat_proofs(), 1);

        state.depth = 5;
        state.plot_sites.push(plotlines::PlotSite {
            x: 10,
            y: 10,
            kind: plotlines::PlotSiteKind::Larder,
        });
        state.handle_monster_death(10, 10, MonsterKind::Ogre, "The Cook");
        assert_eq!(state.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(state.threads[0].seat_proofs(), 2);
        assert!(state.plot_sites.is_empty());

        state.depth = 6;
        state.px = 4;
        state.py = 5;
        state.plot_sites.push(plotlines::PlotSite {
            x: 5,
            y: 5,
            kind: plotlines::PlotSiteKind::Cellar,
        });
        state.player_move(1, 0);
        assert!(matches!(state.item_prompt, Some(ItemPrompt::Cellar)));
        state.handle_item_prompt(GameKey::Char(b'd'));
        assert_eq!(state.threads[0].seat_proofs(), 3);
        assert!(state.threads[0].flags & plotlines::SEAT_PROOF_CELLAR != 0);
        assert!(state.bless_turns > 0);
        assert!(state.plot_sites.is_empty());

        state.depth = 9;
        state.plot_sites.push(plotlines::PlotSite {
            x: 10,
            y: 10,
            kind: plotlines::PlotSiteKind::HeadOfTable,
        });
        state.handle_monster_death(10, 10, MonsterKind::Jiangshi, "The Host");
        assert_eq!(state.threads[0].stage, plotlines::STAGE_COMPLETE);
        assert_eq!(state.threads[0].seat_proofs(), 3);
        assert!(state.plot_sites.is_empty());
        state.hit_points = 3;
        state.apply_damage(10);
        assert_eq!(state.hit_points, 1);
        assert!(state.threads[0].flags & plotlines::SEAT_BOON_SPENT != 0);
        assert!(last_message(&state).contains("Death will wait"));
        state.apply_damage(10);
        assert_eq!(state.hit_points, 0);

        // Taking the bottle grants the proof and wakes the named Steward.
        let mut bottle = isolated_plot_state(31);
        bottle.threads = vec![plot_thread(
            plotlines::EMPTY_SEAT_ID,
            plotlines::STAGE_STARTED,
            0,
            0,
            [4, 5, 6, 9],
        )];
        bottle.depth = 6;
        bottle.plot_sites.push(plotlines::PlotSite {
            x: 6,
            y: 5,
            kind: plotlines::PlotSiteKind::Cellar,
        });
        bottle.player_move(1, 0);
        bottle.handle_item_prompt(GameKey::Char(b't'));
        assert_eq!(bottle.threads[0].stage, plotlines::STAGE_MIDDLE);
        assert_eq!(bottle.threads[0].seat_proofs(), 2);
        assert!(bottle.plot_sites.is_empty());
        let steward = bottle
            .monsters
            .iter()
            .find(|monster| monster.name() == "The Steward")
            .expect("taking the bottle wakes the Steward");
        assert_eq!(steward.kind, MonsterKind::Wraith);
    }

    fn placed_thread_floor(
        seed: u64,
        depth: u32,
        thread: plotlines::ThreadSlot,
    ) -> DungeonState {
        let mut state = DungeonState::new_with_seed(seed);
        state.select_class(CharacterClass::Warrior);
        let (tiles, rooms, _stairs, _kind, lit) = generate_level(state.seed, depth);
        state.depth = depth;
        state.tiles = tiles;
        state.lit = lit;
        state.explored = vec![false; W * H];
        state.monsters.clear();
        state.items.clear();
        state.hidden_items.clear();
        state.chests.clear();
        state.plot_sites.clear();
        state.px = 0;
        state.py = 0;
        state.threads = vec![thread];
        state.place_plot_sites(&rooms);
        state
    }

    #[test]
    fn thread_final_sites_spawn_the_right_opponents_and_adds() {
        let paid = placed_thread_floor(
            40,
            8,
            plot_thread(
                plotlines::UNPAID_TOLL_ID,
                plotlines::STAGE_MIDDLE,
                plotlines::TOLL_BRANCH_PAID,
                0,
                [2, 5, 8, 0],
            ),
        );
        assert_eq!(paid.monsters.len(), 1);
        assert_eq!(paid.monsters[0].name(), "Nib the Tallyman");

        let refused = placed_thread_floor(
            40,
            8,
            plot_thread(
                plotlines::UNPAID_TOLL_ID,
                plotlines::STAGE_MIDDLE,
                plotlines::TOLL_BRANCH_REFUSED,
                0,
                [2, 5, 8, 0],
            ),
        );
        assert_eq!(refused.monsters.len(), 3);
        assert!(refused
            .monsters
            .iter()
            .any(|monster| monster.name() == "Nib the Tallyman"));
        assert_eq!(
            refused
                .monsters
                .iter()
                .filter(|monster| monster.kind == MonsterKind::Hobgoblin)
                .count(),
            2
        );

        let cook = placed_thread_floor(
            40,
            5,
            plot_thread(
                plotlines::EMPTY_SEAT_ID,
                plotlines::STAGE_STARTED,
                0,
                0,
                [4, 5, 6, 9],
            ),
        );
        assert_eq!(cook.monsters.len(), 1);
        assert_eq!(cook.monsters[0].name(), "The Cook");

        let two_proofs = placed_thread_floor(
            40,
            9,
            plot_thread(
                plotlines::EMPTY_SEAT_ID,
                plotlines::STAGE_MIDDLE,
                0,
                plotlines::SEAT_PROOF_LARDER,
                [4, 5, 6, 9],
            ),
        );
        assert_eq!(two_proofs.monsters.len(), 3);
        assert!(two_proofs
            .monsters
            .iter()
            .any(|monster| monster.name() == "The Host"));
        assert_eq!(
            two_proofs
                .monsters
                .iter()
                .filter(|monster| monster.kind == MonsterKind::Skeleton)
                .count(),
            2
        );

        let three_proofs = placed_thread_floor(
            40,
            9,
            plot_thread(
                plotlines::EMPTY_SEAT_ID,
                plotlines::STAGE_MIDDLE,
                0,
                plotlines::SEAT_PROOF_LARDER | plotlines::SEAT_PROOF_CELLAR,
                [4, 5, 6, 9],
            ),
        );
        assert_eq!(three_proofs.monsters.len(), 1);
        assert_eq!(three_proofs.monsters[0].name(), "The Host");
    }

    #[test]
    fn other_threads_run_on_scheduled_generated_floors() {
        let mut tested_toll = false;
        let mut tested_seat = false;
        for seed in 0..300u64 {
            let mut state = DungeonState::new_with_seed(seed);
            let toll = state
                .threads
                .iter()
                .copied()
                .find(|thread| thread.id == plotlines::UNPAID_TOLL_ID);
            let seat = state
                .threads
                .iter()
                .copied()
                .find(|thread| thread.id == plotlines::EMPTY_SEAT_ID);
            if toll.is_none() && seat.is_none() {
                continue;
            }
            let max_depth = toll
                .map(|thread| thread.sites[2] as u32)
                .into_iter()
                .chain(seat.map(|thread| thread.sites[3] as u32))
                .max()
                .unwrap();
            for depth in 1..=max_depth {
                assert_eq!(state.depth, depth);
                if let Some(thread) = toll {
                    if depth == thread.sites[0] as u32 {
                        let site = *state
                            .plot_sites
                            .iter()
                            .find(|site| site.kind == plotlines::PlotSiteKind::WreckedWagon)
                            .expect("wagon should be placed on its floor");
                        state.px = site.x;
                        state.py = site.y;
                        state.trigger_plot_site();
                        let current = state
                            .threads
                            .iter()
                            .find(|slot| slot.id == plotlines::UNPAID_TOLL_ID)
                            .unwrap();
                        assert_eq!(current.stage, plotlines::STAGE_STARTED);
                    }
                    if depth == thread.sites[1] as u32 {
                        let site = *state
                            .plot_sites
                            .iter()
                            .find(|site| site.kind == plotlines::PlotSiteKind::TollHouse)
                            .expect("toll house should be placed on its floor");
                        state.px = site.x;
                        state.py = site.y;
                        state.trigger_plot_site();
                        assert!(state.resolve_toll_house(b'r'));
                        state.item_prompt = None;
                    }
                    if depth == thread.sites[2] as u32 {
                        assert!(state
                            .plot_sites
                            .iter()
                            .any(|site| site.kind == plotlines::PlotSiteKind::CountingHouse));
                        assert!(state
                            .monsters
                            .iter()
                            .any(|monster| monster.is_alive()
                                && monster.name() == "Nib the Tallyman"));
                    }
                }
                if let Some(thread) = seat {
                    if depth == thread.sites[0] as u32 {
                        let site = *state
                            .plot_sites
                            .iter()
                            .find(|site| site.kind == plotlines::PlotSiteKind::LaidTable)
                            .expect("table should be placed on its floor");
                        state.px = site.x;
                        state.py = site.y;
                        state.trigger_plot_site();
                    }
                    if depth == thread.sites[1] as u32 {
                        assert!(state
                            .plot_sites
                            .iter()
                            .any(|site| site.kind == plotlines::PlotSiteKind::Larder));
                        let (cx, cy) = state
                            .monsters
                            .iter()
                            .find(|monster| monster.is_alive() && monster.name() == "The Cook")
                            .map(|monster| (monster.x, monster.y))
                            .expect("the Cook should guard the larder");
                        state.handle_monster_death(cx, cy, MonsterKind::Ogre, "The Cook");
                        let current = state
                            .threads
                            .iter()
                            .find(|slot| slot.id == plotlines::EMPTY_SEAT_ID)
                            .unwrap();
                        assert_eq!(current.stage, plotlines::STAGE_MIDDLE);
                        assert!(current.flags & plotlines::SEAT_PROOF_LARDER != 0);
                    }
                    if depth == thread.sites[2] as u32 {
                        let site = *state
                            .plot_sites
                            .iter()
                            .find(|site| site.kind == plotlines::PlotSiteKind::Cellar)
                            .expect("cellar should be placed on its floor");
                        state.px = site.x;
                        state.py = site.y;
                        state.trigger_plot_site();
                        assert!(state.resolve_cellar(b'd'));
                        state.item_prompt = None;
                        let current = state
                            .threads
                            .iter()
                            .find(|slot| slot.id == plotlines::EMPTY_SEAT_ID)
                            .unwrap();
                        assert_eq!(current.seat_proofs(), 3);
                    }
                    if depth == thread.sites[3] as u32 {
                        assert!(state
                            .plot_sites
                            .iter()
                            .any(|site| site.kind == plotlines::PlotSiteKind::HeadOfTable));
                        assert!(state
                            .monsters
                            .iter()
                            .any(|monster| monster.is_alive() && monster.name() == "The Host"));
                    }
                }
                if depth < max_depth {
                    state.descend();
                }
            }
            tested_toll |= toll.is_some();
            tested_seat |= seat.is_some();
            if tested_toll && tested_seat {
                break;
            }
        }
        assert!(tested_toll, "no generated run included The Unpaid Toll");
        assert!(tested_seat, "no generated run included The Empty Seat");
    }

    #[test]
    fn last_survey_sites_appear_on_the_scheduled_generated_floors() {
        let mut tested = 0;
        for seed in 0..200u64 {
            let mut state = DungeonState::new_with_seed(seed);
            let Some(thread) = state
                .threads
                .iter()
                .copied()
                .find(|thread| thread.id == plotlines::LAST_SURVEY_ID)
            else {
                continue;
            };
            assert!(thread.is_valid());
            for depth in 1..=thread.sites[2] as u32 {
                assert_eq!(state.depth, depth);
                if depth == thread.sites[0] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::SurveyCamp)
                        .expect("camp should be placed by its scheduled floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                    assert_eq!(
                        state
                            .threads
                            .iter()
                            .find(|thread| thread.id == plotlines::LAST_SURVEY_ID)
                            .unwrap()
                            .stage,
                        plotlines::STAGE_STARTED
                    );
                }
                if depth == thread.sites[1] as u32 {
                    let site = *state
                        .plot_sites
                        .iter()
                        .find(|site| site.kind == plotlines::PlotSiteKind::SurveyCairn)
                        .expect("cairn should be placed by its scheduled floor");
                    state.px = site.x;
                    state.py = site.y;
                    state.trigger_plot_site();
                    assert!(state.resolve_survey_cairn(b'b'));
                    state.item_prompt = None;
                }
                if depth == thread.sites[2] as u32 {
                    assert!(state
                        .plot_sites
                        .iter()
                        .any(|site| site.kind == plotlines::PlotSiteKind::BlankSpot));
                    assert!(state
                        .monsters
                        .iter()
                        .any(|monster| monster.is_alive() && monster.name() == "The Unmapped"));
                } else {
                    state.descend();
                }
            }
            tested += 1;
            if tested == 3 {
                break;
            }
        }
        assert_eq!(tested, 3);
    }

    #[test]
    fn thread_schedules_use_normal_run_floors() {
        for seed in 0..200u64 {
            let threads = plotlines::initial_threads(seed, |depth| {
                level_kind_at_depth(seed, depth) == LevelKind::Normal
            });
            assert_eq!(threads.len(), 2);
            for thread in threads {
                for depth in thread.sites.iter().copied().filter(|&depth| depth != 0) {
                    assert_eq!(
                        level_kind_at_depth(seed, depth as u32),
                        LevelKind::Normal,
                        "seed {seed} thread {} depth {depth}",
                        thread.id
                    );
                }
            }
        }
    }

}
