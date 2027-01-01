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

mod awareness;
mod boons;
mod classes;
mod combat;
mod corpses;
mod history;
mod inventory;
mod items;
mod jars;
mod legacy;
mod levels;
mod lore;
mod monster_turn;
mod monsters;
mod options;
mod prayer;
mod render;
mod sanity;
mod spawn;
mod spells;
mod talents;
mod text;
mod town;
mod threads;
mod travel;
mod vision;
#[cfg(test)]
mod tests;

pub(crate) use self::boons::*;
pub(crate) use self::classes::*;
pub(crate) use self::combat::*;
pub(crate) use self::corpses::*;
pub(crate) use self::history::*;
pub(crate) use self::items::*;
pub(crate) use self::jars::*;
use self::levels::*;
pub(crate) use self::monsters::*;
pub(crate) use self::options::*;
pub use self::prayer::God;
use self::prayer::*;
use self::spawn::*;
pub(crate) use self::talents::*;
use self::text::*;
use self::vision::*;

pub(crate) const W: usize = 60;
pub(crate) const H: usize = 30;

const MAX_SATIETY: i32 = 600;
const HUNGER_PER_TURN: i32 = 1;
const HUNGER_WELL_FED_ABOVE: i32 = 400;
const HUNGER_HUNGRY_AT: i32 = 250;
const HUNGER_VERY_HUNGRY_AT: i32 = 100;
const MYTH_FOOD_SATIETY: i32 = 250;
const MESSAGE_LINES: usize = 3;
const MESSAGE_WIDTH: usize = 78;

#[derive(Clone, Debug)]
struct DisplayLine {
    text: alloc::string::String,
    current_turn: bool,
}
const MONSTER_PAGE_SIZE: usize = 18;
const MESSAGE_HISTORY: usize = 64;

