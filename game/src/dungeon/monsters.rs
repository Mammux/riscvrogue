//! Monster kinds, their stats and abilities, and the named monsters.

use super::*;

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
    #[allow(dead_code)]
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

    pub(crate) fn faction(self) -> Faction {
        match self {
            MonsterKind::Rat
            | MonsterKind::Bat
            | MonsterKind::Snake
            | MonsterKind::Wolf
            | MonsterKind::GiantSpider
            | MonsterKind::Griffin
            | MonsterKind::Manticore
            | MonsterKind::Taniwha
            | MonsterKind::Bunyip => Faction::Beast,
            MonsterKind::Goblin
            | MonsterKind::Orc
            | MonsterKind::Ogre
            | MonsterKind::Troll
            | MonsterKind::Hobgoblin
            | MonsterKind::Bugbear
            | MonsterKind::GoblinArcher
            | MonsterKind::OrcArcher
            | MonsterKind::FrostTroll => Faction::Goblinoid,
            MonsterKind::Wraith
            | MonsterKind::Skeleton
            | MonsterKind::Lich
            | MonsterKind::Jiangshi
            | MonsterKind::Dullahan
            | MonsterKind::Banshee
            | MonsterKind::Draugr
            | MonsterKind::Rusalka => Faction::Undead,
            MonsterKind::FireImp
            | MonsterKind::Kitsune
            | MonsterKind::Sphinx
            | MonsterKind::Rakshasa
            | MonsterKind::Oni
            | MonsterKind::Ifrit
            | MonsterKind::Wendigo
            | MonsterKind::FeatheredSerpent => Faction::Outsider,
            _ => Faction::Mortal,
        }
    }

    pub(crate) fn special_ability(self) -> Option<MonsterSpell> {
        match self {
            MonsterKind::FireImp | MonsterKind::Kitsune => Some(MonsterSpell::FireBolt),
            MonsterKind::Ifrit | MonsterKind::DragonWhelp => Some(MonsterSpell::FireBreath),
            MonsterKind::Lich => Some(MonsterSpell::NecroticBolt),
            MonsterKind::Zealot => Some(MonsterSpell::HolyBolt),
            MonsterKind::Sphinx => Some(MonsterSpell::Riddle),
            MonsterKind::Banshee => Some(MonsterSpell::Wail),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Faction {
    Player,
    Beast,
    Goblinoid,
    Undead,
    Outsider,
    Mortal,
}

impl Faction {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Beast => "beast",
            Self::Goblinoid => "goblinoid",
            Self::Undead => "undead",
            Self::Outsider => "outsider",
            Self::Mortal => "mortal",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MonsterSpell {
    FireBolt,
    FireBreath,
    NecroticBolt,
    HolyBolt,
    Riddle,
    Wail,
}

impl MonsterSpell {
    pub(crate) fn id(self) -> u8 {
        match self {
            Self::FireBolt => 0,
            Self::FireBreath => 1,
            Self::NecroticBolt => 2,
            Self::HolyBolt => 3,
            Self::Riddle => 4,
            Self::Wail => 5,
        }
    }

    pub(crate) fn from_id(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::FireBolt),
            1 => Some(Self::FireBreath),
            2 => Some(Self::NecroticBolt),
            3 => Some(Self::HolyBolt),
            4 => Some(Self::Riddle),
            5 => Some(Self::Wail),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::FireBolt => "fire bolt",
            Self::FireBreath => "fire breath",
            Self::NecroticBolt => "necrotic bolt",
            Self::HolyBolt => "holy bolt",
            Self::Riddle => "confounding riddle",
            Self::Wail => "wailing cry",
        }
    }

    pub(crate) fn range(self) -> i32 {
        match self {
            Self::FireBolt | Self::HolyBolt | Self::Wail => 5,
            Self::FireBreath | Self::NecroticBolt | Self::Riddle => 6,
        }
    }

    pub(crate) fn cooldown(self) -> u8 {
        match self {
            Self::FireBolt => 2,
            Self::FireBreath | Self::NecroticBolt | Self::HolyBolt => 3,
            Self::Riddle | Self::Wail => 4,
        }
    }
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

pub(super) fn named_def(id: u8) -> Option<&'static NamedMonsterDef> {
    if id == 0 {
        return None;
    }
    NAMED_MONSTERS.get(id as usize - 1)
}

pub(crate) const AWARENESS_UNAWARE: u8 = 0;
pub(crate) const AWARENESS_SUSPICIOUS: u8 = 1;
pub(crate) const AWARENESS_AWARE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Monster {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) hp: i32,
    pub(crate) max_hp: i32,
    pub(crate) attack: i32,
    pub(crate) energy: u16,
    pub(crate) ability_cooldown: u8,
    pub(crate) intent: u8,
    pub(crate) windup: u8,
    pub(crate) name_id: u8,
    pub(crate) legend_id: u16,
    pub(crate) sleep_turns: u8,
    pub(crate) curse_turns: u8,
    pub(crate) friendly: bool,
    pub(crate) awareness: u8,
    pub(crate) last_noise: Option<(u8, u8)>,
    pub(crate) kind: MonsterKind,
}

impl Monster {
    pub(super) fn new(kind: MonsterKind, x: usize, y: usize, depth: u32) -> Self {
        let def = kind.def();
        let bonus = (depth.saturating_sub(1)) as i32;
        let hp = def.hp + bonus * 2;
        Self {
            x,
            y,
            hp,
            max_hp: hp,
            attack: def.attack + bonus / 2,
            energy: 0, ability_cooldown: 0, intent: 0, windup: 0,
            name_id: 0,
            legend_id: 0,
            sleep_turns: 0,
            curse_turns: 0,
            friendly: false,
            awareness: AWARENESS_AWARE,
            last_noise: None,
            kind,
        }
    }

    pub(super) fn new_legend(id: u16, x: usize, y: usize, depth: u32) -> Option<Self> {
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

    pub(crate) fn faction(&self) -> Faction {
        if self.friendly {
            Faction::Player
        } else {
            self.kind.faction()
        }
    }
}
