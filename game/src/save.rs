//! Versioned, checksummed save-game codec. Storage is deliberately not part
//! of this module so the format can be tested on any host.

use alloc::vec;
use alloc::vec::Vec;

use crate::dungeon::{
    AutoPickup, CharacterClass, Chest, ClassPath, DisplayOptions, DungeonState, FontChoice, FoodStack, Gear, God, Item, ItemKind, Keymap, PotionStack, ScrollStack, NAMED_MONSTERS, Monster, MonsterKind, AUTOPICKUP_MAX, SCROLL_LABELS, SLOT_COUNT, MAX_CARRY, H, W,
};
use crate::legendary::LEGENDS;
use crate::mythic_items::MYTH_ITEMS;
use crate::plotlines::{self, PlotSite, PlotSiteKind, ThreadSlot};
use crate::rng::GameRng;

const MAGIC: &[u8; 4] = b"RSRV";
const VERSION: u16 = 37;
const HEADER_LEN: usize = 18;
const MAX_PAYLOAD: usize = 128 * 1024;

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn push_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn push_i32(out: &mut Vec<u8>, value: i32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn blessing_code(blessing: Option<God>) -> u8 {
    blessing.map(|god| god as u8 + 1).unwrap_or(0)
}

fn decode_blessing(code: u8) -> Option<Option<God>> {
    if code == 0 {
        Some(None)
    } else {
        Some(Some(God::from_u8(code - 1)?))
    }
}

pub fn encode(state: &DungeonState) -> Vec<u8> {
    let mut payload = Vec::new();
    push_u64(&mut payload, state.seed);
    push_u32(&mut payload, state.depth);
    push_u32(&mut payload, state.unique_mask);
    push_u16(&mut payload, state.mythic_mask.len() as u16);
    for word in &state.mythic_mask {
        push_u64(&mut payload, *word);
    }
    push_u16(&mut payload, state.named_mask);
    push_u64(&mut payload, state.encountered_kinds);
    push_u16(&mut payload, state.encountered_names);
    push_u16(&mut payload, state.encountered_legends.len() as u16);
    for id in &state.encountered_legends {
        push_u16(&mut payload, *id);
    }
    payload.push(state.speed);
    payload.push(state.class as u8);
    payload.push(state.class_path.map(|path| path as u8).unwrap_or(0));
    payload.push(state.god as u8);
    push_u16(&mut payload, state.pray_cooldown);
    push_i32(&mut payload, state.god_standing);
    push_u32(&mut payload, state.level);
    push_u64(&mut payload, state.turn);
    payload.push(state.px as u8);
    payload.push(state.py as u8);
    push_i32(&mut payload, state.hit_points);
    push_i32(&mut payload, state.mana);
    push_i32(&mut payload, state.strength);
    push_i32(&mut payload, state.dexterity);
    push_i32(&mut payload, state.constitution);
    push_i32(&mut payload, state.intelligence);
    push_i32(&mut payload, state.wisdom);
    push_i32(&mut payload, state.charisma);
    push_i32(&mut payload, state.xp);
    push_u32(&mut payload, state.money);
    payload.push(state.potion_stacks.len() as u8);
    for stack in &state.potion_stacks {
        payload.push(stack.kind as u8);
        push_u16(&mut payload, stack.count);
        payload.push(stack.letter);
        push_u16(&mut payload, stack.myth_id);
    }
    payload.push(state.scrolls_identified);
    payload.extend_from_slice(&state.scroll_labels);
    payload.push(state.scroll_stacks.len() as u8);
    for stack in &state.scroll_stacks {
        payload.push(stack.kind as u8);
        push_u16(&mut payload, stack.count);
        payload.push(stack.letter);
    }
    push_i32(&mut payload, state.satiety);
    payload.push(state.food_stacks.len() as u8);
    for stack in &state.food_stacks {
        payload.push(stack.kind as u8);
        push_u16(&mut payload, stack.count);
        payload.push(stack.letter);
        push_u16(&mut payload, stack.myth_id);
    }
    payload.push(state.poisoned_turns);
    payload.push(state.diseased as u8);
    payload.push(state.shield_turns);
    payload.push(state.divine_ward_turns);
    payload.push(state.bless_turns);
    payload.push(state.light_spell_turns);
    payload.push(state.path_buff_turns);
    payload.push(state.path_cooldown);
    push_u64(&mut payload, state.rng.state());
    push_u16(&mut payload, state.tiles.len() as u16);
    payload.extend_from_slice(&state.tiles);
    push_u16(&mut payload, state.explored.len() as u16);
    payload.extend(state.explored.iter().map(|&e| e as u8));
    push_u16(&mut payload, state.lit.len() as u16);
    payload.extend(state.lit.iter().map(|&l| l as u8));
    push_u16(&mut payload, state.monsters.len() as u16);
    for monster in &state.monsters {
        payload.push(monster.kind as u8);
        payload.push(monster.x as u8);
        payload.push(monster.y as u8);
        push_i32(&mut payload, monster.hp);
        push_i32(&mut payload, monster.max_hp);
        push_i32(&mut payload, monster.attack);
        push_u16(&mut payload, monster.energy);
        payload.push(monster.sleep_turns);
        payload.push(monster.curse_turns);
        payload.push(monster.friendly as u8);
        payload.push(monster.name_id);
        push_u16(&mut payload, monster.legend_id);
    }
    push_u16(&mut payload, state.items.len() as u16);
    for item in &state.items {
        payload.push(item.kind as u8);
        payload.push(item.x as u8);
        payload.push(item.y as u8);
        push_u16(&mut payload, item.amount);
        payload.push(item.bonus);
        payload.push(item.bonus_known as u8);
        payload.push(item.unique);
        push_u16(&mut payload, item.myth_id);
        payload.push(blessing_code(item.blessing));
    }
    push_u16(&mut payload, state.hidden_items.len() as u16);
    for item in &state.hidden_items {
        payload.push(item.kind as u8);
        payload.push(item.x as u8);
        payload.push(item.y as u8);
        push_u16(&mut payload, item.amount);
        payload.push(item.bonus);
        payload.push(item.bonus_known as u8);
        payload.push(item.unique);
        push_u16(&mut payload, item.myth_id);
        payload.push(blessing_code(item.blessing));
    }
    push_u16(&mut payload, state.chests.len() as u16);
    for chest in &state.chests {
        payload.push(chest.x as u8);
        payload.push(chest.y as u8);
        payload.push(chest.contents.len() as u8);
        for item in &chest.contents {
            payload.push(item.kind as u8);
            payload.push(item.x as u8);
            payload.push(item.y as u8);
            push_u16(&mut payload, item.amount);
            payload.push(item.bonus);
            payload.push(item.bonus_known as u8);
            payload.push(item.unique);
            push_u16(&mut payload, item.myth_id);
            payload.push(blessing_code(item.blessing));
        }
    }
    push_u16(&mut payload, state.inventory.len() as u16);
    for gear in &state.inventory {
        payload.push(gear.kind as u8);
        payload.push(gear.bonus);
        payload.push(gear.bonus_known as u8);
        payload.push(gear.letter);
        payload.push(gear.unique);
        push_u16(&mut payload, gear.myth_id);
        payload.push(blessing_code(gear.blessing));
    }
    for slot in 0..SLOT_COUNT {
        match state.equipment[slot] {
            Some(gear) => {
                payload.push(1);
                payload.push(gear.kind as u8);
                payload.push(gear.bonus);
                payload.push(gear.bonus_known as u8);
                payload.push(gear.letter);
                payload.push(gear.unique);
                push_u16(&mut payload, gear.myth_id);
                payload.push(blessing_code(gear.blessing));
            }
            None => {
                payload.push(0);
                payload.push(0);
                payload.push(0);
                payload.push(0);
                payload.push(0);
                payload.push(0);
                push_u16(&mut payload, 0);
                payload.push(0);
            }
        }
    }
    payload.push(state.threads.len() as u8);
    for thread in &state.threads {
        payload.push(thread.id);
        payload.push(thread.stage);
        payload.push(thread.branch);
        payload.push(thread.flags);
        payload.extend_from_slice(&thread.sites);
    }
    payload.push(state.plot_sites.len() as u8);
    for site in &state.plot_sites {
        payload.push(site.x as u8);
        payload.push(site.y as u8);
        payload.push(site.kind as u8);
    }
    let start = state.message_shown.min(state.messages.len());
    let visible = &state.messages[start..];
    push_u16(&mut payload, visible.len().min(u16::MAX as usize) as u16);
    for message in visible.iter().take(u16::MAX as usize) {
        let bytes = &message[..message.len().min(u16::MAX as usize)];
        push_u16(&mut payload, bytes.len() as u16);
        payload.extend_from_slice(bytes);
    }

    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(MAGIC);
    push_u16(&mut out, VERSION);
    push_u32(&mut out, payload.len() as u32);
    push_u64(&mut out, checksum(&payload));
    out.extend_from_slice(&payload);
    out
}

/// Whether `bytes` is a save written by a different version of the format, as
/// opposed to a damaged one.
pub fn is_other_version(bytes: &[u8]) -> bool {
    bytes.len() >= HEADER_LEN
        && bytes.starts_with(MAGIC)
        && bytes[4..6] != VERSION.to_le_bytes()
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(len)?;
        let slice = self.bytes.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        let b = self.take(4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u64(&mut self) -> Option<u64> {
        let b = self.take(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        Some(u64::from_le_bytes(a))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(self.u32()? as i32)
    }
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
}

pub fn decode(bytes: &[u8]) -> Option<DungeonState> {
    let mut r = Reader { bytes, pos: 0 };
    if r.take(4)? != MAGIC || r.u16()? != VERSION {
        return None;
    }
    let len = r.u32()? as usize;
    let expected = r.u64()?;
    if len > MAX_PAYLOAD || len != r.remaining() {
        return None;
    }
    let payload = r.take(len)?;
    if checksum(payload) != expected {
        return None;
    }

    let mut r = Reader { bytes: payload, pos: 0 };
    let seed = r.u64()?;
    let depth = r.u32()?;
    if depth == 0 {
        return None;
    }
    let unique_mask = r.u32()?;
    let myth_mask_len = r.u16()? as usize;
    if myth_mask_len != (MYTH_ITEMS.len() + 63) / 64 {
        return None;
    }
    let mut mythic_mask = Vec::with_capacity(myth_mask_len);
    for _ in 0..myth_mask_len {
        mythic_mask.push(r.u64()?);
    }
    let named_mask = r.u16()?;
    let encountered_kinds = r.u64()?;
    let encountered_names = r.u16()?;
    let legend_count = r.u16()? as usize;
    if legend_count > LEGENDS.len() {
        return None;
    }
    let mut encountered_legends = Vec::with_capacity(legend_count);
    for _ in 0..legend_count {
        let id = r.u16()?;
        if id == 0 || id as usize > LEGENDS.len() {
            return None;
        }
        encountered_legends.push(id);
    }
    let speed = r.u8()?;
    if speed == 0 || speed > 99 {
        return None;
    }
    let class = CharacterClass::from_u8(r.u8()?)?;
    let path_code = r.u8()?;
    let class_path = if path_code == 0 {
        None
    } else {
        let path = ClassPath::from_u8(path_code)?;
        if path.class() != class {
            return None;
        }
        Some(path)
    };
    let god = God::from_u8(r.u8()?)?;
    let pray_cooldown = r.u16()?;
    let god_standing = r.i32()?;
    let level = r.u32()?;
    if level == 0 {
        return None;
    }
    let turn = r.u64()?;
    let px = r.u8()? as usize;
    let py = r.u8()? as usize;
    if px >= W || py >= H {
        return None;
    }
    let hit_points = r.i32()?;
    let mana = r.i32()?;
    let strength = r.i32()?;
    let dexterity = r.i32()?;
    let constitution = r.i32()?;
    let intelligence = r.i32()?;
    let wisdom = r.i32()?;
    let charisma = r.i32()?;
    let xp = r.i32()?;
    let money = r.u32()?;
    let stack_len = r.u8()? as usize;
    if stack_len > MAX_CARRY {
        return None;
    }
    let mut potion_stacks = Vec::with_capacity(stack_len);
    for _ in 0..stack_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        if !kind.is_potion() {
            return None;
        }
        let count = r.u16()?;
        if count == 0 {
            return None;
        }
        let letter = r.u8()?;
        let myth_id = r.u16()?;
        if myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        potion_stacks.push(PotionStack { kind, count, letter, myth_id });
    }
    let scrolls_identified = r.u8()?;
    if scrolls_identified & !0b1_1111 != 0 {
        return None;
    }
    let mut scroll_labels = [0u8; 5];
    for index in 0..scroll_labels.len() {
        let label = r.u8()?;
        if label as usize >= SCROLL_LABELS.len() {
            return None;
        }
        for earlier in &scroll_labels[..index] {
            if *earlier == label {
                return None;
            }
        }
        scroll_labels[index] = label;
    }
    let scroll_len = r.u8()? as usize;
    if scroll_len > MAX_CARRY {
        return None;
    }
    let mut scroll_stacks = Vec::with_capacity(scroll_len);
    for _ in 0..scroll_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        if !kind.is_scroll() {
            return None;
        }
        let count = r.u16()?;
        if count == 0 {
            return None;
        }
        let letter = r.u8()?;
        scroll_stacks.push(ScrollStack { kind, count, letter });
    }
    let satiety = r.i32()?;
    let food_len = r.u8()? as usize;
    if food_len > MAX_CARRY {
        return None;
    }
    let mut food_stacks = Vec::with_capacity(food_len);
    for _ in 0..food_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        let count = r.u16()?;
        if count == 0 {
            return None;
        }
        let letter = r.u8()?;
        let myth_id = r.u16()?;
        if myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        if myth_id == 0 {
            if !kind.is_food() {
                return None;
            }
        } else {
            let def = MYTH_ITEMS.get(myth_id as usize - 1)?;
            if !def.food || !kind.is_potion() {
                return None;
            }
        }
        food_stacks.push(FoodStack { kind, count, letter, myth_id });
    }
    let poisoned_turns = r.u8()?;
    let diseased = r.u8()? != 0;
    let shield_turns = r.u8()?;
    let divine_ward_turns = r.u8()?;
    let bless_turns = r.u8()?;
    let light_spell_turns = r.u8()?;
    let path_buff_turns = r.u8()?;
    let path_cooldown = r.u8()?;
    let rng = GameRng::from_state(r.u64()?);

    let tile_len = r.u16()? as usize;
    if tile_len != W * H {
        return None;
    }
    let tiles = r.take(tile_len)?.to_vec();
    let explored_len = r.u16()? as usize;
    if explored_len != W * H {
        return None;
    }
    let explored: Vec<bool> = r.take(explored_len)?.iter().map(|&b| b != 0).collect();
    let lit_len = r.u16()? as usize;
    if lit_len != W * H {
        return None;
    }
    let lit: Vec<bool> = r.take(lit_len)?.iter().map(|&b| b != 0).collect();

    let monster_len = r.u16()? as usize;
    if monster_len > W * H {
        return None;
    }
    let mut monsters = Vec::with_capacity(monster_len);
    for _ in 0..monster_len {
        let kind = MonsterKind::from_u8(r.u8()?)?;
        let x = r.u8()? as usize;
        let y = r.u8()? as usize;
        if x >= W || y >= H {
            return None;
        }
        let hp = r.i32()?;
        let max_hp = r.i32()?;
        let attack = r.i32()?;
        let energy = r.u16()?;
        let sleep_turns = r.u8()?;
        let curse_turns = r.u8()?;
        let friendly = r.u8()? != 0;
        let name_id = r.u8()?;
        if name_id as usize > NAMED_MONSTERS.len() {
            return None;
        }
        let legend_id = r.u16()?;
        if legend_id as usize > LEGENDS.len() {
            return None;
        }
        monsters.push(Monster { x, y, hp, max_hp, attack, energy, name_id, legend_id, sleep_turns, curse_turns, friendly, kind });
    }

    let item_len = r.u16()? as usize;
    if item_len > W * H {
        return None;
    }
    let mut items = Vec::with_capacity(item_len);
    for _ in 0..item_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        let x = r.u8()? as usize;
        let y = r.u8()? as usize;
        if x >= W || y >= H {
            return None;
        }
        let amount = r.u16()?;
        let bonus = r.u8()?;
        let bonus_known = r.u8()? != 0;
        let unique = r.u8()?;
        let myth_id = r.u16()?;
        let blessing = decode_blessing(r.u8()?)?;
        if bonus > 6 || myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        items.push(Item { x, y, kind, amount, bonus, unique, myth_id, blessing, bonus_known });
    }

    let hidden_len = r.u16()? as usize;
    if hidden_len > W * H {
        return None;
    }
    let mut hidden_items = Vec::with_capacity(hidden_len);
    for _ in 0..hidden_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        let x = r.u8()? as usize;
        let y = r.u8()? as usize;
        if x >= W || y >= H {
            return None;
        }
        let amount = r.u16()?;
        let bonus = r.u8()?;
        let bonus_known = r.u8()? != 0;
        let unique = r.u8()?;
        let myth_id = r.u16()?;
        let blessing = decode_blessing(r.u8()?)?;
        if bonus > 6 || myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        hidden_items.push(Item { x, y, kind, amount, bonus, unique, myth_id, blessing, bonus_known });
    }

    let chest_len = r.u16()? as usize;
    if chest_len > W * H {
        return None;
    }
    let mut chests = Vec::with_capacity(chest_len);
    for _ in 0..chest_len {
        let x = r.u8()? as usize;
        let y = r.u8()? as usize;
        if x >= W || y >= H {
            return None;
        }
        let contents_len = r.u8()? as usize;
        if contents_len == 0 || contents_len > 3 {
            return None;
        }
        let mut contents = Vec::with_capacity(contents_len);
        for _ in 0..contents_len {
            let kind = ItemKind::from_u8(r.u8()?)?;
            let item_x = r.u8()? as usize;
            let item_y = r.u8()? as usize;
            if item_x >= W || item_y >= H {
                return None;
            }
            let amount = r.u16()?;
            let bonus = r.u8()?;
            let bonus_known = r.u8()? != 0;
            let unique = r.u8()?;
            let myth_id = r.u16()?;
            let blessing = decode_blessing(r.u8()?)?;
            if bonus > 6 || myth_id as usize > MYTH_ITEMS.len() {
                return None;
            }
            contents.push(Item {
                x: item_x,
                y: item_y,
                kind,
                amount,
                bonus,
                unique,
                myth_id,
                blessing,
                bonus_known,
            });
        }
        chests.push(Chest { x, y, contents });
    }

    let inv_len = r.u16()? as usize;
    if inv_len > MAX_CARRY {
        return None;
    }
    let mut inventory = Vec::with_capacity(inv_len);
    for _ in 0..inv_len {
        let kind = ItemKind::from_u8(r.u8()?)?;
        let bonus = r.u8()?;
        let bonus_known = r.u8()? != 0;
        let letter = r.u8()?;
        let unique = r.u8()?;
        let myth_id = r.u16()?;
        let blessing = decode_blessing(r.u8()?)?;
        if bonus > 6 || myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        let mut gear = Gear::with_bonus(kind, bonus);
        gear.bonus_known = bonus_known;
        gear.letter = letter;
        gear.unique = unique;
        gear.myth_id = myth_id;
        gear.blessing = blessing;
        inventory.push(gear);
    }
    let mut equipment = [None; SLOT_COUNT];
    for slot in &mut equipment {
        let present = r.u8()?;
        let kind = r.u8()?;
        let bonus = r.u8()?;
        let bonus_known = r.u8()? != 0;
        let letter = r.u8()?;
        let unique = r.u8()?;
        let myth_id = r.u16()?;
        let blessing = decode_blessing(r.u8()?)?;
        if bonus > 6 || myth_id as usize > MYTH_ITEMS.len() {
            return None;
        }
        if present != 0 {
            let mut gear = Gear::with_bonus(ItemKind::from_u8(kind)?, bonus);
            gear.bonus_known = bonus_known;
            gear.letter = letter;
            gear.unique = unique;
            gear.myth_id = myth_id;
            gear.blessing = blessing;
            *slot = Some(gear);
        }
    }
    let thread_len = r.u8()? as usize;
    if thread_len > plotlines::MAX_THREADS {
        return None;
    }
    let mut threads = Vec::with_capacity(thread_len);
    for _ in 0..thread_len {
        let thread = ThreadSlot {
            id: r.u8()?,
            stage: r.u8()?,
            branch: r.u8()?,
            flags: r.u8()?,
            sites: [r.u8()?, r.u8()?, r.u8()?, r.u8()?],
        };
        if !thread.is_valid() || threads.iter().any(|existing: &ThreadSlot| existing.id == thread.id) {
            return None;
        }
        threads.push(thread);
    }
    let site_len = r.u8()? as usize;
    if site_len > W * H {
        return None;
    }
    let mut plot_sites = Vec::with_capacity(site_len);
    for _ in 0..site_len {
        let x = r.u8()? as usize;
        let y = r.u8()? as usize;
        if x >= W || y >= H {
            return None;
        }
        let kind = PlotSiteKind::from_u8(r.u8()?)?;
        if plot_sites
            .iter()
            .any(|site: &PlotSite| site.x == x && site.y == y)
        {
            return None;
        }
        plot_sites.push(PlotSite { x, y, kind });
    }
    let message_count = r.u16()? as usize;
    if message_count > 64 {
        return None;
    }
    let mut messages = Vec::with_capacity(message_count);
    for _ in 0..message_count {
        let len = r.u16()? as usize;
        messages.push(r.take(len)?.to_vec());
    }
    if r.remaining() != 0 {
        return None;
    }

    Some(DungeonState {
        tiles,
        explored,
        lit,
        px,
        py,
        hit_points,
        mana,
        strength,
        dexterity,
        constitution,
        intelligence,
        wisdom,
        charisma,
        xp,
        monsters,
        options: DisplayOptions::default(),
        font_dirty: true,
        keymap_dirty: true,
        seed,
        depth,
        unique_mask,
        mythic_mask,
        named_mask,
        encountered_kinds,
        encountered_names,
        encountered_legends,
        monster_page: 0,
        speed,
        class,
        class_path,
        god,
        god_standing,
        pray_cooldown,
        level,
        choosing_class: false,
        choosing_path: class_path.is_none() && level >= 10,
        turn,
        rng,
        items,
        hidden_items,
        chests,
        threads,
        plot_sites,
        inventory,
        potion_stacks,
        scroll_stacks,
        scrolls_identified,
        scroll_labels,
        food_stacks,
        satiety,
        poisoned_turns,
        diseased,
        shield_turns,
        divine_ward_turns,
        bless_turns,
        light_spell_turns,
        path_buff_turns,
        path_cooldown,
        equipment,
        money,
        item_prompt: None,
        pickup_list: false,
        monster_list: false,
        spell_help_open: false,
        pickup_edit: None,
        money_drop_input: None,
        debug_log: Vec::new(),
        message_serial: 0,
        action_serial: 0,
        messages,
        message_shown: 0,
        message_line_offset: 0,
        command_buf: Vec::new(),
        confirm_quit: false,
        save_quit_prompt: false,
        startup_save_checked: true,
        startup_reload_prompt: None,
        look_cursor: None,
        fire_mode: false,
        autorunning: false,
        pending_path_spell: 0,
    })
}