const SEARCH_RADIUS: i32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HungerStage {
    WellFed,
    Normal,
    Hungry,
    VeryHungry,
    Starving,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ItemPrompt {
    Equip,
    Unequip,
    Drop,
    Apply,
    Quaff,
    ReadScroll,
    IdentifyTarget,
    CastSpell,
    /// Choosing a direction for the spell with this key.
    SpellTarget(u8),
    Eat,
    Examine,
    Pickup,
    Monster,
    SurveyCairn,
    TollHouse,
    Cellar,
    ShopMenu,
    ShopSell,
    Train,
    Brew,
    PutJar,
    PutJarItem(u8),
    GetJar,
    GetJarItem(u8),
    Butcher,
    Cook,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum Skill {
    Melee = 0,
    Ranged = 1,
    Armor = 2,
    Arcana = 3,
}

impl Skill {
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn label(self) -> &'static str {
        SKILL_NAMES[self.index()].0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum Alignment {
    Chaotic = 0,
    Neutral = 1,
    Lawful = 2,
}

impl Alignment {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Chaotic),
            1 => Some(Self::Neutral),
            2 => Some(Self::Lawful),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Chaotic => "Chaotic",
            Self::Neutral => "Neutral",
            Self::Lawful => "Lawful",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum ShopKind {
    Merchant = 0,
    Alchemist = 1,
    Armorer = 2,
}

impl ShopKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Merchant),
            1 => Some(Self::Alchemist),
            2 => Some(Self::Armorer),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Merchant => "traveling merchant",
            Self::Alchemist => "hooded alchemist",
            Self::Armorer => "dwarven armorer",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shop {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) kind: ShopKind,
    pub(crate) stock: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeathRecap {
    pub(crate) class_title: alloc::string::String,
    pub(crate) level: u32,
    pub(crate) depth: u32,
    pub(crate) turn: u64,
    pub(crate) gold: u32,
    pub(crate) xp: i32,
    pub(crate) score: u32,
    pub(crate) killer: alloc::string::String,
    pub(crate) alignment: Alignment,
    pub(crate) piety: i32,
    pub(crate) conducts_intact: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BonesRecord {
    pub(crate) depth: u32,
    pub(crate) class: CharacterClass,
    pub(crate) level: u32,
    pub(crate) gold: u32,
    pub(crate) score: u32,
    pub(crate) killer: alloc::string::String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScoreEntry {
    pub(crate) score: u32,
    pub(crate) depth: u32,
    pub(crate) level: u32,
    pub(crate) class: CharacterClass,
    pub(crate) killer: alloc::string::String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BoonDraft {
    pub(crate) offered: Vec<u8>,
}

pub(crate) const NOTE_MAX: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Note {
    pub(crate) x: u8,
    pub(crate) y: u8,
    pub(crate) text: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LevelSnapshot {
    pub(crate) seed: u64,
    pub(crate) turn: u64,
    pub(crate) tiles: Vec<u8>,
    pub(crate) explored: Vec<bool>,
    pub(crate) lit: Vec<bool>,
    pub(crate) monsters: Vec<Monster>,
    pub(crate) items: Vec<Item>,
    pub(crate) hidden_items: Vec<Item>,
    pub(crate) chests: Vec<Chest>,
    pub(crate) shops: Vec<Shop>,
    pub(crate) plot_sites: Vec<plotlines::PlotSite>,
    pub(crate) notes: Vec<Note>,
    pub(crate) corpses: Vec<Corpse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TravelChoice {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) label: Vec<u8>,
}

pub(crate) const DEATH_CAUSE_UNKNOWN: u8 = 0;
pub(crate) const DEATH_CAUSE_TRAP: u8 = 1;
pub(crate) const DEATH_CAUSE_MONSTER_MELEE: u8 = 2;
pub(crate) const DEATH_CAUSE_MONSTER_SPELL: u8 = 3;
pub(crate) const DEATH_CAUSE_STARVATION: u8 = 4;
pub(crate) const DEATH_CAUSE_POISON: u8 = 5;
pub(crate) const DEATH_CAUSE_DISEASE: u8 = 6;
pub(crate) const DEATH_CAUSE_MAGIC: u8 = 7;
pub(crate) const DEATH_CAUSE_OTHER: u8 = 8;

pub(crate) fn death_cause_code(text: &str) -> u8 {
    let lower = text.to_ascii_lowercase();
    if lower.contains("starve") {
        DEATH_CAUSE_STARVATION
    } else if lower.contains("poison") {
        DEATH_CAUSE_POISON
    } else if lower.contains("disease") || lower.contains("plague") {
        DEATH_CAUSE_DISEASE
    } else if lower.contains("trap")
        || lower.contains("spike")
        || lower.contains("pit")
        || lower.contains("needle")
        || lower.contains("vent")
    {
        DEATH_CAUSE_TRAP
    } else if lower.contains("bolt")
        || lower.contains("breath")
        || lower.contains("riddle")
        || lower.contains("wail")
        || lower.contains("spell")
        || lower.contains("magic")
    {
        DEATH_CAUSE_MONSTER_SPELL
    } else if lower.contains("attack")
        || lower.contains("hits you")
        || lower.contains("bites")
        || lower.contains("claws")
        || lower.contains("slashes")
        || lower.contains("strikes")
        || lower.contains("shoots")
        || lower.contains("drains")
        || lower.contains("burns")
        || lower.contains("gores")
    {
        DEATH_CAUSE_MONSTER_MELEE
    } else if lower.is_empty() {
        DEATH_CAUSE_UNKNOWN
    } else {
        DEATH_CAUSE_OTHER
    }
}

pub(crate) fn death_cause_label(code: u8) -> &'static str {
    match code {
        DEATH_CAUSE_TRAP => "trap",
        DEATH_CAUSE_MONSTER_MELEE => "monster melee",
        DEATH_CAUSE_MONSTER_SPELL => "monster spell",
        DEATH_CAUSE_STARVATION => "starvation",
        DEATH_CAUSE_POISON => "poison",
        DEATH_CAUSE_DISEASE => "disease",
        DEATH_CAUSE_MAGIC => "magic",
        DEATH_CAUSE_OTHER => "other",
        _ => "the dungeon",
    }
}

const BLESSING_STANDING_INTERVAL: u64 = 10;
const SKILL_MAX_RANK: u8 = 5;
const SKILL_NAMES: [(&str, &str); 4] = [
    ("Melee", "m"),
    ("Ranged", "r"),
    ("Armor", "a"),
    ("Arcana", "s"),
];
const CONDUCT_VEGETARIAN: u8 = 1;
const CONDUCT_ILLITERATE: u8 = 2;
const CONDUCT_PACIFIST: u8 = 4;
const CONDUCT_ATHEIST: u8 = 8;
const CONDUCT_POVERTY: u8 = 16;
const CONDUCT_NAMES: [(&str, u8); 5] = [
    ("vegetarian", CONDUCT_VEGETARIAN),
    ("illiterate", CONDUCT_ILLITERATE),
    ("pacifist", CONDUCT_PACIFIST),
    ("atheist", CONDUCT_ATHEIST),
    ("poverty", CONDUCT_POVERTY),
];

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
    pub(crate) deepest_depth: u32,
    pub(crate) levels: Vec<Option<LevelSnapshot>>,
    pub(crate) speed: u8,
    pub(crate) unique_mask: u32,
    pub(crate) mythic_mask: Vec<u64>,
    pub(crate) named_mask: u16,
    pub(crate) class: CharacterClass,
    pub(crate) class_path: Option<ClassPath>,
    pub(crate) god: God,
    pub(crate) god_standing: i32,
    pub(crate) alignment: Alignment,
    pub(crate) piety: i32,
    pub(crate) boon_ranks: [u8; BOON_COUNT],
    pub(crate) boon_save_depth: u32,
    pub(crate) boon_choice: Option<BoonDraft>,
    pub(crate) conducts_broken: u8,
    pub(crate) skills: [u8; 4],
    pub(crate) skill_points: u16,
    pub(crate) talent_points: u16,
    pub(crate) talent_ranks: [u8; TALENT_COUNT],
    pub(crate) prepared_actives: Vec<u8>,
    pub(crate) talent_cooldowns: [u8; TALENT_COUNT],
    pub(crate) pray_cooldown: u16,
    pub(crate) level: u32,
    pub(crate) choosing_class: bool,
    pub(crate) choosing_path: bool,
    pub(crate) turn: u64,
    pub(crate) rng: GameRng,
    pub(crate) items: Vec<Item>,
    pub(crate) hidden_items: Vec<Item>,
    pub(crate) chests: Vec<Chest>,
    pub(crate) shops: Vec<Shop>,
    pub(crate) corpses: Vec<Corpse>,
    pub(crate) world_turn: u64,
    pub(crate) tinderbox: bool,
    pub(crate) butcher_choices: Option<Vec<usize>>,
    pub(crate) shop_at: Option<usize>,
    pub(crate) threads: Vec<plotlines::ThreadSlot>,
    pub(crate) plot_sites: Vec<plotlines::PlotSite>,
    pub(crate) inventory: Vec<Gear>,
    pub(crate) potion_stacks: Vec<PotionStack>,
    pub(crate) scroll_stacks: Vec<ScrollStack>,
    pub(crate) scrolls_identified: u8,
    pub(crate) scroll_labels: [u8; 6],
    pub(crate) food_stacks: Vec<FoodStack>,
    pub(crate) jars: Vec<Jar>,
    pub(crate) satiety: i32,
    pub(crate) poisoned_turns: u8,
    pub(crate) diseased: bool,
    pub(crate) confused_turns: u8,
    pub(crate) blinded_turns: u8,
    pub(crate) stunned_turns: u8,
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
    pub(crate) spell_help_open: bool,
    pub(crate) encountered_kinds: u64,
    pub(crate) encountered_names: u16,
    pub(crate) encountered_legends: Vec<u16>,
    pub(crate) monster_page: usize,
    pub(crate) pickup_edit: Option<Vec<u8>>,
    pub(crate) money_drop_input: Option<Vec<u8>>,
    pub(crate) debug_log: Vec<Vec<u8>>,
    pub(crate) message_serial: u64,
    pub(crate) action_serial: u64,
    pub(crate) messages: Vec<Vec<u8>>,
    pub(crate) message_shown: usize,
    pub(crate) message_line_offset: usize,
    /// Page back through messages from before the current action; 0 is live.
    pub(crate) message_history_page: usize,
    /// Quantity prefix typed into a quantity-aware item prompt; 0 means one.
    pub(crate) item_prompt_count: u32,
    pub(crate) command_buf: Vec<u8>,
    pub(crate) confirm_quit: bool,
    pub(crate) save_quit_prompt: bool,
    pub(crate) startup_save_checked: bool,
    pub(crate) startup_reload_prompt: Option<Vec<u8>>,
    pub(crate) look_cursor: Option<(usize, usize)>,
    pub(crate) fire_mode: bool,
    pub(crate) autorunning: bool,
    pub(crate) death_recap: Option<DeathRecap>,
    pub(crate) scoreboard: Vec<ScoreEntry>,
    pub(crate) pending_bones: Option<BonesRecord>,
    pub(crate) bones_checked: bool,
    pub(crate) recap_log: Vec<Vec<u8>>,
    pub(crate) notes: Vec<Note>,
    pub(crate) note_edit: Option<(usize, usize, Vec<u8>)>,
    pub(crate) travel_choices: Option<Vec<TravelChoice>>,
    pub(crate) house_door_slam_shown: bool,
    pub(crate) talent_screen: bool,
    pub(crate) talent_cursor: usize,
    pub(crate) reputation: [i16; WORLD_FACTION_COUNT],
    pub(crate) deeds: Vec<Deed>,
    pub(crate) world_history_open: bool,
    pub(crate) world_history_page: usize,
    pub(crate) stash: Vec<Item>,
    pub(crate) recall_depth: u32,
    pub(crate) stash_open: bool,
    pub(crate) stash_page: usize,
    pub(crate) sanity: i32,
    pub(crate) madness_turns: u8,
    pub(crate) horror_seen: Vec<u64>,
    pub(crate) perk_ranks: [u8; PERK_COUNT],
    pub(crate) active_perks: u8,
    pub(crate) second_wind_used: bool,
    pub(crate) challenge_seed: u64,
    pub(crate) seed_input: Option<Vec<u8>>,
    pub(crate) perk_screen: bool,
    /// Whether the current equip prompt opened the inventory itself.
    pub(crate) equip_opened_inventory: bool,
}

impl DungeonState {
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
        occupied.extend(chests.iter().map(|chest| (chest.x, chest.y)));
        spawn_traps(&mut tiles, &rooms, 1, &mut extras_rng, &occupied);
        let shops = spawn_shops(&mut tiles, &rooms, 1, &mut extras_rng, &occupied);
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
            deepest_depth: 1,
            levels: Vec::new(),
            speed: 10,
            class: CharacterClass::Warrior,
            class_path: None,
            god,
            god_standing: GOD_STANDING_START,
            alignment: Alignment::Neutral,
            piety: 25,
            boon_ranks: [0; BOON_COUNT],
            boon_save_depth: 0,
            boon_choice: None,
            conducts_broken: 0,
            skills: [0; 4],
            skill_points: 0,
            talent_points: 0,
            talent_ranks: [0; TALENT_COUNT],
            prepared_actives: Vec::new(),
            talent_cooldowns: [0; TALENT_COUNT],
            pray_cooldown: 0,
            level: 1,
            choosing_class: true,
            choosing_path: false,
            turn: 0,
            rng,
            items,
            hidden_items,
            chests,
            shops,
            corpses: Vec::new(),
            world_turn: 0,
            tinderbox: true,
            butcher_choices: None,
            shop_at: None,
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
            jars: Vec::new(),
            satiety: MAX_SATIETY,
            poisoned_turns: 0,
            diseased: false,
            confused_turns: 0,
            blinded_turns: 0,
            stunned_turns: 0,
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
            spell_help_open: false,
            encountered_kinds: 0,
            encountered_names: 0,
            encountered_legends: Vec::new(),
            monster_page: 0,
            pickup_edit: None,
            money_drop_input: None,
            debug_log: Vec::new(),
            message_serial: 0,
            action_serial: 0,
            messages: vec![b"Welcome to the dungeon.".to_vec()],
            message_shown: 0,
            message_line_offset: 0,
            message_history_page: 0,
            item_prompt_count: 0,
            command_buf: Vec::new(),
            confirm_quit: false,
            save_quit_prompt: false,
            startup_save_checked: false,
            startup_reload_prompt: None,
            look_cursor: None,
            fire_mode: false,
            autorunning: false,
            death_recap: None,
            scoreboard: Vec::new(),
            pending_bones: None,
            bones_checked: false,
            recap_log: Vec::new(),
            notes: Vec::new(),
            note_edit: None,
            travel_choices: None,
            house_door_slam_shown: false,
            talent_screen: false,
            talent_cursor: 0,
            reputation: [0; WORLD_FACTION_COUNT],
            deeds: Vec::new(),
            world_history_open: false,
            world_history_page: 0,
            stash: Vec::new(),
            recall_depth: 0,
            stash_open: false,
            stash_page: 0,
            sanity: 100,
            madness_turns: 0,
            horror_seen: vec![0u64; (MYTH_ITEMS.len() + 63) / 64],
            perk_ranks: [0; PERK_COUNT],
            active_perks: 0,
            second_wind_used: false,
            challenge_seed: 0,
            seed_input: None,
            perk_screen: false,
            equip_opened_inventory: false,
        };
        state.place_plot_sites(&rooms);
        state
    }

    pub(crate) fn stairs_pos(&self) -> Option<(usize, usize)> {
        self.tiles.iter().position(|&t| t == TILE_STAIRS).map(|i| (i % W, i / W))
    }

    pub(crate) fn up_stairs_pos(&self) -> Option<(usize, usize)> {
        self.tiles
            .iter()
            .position(|&t| t == TILE_STAIRS_UP)
            .map(|i| (i % W, i / W))
    }

    fn take_companions(&mut self) -> Vec<Monster> {
        let mut companions = Vec::new();
        let mut remaining = Vec::with_capacity(self.monsters.len());
        for monster in self.monsters.drain(..) {
            if monster.is_alive() && monster.friendly {
                companions.push(monster);
            } else {
                remaining.push(monster);
            }
        }
        self.monsters = remaining;
        companions
    }

    fn find_free_spot_near_player(&self) -> Option<(usize, usize)> {
        for radius in 1i32..=4 {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dy.abs()) != radius {
                        continue;
                    }
                    let nx = self.px as i32 + dx;
                    let ny = self.py as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                        continue;
                    }
                    let ux = nx as usize;
                    let uy = ny as usize;
                    if self.find_monster_at(ux, uy).is_none() && self.is_walkable(nx, ny) {
                        return Some((ux, uy));
                    }
                }
            }
        }
        None
    }

    fn place_companions(&mut self, companions: Vec<Monster>) {
        for mut companion in companions {
            if let Some((x, y)) = self.find_free_spot_near_player() {
                companion.x = x;
                companion.y = y;
            } else {
                companion.x = self.px;
                companion.y = self.py;
            }
            companion.energy = 0;
            companion.sleep_turns = 0;
            self.monsters.push(companion);
        }
    }

    fn try_recruit_companion(&mut self) -> bool {
        let mut target: Option<(usize, i32)> = None;
        for (index, monster) in self.monsters.iter().enumerate() {
            if !monster.is_alive() || monster.friendly {
                continue;
            }
            let distance = (monster.x as i32 - self.px as i32)
                .abs()
                .max((monster.y as i32 - self.py as i32).abs());
            if distance <= 1 && target.map(|(_, best)| distance < best).unwrap_or(true) {
                target = Some((index, distance));
            }
        }
        let Some((index, _)) = target else {
            self.set_message("There is no adjacent monster to recruit.");
            return false;
        };
        let kind = self.monsters[index].kind;
        let name = self.monsters[index].name();
        let mut chance = 20 + self.charisma.max(0) * 3 + self.level as i32 * 2;
        chance += match kind.faction() {
            Faction::Beast => 20,
            Faction::Goblinoid | Faction::Mortal => 0,
            Faction::Undead => {
                if self.class_path == Some(ClassPath::Necromancer) {
                    30
                } else {
                    -25
                }
            }
            Faction::Outsider => -30,
            Faction::Player => 0,
        };
        let chance = chance.clamp(5, 90) as u32;
        if self.rng.next_u32() % 100 < chance {
            self.monsters[index].friendly = true;
            self.monsters[index].sleep_turns = 0;
            self.monsters[index].energy = 0;
            self.set_message(&alloc::format!(
                "The {} joins your cause! ({} chance)",
                name, chance
            ));
            self.record_debug(alloc::format!(
                "Recruited {} ({} faction) with {}% chance.",
                name,
                kind.faction().label(),
                chance
            ));
            true
        } else {
            self.set_message(&alloc::format!(
                "The {} refuses your offer. ({} chance)",
                name, chance
            ));
            self.record_debug(alloc::format!(
                "Failed to recruit {} ({}% chance).",
                name,
                chance
            ));
            false
        }
    }

    fn companion_report(&self) -> Vec<alloc::string::String> {
        let mut lines = Vec::new();
        for monster in &self.monsters {
            if monster.is_alive() && monster.friendly {
                lines.push(alloc::format!(
                    "{}: HP {}/{} ({}).",
                    monster.name(),
                    monster.hp.max(0),
                    monster.max_hp,
                    monster.kind.faction().label()
                ));
            }
        }
        if lines.is_empty() {
            lines.push(alloc::string::String::from("You have no companions."));
        }
        lines
    }

    fn shift_alignment(&mut self, toward_lawful: bool) {
        self.alignment = match (self.alignment, toward_lawful) {
            (Alignment::Lawful, _) => Alignment::Lawful,
            (Alignment::Chaotic, _) => Alignment::Chaotic,
            (Alignment::Neutral, true) => Alignment::Lawful,
            (Alignment::Neutral, false) => Alignment::Chaotic,
        };
    }

    fn break_conduct(&mut self, bit: u8) {
        if self.conducts_broken & bit != 0 {
            return;
        }
        self.conducts_broken |= bit;
        if let Some((name, _)) = CONDUCT_NAMES.iter().find(|(_, value)| *value == bit) {
            self.record_debug(alloc::format!("Conduct broken: {}.", name));
        }
    }

    fn conduct_lines(&self) -> Vec<alloc::string::String> {
        let mut lines = Vec::new();
        for (name, bit) in CONDUCT_NAMES {
            let status = if self.conducts_broken & bit == 0 {
                "intact"
            } else {
                "broken"
            };
            lines.push(alloc::format!("Conduct: {} - {}.", name, status));
        }
        lines.push(alloc::format!(
            "Alignment: {}  Piety: {}/100.",
            self.alignment.label(),
            self.piety.clamp(0, 100)
        ));
        lines.push(alloc::format!(
            "Patron: {}  Standing: {}. Relations: {}.",
            self.god.label(),
            self.god_standing,
            self.god.relation_summary()
        ));
        lines
    }

    fn tick_blessing_standing(&mut self) {
        if self.turn == 0 || self.turn % BLESSING_STANDING_INTERVAL != 0 {
            return;
        }
        let mut delta = 0i32;
        for gear in self.equipment.iter().flatten() {
            match gear.blessing {
                Blessing::Blessed(god) if god == self.god => delta += 1,
                Blessing::Blessed(god)
                    if matches!(
                        self.god.relation_to(god),
                        GodRelation::Friend | GodRelation::Family
                    ) =>
                {
                    delta += 1;
                }
                Blessing::Blessed(god)
                    if self.god.relation_to(god) == GodRelation::Enemy =>
                {
                    delta -= 1;
                }
                Blessing::Cursed(god) if god == self.god => delta -= 1,
                _ => {}
            }
        }
        if delta == 0 {
            return;
        }
        let before = self.god_standing;
        self.god_standing = (self.god_standing + delta).clamp(-100, 100);
        if self.god_standing != before {
            self.record_debug(alloc::format!(
                "{} {} by equipped gear; standing {} -> {}.",
                self.god.label(),
                if delta > 0 { "is pleased" } else { "is displeased" },
                before,
                self.god_standing
            ));
        }
    }

    fn skill_rank(&self, skill: Skill) -> i32 {
        self.skills[skill.index()] as i32
    }

    fn train_skill(&mut self, skill: Skill) -> bool {
        if self.skill_points == 0 {
            self.set_message("You have no skill points to spend.");
            return false;
        }
        let index = skill.index();
        if self.skills[index] >= SKILL_MAX_RANK {
            self.set_message(&alloc::format!("{} is already mastered.", skill.label()));
            return false;
        }
        self.skills[index] += 1;
        self.skill_points -= 1;
        self.set_message(&alloc::format!(
            "Your {} skill rises to rank {}.",
            skill.label(),
            self.skills[index]
        ));
        self.record_debug(alloc::format!(
            "Trained {} to rank {} ({} skill points left).",
            skill.label(),
            self.skills[index],
            self.skill_points
        ));
        true
    }

    fn skill_lines(&self) -> Vec<alloc::string::String> {
        let mut lines = Vec::new();
        for (index, (name, key)) in SKILL_NAMES.iter().enumerate() {
            lines.push(alloc::format!(
                "{} [{}]: rank {}/{}{}",
                name,
                key,
                self.skills[index],
                SKILL_MAX_RANK,
                if self.skills[index] >= SKILL_MAX_RANK {
                    " (mastered)"
                } else {
                    ""
                }
            ));
        }
        lines.push(alloc::format!(
            "Unspent skill points: {}.",
            self.skill_points
        ));
        lines
    }

    fn trigger_trap_at(&mut self, x: usize, y: usize) -> bool {
        let index = y * W + x;
        let Some((kind, _)) = trap_from_tile(self.tiles[index]) else {
            return false;
        };
        self.tiles[index] = TILE_ROOM;
        self.record_debug(alloc::format!(
            "Player triggered a {} at ({}, {}).",
            kind.name(),
            x,
            y
        ));
        match kind {
            TrapKind::Spike => {
                let damage = 3 + self.depth as i32 / 2;
                self.apply_damage(damage);
                self.set_message(&alloc::format!(
                    "A spike trap stabs you for {} damage!",
                    damage
                ));
            }
            TrapKind::PoisonNeedle => {
                self.apply_damage(1);
                self.poisoned_turns = self.poisoned_turns.max(6);
                self.set_message("A poison needle pricks you!");
            }
            TrapKind::Teleport => {
                for _ in 0..200 {
                    let tx = (self.rng.next_u32() as usize) % W;
                    let ty = (self.rng.next_u32() as usize) % H;
                    if self.is_walkable(tx as i32, ty as i32)
                        && self.find_monster_at(tx, ty).is_none()
                    {
                        self.px = tx;
                        self.py = ty;
                        break;
                    }
                }
                self.set_message("A teleport trap flashes and hurls you elsewhere!");
            }
            TrapKind::Alarm => {
                for monster in &mut self.monsters {
                    if monster.is_alive() {
                        monster.sleep_turns = 0;
                    }
                }
                self.set_message("An alarm shrieks through the dungeon!");
            }
            TrapKind::Pit => {
                let damage = 2 + (self.rng.next_u32() % 3) as i32;
                self.apply_damage(damage);
                self.set_message(&alloc::format!(
                    "You fall into a pit for {} damage!",
                    damage
                ));
            }
            TrapKind::FireVent => {
                let raw = 3 + self.depth as i32 / 2;
                let (dealt, soak, halved) =
                    self.mitigate_incoming(raw, DamageType::Fire);
                self.apply_damage(dealt);
                let _ = (soak, halved);
                self.set_message(&alloc::format!(
                    "A vent erupts with flame for {} damage!",
                    dealt
                ));
            }
        }
        true
    }

    fn nearby_shop(&self) -> Option<usize> {
        self.shops.iter().position(|shop| {
            (shop.x as i32 - self.px as i32)
                .abs()
                .max((shop.y as i32 - self.py as i32).abs())
                <= 1
        })
    }

    fn item_value(item: &Item) -> u32 {
        let mut value = item.kind.base_value() as i32;
        if item.kind.is_gear() && !item.kind.is_jewelry() {
            value += item.bonus as i32 * 25;
        }
        if item.blessing.god().is_some() {
            value += 50;
        }
        value = match item.blessing {
            Blessing::Blessed(_) => value + value / 5,
            Blessing::Cursed(_) => (value * 2) / 3,
            Blessing::Uncursed => value,
        };
        value.max(1) as u32
    }

    fn gear_value(gear: &Gear) -> u32 {
        let mut value = gear.kind.base_value() as i32;
        if gear.kind.is_gear() && !gear.kind.is_jewelry() {
            value += gear.bonus as i32 * 25;
        }
        if gear.unique > 0 || gear.myth_id > 0 {
            value += 100;
        }
        if gear.blessing.god().is_some() {
            value += 50;
        }
        value = match gear.blessing {
            Blessing::Blessed(_) => value + value / 5,
            Blessing::Cursed(_) => (value * 2) / 3,
            Blessing::Uncursed => value,
        };
        value.max(1) as u32
    }

    fn open_shop(&mut self) {
        let Some(index) = self.nearby_shop() else {
            self.set_message("There is no shopkeeper nearby.");
            return;
        };
        self.shop_at = Some(index);
        self.options.inventory_open = true;
        self.options.help_open = false;
        self.options.menu_open = false;
        self.item_prompt = Some(ItemPrompt::ShopMenu);
        let greeting = self.shop_greeting();
        self.replace_message(greeting);
    }

    fn acquire_item_for_purchase(&mut self, item: Item) -> bool {
        if item.kind.is_potion() {
            if let Some(stack) = self
                .potion_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
            {
                stack.count = stack.count.saturating_add(1);
                return true;
            }
            if let Some(letter) = self.allocate_letter() {
                self.potion_stacks.push(PotionStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                    myth_id: item.myth_id,
                });
                return true;
            }
            return false;
        }
        if item.kind.is_scroll() {
            if let Some(stack) = self
                .scroll_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind)
            {
                stack.count = stack.count.saturating_add(1);
                return true;
            }
            if let Some(letter) = self.allocate_letter() {
                self.scroll_stacks.push(ScrollStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                });
                return true;
            }
            return false;
        }
        if item.kind.is_food() || item.is_myth_food() {
            if let Some(stack) = self
                .food_stacks
                .iter_mut()
                .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
            {
                stack.count = stack.count.saturating_add(1);
                return true;
            }
            if let Some(letter) = self.allocate_letter() {
                self.food_stacks.push(FoodStack {
                    kind: item.kind,
                    count: 1,
                    letter,
                    myth_id: item.myth_id,
                });
                return true;
            }
            return false;
        }
        if item.kind.is_jar() {
            return self.add_jar_from_item(&item).is_ok();
        }
        let Some(mut gear) = item.gear() else {
            return false;
        };
        let Some(letter) = self.allocate_letter() else {
            return false;
        };
        gear.letter = letter;
        self.inventory.push(gear);
        true
    }

    fn sell_carried_item(&mut self, letter: u8) -> Option<(alloc::string::String, u32)> {
        let Some(shop_index) = self.shop_at else {
            return None;
        };
        let mut sold_item: Option<Item> = None;
        let result = if let Some(index) = self.carried_index_for_letter(letter) {
            let gear = self.inventory.remove(index);
            let label = gear.name();
            let price = (Self::gear_value(&gear) / 2).max(1);
            sold_item = Some(Item {
                x: 0,
                y: 0,
                kind: gear.kind,
                amount: 0,
                bonus: gear.bonus,
                unique: gear.unique,
                myth_id: gear.myth_id,
                blessing: gear.blessing,
                bonus_known: gear.bonus_known,
            });
            Some((label, price))
        } else if let Some(index) = self.potion_stack_for_letter(letter) {
            let stack = self.potion_stacks[index];
            let label = if let Some(def) = myth_def(stack.myth_id) {
                alloc::string::String::from(def.name)
            } else {
                alloc::string::String::from(stack.kind.name())
            };
            let item = Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: stack.myth_id,
                blessing: Blessing::Uncursed,
                bonus_known: false,
            };
            let price = (Self::item_value(&item) / 2).max(1);
            self.potion_stacks[index].count -= 1;
            if self.potion_stacks[index].count == 0 {
                self.potion_stacks.remove(index);
            }
            sold_item = Some(item);
            Some((label, price))
        } else if let Some(index) = self.scroll_stack_for_letter(letter) {
            let stack = self.scroll_stacks[index];
            let label = self.scroll_stack_name(stack);
            let item = Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                blessing: Blessing::Uncursed,
                bonus_known: false,
            };
            let price = (Self::item_value(&item) / 2).max(1);
            self.scroll_stacks[index].count -= 1;
            if self.scroll_stacks[index].count == 0 {
                self.scroll_stacks.remove(index);
            }
            sold_item = Some(item);
            Some((label, price))
        } else if let Some(index) = self.food_stack_for_letter(letter) {
            let stack = self.food_stacks[index];
            let label = if let Some(def) = myth_def(stack.myth_id) {
                alloc::string::String::from(def.name)
            } else {
                alloc::string::String::from(stack.kind.name())
            };
            let item = Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: stack.myth_id,
                blessing: Blessing::Uncursed,
                bonus_known: false,
            };
            let price = (Self::item_value(&item) / 2).max(1);
            self.food_stacks[index].count -= 1;
            if self.food_stacks[index].count == 0 {
                self.food_stacks.remove(index);
            }
            sold_item = Some(item);
            Some((label, price))
        } else {
            None
        };
        if result.is_some() {
            if let Some(item) = sold_item {
                if let Some(shop) = self.shops.get_mut(shop_index) {
                    if shop.stock.len() < 12 {
                        shop.stock.push(item);
                    }
                }
            }
        }
        result
    }

    fn current_score(&self) -> u32 {
        let intact = CONDUCT_NAMES
            .iter()
            .filter(|(_, bit)| self.conducts_broken & bit == 0)
            .count() as u32;
        self.depth
            .saturating_mul(100)
            .saturating_add(self.level.saturating_mul(75))
            .saturating_add(self.money)
            .saturating_add((self.xp.max(0) as u32) / 10)
            .saturating_add(self.piety.clamp(0, 100) as u32)
            .saturating_add(intact * 25)
    }

    fn finalize_death(&mut self) -> DeathRecap {
        if let Some(recap) = &self.death_recap {
            return recap.clone();
        }
        let killer = self
            .messages
            .iter()
            .rev()
            .map(|message| alloc::string::String::from_utf8_lossy(message).into_owned())
            .find(|message| {
                let text = message.trim();
                !text.is_empty() && text != "You die in the dungeon."
            })
            .unwrap_or_else(|| alloc::string::String::from("the dungeon"));
        let intact = CONDUCT_NAMES
            .iter()
            .filter(|(_, bit)| self.conducts_broken & bit == 0)
            .count() as u8;
        let recap = DeathRecap {
            class_title: alloc::string::String::from(self.class_title()),
            level: self.level,
            depth: self.depth,
            turn: self.turn,
            gold: self.money,
            xp: self.xp,
            score: self.current_score(),
            killer,
            alignment: self.alignment,
            piety: self.piety.clamp(0, 100),
            conducts_intact: intact,
        };
        self.death_recap = Some(recap.clone());
        self.record_debug(alloc::format!(
            "Death at depth {} on turn {}; killer/cause: {}; final score {}.",
            recap.depth,
            recap.turn,
            recap.killer,
            recap.score
        ));
        recap
    }

    fn try_spawn_bones(&mut self) -> bool {
        let Some(record) = self.pending_bones.clone() else {
            return false;
        };
        if record.depth != self.depth {
            return false;
        }
        let position = self.find_free_spot_near_player().or_else(|| {
            self.tiles.iter().position(|&tile| tile == TILE_ROOM).map(|index| {
                (index % W, index / W)
            })
        });
        let Some((x, y)) = position else {
            return false;
        };
        self.pending_bones = None;
        self.tiles[y * W + x] = TILE_BONES;
        let gold = (record.gold / 4).clamp(1, 50) as u16;
        self.items.push(Item {
            x,
            y,
            kind: ItemKind::Gold,
            amount: gold,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            blessing: Blessing::Uncursed,
            bonus_known: false,
        });
        let mut skeleton = Monster::new(MonsterKind::Skeleton, x, y, self.depth);
        let bonus_hp = ((record.level as i32).max(1) * 2)
            .saturating_add((record.score / 100) as i32);
        skeleton.max_hp = skeleton.max_hp.saturating_add(bonus_hp);
        skeleton.hp = skeleton.max_hp;
        skeleton.attack = skeleton.attack.saturating_add((record.level as i32) / 4);
        skeleton.sleep_turns = 0;
        self.monsters.push(skeleton);
        self.set_message(&alloc::format!(
            "You find the bones of a fallen {} (level {})! Its remains stir.",
            record.class.label(),
            record.level
        ));
        self.record_debug(alloc::format!(
            "Loaded bones at depth {}: class {}, level {}, score {}, gold {}.",
            record.depth,
            record.class.label(),
            record.level,
            record.score,
            record.gold
        ));
        true
    }

    fn load_bones_from_storage<C: Console + ?Sized>(&mut self, console: &mut C) {
        if let Some(bytes) = console.load_bones() {
            if let Some(record) = crate::save::decode_bones(&bytes) {
                self.pending_bones = Some(record);
                self.try_spawn_bones();
            }
        }
    }

    fn record_death_and_store<C: Console + ?Sized>(&mut self, console: &mut C) {
        if self.death_recap.is_some() {
            return;
        }
        let recap = self.finalize_death();
        let cause = death_cause_code(&recap.killer);
        let _renown = self.grant_run_renown();
        self.options.run_history.push(RunRecord {
            class: self.class,
            path: self.class_path,
            level: recap.level,
            depth: recap.depth,
            turns: recap.turn,
            gold: recap.gold,
            cause,
            seed: self.seed,
        });
        let _ = console.save_options(&crate::save::encode_options(&self.options));
        let bones = BonesRecord {
            depth: recap.depth,
            class: self.class,
            level: recap.level,
            gold: recap.gold,
            score: recap.score,
            killer: recap.killer.clone(),
        };
        let _ = console.save_bones(&crate::save::encode_bones(&bones));
        let mut scores = console
            .load_scores()
            .and_then(|bytes| crate::save::decode_scores(&bytes))
            .unwrap_or_default();
        scores.push(ScoreEntry {
            score: recap.score,
            depth: recap.depth,
            level: recap.level,
            class: self.class,
            killer: recap.killer.clone(),
        });
        scores.sort_by(|a, b| b.score.cmp(&a.score));
        scores.truncate(10);
        self.scoreboard = scores.clone();
        let _ = console.save_scores(&crate::save::encode_scores(&scores));
    }

    fn set_message(&mut self, text: &str) {
        self.message_history_page = 0;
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

    pub(crate) fn record_recap(&mut self, text: alloc::string::String) {
        self.recap_log.push(text.into_bytes());
        if self.recap_log.len() > 12 {
            let drop = self.recap_log.len() - 12;
            self.recap_log.drain(0..drop);
        }
    }

    /// Index of the first message produced during the current player action.
    fn current_action_message_start(&self) -> usize {
        let count = self.message_serial.saturating_sub(self.action_serial);
        let count = usize::try_from(count).unwrap_or(usize::MAX);
        self.messages.len().saturating_sub(count)
    }

    fn flowed_message_lines_range(&self, start: usize, end: usize) -> Vec<DisplayLine> {
        let mut lines: Vec<DisplayLine> = Vec::new();
        let mut current = alloc::string::String::new();
        let mut current_turn = false;
        let start = start.min(self.messages.len());
        let end = end.min(self.messages.len()).max(start);
        let current_start = self.current_action_message_start();
        for (offset, bytes) in self.messages[start..end].iter().enumerate() {
            let is_current = start + offset >= current_start;
            let text = core::str::from_utf8(bytes).unwrap_or("");
            for word in text.split_whitespace() {
                if word.len() > MESSAGE_WIDTH {
                    if !current.is_empty() {
                        lines.push(DisplayLine {
                            text: core::mem::take(&mut current),
                            current_turn,
                        });
                    }
                    let mut chunk = alloc::string::String::new();
                    for ch in word.chars() {
                        if chunk.len() + ch.len_utf8() > MESSAGE_WIDTH {
                            lines.push(DisplayLine {
                                text: core::mem::take(&mut chunk),
                                current_turn: is_current,
                            });
                        }
                        chunk.push(ch);
                    }
                    if !chunk.is_empty() {
                        lines.push(DisplayLine {
                            text: chunk,
                            current_turn: is_current,
                        });
                    }
                    continue;
                }
                if !current.is_empty() && current.len() + 1 + word.len() > MESSAGE_WIDTH {
                    lines.push(DisplayLine {
                        text: core::mem::take(&mut current),
                        current_turn,
                    });
                }
                if !current.is_empty() {
                    current.push(' ');
                    current_turn = current_turn && is_current;
                } else {
                    current_turn = is_current;
                }
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(DisplayLine {
                text: current,
                current_turn,
            });
        }
        lines
    }

    fn flowed_message_lines(&self) -> Vec<DisplayLine> {
        let start = self.message_shown.min(self.messages.len());
        self.flowed_message_lines_range(start, self.messages.len())
    }

    fn history_message_lines(&self) -> Vec<DisplayLine> {
        let end = self.message_shown.min(self.messages.len());
        self.flowed_message_lines_range(0, end)
    }

    fn history_page_count(&self) -> usize {
        let lines = self.history_message_lines().len();
        (lines + MESSAGE_LINES - 1) / MESSAGE_LINES
    }

    fn history_page_window(&self) -> Vec<DisplayLine> {
        if self.message_history_page == 0 {
            return Vec::new();
        }
        let lines = self.history_message_lines();
        let total = lines.len();
        let skip_back = self
            .message_history_page
            .saturating_sub(1)
            .saturating_mul(MESSAGE_LINES);
        let end = total.saturating_sub(skip_back);
        let start = end.saturating_sub(MESSAGE_LINES);
        lines[start..end].to_vec()
    }

    fn scroll_message_history_back(&mut self) {
        let pages = self.history_page_count();
        if pages == 0 {
            return;
        }
        if self.message_history_page == 0 {
            self.message_history_page = 1;
        } else if self.message_history_page < pages {
            self.message_history_page += 1;
        }
    }

    fn scroll_message_history_forward(&mut self) {
        if self.message_history_page > 1 {
            self.message_history_page -= 1;
        } else {
            self.message_history_page = 0;
        }
    }

    fn wrapped_message_page(&self) -> (Vec<DisplayLine>, bool) {
        if self.message_history_page > 0 {
            let lines = self.history_page_window();
            if !lines.is_empty() {
                return (lines, false);
            }
        }
        let all_lines = self.flowed_message_lines();
        let offset = self.message_line_offset.min(all_lines.len());
        let lines: Vec<DisplayLine> = all_lines.into_iter().skip(offset).collect();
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

    fn advance_action_turns(&mut self, turns: u8) {
        for _ in 0..turns {
            if self.is_dead() {
                break;
            }
            self.end_turn();
        }
    }

    fn prompt_accepts_count(prompt: ItemPrompt) -> bool {
        matches!(prompt, ItemPrompt::Drop | ItemPrompt::Cook)
    }

    pub(crate) fn item_prompt_text(prompt: ItemPrompt, count: u32) -> alloc::string::String {
        match prompt {
            ItemPrompt::Drop if count > 0 => {
                alloc::format!("Drop {} of which carried item? [a-z or $]", count)
            }
            ItemPrompt::Cook if count > 0 => {
                alloc::format!("Cook {} of raw meat? [a-z, Esc]", count)
            }
            ItemPrompt::Equip => alloc::string::String::from("Equip which item? [a-z]"),
            ItemPrompt::Unequip => alloc::string::String::from("Unequip which? [a-z]"),
            ItemPrompt::Drop => {
                alloc::string::String::from("Drop which carried item? [a-z or $]")
            }
            ItemPrompt::Apply => alloc::string::String::from("Apply which item? [a-z]"),
            ItemPrompt::Quaff => alloc::string::String::from("Quaff which potion? [a-z]"),
            ItemPrompt::ReadScroll => alloc::string::String::from("Read which scroll? [a-z]"),
            ItemPrompt::IdentifyTarget => {
                alloc::string::String::from("Identify which item? [a-z]")
            }
            ItemPrompt::CastSpell => {
                alloc::string::String::from("Cast which spell? [letter, ? help]")
            }
            ItemPrompt::SpellTarget(_) => alloc::string::String::from("Which direction?"),
            ItemPrompt::Eat => alloc::string::String::from("Eat which food? [a-z]"),
            ItemPrompt::Examine => alloc::string::String::from("Examine which item? [a-z]"),
            ItemPrompt::Pickup => alloc::string::String::from("Pick up which item? [a-z]"),
            ItemPrompt::Monster => {
                alloc::string::String::from("Which monster? [a-r] < >")
            }
            ItemPrompt::SurveyCairn => {
                alloc::string::String::from("Survey cairn: [k]it or [b]earings?")
            }
            ItemPrompt::TollHouse => {
                alloc::string::String::from("Toll house: [p]ay or [r]efuse?")
            }
            ItemPrompt::Cellar => {
                alloc::string::String::from("Cellar: [d]rink or [t]ake bottle?")
            }
            ItemPrompt::ShopMenu => {
                alloc::string::String::from("Buy which item? [a-z] s sell")
            }
            ItemPrompt::ShopSell => alloc::string::String::from("Sell which item? [a-z]"),
            ItemPrompt::Train => alloc::string::String::from("Train which skill? [m/r/a/s]"),
            ItemPrompt::Brew => alloc::string::String::from("Brew which recipe? [a-z]"),
            ItemPrompt::PutJar => alloc::string::String::from("Put into which jar? [a-z]"),
            ItemPrompt::PutJarItem(_) => alloc::string::String::from("Put which item? [a-z]"),
            ItemPrompt::GetJar => alloc::string::String::from("Get from which jar? [a-z]"),
            ItemPrompt::GetJarItem(_) => alloc::string::String::from("Take which item? [a-z]"),
            ItemPrompt::Butcher => alloc::string::String::from("Butcher which corpse? [a-z]"),
            ItemPrompt::Cook => {
                alloc::string::String::from("Cook which raw meat? [a-z, Esc]")
            }
        }
    }

    fn handle_item_prompt(&mut self, key: GameKey) {
        if let Some(prompt) = self.item_prompt {
            if Self::prompt_accepts_count(prompt) {
                if let Some(ch) = Self::command_char(key) {
                    if ch.is_ascii_digit() {
                        if !(self.item_prompt_count == 0 && ch == b'0') {
                            self.item_prompt_count = self
                                .item_prompt_count
                                .saturating_mul(10)
                                .saturating_add((ch - b'0') as u32)
                                .min(999);
                            let text = Self::item_prompt_text(prompt, self.item_prompt_count);
                            self.replace_message(&text);
                        }
                        return;
                    }
                    if matches!(ch, 0x08 | 0x7f) && self.item_prompt_count > 0 {
                        self.item_prompt_count /= 10;
                        let text = Self::item_prompt_text(prompt, self.item_prompt_count);
                        self.replace_message(&text);
                        return;
                    }
                }
            }
        }
        let Some(prompt) = self.item_prompt.take() else {
            return;
        };
        let count = if self.item_prompt_count == 0 {
            1
        } else {
            self.item_prompt_count
        };
        self.item_prompt_count = 0;
        self.pickup_list = false;
        self.monster_list = false;
        self.begin_action();
        if matches!(key, GameKey::Char(0x1b))
            && matches!(prompt, ItemPrompt::ShopMenu | ItemPrompt::ShopSell)
        {
            self.shop_at = None;
            self.set_message("You leave the shop.");
            return;
        }
        let Some(ch) = Self::command_char(key) else {
            self.set_message("Cancelled.");
            return;
        };
        let letter = ch.to_ascii_lowercase();
        match prompt {
            ItemPrompt::Brew => {
                if ch == 0x1b {
                    self.set_message("Cancelled.");
                    return;
                }
                let choices = self.brewable_recipes();
                if !(b'a'..=b'z').contains(&letter) {
                    self.item_prompt = Some(ItemPrompt::Brew);
                    self.replace_message("Brew which recipe? [a-z, Esc cancels]");
                    return;
                }
                let slot = (letter - b'a') as usize;
                if let Some(&recipe_index) = choices.get(slot) {
                    if self.brew_recipe(recipe_index) {
                        self.end_turn();
                    } else {
                        self.item_prompt = Some(ItemPrompt::Brew);
                    }
                } else {
                    self.item_prompt = Some(ItemPrompt::Brew);
                    self.set_message("No such recipe.");
                }
            }
            ItemPrompt::PutJar => {
                if let Some(jar_index) = self.jar_index_for_letter(letter) {
                    let jar_letter = self.jars[jar_index].letter;
                    self.item_prompt = Some(ItemPrompt::PutJarItem(jar_letter));
                    self.replace_message("Put which item? [a-z]");
                } else {
                    self.set_message("No jar with that letter.");
                    self.item_prompt = Some(ItemPrompt::PutJar);
                }
            }
            ItemPrompt::PutJarItem(jar_letter) => {
                if self.put_item_in_jar(jar_letter, letter) {
                    self.end_turn();
                } else {
                    self.item_prompt = Some(ItemPrompt::PutJarItem(jar_letter));
                }
            }
            ItemPrompt::GetJar => {
                if let Some(jar_index) = self.jar_index_for_letter(letter) {
                    let jar_letter = self.jars[jar_index].letter;
                    if self.jars[jar_index].contents.is_empty() {
                        self.set_message("The jar is empty.");
                        self.item_prompt = Some(ItemPrompt::GetJar);
                    } else {
                        self.item_prompt = Some(ItemPrompt::GetJarItem(jar_letter));
                        self.replace_message("Take which item? [a-z]");
                    }
                } else {
                    self.set_message("No jar with that letter.");
                    self.item_prompt = Some(ItemPrompt::GetJar);
                }
            }
            ItemPrompt::GetJarItem(jar_letter) => {
                if self.get_item_from_jar(jar_letter, letter) {
                    self.end_turn();
                } else {
                    self.item_prompt = Some(ItemPrompt::GetJarItem(jar_letter));
                }
            }
            ItemPrompt::Butcher => {
                if ch == 0x1b {
                    self.butcher_choices = None;
                    self.set_message("Cancelled.");
                    return;
                }
                let choices = self.butcher_choices.take().unwrap_or_default();
                if !(b'a'..=b'z').contains(&letter) {
                    self.set_message("No such corpse.");
                    return;
                }
                let slot = (letter - b'a') as usize;
                if let Some(&corpse_index) = choices.get(slot) {
                    if self.butcher_corpse(corpse_index) {
                        self.end_turn();
                    }
                } else {
                    self.set_message("No such corpse.");
                }
            }
            ItemPrompt::Cook => {
                if ch == 0x1b {
                    self.set_message("Cancelled.");
                    return;
                }
                if self.cook_raw_meat_count(letter, count) {
                    self.end_turn();
                } else {
                    self.item_prompt = Some(ItemPrompt::Cook);
                    let text = Self::item_prompt_text(ItemPrompt::Cook, 0);
                    self.replace_message(&text);
                }
            }
            ItemPrompt::Train => {
                let skill = match letter {
                    b'm' => Some(Skill::Melee),
                    b'r' => Some(Skill::Ranged),
                    b'a' => Some(Skill::Armor),
                    b's' => Some(Skill::Arcana),
                    _ => None,
                };
                if let Some(skill) = skill {
                    self.train_skill(skill);
                } else {
                    self.set_message("Cancelled.");
                }
            }
            ItemPrompt::ShopMenu => {
                if letter == b's' {
                    self.options.inventory_open = true;
                    self.item_prompt = Some(ItemPrompt::ShopSell);
                    self.replace_message("Sell which item? [a-z]");
                    return;
                }
                let Some(shop_index) = self.shop_at else {
                    self.set_message("You leave the shop.");
                    return;
                };
                let index = letter.wrapping_sub(b'a') as usize;
                let Some(item) = self
                    .shops
                    .get(shop_index)
                    .and_then(|shop| shop.stock.get(index))
                    .copied()
                else {
                    self.set_message("The shop has no such item.");
                    self.item_prompt = Some(ItemPrompt::ShopMenu);
                    return;
                };
                let price = self.shop_price(&item);
                let label = self.pickup_item_label(&item);
                if self.money < price {
                    self.set_message("You cannot afford that.");
                    self.item_prompt = Some(ItemPrompt::ShopMenu);
                    return;
                }
                if self.carried_len() >= MAX_CARRY {
                    self.set_message("Your pack is full.");
                    self.item_prompt = Some(ItemPrompt::ShopMenu);
                    return;
                }
                if self.acquire_item_for_purchase(item) {
                    self.money -= price;
                    if let Some(shop) = self.shops.get_mut(shop_index) {
                        if index < shop.stock.len() {
                            shop.stock.remove(index);
                        }
                    }
                    self.set_message(&alloc::format!(
                        "You buy the {} for {} gold.",
                        label,
                        price
                    ));
                    self.record_debug(alloc::format!(
                        "Player bought {} for {} gold ({} remaining).",
                        label,
                        price,
                        self.money
                    ));
                } else {
                    self.set_message("You cannot carry that.");
                }
                self.item_prompt = Some(ItemPrompt::ShopMenu);
            }
            ItemPrompt::ShopSell => {
                if let Some((label, price)) = self.sell_carried_item(letter) {
                    self.money = self.money.saturating_add(price);
                    self.set_message(&alloc::format!(
                        "You sell the {} for {} gold.",
                        label,
                        price
                    ));
                    self.record_debug(alloc::format!(
                        "Player sold {} for {} gold ({} total).",
                        label,
                        price,
                        self.money
                    ));
                } else {
                    self.set_message("You have no such item to sell.");
                }
                self.item_prompt = Some(ItemPrompt::ShopSell);
            }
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
                        if self.equip_opened_inventory {
                            self.options.inventory_open = false;
                            self.equip_opened_inventory = false;
                        }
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
                if ch == b'$' {
                    if self.money == 0 {
                        self.replace_message("You have no gold to drop.");
                    } else {
                        self.money_drop_input = Some(Vec::new());
                        let prompt = Self::money_drop_prompt(&[]);
                        self.replace_message(&prompt);
                    }
                    return;
                }
                let dropped = if self.jar_index_for_letter(letter).is_some() {
                    self.drop_jar(letter)
                } else if self.potion_stack_for_letter(letter).is_some() {
                    self.drop_n_potion(letter, count)
                } else if self.scroll_stack_for_letter(letter).is_some() {
                    self.drop_n_scroll(letter, count)
                } else if self.food_stack_for_letter(letter).is_some() {
                    self.drop_n_food(letter, count)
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
            ItemPrompt::Apply => {
                if self.apply_carried_item(letter) {
                    self.end_turn();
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
                if ch == b'?' {
                    self.spell_help_open = true;
                    self.item_prompt = Some(ItemPrompt::CastSpell);
                    self.replace_message("Spell descriptions: press ? or Esc to close.");
                    return;
                }
                if self.choose_spell(ch) {
                    self.end_turn();
                }
            }
            ItemPrompt::SpellTarget(spell) => {
                let Some((dx, dy)) = Self::command_direction(letter) else {
                    self.replace_message("Cancelled.");
                    return;
                };
                if self.cast(spell, dx, dy) {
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

    fn store_current_level(&mut self) {
        let index = self.depth.saturating_sub(1) as usize;
        if self.levels.len() <= index {
            self.levels.resize(index + 1, None);
        }
        let snapshot = LevelSnapshot {
            seed: self.seed,
            turn: self.turn,
            tiles: core::mem::take(&mut self.tiles),
            explored: core::mem::take(&mut self.explored),
            lit: core::mem::take(&mut self.lit),
            monsters: core::mem::take(&mut self.monsters),
            items: core::mem::take(&mut self.items),
            hidden_items: core::mem::take(&mut self.hidden_items),
            chests: core::mem::take(&mut self.chests),
            shops: core::mem::take(&mut self.shops),
            plot_sites: core::mem::take(&mut self.plot_sites),
            notes: core::mem::take(&mut self.notes),
            corpses: core::mem::take(&mut self.corpses),
        };
        self.levels[index] = Some(snapshot);
    }

    fn restore_level_snapshot(&mut self, snapshot: LevelSnapshot, marker: u8) {
        let fallback = (self.py * W + self.px).min(W * H - 1);
        let pos = snapshot
            .tiles
            .iter()
            .position(|&tile| tile == marker)
            .or_else(|| snapshot.tiles.iter().position(|&tile| tile == TILE_ROOM))
            .unwrap_or(fallback);
        self.seed = snapshot.seed;
        self.turn = snapshot.turn;
        self.tiles = snapshot.tiles;
        self.explored = snapshot.explored;
        self.lit = snapshot.lit;
        self.monsters = snapshot.monsters;
        self.items = snapshot.items;
        self.hidden_items = snapshot.hidden_items;
        self.chests = snapshot.chests;
        self.shops = snapshot.shops;
        self.plot_sites = snapshot.plot_sites;
        self.notes = snapshot.notes;
        self.corpses = snapshot.corpses;
        self.tick_corpses();
        self.shop_at = None;
        self.px = pos % W;
        self.py = pos / W;
    }

    pub(crate) fn descend(&mut self) {
        let companions = self.take_companions();
        self.store_current_level();
        self.depth += 1;
        self.house_door_slam_shown = false;
        if self.depth > self.deepest_depth {
            let previous = self.deepest_depth;
            let gained = Self::depth_xp(self.depth).saturating_sub(Self::depth_xp(previous));
            self.deepest_depth = self.depth;
            self.record_depth_standing(self.depth);
            if gained > 0 {
                self.gain_xp(gained);
                self.record_recap(alloc::format!(
                    "Reached depth {} (+{} XP).",
                    self.depth,
                    gained
                ));
            }
        }
        let target_index = self.depth.saturating_sub(1) as usize;
        if let Some(snapshot) = self
            .levels
            .get_mut(target_index)
            .and_then(|slot| slot.take())
        {
            self.restore_level_snapshot(snapshot, TILE_STAIRS_UP);
            self.place_companions(companions);
            self.set_message("You descend deeper into the dungeon.");
            let depth = self.depth;
            self.record_recap(alloc::format!("Descended to depth {}.", depth));
            self.record_debug(alloc::format!("Player descended to depth {}.", depth));
            return;
        }
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(self.depth as u64);
        let (mut tiles, rooms, _stairs, level_kind, lit) = generate_level(self.seed, self.depth);
        let (px, py) = find_up_stairs_location(&rooms, &tiles);
        tiles[py * W + px] = TILE_STAIRS_UP;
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
        self.apply_reputation_spawn_weighting();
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
        occupied.push((px, py));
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
        occupied.extend(self.chests.iter().map(|chest| (chest.x, chest.y)));
        spawn_traps(&mut tiles, &rooms, self.depth, &mut extras_rng, &occupied);
        self.shops = spawn_shops(&mut tiles, &rooms, self.depth, &mut extras_rng, &occupied);
        self.corpses.clear();
        self.tiles = tiles;
        self.explored = vec![false; W * H];
        self.lit = lit;
        self.px = px;
        self.py = py;
        self.turn = 0;
        self.set_message("You descend deeper into the dungeon.");
        self.place_plot_sites(&rooms);
        self.apply_completed_chart();
        self.place_companions(companions);
        self.try_spawn_bones();
        let depth = self.depth;
        self.record_recap(alloc::format!("Descended to depth {}.", depth));
        self.record_debug(alloc::format!("Player descended to depth {}.", depth));
    }

    pub(crate) fn ascend(&mut self) {
        if self.depth <= 1 {
            self.set_message("There are no stairs leading up from here.");
            return;
        }
        let companions = self.take_companions();
        self.store_current_level();
        self.depth -= 1;
        self.house_door_slam_shown = false;
        let target_index = self.depth.saturating_sub(1) as usize;
        if let Some(snapshot) = self
            .levels
            .get_mut(target_index)
            .and_then(|slot| slot.take())
        {
            self.restore_level_snapshot(snapshot, TILE_STAIRS);
            self.place_companions(companions);
            self.set_message("You climb back up the stairs.");
            let depth = self.depth;
            self.record_recap(alloc::format!("Ascended to depth {}.", depth));
            self.record_debug(alloc::format!("Player ascended to depth {}.", depth));
        } else {
            self.depth += 1;
            self.set_message("The way up is blocked.");
            if let Some(snapshot) = self
                .levels
                .get_mut(self.depth.saturating_sub(1) as usize)
                .and_then(|slot| slot.take())
            {
                self.restore_level_snapshot(snapshot, TILE_STAIRS_UP);
            }
            self.place_companions(companions);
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

    fn try_descend(&mut self) {
        if self.stairs_pos() == Some((self.px, self.py)) {
            self.descend();
        } else {
            self.set_message("There are no stairs leading down here.");
        }
    }

    fn try_ascend(&mut self) {
        if self.up_stairs_pos() == Some((self.px, self.py)) {
            self.ascend();
        } else {
            self.set_message("There are no stairs leading up here.");
        }
    }

    fn perform_search(&mut self, announce_empty: bool) -> (usize, usize, usize, usize) {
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
        let mut found_traps = 0usize;
        let mut disarmed_traps = 0usize;
        let mut disarm_candidates: Vec<(usize, usize)> = Vec::new();
        let min_x = (px - SEARCH_RADIUS).max(0);
        let max_x = (px + SEARCH_RADIUS).min(W as i32 - 1);
        let min_y = (py - SEARCH_RADIUS).max(0);
        let max_y = (py + SEARCH_RADIUS).min(H as i32 - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let index = (y as usize) * W + x as usize;
                let tile = self.tiles[index];
                if tile == TILE_HIDDEN_DOOR {
                    self.tiles[index] = TILE_DOOR;
                    self.explored[index] = true;
                    found_doors += 1;
                } else if let Some((kind, hidden)) = trap_from_tile(tile) {
                    if hidden {
                        self.tiles[index] = trap_tile(kind, false);
                        self.explored[index] = true;
                        found_traps += 1;
                    } else {
                        disarm_candidates.push((x as usize, y as usize));
                    }
                }
            }
        }
        let disarm_chance = (20 + self.dexterity.max(0) * 2 + self.level as i32 * 2)
            .clamp(10, 90) as u32;
        for (x, y) in disarm_candidates {
            if self.rng.next_u32() % 100 < disarm_chance {
                self.tiles[y * W + x] = TILE_ROOM;
                disarmed_traps += 1;
            }
        }

        let found_item_count = found_items.len();
        if announce_empty
            || found_item_count > 0
            || found_doors > 0
            || found_traps > 0
            || disarmed_traps > 0
        {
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
            if found_traps > 0 {
                msg.push_str(&alloc::format!(
                    " You spot {} hidden trap{}.",
                    found_traps,
                    if found_traps == 1 { "" } else { "s" }
                ));
            }
            if disarmed_traps > 0 {
                msg.push_str(&alloc::format!(
                    " You disarm {} trap{}.",
                    disarmed_traps,
                    if disarmed_traps == 1 { "" } else { "s" }
                ));
            }
            if found_item_count == 0
                && found_doors == 0
                && found_traps == 0
                && disarmed_traps == 0
            {
                msg.push_str(" You find nothing hidden.");
            }
            self.set_message(&msg);
            self.record_debug(alloc::format!(
                "Search found {} hidden item(s), {} hidden door(s), {} trap(s), and disarmed {} trap(s).",
                found_item_count,
                found_doors,
                found_traps,
                disarmed_traps
            ));
        }
        (found_item_count, found_doors, found_traps, disarmed_traps)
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
            let (items, doors, traps, disarmed) = self.perform_search(false);
            if items > 0 || doors > 0 || traps > 0 || disarmed > 0 {
                self.record_debug(alloc::format!(
                    "Ring of seeking triggered a free search, finding {} item(s), {} door(s), {} trap(s), disarming {}.",
                    items,
                    doors,
                    traps,
                    disarmed
                ));
            }
        }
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
        const COMMANDS: [&[u8]; 24] = [
            b"#quit",
            b"#down",
            b"#descend",
            b"#up",
            b"#ascend",
            b"#examine",
            b"#monster",
            b"#pray",
            b"#loot",
            b"#shop",
            b"#conduct",
            b"#recruit",
            b"#companions",
            b"#skills",
            b"#train",
            b"#boons",
            b"#explore",
            b"#note",
            b"#brew",
            b"#talents",
            b"#butcher",
            b"#cook",
            b"#history",
            b"#stash",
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
            if command.as_slice() == b"#ex" {
                matched = Some(b"#examine");
                matches = 1;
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
                    b"#up" | b"#ascend" => {
                        self.begin_action();
                        self.try_ascend();
                    }
                    b"#shop" => {
                        self.begin_action();
                        self.open_shop();
                    }
                    b"#conduct" => {
                        self.begin_action();
                        for line in self.conduct_lines() {
                            self.set_message(&line);
                        }
                    }
                    b"#recruit" => {
                        self.begin_action();
                        self.try_recruit_companion();
                    }
                    b"#companions" => {
                        self.begin_action();
                        for line in self.companion_report() {
                            self.set_message(&line);
                        }
                    }
                    b"#skills" => {
                        self.begin_action();
                        for line in self.skill_lines() {
                            self.set_message(&line);
                        }
                    }
                    b"#train" => {
                        self.item_prompt = Some(ItemPrompt::Train);
                        self.replace_message("Train which skill? m melee, r ranged, a armor, s arcana");
                    }
                    b"#boons" => {
                        self.begin_action();
                        for line in self.boon_lines() {
                            self.set_message(&line);
                        }
                    }
                    b"#explore" => {
                        self.begin_action();
                        self.start_auto_explore();
                    }
                    b"#note" => {
                        self.begin_action();
                        self.start_note_at(self.px, self.py);
                    }
                    b"#brew" => {
                        let choices = self.brewable_recipes();
                        if choices.is_empty() {
                            self.replace_message("No brewable recipes.");
                        } else {
                            self.options.inventory_open = true;
                            self.item_prompt = Some(ItemPrompt::Brew);
                            self.replace_message("Brew which recipe? [a-z, Esc cancels]");
                        }
                    }
                    b"#talents" => {
                        self.open_talent_screen();
                    }
                    b"#butcher" => {
                        self.begin_action();
                        if self.start_butcher() {
                            self.end_turn();
                        }
                    }
                    b"#cook" => {
                        self.begin_action();
                        let _ = self.start_cook();
                    }
                    b"#history" => {
                        self.open_world_history();
                    }
                    b"#stash" => {
                        self.open_stash();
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
        self.message_history_page = 0;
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
        self.item_prompt_count = 0;
        self.options.inventory_open = false;
        self.options.menu_open = false;
        self.options.help_open = false;
        self.options.history_open = false;
        self.item_prompt = None;
        self.pickup_list = false;
        self.monster_list = false;
        self.spell_help_open = false;
        self.money_drop_input = None;
        self.note_edit = None;
        self.travel_choices = None;
        self.talent_screen = false;
        self.butcher_choices = None;
        self.world_history_open = false;
        self.stash_open = false;
    }

    fn close_spell_help(&mut self) {
        self.spell_help_open = false;
        if matches!(self.item_prompt, Some(ItemPrompt::CastSpell)) {
            let prompt = self.cast_prompt_text();
            self.replace_message(&prompt);
        }
    }

    fn replace_message(&mut self, text: &str) {
        self.message_shown = self.messages.len();
        self.message_line_offset = 0;
        self.set_message(text);
    }

    fn is_dead(&self) -> bool {
        self.hit_points <= 0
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

    fn player_move(&mut self, mut dx: i32, mut dy: i32) {
        if self.confused_turns > 0 && (dx != 0 || dy != 0) {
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
            let direction = DIRECTIONS[(self.rng.next_u32() as usize) % DIRECTIONS.len()];
            dx = direction.0;
            dy = direction.1;
            self.set_message("You stumble in your confusion.");
        }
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
        if self.tiles[index] == TILE_SHOPKEEPER {
            self.set_message("The shopkeeper nods. Use #shop to trade.");
            return;
        }
        if self.tiles[index] == TILE_DOOR {
            // Opening a door uses the turn; the player remains in place and
            // can step through on a later turn.
            self.tiles[index] = TILE_DOOR_OPEN;
            self.set_message("You open the door.");
            self.record_debug(alloc::string::String::from("Player opened a door."));
            let radius = self.noise_radius(4);
            self.make_noise((self.px, self.py), radius);
            self.end_turn();
            return;
        }
        match self.tiles[index] {
            TILE_CHEST => {
                self.set_message("There is a large chest there; use #loot to open it.");
                return;
            }
            TILE_STATUE => {
                self.set_message("A stone statue blocks your way.");
                return;
            }
            TILE_GRAVE => {
                self.set_message("A gravestone blocks your way.");
                return;
            }
            TILE_CAMPFIRE => {
                self.set_message("A campfire blocks your way.");
                return;
            }
            _ => {}
        }
        if self.is_walkable(nx as i32, ny as i32) {
            self.px = nx;
            self.py = ny;
            let _trapped = self.trigger_trap_at(nx, ny);
            let _ = self.auto_pickup_at_player();
            self.trigger_plot_site();
            let radius = self.noise_radius(2);
            self.make_noise((self.px, self.py), radius);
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
            let trapped = self.trigger_trap_at(nx as usize, ny as usize);
            let _ = self.auto_pickup_at_player();

            // Reveal what the character passes through during the run, not
            // just the final square when the run finishes.
            let visibility = self.compute_visibility();
            self.update_explored(&visibility);
            self.note_visible_monsters(&visibility);
            self.end_turn();
            if trapped || self.is_dead() {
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
            // Arriving at stairs down or up always ends the run.
            if matches!(tile, TILE_STAIRS | TILE_STAIRS_UP) {
                break;
            }
            // Leaving a room through its door continues into the tunnel
            // beyond. Arriving at a door from a tunnel still stops so the
            // player can decide whether to enter the room.
            if tile == TILE_DOOR_OPEN
                && previous_tile != TILE_ROOM
                && previous_tile != TILE_STAIRS
                && previous_tile != TILE_STAIRS_UP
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
        self.world_turn = self.world_turn.wrapping_add(1);
        if self.pray_cooldown > 0 {
            self.pray_cooldown -= 1;
        }
        self.tick_jars();
        self.tick_talent_cooldowns();
        self.tick_corpses();
        self.tick_madness_episode();
        self.maybe_hallucinate();
        self.check_house_awareness();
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
            self.tick_blessing_standing();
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
        if self.confused_turns > 0 {
            self.confused_turns -= 1;
            if self.confused_turns == 0 {
                self.record_debug(alloc::string::String::from("Confusion ended."));
            }
        }
        if self.blinded_turns > 0 {
            self.blinded_turns -= 1;
            if self.blinded_turns == 0 {
                self.record_debug(alloc::string::String::from("Blindness ended."));
            }
        }
        if self.stunned_turns > 0 {
            self.stunned_turns -= 1;
            if self.stunned_turns == 0 {
                self.record_debug(alloc::string::String::from("Stun ended."));
            }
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
                    b'r' | b'R' => {
                        self.options.history_open = true;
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
        if !self.bones_checked {
            self.bones_checked = true;
            self.load_bones_from_storage(ctx.console_mut());
        }

        if !self.startup_save_checked {
            self.startup_save_checked = true;
            self.startup_reload_prompt = ctx.console_mut().load_slot();
        }
        if let Some(bytes) = self.startup_reload_prompt.take() {
            self.render_reload_prompt(ctx);
            if let Some(key) = ctx.poll_key() {
                match Self::command_char(key) {
                    Some(b'y') | Some(b'Y') => match crate::save::decode(&bytes) {
                        Some(loaded) => {
                            let options = self.options;
                            let font_dirty = self.font_dirty;
                            let keymap_dirty = self.keymap_dirty;
                            *self = loaded;
                            self.options = options;
                            self.font_dirty = font_dirty;
                            self.keymap_dirty = keymap_dirty;
                            self.startup_save_checked = true;
                            let deleted = ctx.console_mut().delete_slot();
                            if deleted {
                                self.set_message("Game loaded. The save has been deleted.");
                            } else {
                                self.set_message(
                                    "Game loaded, but the save could not be deleted.",
                                );
                            }
                            self.render_current(ctx);
                        }
                        None if crate::save::is_other_version(&bytes) => {
                            self.set_message(
                                "That save is from another version of the game and cannot be loaded.",
                            );
                        }
                        None => {
                            self.set_message("Save data is corrupt; starting a new game.");
                        }
                    },
                    Some(b'n') | Some(b'N') => {}
                    _ => self.startup_reload_prompt = Some(bytes),
                }
            } else {
                self.startup_reload_prompt = Some(bytes);
            }
            return TickResult::Continue;
        }

        if self.save_quit_prompt {
            self.render_current(ctx);
            return match ctx.poll_key() {
                Some(GameKey::Char(b' ')) => TickResult::Quit,
                _ => TickResult::Continue,
            };
        }

        if self.choosing_class {
            if self.perk_screen {
                if let Some(key) = ctx.poll_key() {
                    let before = crate::save::encode_options(&self.options);
                    self.handle_perk_key(key);
                    let after = crate::save::encode_options(&self.options);
                    if before != after {
                        let _ = ctx.console_mut().save_options(&after);
                    }
                }
                if self.perk_screen {
                    self.render_perk_screen(ctx);
                } else {
                    self.render_class_select(ctx);
                }
                return TickResult::Continue;
            }
            let mut started = false;
            if let Some(key) = ctx.poll_key() {
                if self.seed_input.is_some() {
                    self.handle_seed_entry_key(key);
                } else {
                    match key {
                        GameKey::Char(b'k')
                        | GameKey::Char(b'K')
                        | GameKey::Move { dx: 0, dy: -1 } => {
                            self.perk_screen = true;
                        }
                        GameKey::Char(b'e') | GameKey::Char(b'E') => {
                            self.seed_input = Some(Vec::new());
                        }
                        GameKey::Char(b'1'..=b'4') => {
                            if let GameKey::Char(ch) = key {
                                let index = (ch - b'1') as usize;
                                let _ = self.start_featured_challenge(index);
                            }
                        }
                        _ => {
                            let class = match key {
                                GameKey::Char(b'w') | GameKey::Char(b'W') => {
                                    Some(CharacterClass::Warrior)
                                }
                                GameKey::Char(b'r') | GameKey::Char(b'R') => {
                                    Some(CharacterClass::Rogue)
                                }
                                GameKey::Char(b'p') | GameKey::Char(b'P') => {
                                    Some(CharacterClass::Paladin)
                                }
                                GameKey::Char(b'c') | GameKey::Char(b'C') => {
                                    Some(CharacterClass::Cleric)
                                }
                                GameKey::Char(b'z') | GameKey::Char(b'Z') => {
                                    Some(CharacterClass::Wizard)
                                }
                                GameKey::Char(b'a') | GameKey::Char(b'A') => {
                                    Some(CharacterClass::Ranger)
                                }
                                GameKey::Char(b'm') | GameKey::Char(b'M') => {
                                    Some(CharacterClass::Bard)
                                }
                                GameKey::Char(b'd') | GameKey::Char(b'D') => {
                                    Some(CharacterClass::Druid)
                                }
                                _ => None,
                            };
                            if let Some(class) = class {
                                self.select_class(class);
                                started = true;
                            }
                        }
                    }
                }
            }
            if started {
                self.render_current(ctx);
            } else if self.perk_screen {
                self.render_perk_screen(ctx);
            } else if self.choosing_class {
                self.render_class_select(ctx);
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

        if self.boon_choice.is_some() {
            self.render_boon_draft(ctx);
            if let Some(key) = ctx.poll_key() {
                if matches!(key, GameKey::Char(0x1b)) {
                    self.skip_boon_draft();
                } else if let Some(ch) = Self::command_char(key) {
                    let slot = match ch.to_ascii_lowercase() {
                        b'a' => Some(0),
                        b'b' => Some(1),
                        b'c' => Some(2),
                        _ => None,
                    };
                    if let Some(slot) = slot {
                        let _ = self.choose_boon_slot(slot);
                    }
                }
                if self.boon_choice.is_none() {
                    self.render_current(ctx);
                }
            }
            return TickResult::Continue;
        }

        if self.is_dead() {
            if self.death_recap.is_none() {
                self.record_death_and_store(ctx.console_mut());
            }
            self.render_dead(ctx);
            if matches!(
                ctx.poll_key(),
                Some(GameKey::Char(b'q')) | Some(GameKey::Char(b'Q'))
            ) {
                let mut next_seed = ((self.rng.next_u32() as u64) << 32)
                    | self.rng.next_u32() as u64;
                if next_seed == 0 {
                    next_seed = 1;
                }
                self.restart_with_seed(next_seed);
                self.render_class_select(ctx);
            }
            return TickResult::Continue;
        }

        let key = ctx.poll_key();

        if matches!(&key, Some(GameKey::MessageHistoryBack)) {
            self.scroll_message_history_back();
            self.render_current(ctx);
            return TickResult::Continue;
        }
        if matches!(&key, Some(GameKey::MessageHistoryForward)) {
            self.scroll_message_history_forward();
            self.render_current(ctx);
            return TickResult::Continue;
        }
        if self.message_history_page > 0 {
            if matches!(&key, Some(GameKey::Char(0x1b))) {
                self.message_history_page = 0;
                self.render_current(ctx);
                return TickResult::Continue;
            }
            if key.is_some() {
                self.message_history_page = 0;
            }
        }

        // A full message page waits for acknowledgement before another
        // command can be issued, just like Hack/NetHack's --more-- prompt.
        if self.has_more_messages() {
            if key.is_some() {
                self.acknowledge_messages();
            }
            self.render_current(ctx);
            return TickResult::Continue;
        }

        if self.stunned_turns > 0 && key.is_some() {
            self.begin_action();
            self.set_message("You are stunned and cannot act.");
            self.end_turn();
            self.finish_action();
            self.apply_options(ctx);
            self.render_current(ctx);
            return TickResult::Continue;
        }

        if self.madness_turns > 0 && key.is_some() {
            self.handle_madness_turn();
            self.apply_options(ctx);
            self.render_current(ctx);
            return TickResult::Continue;
        }

        // Consume and apply input before drawing. The console flushes its
        // framebuffer when the engine goes idle, so drawing before handling
        // the key would leave the result invisible until the next wake-up.
        if let Some(key) = key {
            if matches!(key, GameKey::Char(0x1b)) {
                if self.spell_help_open {
                    self.close_spell_help();
                } else {
                    let cancelling_prompt = self.item_prompt.is_some()
                        || self.money_drop_input.is_some()
                        || self.note_edit.is_some()
                        || self.travel_choices.is_some();
                    let cancelling_fire = self.fire_mode;
                    self.item_prompt_count = 0;
                    self.options.menu_open = false;
                    self.options.inventory_open = false;
                    self.options.help_open = false;
                    self.options.debug_open = false;
                    self.options.history_open = false;
                    self.item_prompt = None;
                    self.pickup_list = false;
                    self.monster_list = false;
                    self.spell_help_open = false;
                    self.pickup_edit = None;
                    self.money_drop_input = None;
                    self.note_edit = None;
                    self.travel_choices = None;
                    self.butcher_choices = None;
                    self.command_buf.clear();
                    self.confirm_quit = false;
                    self.look_cursor = None;
                    self.fire_mode = false;
                    self.shop_at = None;
                    self.talent_screen = false;
                    self.world_history_open = false;
                    self.stash_open = false;
                    if cancelling_prompt {
                        self.replace_message("Cancelled.");
                    } else if cancelling_fire {
                        self.replace_message("Firing cancelled.");
                    }
                }
            } else if self.spell_help_open {
                if matches!(
                    key,
                    GameKey::Char(b'?')
                        | GameKey::Char(b'\n')
                        | GameKey::Char(b'\r')
                        | GameKey::Char(b' ')
                ) {
                    self.close_spell_help();
                }
            } else if self.talent_screen {
                self.handle_talent_key(key);
            } else if self.world_history_open {
                self.handle_world_history_key(key);
            } else if self.stash_open {
                self.handle_stash_key(key);
            } else if self.note_edit.is_some() {
                self.handle_note_edit(key);
            } else if self.travel_choices.is_some() {
                self.handle_travel_chooser(key);
            } else if self.look_cursor.is_some() {
                self.handle_look_cursor(key);
            } else if self.fire_mode {
                self.fire_mode = false;
                let direction = match key {
                    GameKey::Move { dx, dy } | GameKey::Run { dx, dy } => Some((dx, dy)),
                    GameKey::Char(ch) => Self::command_direction(ch),
                    _ => None,
                };
                match direction {
                    Some((dx, dy)) if dx != 0 || dy != 0 => {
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
            } else if self.money_drop_input.is_some() {
                self.handle_money_drop_input(key);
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
            } else if self.options.history_open {
                if matches!(
                    key,
                    GameKey::Char(b'r')
                        | GameKey::Char(b'R')
                        | GameKey::Char(0x1b)
                        | GameKey::Char(b'\n')
                        | GameKey::Char(b'\r')
                        | GameKey::Char(b' ')
                ) {
                    self.options.history_open = false;
                }
            } else if self.options.menu_open {
                if matches!(self.on_options_key(key, ctx), TickResult::Quit) {
                    return TickResult::Quit;
                }
            } else if matches!(key, GameKey::Char(b'i')) {
                // Opening/closing UI overlays must not disturb the visible
                // message page or reset its pagination.
                self.shop_at = None;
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
                let inventory_was_open = self.options.inventory_open;
                self.begin_action();
                self.options.help_open = false;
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
                    GameKey::Char(ch) if Self::command_direction(ch).is_some() => {
                        let (dx, dy) = Self::command_direction(ch).unwrap();
                        self.player_move(dx, dy);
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
                    GameKey::Char(b'o') => {
                        self.start_auto_explore();
                    }
                    GameKey::Char(b't') => {
                        self.open_travel_chooser();
                    }
                    GameKey::Char(b'v') => {
                        self.open_talent_screen();
                    }
                    GameKey::Char(b'B') => {
                        if self.start_butcher() {
                            self.end_turn();
                        }
                    }
                    GameKey::Char(b'e') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Eat);
                        self.replace_message("Eat which food? [a-z]");
                    }
                    GameKey::Char(b'w') | GameKey::Char(b'W') => {
                        self.equip_opened_inventory = !inventory_was_open;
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
                    GameKey::Char(b'a') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Apply);
                        self.replace_message("Apply which item? [a-z]");
                    }
                    GameKey::Char(b'q') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Quaff);
                        self.replace_message("Quaff which potion? [a-z]");
                    }
                    GameKey::Char(b'p') => {
                        if self.jars.is_empty() {
                            self.set_message("You have no jars.");
                        } else {
                            self.options.inventory_open = true;
                            self.item_prompt = Some(ItemPrompt::PutJar);
                            self.replace_message("Put an item into which jar? [a-z]");
                        }
                    }
                    GameKey::Char(b'g') => {
                        if self.jars.is_empty() {
                            self.set_message("You have no jars.");
                        } else {
                            self.options.inventory_open = true;
                            self.item_prompt = Some(ItemPrompt::GetJar);
                            self.replace_message("Get an item from which jar? [a-z]");
                        }
                    }
                    GameKey::Char(b'r') => {
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::ReadScroll);
                        self.replace_message("Read which scroll? [a-z]");
                    }
                    GameKey::Char(b'c') => {
                        if self.has_spells() {
                            self.item_prompt = Some(ItemPrompt::CastSpell);
                            let prompt = self.cast_prompt_text();
                            self.replace_message(&prompt);
                        } else {
                            self.set_message("You have no magical training.");
                        }
                    }
                    GameKey::Char(b'd') => {
                        self.item_prompt_count = 0;
                        self.options.inventory_open = true;
                        self.item_prompt = Some(ItemPrompt::Drop);
                        let text = Self::item_prompt_text(ItemPrompt::Drop, 0);
                        self.replace_message(&text);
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
                    GameKey::Char(b'<') => {
                        self.try_ascend();
                    }
                    GameKey::Char(b'S') => {
                        let bytes = crate::save::encode(self);
                        if ctx.console_mut().save_slot(&bytes) {
                            self.save_quit_prompt = true;
                            self.set_message("Game saved. Press SPACE to quit the game.");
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
                                    let keymap_dirty = self.keymap_dirty;
                                    *self = loaded;
                                    self.options = options;
                                    self.font_dirty = font_dirty;
                                    self.keymap_dirty = keymap_dirty;
                                    let deleted = ctx.console_mut().delete_slot();
                                    if deleted {
                                        self.set_message("Game loaded. The save has been deleted.");
                                    } else {
                                        self.set_message(
                                            "Game loaded, but the save could not be deleted.",
                                        );
                                    }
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
                    GameKey::Options
                    | GameKey::Char(_)
                    | GameKey::MessageHistoryBack
                    | GameKey::MessageHistoryForward
                    | GameKey::Unknown => {}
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

    fn next_deadline(&self, now_ms: u64) -> Option<u64> {
        if !self.has_animated_visuals() {
            return None;
        }
        let frame = render::FLICKER_FRAME_MS;
        Some((now_ms / frame + 1).saturating_mul(frame))
    }
}
