use alloc::vec;
use alloc::vec::Vec;

use rand_core::RngCore;

use crate::engine::{BTerm, GameState, TickResult};
use crate::input::GameKey;
use crate::io::Console;
use crate::legendary::{LegendDef, LEGENDS};
use crate::mythic_items::{MythItemDef, MYTH_ITEMS};
use crate::rng::GameRng;

mod classes;
mod combat;
mod inventory;
mod items;
mod levels;
mod lore;
mod monster_turn;
mod monsters;
mod options;
mod prayer;
mod render;
mod spawn;
mod spells;
mod text;
mod vision;
#[cfg(test)]
mod tests;

pub(crate) use self::classes::*;
pub(crate) use self::combat::*;
pub(crate) use self::items::*;
use self::levels::*;
pub(crate) use self::monsters::*;
pub(crate) use self::options::*;
pub use self::prayer::God;
use self::prayer::*;
use self::spawn::*;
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

struct DisplayLine {
    text: alloc::string::String,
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
    pub fn new_with_seed(seed: u64) -> Self {
        let mut rng = GameRng::new(seed);
        let (mut tiles, rooms, _stairs, level_kind, lit) = generate_level(seed, 1);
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

        Self {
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
        }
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

    fn advance_action_turns(&mut self, turns: u8) {
        for _ in 0..turns {
            if self.is_dead() {
                break;
            }
            self.end_turn();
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
        let depth = self.depth;
        self.record_debug(alloc::format!("Player descended to depth {}.", depth));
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