const OPTIONS_MAGIC: &[u8; 4] = b"RSVO";
const OPTIONS_VERSION: u8 = 2;

/// Encode the persistent subset of display options (layout/menu state is
/// deliberately omitted).
pub(crate) fn encode_options(options: &DisplayOptions) -> Vec<u8> {
    let font = match options.font {
        FontChoice::Regular8x8 => 0,
        FontChoice::Bold8x8 => 1,
        FontChoice::Regular9x14 => 2,
    };
    let keymap = match options.keymap {
        Keymap::No => 0,
        Keymap::En => 1,
    };
    let pickup_chars = options.autopickup.chars();
    let mut body = vec![
        font,
        options.graphical_tiles as u8,
        options.color as u8,
        keymap,
        options.autopickup.mode(),
        pickup_chars.len() as u8,
    ];
    body.extend_from_slice(pickup_chars);
    let mut out = Vec::with_capacity(5 + body.len() + 8);
    out.extend_from_slice(OPTIONS_MAGIC);
    out.push(OPTIONS_VERSION);
    out.extend_from_slice(&body);
    push_u64(&mut out, checksum(&body));
    out
}

/// Decode persistent options into `options`, leaving transient menu state
/// closed. Returns false and leaves the target untouched if invalid.
pub(crate) fn decode_options(bytes: &[u8], options: &mut DisplayOptions) -> bool {
    if bytes.len() < 19 || &bytes[..4] != OPTIONS_MAGIC || bytes[4] != OPTIONS_VERSION {
        return false;
    }
    let body = &bytes[5..bytes.len() - 8];
    let mut sum = [0u8; 8];
    sum.copy_from_slice(&bytes[bytes.len() - 8..]);
    if body.len() < 6 || checksum(body) != u64::from_le_bytes(sum) {
        return false;
    }
    let font = match FontChoice::from_u8(body[0]) {
        Some(font) => font,
        None => return false,
    };
    let keymap = match Keymap::from_u8(body[3]) {
        Some(keymap) => keymap,
        None => return false,
    };
    let pickup_len = body[5] as usize;
    if pickup_len > AUTOPICKUP_MAX || body.len() != 6 + pickup_len {
        return false;
    }
    let autopickup = match AutoPickup::from_parts(body[4], &body[6..]) {
        Some(pickup) => pickup,
        None => return false,
    };
    options.font = font;
    options.graphical_tiles = body[1] != 0;
    options.color = body[2] != 0;
    options.keymap = keymap;
    options.autopickup = autopickup;
    options.menu_open = false;
    options.inventory_open = false;
    options.help_open = false;
    options.debug_open = false;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::GearSlot;

    #[test]
    fn round_trip_preserves_world() {
        let mut state = DungeonState::new_with_seed(0x1234);
        state.hit_points = 13;
        state.px = 5;
        state.py = 6;
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 3,
            letter: b'c',
            myth_id: 0,
        });
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::CurePoisonPotion,
            count: 2,
            letter: b'p',
            myth_id: 0,
        });
        state.poisoned_turns = 4;
        state.diseased = true;
        state.money = 42;
        state.wisdom = 15;
        state.charisma = 13;
        state.class = CharacterClass::Paladin;
        state.level = 4;
        state.speed = 14;
        let mut helmet = Gear::with_bonus(ItemKind::IronHelmet, 3);
        helmet.letter = b'a';
        state.equipment[4] = Some(helmet);
        let mut armor = Gear::with_bonus(ItemKind::GoblinArmor, 2);
        armor.bonus_known = false;
        armor.letter = b'b';
        state.equipment[5] = Some(armor);
        state.items.push(Item {
            blessing: None,
            x: 2,
            y: 2,
            kind: ItemKind::ChainMail,
            amount: 0,
            bonus: 2,
            unique: 0,
            myth_id: 0,
            bonus_known: true,
        });
        state.hidden_items.push(Item {
            blessing: None,
            x: 4,
            y: 5,
            kind: ItemKind::Potion,
            amount: 0,
            bonus: 0,
            unique: 0,
            myth_id: 0,
            bonus_known: false,
        });
        state.chests.push(Chest {
            x: 6,
            y: 7,
            contents: vec![
                Item {
                    blessing: None,
                    x: 6,
                    y: 7,
                    kind: ItemKind::Gold,
                    amount: 11,
                    bonus: 0,
                    unique: 0,
                    myth_id: 0,
                    bonus_known: false,
                },
                Item {
                    blessing: None,
                    x: 6,
                    y: 7,
                    kind: ItemKind::FoodApple,
                    amount: 0,
                    bonus: 0,
                    unique: 0,
                    myth_id: 0,
                    bonus_known: false,
                },
            ],
        });
        let mut focus = Gear::new(ItemKind::RingOfFocus);
        focus.letter = b'r';
        state.inventory.push(focus);
        let mut rapier = Gear::unique_gear(1).unwrap();
        rapier.letter = b'q';
        state.inventory.push(rapier);
        state.unique_mask = (1u32 << 25) | 1;
        state.threads = vec![
            ThreadSlot {
                id: plotlines::LAST_SURVEY_ID,
                stage: plotlines::STAGE_MIDDLE,
                branch: plotlines::SURVEY_BRANCH_KIT,
                flags: 0,
                sites: [1, 4, 6, 0],
            },
            ThreadSlot {
                id: plotlines::EMPTY_SEAT_ID,
                stage: plotlines::STAGE_MIDDLE,
                branch: 0,
                flags: plotlines::SEAT_PROOF_LARDER | plotlines::SEAT_PROOF_CELLAR,
                sites: [4, 5, 6, 9],
            },
        ];
        state.plot_sites.clear();
        state.plot_sites.push(PlotSite {
            x: 12,
            y: 9,
            kind: PlotSiteKind::BlankSpot,
        });
        state.rng.next_u64();
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.seed, state.seed);
        assert_eq!(loaded.depth, state.depth);
        assert_eq!(loaded.turn, state.turn);
        assert_eq!((loaded.px, loaded.py), (5, 6));
        assert_eq!(loaded.hit_points, 13);
        assert_eq!(loaded.rng.state(), state.rng.state());
        assert_eq!(loaded.tiles, state.tiles);
        assert_eq!(loaded.lit, state.lit);
        assert_eq!(loaded.monsters.len(), state.monsters.len());
        assert_eq!(loaded.inventory, state.inventory);
        assert_eq!(loaded.potion_stacks.len(), 2);
        assert_eq!(loaded.potion_stacks[1].kind, ItemKind::CurePoisonPotion);
        assert_eq!(loaded.potion_stacks[1].count, 2);
        assert_eq!(loaded.money, 42);
        assert_eq!(loaded.wisdom, 15);
        assert_eq!(loaded.charisma, 13);
        assert_eq!(loaded.class, CharacterClass::Paladin);
        assert_eq!(loaded.level, 4);
        assert_eq!(loaded.speed, 14);
        assert_eq!(loaded.equipment, state.equipment);
        assert_eq!(loaded.equipment[4].unwrap().bonus, 3);
        assert!(loaded.equipment[4].unwrap().bonus_known);
        assert_eq!(loaded.equipment[4].unwrap().letter, b'a');
        assert_eq!(loaded.equipment[5].unwrap().letter, b'b');
        assert!(!loaded.equipment[5].unwrap().bonus_known);
        assert_eq!(loaded.items.len(), state.items.len());
        assert_eq!(loaded.hidden_items, state.hidden_items);
        assert_eq!(loaded.chests, state.chests);
        assert!(loaded.items.last().unwrap().bonus_known);
        assert_eq!(loaded.items.last().unwrap().bonus, 2);
        assert_eq!(loaded.inventory[0].kind, ItemKind::RingOfFocus);
        assert_eq!(loaded.inventory.last().unwrap().unique, 1);
        assert_eq!(loaded.inventory.last().unwrap().name(), "Restbringer");
        assert_eq!(loaded.inventory.last().unwrap().letter, b'q');
        assert_eq!(loaded.unique_mask, (1u32 << 25) | 1);
        assert_eq!(loaded.potion_stacks[0].letter, b'c');
        assert_eq!(loaded.potion_stacks[1].letter, b'p');
        assert_eq!(loaded.poisoned_turns, 4);
        assert!(loaded.diseased);
        assert_eq!(loaded.threads, state.threads);
        assert_eq!(loaded.plot_sites, state.plot_sites);
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn other_versions_are_told_apart_from_corruption() {
        let mut bytes = encode(&DungeonState::new_with_seed(5));
        assert!(!is_other_version(&bytes));
        bytes[4..6].copy_from_slice(&(VERSION - 1).to_le_bytes());
        assert!(decode(&bytes).is_none());
        assert!(is_other_version(&bytes));
        assert!(!is_other_version(b"RSRV"));
        assert!(!is_other_version(&[0; 64]));
    }

    #[test]
    fn rejects_corruption_and_truncation() {
        let state = DungeonState::new_with_seed(9);
        let bytes = encode(&state);
        let mut bad = bytes.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0x55;
        assert!(decode(&bad).is_none());
        assert!(decode(&bytes[..bytes.len() - 3]).is_none());
        assert!(decode(b"not a save").is_none());
    }
    #[test]
    fn options_round_trip_and_default_keymap_is_no() {
        let mut options = DisplayOptions::default();
        assert_eq!(options.keymap, Keymap::No);
        options.graphical_tiles = false;
        options.keymap = Keymap::En;
        options.autopickup = AutoPickup::from_text(b"!$");
        let bytes = encode_options(&options);
        let mut loaded = DisplayOptions::default();
        assert!(decode_options(&bytes, &mut loaded));
        assert!(!loaded.graphical_tiles);
        assert_eq!(loaded.keymap, Keymap::En);
        assert_eq!(loaded.autopickup, AutoPickup::from_text(b"!$"));
        assert_eq!(loaded.autopickup.chars(), b"!$");
        let mut bad = bytes.clone();
        bad[6] ^= 1;
        let mut untouched = DisplayOptions::default();
        assert!(!decode_options(&bad, &mut untouched));
        assert_eq!(untouched.keymap, Keymap::No);
    }

    #[test]
    fn round_trip_preserves_wizard_mana() {
        let mut state = DungeonState::new_with_seed(0x77aa);
        state.select_class(CharacterClass::Wizard);
        state.mana = state.max_mana() - 5;
        let before = state.mana;
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.class, CharacterClass::Wizard);
        assert_eq!(loaded.mana, before);
        assert_eq!(loaded.max_mana(), state.max_mana());
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn round_trip_preserves_spell_buffs_and_monster_sleep() {
        let mut state = DungeonState::new_with_seed(0x8899);
        state.select_class(CharacterClass::Cleric);
        state.select_path(ClassPath::Bishop);
        state.level = 10;
        state.shield_turns = 1;
        state.divine_ward_turns = 2;
        state.bless_turns = 3;
        state.light_spell_turns = 4;
        state.path_buff_turns = 5;
        state.path_cooldown = 3;
        state.god = God::Quetzalcoatl;
        state.god_standing = -15;
        state.pray_cooldown = 123;
        state.monsters.clear();
        state.monsters.push(Monster {
            x: 5,
            y: 5,
            hp: 10,
            max_hp: 10,
            attack: 1,
            energy: 0,
            sleep_turns: 7,
            curse_turns: 4,
            friendly: true,
            name_id: 0,
            legend_id: 0,
            kind: MonsterKind::Goblin,
        });
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.class_path, Some(ClassPath::Bishop));
        assert_eq!(loaded.class_title(), "Bishop");
        assert_eq!(loaded.shield_turns, 1);
        assert_eq!(loaded.divine_ward_turns, 2);
        assert_eq!(loaded.bless_turns, 3);
        assert_eq!(loaded.light_spell_turns, 4);
        assert_eq!(loaded.path_buff_turns, 5);
        assert_eq!(loaded.path_cooldown, 3);
        assert_eq!(loaded.god, God::Quetzalcoatl);
        assert_eq!(loaded.god_standing, -15);
        assert_eq!(loaded.pray_cooldown, 123);
        assert_eq!(loaded.monsters[0].sleep_turns, 7);
        assert_eq!(loaded.monsters[0].curse_turns, 4);
        assert!(loaded.monsters[0].friendly);
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn round_trip_preserves_weapon_blessings() {
        let mut state = DungeonState::new_with_seed(0xabcc);
        state.items.clear();
        state.inventory.clear();
        state.items.push(Item {
            x: 2,
            y: 3,
            kind: ItemKind::IronLongsword,
            amount: 0,
            bonus: 1,
            unique: 0,
            myth_id: 0,
            blessing: Some(God::Zeus),
            bonus_known: true,
        });
        let mut inventory_weapon = Gear::new(ItemKind::Rapier);
        inventory_weapon.letter = b'a';
        inventory_weapon.blessing = Some(God::Brigid);
        state.inventory.push(inventory_weapon);
        let mut equipped_weapon = Gear::new(ItemKind::IronLongsword);
        equipped_weapon.blessing = Some(God::Odin);
        state.equipment[GearSlot::RightHand.index()] = Some(equipped_weapon);
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.items[0].blessing, Some(God::Zeus));
        assert_eq!(loaded.inventory[0].blessing, Some(God::Brigid));
        assert_eq!(
            loaded.equipment[GearSlot::RightHand.index()]
                .unwrap()
                .blessing,
            Some(God::Odin)
        );
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn round_trip_preserves_new_classes_and_paths() {
        for (class, path) in [
            (CharacterClass::Ranger, ClassPath::Hunter),
            (CharacterClass::Ranger, ClassPath::Beastmaster),
            (CharacterClass::Bard, ClassPath::Minstrel),
            (CharacterClass::Bard, ClassPath::Swordsinger),
            (CharacterClass::Druid, ClassPath::Shapeshifter),
            (CharacterClass::Druid, ClassPath::GroveWarden),
        ] {
            let mut state = DungeonState::new_with_seed(0x5511);
            state.select_class(class);
            state.level = 10;
            state.select_path(path);
            state.mana = state.max_mana() / 2;
            let bytes = encode(&state);
            let loaded = decode(&bytes).expect("valid save");
            assert_eq!(loaded.class, class);
            assert_eq!(loaded.class_path, Some(path));
            assert_eq!(loaded.class_title(), path.label());
            assert_eq!(loaded.mana, state.mana);
            assert_eq!(encode(&loaded), bytes);
        }
    }

    #[test]
    fn round_trip_preserves_mythic_items() {
        let mut state = DungeonState::new_with_seed(0x5678);
        state.items.clear();
        state.inventory.clear();
        state.potion_stacks.clear();
        let aegis = MYTH_ITEMS.iter().position(|def| def.name == "Aegis").unwrap() as u16 + 1;
        let aether = MYTH_ITEMS.iter().position(|def| def.name == "Aether").unwrap() as u16 + 1;
        let mut gear = Gear::myth_gear(aegis).unwrap();
        gear.letter = b'a';
        state.inventory.push(gear);
        state.items.push(Item {
            blessing: None,
            x: 3,
            y: 4,
            kind: ItemKind::TowerShield,
            amount: 0,
            bonus: 3,
            unique: 0,
            myth_id: aegis,
            bonus_known: false,
        });
        state.potion_stacks.push(PotionStack {
            kind: ItemKind::Potion,
            count: 1,
            letter: b'b',
            myth_id: aether,
        });
        state.mythic_mask[0] = 0x8000_0000_0000_0001;
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.inventory[0].myth_id, aegis);
        assert_eq!(loaded.inventory[0].name(), "Aegis");
        assert_eq!(loaded.items[0].myth_id, aegis);
        assert_eq!(loaded.potion_stacks[0].myth_id, aether);
        assert_eq!(loaded.potion_stacks[0].name(), "Aether");
        assert_eq!(loaded.mythic_mask, state.mythic_mask);
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn round_trip_preserves_scroll_stacks_and_identification() {
        let mut state = DungeonState::new_with_seed(0x99aa);
        state.scroll_stacks.clear();
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantArmor,
            count: 2,
            letter: b'b',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyArmor,
            count: 1,
            letter: b'c',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollEnchantWeapon,
            count: 1,
            letter: b'd',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollDestroyWeapon,
            count: 1,
            letter: b'e',
        });
        state.scroll_stacks.push(ScrollStack {
            kind: ItemKind::ScrollIdentify,
            count: 2,
            letter: b'f',
        });
        state.scrolls_identified = 0b1_1111;
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.scroll_stacks, state.scroll_stacks);
        assert_eq!(loaded.scrolls_identified, 0b1_1111);
        assert_eq!(loaded.scroll_labels, state.scroll_labels);
        assert_eq!(encode(&loaded), bytes);
    }

    #[test]
    fn round_trip_preserves_food_and_hunger() {
        let mut state = DungeonState::new_with_seed(0x55aa);
        state.food_stacks.clear();
        state.food_stacks.push(FoodStack {
            kind: ItemKind::FoodRation,
            count: 2,
            letter: b'd',
            myth_id: 0,
        });
        state.food_stacks.push(FoodStack {
            kind: ItemKind::FoodMeat,
            count: 1,
            letter: b'e',
            myth_id: 0,
        });
        let golden_id = MYTH_ITEMS
            .iter()
            .position(|def| def.name == "Golden apple")
            .unwrap() as u16
            + 1;
        state.food_stacks.push(FoodStack {
            kind: MYTH_ITEMS[golden_id as usize - 1].base,
            count: 1,
            letter: b'f',
            myth_id: golden_id,
        });
        state.satiety = 137;
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.food_stacks, state.food_stacks);
        assert_eq!(loaded.satiety, 137);
        assert_eq!(encode(&loaded), bytes);
    }

}
