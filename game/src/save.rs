//! Versioned, checksummed save-game codec. Storage is deliberately not part
//! of this module so the format can be tested on any host.

use alloc::vec;
use alloc::vec::Vec;

use crate::dungeon::{
    Alignment, AutoPickup, Blessing, BonesRecord, ChallengeRecord, CharacterClass, Chest, ClassPath, Corpse, Deed, DisplayOptions, DungeonState, FontChoice, FoodStack, Gear, God, Item, ItemKind, Jar, JarKind, Keymap, LevelSnapshot, MonsterSpell, Note, PotionStack, RunHistory, RunRecord, ScoreEntry, ScrollStack, Shop, ShopKind, StoredStack, BOONS, BOON_COUNT, CHALLENGE_COUNT, DEED_CAP, NAMED_MONSTERS, PERKS, PERK_COUNT, Monster, MonsterKind, TALENTS, TALENT_COUNT, WORLD_FACTION_COUNT, AUTOPICKUP_MAX, NOTE_MAX, RUN_HISTORY_MAX, SCROLL_LABELS, SLOT_COUNT, MAX_CARRY, H, W,
};
use crate::legendary::LEGENDS;
use crate::mythic_items::MYTH_ITEMS;
use crate::plotlines::{self, PlotSite, PlotSiteKind, ThreadSlot};
use crate::rng::GameRng;

const MAGIC: &[u8; 4] = b"RSRV";
const VERSION: u16 = 52;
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

fn blessing_code(blessing: Blessing) -> u8 {
    let god_count = God::ALL.len() as u8;
    match blessing {
        Blessing::Uncursed => 0,
        Blessing::Blessed(god) => 1 + god as u8,
        Blessing::Cursed(god) => 1 + god_count + god as u8,
    }
}

fn decode_blessing(code: u8) -> Option<Blessing> {
    let god_count = God::ALL.len() as u8;
    match code {
        0 => Some(Blessing::Uncursed),
        value if value <= god_count => Some(Blessing::Blessed(God::from_u8(value - 1)?)),
        value if value <= god_count * 2 => {
            Some(Blessing::Cursed(God::from_u8(value - 1 - god_count)?))
        }
        _ => None,
    }
}

fn push_item(out: &mut Vec<u8>, item: &Item) {
    out.push(item.kind as u8);
    out.push(item.x as u8);
    out.push(item.y as u8);
    push_u16(out, item.amount);
    out.push(item.bonus);
    out.push(item.bonus_known as u8);
    out.push(item.unique);
    push_u16(out, item.myth_id);
    out.push(blessing_code(item.blessing));
}

/// Bytes written by `push_gear`.
const GEAR_LEN: usize = 8;

fn push_gear(out: &mut Vec<u8>, gear: &Gear) {
    out.push(gear.kind as u8);
    out.push(gear.bonus);
    out.push(gear.bonus_known as u8);
    out.push(gear.letter);
    out.push(gear.unique);
    push_u16(out, gear.myth_id);
    out.push(blessing_code(gear.blessing));
}

fn push_monster(out: &mut Vec<u8>, monster: &Monster) {
    out.push(monster.kind as u8);
    out.push(monster.x as u8);
    out.push(monster.y as u8);
    push_i32(out, monster.hp);
    push_i32(out, monster.max_hp);
    push_i32(out, monster.attack);
    push_u16(out, monster.energy);
    out.push(monster.ability_cooldown);
    out.push(monster.intent);
    out.push(monster.windup);
    out.push(monster.sleep_turns);
    out.push(monster.curse_turns);
    out.push(monster.friendly as u8);
    out.push(monster.awareness);
    out.push(monster.name_id);
    push_u16(out, monster.legend_id);
}

fn push_shop(out: &mut Vec<u8>, shop: &Shop) {
    out.push(shop.x as u8);
    out.push(shop.y as u8);
    out.push(shop.kind as u8);
    push_u16(out, shop.stock.len() as u16);
    for item in &shop.stock {
        push_item(out, item);
    }
}

fn push_plot_sites(out: &mut Vec<u8>, sites: &[PlotSite]) {
    out.push(sites.len() as u8);
    for site in sites {
        out.push(site.x as u8);
        out.push(site.y as u8);
        out.push(site.kind as u8);
    }
}

fn push_notes(out: &mut Vec<u8>, notes: &[Note]) {
    push_u16(out, notes.len().min(512) as u16);
    for note in notes.iter().take(512) {
        out.push(note.x);
        out.push(note.y);
        let len = note.text.len().min(NOTE_MAX);
        out.push(len as u8);
        out.extend_from_slice(&note.text[..len]);
    }
}

fn push_corpses(out: &mut Vec<u8>, corpses: &[Corpse]) {
    push_u16(out, corpses.len().min(512) as u16);
    for corpse in corpses.iter().take(512) {
        out.push(corpse.x);
        out.push(corpse.y);
        out.push(corpse.kind as u8);
        out.push(corpse.meat as u8);
        push_u64(out, corpse.rot_turn);
    }
}

fn push_level_snapshot(out: &mut Vec<u8>, level: &LevelSnapshot) {
    push_u64(out, level.seed);
    push_u64(out, level.turn);
    push_u16(out, level.tiles.len() as u16);
    out.extend_from_slice(&level.tiles);
    push_u16(out, level.explored.len() as u16);
    out.extend(level.explored.iter().map(|&value| value as u8));
    push_u16(out, level.lit.len() as u16);
    out.extend(level.lit.iter().map(|&value| value as u8));
    push_u16(out, level.monsters.len() as u16);
    for monster in &level.monsters {
        push_monster(out, monster);
    }
    push_u16(out, level.items.len() as u16);
    for item in &level.items {
        push_item(out, item);
    }
    push_u16(out, level.hidden_items.len() as u16);
    for item in &level.hidden_items {
        push_item(out, item);
    }
    push_u16(out, level.chests.len() as u16);
    for chest in &level.chests {
        out.push(chest.x as u8);
        out.push(chest.y as u8);
        out.push(chest.contents.len() as u8);
        for item in &chest.contents {
            push_item(out, item);
        }
    }
    push_u16(out, level.shops.len() as u16);
    for shop in &level.shops {
        push_shop(out, shop);
    }
    push_plot_sites(out, &level.plot_sites);
    push_notes(out, &level.notes);
    push_corpses(out, &level.corpses);
}

pub fn encode(state: &DungeonState) -> Vec<u8> {
    let mut payload = Vec::new();
    push_u64(&mut payload, state.seed);
    push_u32(&mut payload, state.depth);
    push_u32(&mut payload, state.deepest_depth);
    push_u64(&mut payload, state.world_turn);
    payload.push(state.tinderbox as u8);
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
    payload.push(state.alignment as u8);
    push_i32(&mut payload, state.piety);
    payload.push(state.conducts_broken);
    payload.extend_from_slice(&state.skills);
    push_u16(&mut payload, state.skill_points);
    payload.extend_from_slice(&state.boon_ranks);
    push_u32(&mut payload, state.boon_save_depth);
    push_u32(&mut payload, state.level);
    push_u16(&mut payload, state.talent_points);
    payload.extend_from_slice(&state.talent_ranks);
    payload.push(state.prepared_actives.len().min(255) as u8);
    for &id in state.prepared_actives.iter().take(255) {
        payload.push(id);
    }
    payload.extend_from_slice(&state.talent_cooldowns);
    for reputation in state.reputation {
        push_u16(&mut payload, reputation as u16);
    }
    payload.push(state.deeds.len().min(DEED_CAP) as u8);
    for deed in state.deeds.iter().take(DEED_CAP) {
        payload.push(deed.kind);
        push_u16(&mut payload, deed.id);
        push_u16(&mut payload, deed.depth);
        push_u32(&mut payload, deed.turn);
    }
    push_u16(&mut payload, state.stash.len().min(1024) as u16);
    for item in state.stash.iter().take(1024) {
        push_item(&mut payload, item);
    }
    push_u32(&mut payload, state.recall_depth);
    push_i32(&mut payload, state.sanity);
    payload.push(state.madness_turns);
    push_u16(&mut payload, state.horror_seen.len() as u16);
    for word in &state.horror_seen {
        push_u64(&mut payload, *word);
    }
    payload.extend_from_slice(&state.perk_ranks);
    payload.push(state.active_perks);
    payload.push(state.second_wind_used as u8);
    push_u64(&mut payload, state.challenge_seed);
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
    payload.push(state.jars.len() as u8);
    for jar in &state.jars {
        payload.push(jar.kind as u8);
        payload.push(jar.capacity);
        payload.push(jar.letter);
        payload.push(jar.timer);
        payload.push(jar.contents.len() as u8);
        for stack in &jar.contents {
            payload.push(stack.kind as u8);
            push_u16(&mut payload, stack.count);
            push_u16(&mut payload, stack.myth_id);
        }
    }
    payload.push(state.poisoned_turns);
    payload.push(state.diseased as u8);
    payload.push(state.confused_turns);
    payload.push(state.blinded_turns);
    payload.push(state.stunned_turns);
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
    push_notes(&mut payload, &state.notes);
    push_corpses(&mut payload, &state.corpses);
    push_u16(&mut payload, state.monsters.len() as u16);
    for monster in &state.monsters {
        push_monster(&mut payload, monster);
    }
    push_u16(&mut payload, state.items.len() as u16);
    for item in &state.items {
        push_item(&mut payload, item);
    }
    push_u16(&mut payload, state.hidden_items.len() as u16);
    for item in &state.hidden_items {
        push_item(&mut payload, item);
    }
    push_u16(&mut payload, state.chests.len() as u16);
    for chest in &state.chests {
        payload.push(chest.x as u8);
        payload.push(chest.y as u8);
        payload.push(chest.contents.len() as u8);
        for item in &chest.contents {
            push_item(&mut payload, item);
        }
    }
    push_u16(&mut payload, state.shops.len() as u16);
    for shop in &state.shops {
        push_shop(&mut payload, shop);
    }
    push_u16(&mut payload, state.inventory.len() as u16);
    for gear in &state.inventory {
        push_gear(&mut payload, gear);
    }
    for slot in &state.equipment {
        payload.push(slot.is_some() as u8);
        match slot {
            Some(gear) => push_gear(&mut payload, gear),
            None => payload.extend_from_slice(&[0; GEAR_LEN]),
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
    push_plot_sites(&mut payload, &state.plot_sites);
    push_u16(&mut payload, state.levels.len() as u16);
    for slot in &state.levels {
        match slot {
            Some(level) => {
                payload.push(1);
                push_level_snapshot(&mut payload, level);
            }
            None => payload.push(0),
        }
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
    fn position(&mut self) -> Option<(usize, usize)> {
        let x = self.u8()? as usize;
        let y = self.u8()? as usize;
        (x < W && y < H).then_some((x, y))
    }
    fn item(&mut self) -> Option<Item> {
        let kind = ItemKind::from_u8(self.u8()?)?;
        let (x, y) = self.position()?;
        let amount = self.u16()?;
        let bonus = self.bonus()?;
        let bonus_known = self.u8()? != 0;
        let unique = self.u8()?;
        let myth_id = self.myth_id()?;
        let blessing = decode_blessing(self.u8()?)?;
        Some(Item {
            x,
            y,
            kind,
            amount,
            bonus,
            unique,
            myth_id,
            blessing,
            bonus_known,
        })
    }
    /// A count followed by that many items.
    fn items(&mut self) -> Option<Vec<Item>> {
        let len = self.u16()? as usize;
        if len > W * H {
            return None;
        }
        (0..len).map(|_| self.item()).collect()
    }
    fn gear(&mut self) -> Option<Gear> {
        let kind = ItemKind::from_u8(self.u8()?)?;
        let mut gear = Gear::with_bonus(kind, self.bonus()?);
        gear.bonus_known = self.u8()? != 0;
        gear.letter = self.u8()?;
        gear.unique = self.u8()?;
        gear.myth_id = self.myth_id()?;
        gear.blessing = decode_blessing(self.u8()?)?;
        Some(gear)
    }
    fn monster(&mut self) -> Option<Monster> {
        let kind = MonsterKind::from_u8(self.u8()?)?;
        let (x, y) = self.position()?;
        let hp = self.i32()?;
        let max_hp = self.i32()?;
        let attack = self.i32()?;
        let energy = self.u16()?;
        let ability_cooldown = self.u8()?;
        let intent = self.u8()?;
        if intent != 0 && MonsterSpell::from_id(intent - 1).is_none() {
            return None;
        }
        let windup = self.u8()?;
        if windup > 2 {
            return None;
        }
        let sleep_turns = self.u8()?;
        let curse_turns = self.u8()?;
        let friendly = self.u8()? != 0;
        let awareness = self.u8()?;
        if awareness > 2 {
            return None;
        }
        let name_id = self.u8()?;
        if name_id as usize > NAMED_MONSTERS.len() {
            return None;
        }
        let legend_id = self.u16()?;
        if legend_id as usize > LEGENDS.len() {
            return None;
        }
        Some(Monster {
            x,
            y,
            hp,
            max_hp,
            attack,
            energy,
            ability_cooldown,
            intent,
            windup,
            name_id,
            legend_id,
            sleep_turns,
            curse_turns,
            friendly,
            awareness,
            last_noise: None,
            kind,
        })
    }
    fn shop(&mut self) -> Option<Shop> {
        let (x, y) = self.position()?;
        let kind = ShopKind::from_u8(self.u8()?)?;
        let stock_len = self.u16()? as usize;
        if stock_len > 12 {
            return None;
        }
        let stock = (0..stock_len).map(|_| self.item()).collect::<Option<Vec<_>>>()?;
        Some(Shop {
            x,
            y,
            kind,
            stock,
        })
    }
    fn plot_sites(&mut self) -> Option<Vec<PlotSite>> {
        let site_len = self.u8()? as usize;
        if site_len > W * H {
            return None;
        }
        let mut sites = Vec::with_capacity(site_len);
        for _ in 0..site_len {
            let x = self.u8()? as usize;
            let y = self.u8()? as usize;
            if x >= W || y >= H {
                return None;
            }
            let kind = PlotSiteKind::from_u8(self.u8()?)?;
            if sites
                .iter()
                .any(|site: &PlotSite| site.x == x && site.y == y)
            {
                return None;
            }
            sites.push(PlotSite { x, y, kind });
        }
        Some(sites)
    }
    fn notes(&mut self) -> Option<Vec<Note>> {
        let count = self.u16()? as usize;
        if count > 512 {
            return None;
        }
        let mut notes = Vec::with_capacity(count);
        for _ in 0..count {
            let (x, y) = self.position()?;
            let len = self.u8()? as usize;
            if len > NOTE_MAX {
                return None;
            }
            let text = self.take(len)?.to_vec();
            if text.iter().any(|&byte| byte < 0x20 || byte > 0x7e) {
                return None;
            }
            notes.push(Note {
                x: x as u8,
                y: y as u8,
                text,
            });
        }
        Some(notes)
    }
    fn corpses(&mut self) -> Option<Vec<Corpse>> {
        let count = self.u16()? as usize;
        if count > 512 {
            return None;
        }
        let mut corpses = Vec::with_capacity(count);
        for _ in 0..count {
            let (x, y) = self.position()?;
            let kind = MonsterKind::from_u8(self.u8()?)?;
            let meat = ItemKind::from_u8(self.u8()?)?;
            if !meat.is_raw_meat() {
                return None;
            }
            let rot_turn = self.u64()?;
            corpses.push(Corpse {
                x: x as u8,
                y: y as u8,
                kind,
                meat,
                rot_turn,
            });
        }
        Some(corpses)
    }
    fn level_snapshot(&mut self) -> Option<LevelSnapshot> {
        let seed = self.u64()?;
        let turn = self.u64()?;
        let tile_len = self.u16()? as usize;
        if tile_len != W * H {
            return None;
        }
        let tiles = self.take(tile_len)?.to_vec();
        let explored_len = self.u16()? as usize;
        if explored_len != W * H {
            return None;
        }
        let explored: Vec<bool> =
            self.take(explored_len)?.iter().map(|&b| b != 0).collect();
        let lit_len = self.u16()? as usize;
        if lit_len != W * H {
            return None;
        }
        let lit: Vec<bool> = self.take(lit_len)?.iter().map(|&b| b != 0).collect();
        let monster_len = self.u16()? as usize;
        if monster_len > W * H {
            return None;
        }
        let monsters = (0..monster_len)
            .map(|_| self.monster())
            .collect::<Option<Vec<_>>>()?;
        let items = self.items()?;
        let hidden_items = self.items()?;
        let chest_len = self.u16()? as usize;
        if chest_len > W * H {
            return None;
        }
        let mut chests = Vec::with_capacity(chest_len);
        for _ in 0..chest_len {
            let (x, y) = self.position()?;
            let contents_len = self.u8()? as usize;
            if contents_len == 0 || contents_len > 3 {
                return None;
            }
            let contents = (0..contents_len)
                .map(|_| self.item())
                .collect::<Option<Vec<_>>>()?;
            chests.push(Chest { x, y, contents });
        }
        let shop_len = self.u16()? as usize;
        if shop_len > 64 {
            return None;
        }
        let shops = (0..shop_len)
            .map(|_| self.shop())
            .collect::<Option<Vec<_>>>()?;
        let plot_sites = self.plot_sites()?;
        let notes = self.notes()?;
        let corpses = self.corpses()?;
        Some(LevelSnapshot {
            seed,
            turn,
            tiles,
            explored,
            lit,
            monsters,
            items,
            hidden_items,
            chests,
            shops,
            plot_sites,
            notes,
            corpses,
        })
    }
    fn bonus(&mut self) -> Option<u8> {
        self.u8().filter(|&bonus| bonus <= 6)
    }
    fn myth_id(&mut self) -> Option<u16> {
        self.u16().filter(|&id| id as usize <= MYTH_ITEMS.len())
    }
}

fn push_recap_string(out: &mut Vec<u8>, text: &str) {
    let bytes = text.as_bytes();
    let len = bytes.len().min(120);
    push_u16(out, len as u16);
    out.extend_from_slice(&bytes[..len]);
}

fn read_recap_string(r: &mut Reader) -> Option<alloc::string::String> {
    let len = r.u16()? as usize;
    if len > 120 {
        return None;
    }
    let bytes = r.take(len)?;
    core::str::from_utf8(bytes)
        .ok()
        .map(alloc::string::String::from)
}

pub(crate) fn encode_bones(bones: &BonesRecord) -> Vec<u8> {
    let mut body = Vec::new();
    push_u32(&mut body, bones.depth);
    body.push(bones.class as u8);
    push_u32(&mut body, bones.level);
    push_u32(&mut body, bones.gold);
    push_u32(&mut body, bones.score);
    push_recap_string(&mut body, &bones.killer);
    let mut out = Vec::with_capacity(12 + body.len());
    out.extend_from_slice(b"RSB1");
    out.extend_from_slice(&body);
    push_u64(&mut out, checksum(&body));
    out
}

pub(crate) fn decode_bones(bytes: &[u8]) -> Option<BonesRecord> {
    if bytes.len() < 12 || &bytes[..4] != b"RSB1" {
        return None;
    }
    let body = &bytes[4..bytes.len() - 8];
    let mut sum = [0u8; 8];
    sum.copy_from_slice(&bytes[bytes.len() - 8..]);
    if checksum(body) != u64::from_le_bytes(sum) {
        return None;
    }
    let mut r = Reader { bytes: body, pos: 0 };
    let depth = r.u32()?;
    let class = CharacterClass::from_u8(r.u8()?)?;
    let level = r.u32()?;
    let gold = r.u32()?;
    let score = r.u32()?;
    let killer = read_recap_string(&mut r)?;
    if depth == 0 || level == 0 || r.remaining() != 0 {
        return None;
    }
    Some(BonesRecord {
        depth,
        class,
        level,
        gold,
        score,
        killer,
    })
}

pub(crate) fn encode_scores(entries: &[ScoreEntry]) -> Vec<u8> {
    let mut body = Vec::new();
    let count = entries.len().min(10);
    body.push(count as u8);
    for entry in entries.iter().take(count) {
        push_u32(&mut body, entry.score);
        push_u32(&mut body, entry.depth);
        push_u32(&mut body, entry.level);
        body.push(entry.class as u8);
        push_recap_string(&mut body, &entry.killer);
    }
    let mut out = Vec::with_capacity(12 + body.len());
    out.extend_from_slice(b"RSC1");
    out.extend_from_slice(&body);
    push_u64(&mut out, checksum(&body));
    out
}

pub(crate) fn decode_scores(bytes: &[u8]) -> Option<Vec<ScoreEntry>> {
    if bytes.len() < 12 || &bytes[..4] != b"RSC1" {
        return None;
    }
    let body = &bytes[4..bytes.len() - 8];
    let mut sum = [0u8; 8];
    sum.copy_from_slice(&bytes[bytes.len() - 8..]);
    if checksum(body) != u64::from_le_bytes(sum) {
        return None;
    }
    let mut r = Reader { bytes: body, pos: 0 };
    let count = r.u8()? as usize;
    if count > 10 {
        return None;
    }
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let score = r.u32()?;
        let depth = r.u32()?;
        let level = r.u32()?;
        let class = CharacterClass::from_u8(r.u8()?)?;
        let killer = read_recap_string(&mut r)?;
        entries.push(ScoreEntry {
            score,
            depth,
            level,
            class,
            killer,
        });
    }
    if r.remaining() != 0 {
        return None;
    }
    Some(entries)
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
    let deepest_depth = r.u32()?;
    if deepest_depth < depth {
        return None;
    }
    let world_turn = r.u64()?;
    let tinderbox = r.u8()? != 0;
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
    let alignment = Alignment::from_u8(r.u8()?)?;
    let piety = r.i32()?;
    if !(0..=100).contains(&piety) {
        return None;
    }
    let conducts_broken = r.u8()?;
    if conducts_broken & !0b1_1111 != 0 {
        return None;
    }
    let mut skills = [0u8; 4];
    for skill in &mut skills {
        let rank = r.u8()?;
        if rank > 5 {
            return None;
        }
        *skill = rank;
    }
    let skill_points = r.u16()?;
    let mut boon_ranks = [0u8; BOON_COUNT];
    for (index, rank) in boon_ranks.iter_mut().enumerate() {
        let value = r.u8()?;
        let max_rank = BOONS.get(index).map(|def| def.max_rank).unwrap_or(0);
        if value > max_rank {
            return None;
        }
        *rank = value;
    }
    let boon_save_depth = r.u32()?;
    let level = r.u32()?;
    if level == 0 {
        return None;
    }
    let talent_points = r.u16()?;
    let mut talent_ranks = [0u8; TALENT_COUNT];
    for (index, rank) in talent_ranks.iter_mut().enumerate() {
        let value = r.u8()?;
        let max_rank = TALENTS.get(index).map(|def| def.max_rank).unwrap_or(0);
        if value > max_rank {
            return None;
        }
        *rank = value;
    }
    let prepared_raw_len = r.u8()? as usize;
    if prepared_raw_len > TALENT_COUNT {
        return None;
    }
    let mut prepared_raw = Vec::with_capacity(prepared_raw_len);
    for _ in 0..prepared_raw_len {
        prepared_raw.push(r.u8()?);
    }
    let mut talent_cooldowns = [0u8; TALENT_COUNT];
    for cooldown in talent_cooldowns.iter_mut() {
        *cooldown = r.u8()?;
    }
    let mut reputation = [0i16; WORLD_FACTION_COUNT];
    for rep in reputation.iter_mut() {
        *rep = (r.u16()? as i16).clamp(-100, 100);
    }
    let deed_len = r.u8()? as usize;
    if deed_len > DEED_CAP {
        return None;
    }
    let mut deeds = Vec::with_capacity(deed_len);
    for _ in 0..deed_len {
        let kind = r.u8()?;
        if !(1..=6).contains(&kind) {
            return None;
        }
        deeds.push(Deed {
            kind,
            id: r.u16()?,
            depth: r.u16()?,
            turn: r.u32()?,
        });
    }
    let stash = r.items()?;
    let recall_depth = r.u32()?;
    let sanity = r.i32()?.clamp(0, 100);
    let madness_turns = r.u8()?;
    if madness_turns > 10 {
        return None;
    }
    let horror_words = r.u16()? as usize;
    let expected_horror = (MYTH_ITEMS.len() + 63) / 64;
    if horror_words != expected_horror {
        return None;
    }
    let mut horror_seen = Vec::with_capacity(horror_words);
    for _ in 0..horror_words {
        horror_seen.push(r.u64()?);
    }
    let mut perk_ranks = [0u8; PERK_COUNT];
    for (index, rank) in perk_ranks.iter_mut().enumerate() {
        let value = r.u8()?;
        let max_rank = PERKS.get(index).map(|def| def.max_rank).unwrap_or(0);
        if value > max_rank {
            return None;
        }
        *rank = value;
    }
    let active_perks = r.u8()?;
    if active_perks & !0x1f != 0 {
        return None;
    }
    for (index, rank) in perk_ranks.iter().enumerate() {
        if active_perks & (1 << index) != 0 && *rank == 0 {
            return None;
        }
    }
    let second_wind_used = r.u8()? != 0;
    let challenge_seed = r.u64()?;
    let slots = ((2 + level / 10).min(8) as usize).min(prepared_raw.len());
    let mut prepared_actives: Vec<u8> = Vec::new();
    for id in prepared_raw {
        let Some(def) = TALENTS.get(id as usize) else {
            continue;
        };
        if def.class != class
            || !def.is_active()
            || talent_ranks[id as usize] == 0
            || prepared_actives.contains(&id)
            || prepared_actives.len() >= slots
        {
            continue;
        }
        prepared_actives.push(id);
    }
    let turn = r.u64()?;
    let (px, py) = r.position()?;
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
        let myth_id = r.myth_id()?;
        potion_stacks.push(PotionStack { kind, count, letter, myth_id });
    }
    let scrolls_identified = r.u8()?;
    if scrolls_identified & !0b11_1111 != 0 {
        return None;
    }
    let mut scroll_labels = [0u8; 6];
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
        let myth_id = r.myth_id()?;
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
    let jar_len = r.u8()? as usize;
    if jar_len > MAX_CARRY {
        return None;
    }
    let mut jars = Vec::with_capacity(jar_len);
    for _ in 0..jar_len {
        let kind = JarKind::from_u8(r.u8()?)?;
        let capacity = r.u8()?;
        if capacity != kind.capacity() {
            return None;
        }
        let letter = r.u8()?;
        if !(b'a'..=b'z').contains(&letter)
            || jars.iter().any(|jar: &Jar| jar.letter == letter)
        {
            return None;
        }
        let timer = r.u8()?;
        if timer > 20 {
            return None;
        }
        let content_len = r.u8()? as usize;
        if content_len > 8 {
            return None;
        }
        let mut contents = Vec::with_capacity(content_len);
        let mut used = 0u16;
        for _ in 0..content_len {
            let stack_kind = ItemKind::from_u8(r.u8()?)?;
            if !(stack_kind.is_potion() || stack_kind.is_scroll() || stack_kind.is_food()) {
                return None;
            }
            let count = r.u16()?;
            if count == 0 {
                return None;
            }
            let myth_id = r.u16()?;
            if myth_id as usize > MYTH_ITEMS.len() {
                return None;
            }
            used = used.saturating_add(count);
            if used > capacity as u16 {
                return None;
            }
            contents.push(StoredStack {
                kind: stack_kind,
                count,
                myth_id,
            });
        }
        jars.push(Jar {
            kind,
            capacity,
            contents,
            timer,
            letter,
        });
    }
    let poisoned_turns = r.u8()?;
    let diseased = r.u8()? != 0;
    let confused_turns = r.u8()?;
    let blinded_turns = r.u8()?;
    let stunned_turns = r.u8()?;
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
    let notes = r.notes()?;
    let corpses = r.corpses()?;

    let monster_len = r.u16()? as usize;
    if monster_len > W * H {
        return None;
    }
    let mut monsters = Vec::with_capacity(monster_len);
    for _ in 0..monster_len {
        monsters.push(r.monster()?);
    }

    let items = r.items()?;
    let hidden_items = r.items()?;

    let chest_len = r.u16()? as usize;
    if chest_len > W * H {
        return None;
    }
    let mut chests = Vec::with_capacity(chest_len);
    for _ in 0..chest_len {
        let (x, y) = r.position()?;
        let contents_len = r.u8()? as usize;
        if contents_len == 0 || contents_len > 3 {
            return None;
        }
        let contents = (0..contents_len).map(|_| r.item()).collect::<Option<Vec<_>>>()?;
        chests.push(Chest { x, y, contents });
    }

    let shop_len = r.u16()? as usize;
    if shop_len > 64 {
        return None;
    }
    let shops = (0..shop_len)
        .map(|_| r.shop())
        .collect::<Option<Vec<_>>>()?;

    let inv_len = r.u16()? as usize;
    if inv_len > MAX_CARRY {
        return None;
    }
    let inventory = (0..inv_len).map(|_| r.gear()).collect::<Option<Vec<_>>>()?;
    let mut equipment = [None; SLOT_COUNT];
    for slot in &mut equipment {
        if r.u8()? != 0 {
            *slot = Some(r.gear()?);
        } else {
            r.take(GEAR_LEN)?;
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
    let plot_sites = r.plot_sites()?;
    let level_count = r.u16()? as usize;
    if level_count > (depth as usize).saturating_add(64).min(512) {
        return None;
    }
    let mut levels = Vec::with_capacity(level_count);
    for _ in 0..level_count {
        if r.u8()? != 0 {
            levels.push(Some(r.level_snapshot()?));
        } else {
            levels.push(None);
        }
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
        deepest_depth,
        world_turn,
        tinderbox,
        levels,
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
        alignment,
        piety,
        boon_ranks,
        boon_save_depth,
        boon_choice: None,
        conducts_broken,
        skills,
        skill_points,
        talent_points,
        talent_ranks,
        prepared_actives,
        talent_cooldowns,
        reputation,
        deeds,
        world_history_open: false,
        world_history_page: 0,
        stash,
        recall_depth,
        stash_open: false,
        stash_page: 0,
        sanity,
        madness_turns,
        horror_seen,
        perk_ranks,
        active_perks,
        second_wind_used,
        challenge_seed,
        seed_input: None,
        perk_screen: false,
        message_history_page: 0,
        item_prompt_count: 0,
        equip_opened_inventory: false,
        pray_cooldown,
        level,
        choosing_class: false,
        choosing_path: class_path.is_none() && level >= 10,
        turn,
        rng,
        items,
        hidden_items,
        chests,
        shops,
        corpses,
        butcher_choices: None,
        shop_at: None,
        threads,
        plot_sites,
        inventory,
        potion_stacks,
        scroll_stacks,
        scrolls_identified,
        scroll_labels,
        food_stacks,
        jars,
        satiety,
        poisoned_turns,
        diseased,
        confused_turns,
        blinded_turns,
        stunned_turns,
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
        death_recap: None,
        scoreboard: Vec::new(),
        pending_bones: None,
        bones_checked: true,
        recap_log: Vec::new(),
        notes,
        note_edit: None,
        travel_choices: None,
        house_door_slam_shown: false,
        talent_screen: false,
        talent_cursor: 0,
    })
}

const OPTIONS_MAGIC: &[u8; 4] = b"RSVO";
const OPTIONS_VERSION: u8 = 4;
const RUN_RECORD_LEN: usize = 20;
const CHALLENGE_RECORD_LEN: usize = 15;
const OPTIONS_TAIL_LEN: usize = 4 + 2 + 1 + CHALLENGE_COUNT * CHALLENGE_RECORD_LEN;

/// Encode the persistent subset of display options (layout/menu state is
/// deliberately omitted).
pub(crate) fn encode_options(options: &DisplayOptions) -> Vec<u8> {
    let font = match options.font {
        FontChoice::Regular8x8 => 0,
        FontChoice::Bold8x8 => 1,
        FontChoice::Regular9x14 => 2,
        FontChoice::Large8x8 => 3,
        FontChoice::Large9x14 => 4,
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
    let history = options.run_history.records();
    let history_len = history.len().min(RUN_HISTORY_MAX);
    body.push(history_len as u8);
    for record in history.iter().take(history_len) {
        let class_code = (record.class as u8) & 0x07;
        let cause_code = record.cause.min(8) & 0x0f;
        body.push(class_code | (cause_code << 3));
        body.push(record.path.map(|path| path as u8).unwrap_or(0));
        body.push(record.level.min(255) as u8);
        body.push(record.depth.min(255) as u8);
        push_u32(&mut body, record.turns.min(u32::MAX as u64) as u32);
        push_u32(&mut body, record.gold);
        push_u64(&mut body, record.seed);
    }
    push_u32(&mut body, options.renown);
    let mut rank_bits = 0u16;
    for (index, &rank) in options.perk_ranks.iter().enumerate() {
        let max_rank = PERKS.get(index).map(|def| def.max_rank).unwrap_or(0);
        let clamped = rank.min(max_rank);
        rank_bits |= (clamped as u16 & 0x03) << (index * 2);
    }
    push_u16(&mut body, rank_bits);
    body.push(options.active_perks & 0x1f);
    for record in options.challenge_records {
        push_u64(&mut body, record.seed);
        body.push(record.best_depth.min(255) as u8);
        body.push(record.best_level.min(255) as u8);
        push_u32(&mut body, record.best_turns);
        body.push(record.completed as u8);
    }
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
    if body.len() < 7 || checksum(body) != u64::from_le_bytes(sum) {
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
    let base_len = 6 + pickup_len;
    if pickup_len > AUTOPICKUP_MAX || body.len() < base_len + 1 {
        return false;
    }
    let history_len = body[base_len] as usize;
    let history_end = base_len + 1 + history_len * RUN_RECORD_LEN;
    if history_len > RUN_HISTORY_MAX
        || body.len() != history_end + OPTIONS_TAIL_LEN
    {
        return false;
    }
    let autopickup = match AutoPickup::from_parts(body[4], &body[6..base_len]) {
        Some(pickup) => pickup,
        None => return false,
    };
    let mut history = RunHistory::default();
    for index in 0..history_len {
        let offset = base_len + 1 + index * RUN_RECORD_LEN;
        let code = body[offset];
        let class = match CharacterClass::from_u8(code & 0x07) {
            Some(class) => class,
            None => return false,
        };
        let cause = code >> 3;
        if cause > 8 {
            return false;
        }
        let path_code = body[offset + 1];
        let path = if path_code == 0 {
            None
        } else {
            let path = match ClassPath::from_u8(path_code) {
                Some(path) if path.class() == class => path,
                _ => return false,
            };
            Some(path)
        };
        let level = body[offset + 2] as u32;
        let depth = body[offset + 3] as u32;
        if level == 0 || depth == 0 {
            return false;
        }
        let turns = u32::from_le_bytes([
            body[offset + 4],
            body[offset + 5],
            body[offset + 6],
            body[offset + 7],
        ]) as u64;
        let gold = u32::from_le_bytes([
            body[offset + 8],
            body[offset + 9],
            body[offset + 10],
            body[offset + 11],
        ]);
        let mut seed_bytes = [0u8; 8];
        seed_bytes.copy_from_slice(&body[offset + 12..offset + 20]);
        let seed = u64::from_le_bytes(seed_bytes);
        history.records[index] = RunRecord {
            class,
            path,
            level,
            depth,
            turns,
            gold,
            cause,
            seed,
        };
    }
    history.count = history_len;
    let mut pos = history_end;
    let renown = u32::from_le_bytes([
        body[pos],
        body[pos + 1],
        body[pos + 2],
        body[pos + 3],
    ]);
    pos += 4;
    let rank_bits = u16::from_le_bytes([body[pos], body[pos + 1]]);
    pos += 2;
    if rank_bits >> (PERK_COUNT * 2) != 0 {
        return false;
    }
    let mut perk_ranks = [0u8; PERK_COUNT];
    for (index, rank) in perk_ranks.iter_mut().enumerate() {
        let value = ((rank_bits >> (index * 2)) & 0x03) as u8;
        let max_rank = PERKS.get(index).map(|def| def.max_rank).unwrap_or(0);
        if value > max_rank {
            return false;
        }
        *rank = value;
    }
    let active_perks = body[pos];
    pos += 1;
    if active_perks & !0x1f != 0 {
        return false;
    }
    for (index, rank) in perk_ranks.iter().enumerate() {
        if active_perks & (1 << index) != 0 && *rank == 0 {
            return false;
        }
    }
    let mut challenge_records = [ChallengeRecord::default(); CHALLENGE_COUNT];
    for record in challenge_records.iter_mut() {
        let mut seed_bytes = [0u8; 8];
        seed_bytes.copy_from_slice(&body[pos..pos + 8]);
        pos += 8;
        let best_depth = body[pos] as u32;
        let best_level = body[pos + 1] as u32;
        let best_turns = u32::from_le_bytes([
            body[pos + 2],
            body[pos + 3],
            body[pos + 4],
            body[pos + 5],
        ]);
        let completed = match body[pos + 6] {
            0 => false,
            1 => true,
            _ => return false,
        };
        pos += 7;
        *record = ChallengeRecord {
            seed: u64::from_le_bytes(seed_bytes),
            best_depth,
            best_level,
            best_turns,
            completed,
        };
    }
    options.font = font;
    options.graphical_tiles = body[1] != 0;
    options.color = body[2] != 0;
    options.keymap = keymap;
    options.autopickup = autopickup;
    options.menu_open = false;
    options.inventory_open = false;
    options.help_open = false;
    options.debug_open = false;
    options.history_open = false;
    options.run_history = history;
    options.renown = renown;
    options.perk_ranks = perk_ranks;
    options.active_perks = active_perks;
    options.challenge_records = challenge_records;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::{FEATURED_CHALLENGES, GearSlot, PERK_HEIRLOOM, PERK_SECOND_WIND};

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
            blessing: Blessing::Uncursed,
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
            blessing: Blessing::Uncursed,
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
                    blessing: Blessing::Uncursed,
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
                    blessing: Blessing::Uncursed,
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
    fn options_round_trip_preserves_capped_run_history() {
        let mut options = DisplayOptions::default();
        for index in 0..25u64 {
            options.run_history.push(RunRecord {
                class: if index % 2 == 0 {
                    CharacterClass::Warrior
                } else {
                    CharacterClass::Wizard
                },
                path: if index == 24 {
                    Some(ClassPath::Berserker)
                } else {
                    None
                },
                level: (index as u32 % 10) + 1,
                depth: (index as u32 % 12) + 1,
                turns: index * 100,
                gold: index as u32 * 7,
                cause: (index as u8) % 9,
                seed: 0x1000 + index,
            });
        }
        assert_eq!(options.run_history.count, RUN_HISTORY_MAX);
        assert_eq!(options.run_history.records()[0].seed, 0x1000 + 24);
        assert_eq!(options.run_history.records()[19].seed, 0x1000 + 5);
        assert_eq!(
            options.run_history.records()[0].path,
            Some(ClassPath::Berserker)
        );
        let bytes = encode_options(&options);
        assert!(bytes.len() <= 496, "options blob {} bytes", bytes.len());
        let mut loaded = DisplayOptions::default();
        assert!(decode_options(&bytes, &mut loaded));
        assert_eq!(loaded.run_history, options.run_history);
        assert!(!loaded.history_open);
        assert!(!decode_options(&bytes[..bytes.len() - 1], &mut loaded));
    }

    #[test]
    fn options_round_trip_preserves_legacy_renown_perks_and_challenges() {
        let mut options = DisplayOptions::default();
        options.autopickup = AutoPickup::from_text(b"!$%^&*()");
        for index in 0..25u64 {
            options.run_history.push(RunRecord {
                class: CharacterClass::Druid,
                path: None,
                level: 9,
                depth: 8,
                turns: 500 + index,
                gold: 77,
                cause: 2,
                seed: index + 1,
            });
        }
        options.renown = 1234;
        options.perk_ranks = [3, 1, 0, 1, 1];
        options.active_perks = (1 << PERK_HEIRLOOM) | (1 << PERK_SECOND_WIND);
        options.challenge_records[0] = ChallengeRecord {
            seed: FEATURED_CHALLENGES[0].1,
            best_depth: 10,
            best_level: 12,
            best_turns: 5432,
            completed: true,
        };
        options.challenge_records[3] = ChallengeRecord {
            seed: FEATURED_CHALLENGES[3].1,
            best_depth: 4,
            best_level: 5,
            best_turns: 321,
            completed: false,
        };
        let bytes = encode_options(&options);
        assert!(
            bytes.len() <= 496,
            "options blob must fit one kernel sector ({} bytes)",
            bytes.len()
        );
        let mut loaded = DisplayOptions::default();
        assert!(decode_options(&bytes, &mut loaded));
        assert_eq!(loaded.renown, 1234);
        assert_eq!(loaded.perk_ranks, options.perk_ranks);
        assert_eq!(loaded.active_perks, options.active_perks);
        assert_eq!(loaded.challenge_records, options.challenge_records);
        assert_eq!(loaded.run_history, options.run_history);
        assert_eq!(loaded.autopickup, options.autopickup);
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
            energy: 0, ability_cooldown: 1, intent: 3, windup: 2,
            sleep_turns: 7,
            curse_turns: 4,
            friendly: true, awareness: 2, last_noise: None,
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
        assert_eq!(loaded.monsters[0].ability_cooldown, 1);
        assert_eq!(loaded.monsters[0].intent, 3);
        assert_eq!(loaded.monsters[0].windup, 2);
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
            blessing: Blessing::Blessed(God::Zeus),
            bonus_known: true,
        });
        let mut inventory_weapon = Gear::new(ItemKind::Rapier);
        inventory_weapon.letter = b'a';
        inventory_weapon.blessing = Blessing::Cursed(God::Brigid);
        state.inventory.push(inventory_weapon);
        let mut equipped_weapon = Gear::new(ItemKind::IronLongsword);
        equipped_weapon.blessing = Blessing::Blessed(God::Odin);
        state.equipment[GearSlot::RightHand.index()] = Some(equipped_weapon);
        let bytes = encode(&state);
        let loaded = decode(&bytes).expect("valid save");
        assert_eq!(loaded.items[0].blessing, Blessing::Blessed(God::Zeus));
        assert_eq!(
            loaded.inventory[0].blessing,
            Blessing::Cursed(God::Brigid)
        );
        assert_eq!(
            loaded.equipment[GearSlot::RightHand.index()]
                .unwrap()
                .blessing,
            Blessing::Blessed(God::Odin)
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
            blessing: Blessing::Uncursed,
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

#[test]
fn round_trip_preserves_new_systems_state() {
    let mut state = DungeonState::new_with_seed(0x9876);
    state.alignment = Alignment::Lawful;
    state.piety = 61;
    state.conducts_broken = 0b01010;
    state.level = 2;
    state.skills = [1, 2, 3, 4];
    state.skill_points = 5;
    state.boon_ranks[0] = 2;
    state.boon_ranks[5] = 1;
    state.boon_save_depth = 3;
    state.confused_turns = 2;
    state.blinded_turns = 3;
    state.stunned_turns = 1;
    state.descend();
    state.tiles[6 * W + 6] = b'%';
    state.shops.push(Shop {
        x: 2,
        y: 3,
        kind: ShopKind::Merchant,
        stock: vec![Item {
            x: 0,
            y: 0,
            kind: ItemKind::IronLongsword,
            amount: 0,
            bonus: 1,
            unique: 0,
            myth_id: 0,
            blessing: Blessing::Blessed(God::Zeus),
            bonus_known: true,
        }],
    });
    state.ascend();
    let mut gear = Gear::with_bonus(ItemKind::ChainMail, 2);
    gear.blessing = Blessing::Cursed(God::Duskfather);
    gear.letter = b'a';
    state.inventory.push(gear);

    let bytes = encode(&state);
    let loaded = decode(&bytes).expect("valid save with new systems");
    assert_eq!(loaded.alignment, Alignment::Lawful);
    assert_eq!(loaded.piety, 61);
    assert_eq!(loaded.conducts_broken, 0b01010);
    assert_eq!(loaded.skills, [1, 2, 3, 4]);
    assert_eq!(loaded.skill_points, 5);
    assert_eq!(loaded.boon_ranks[0], 2);
    assert_eq!(loaded.boon_ranks[5], 1);
    assert_eq!(loaded.boon_save_depth, 3);
    assert_eq!(loaded.confused_turns, 2);
    assert_eq!(loaded.blinded_turns, 3);
    assert_eq!(loaded.stunned_turns, 1);
    assert_eq!(loaded.inventory[0].blessing, Blessing::Cursed(God::Duskfather));
    assert_eq!(loaded.levels, state.levels);
    let snapshot = loaded.levels[1].as_ref().expect("deep level snapshot");
    assert_eq!(
        snapshot.shops[0].stock[0].blessing,
        Blessing::Blessed(God::Zeus)
    );
    let mut restored = loaded;
    restored.descend();
    assert_eq!(restored.depth, 2);
    assert_eq!(restored.tiles[6 * W + 6], b'%');
}

#[test]
fn bones_and_scoreboard_codecs_round_trip_and_validate() {
    let bones = BonesRecord {
        depth: 4,
        class: CharacterClass::Cleric,
        level: 7,
        gold: 123,
        score: 987,
        killer: alloc::string::String::from("an ogre clubs you."),
    };
    let encoded = encode_bones(&bones);
    assert_eq!(decode_bones(&encoded), Some(bones));
    let mut corrupt = encoded.clone();
    corrupt[5] ^= 0xFF;
    assert!(decode_bones(&corrupt).is_none());
    assert!(decode_bones(&encoded[..encoded.len() - 1]).is_none());

    let entries = vec![
        ScoreEntry {
            score: 500,
            depth: 3,
            level: 5,
            class: CharacterClass::Rogue,
            killer: alloc::string::String::from("poison"),
        },
        ScoreEntry {
            score: 1200,
            depth: 6,
            level: 9,
            class: CharacterClass::Wizard,
            killer: alloc::string::String::from("a lich drains the life from you."),
        },
    ];
    let encoded = encode_scores(&entries);
    assert_eq!(decode_scores(&encoded), Some(entries));
    let mut corrupt = encoded.clone();
    corrupt[7] ^= 0x55;
    assert!(decode_scores(&corrupt).is_none());
    assert!(encode_scores(&[]).len() >= 12);
}

#[test]
fn round_trip_preserves_previous_dungeon_levels() {
    let mut state = DungeonState::new_with_seed(0x5678);
    state.descend();
    state.tiles[7 * W + 7] = b'%';
    state.shops.push(Shop {
        x: 2,
        y: 3,
        kind: ShopKind::Armorer,
        stock: Vec::new(),
    });
    state.ascend();
    let bytes = encode(&state);
    let loaded = decode(&bytes).expect("valid save with levels");
    assert_eq!(loaded.depth, 1);
    assert_eq!(loaded.levels, state.levels);
    assert!(loaded.levels.get(1).and_then(|slot| slot.as_ref()).is_some());
    let mut restored = loaded;
    restored.descend();
    assert_eq!(restored.depth, 2);
    assert_eq!(restored.tiles[7 * W + 7], b'%');
    assert!(restored.up_stairs_pos().is_some());
}

#[test]
fn round_trip_preserves_jars_contents_and_new_concoctions() {
    let mut state = DungeonState::new_with_seed(0xb00b);
    state.potion_stacks.clear();
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::GreaterHealingPotion,
        count: 2,
        letter: b'a',
        myth_id: 0,
    });
    state.potion_stacks.push(PotionStack {
        kind: ItemKind::AntidoteDraught,
        count: 1,
        letter: b'b',
        myth_id: 0,
    });
    state.food_stacks.clear();
    state.food_stacks.push(FoodStack {
        kind: ItemKind::HeartyStew,
        count: 1,
        letter: b'e',
        myth_id: 0,
    });
    state.jars.clear();
    state.jars.push(Jar {
        kind: JarKind::Healing,
        capacity: 3,
        contents: vec![StoredStack {
            kind: ItemKind::Potion,
            count: 2,
            myth_id: 0,
        }],
        timer: 0,
        letter: b'c',
    });
    state.jars.push(Jar {
        kind: JarKind::Synthesis,
        capacity: 2,
        contents: vec![
            StoredStack {
                kind: ItemKind::Potion,
                count: 1,
                myth_id: 0,
            },
            StoredStack {
                kind: ItemKind::Potion,
                count: 1,
                myth_id: 0,
            },
        ],
        timer: 17,
        letter: b'd',
    });
    state.jars.push(Jar {
        kind: JarKind::Holding,
        capacity: 5,
        contents: vec![StoredStack {
            kind: ItemKind::Potion,
            count: 5,
            myth_id: 0,
        }],
        timer: 0,
        letter: b'e',
    });
    let bytes = encode(&state);
    let loaded = decode(&bytes).expect("jars survive save");
    assert_eq!(loaded.jars, state.jars);
    assert_eq!(loaded.potion_stacks, state.potion_stacks);
    assert_eq!(loaded.food_stacks, state.food_stacks);
    assert_eq!(loaded.jars[1].timer, 17);
    assert!(!loaded.house_door_slam_shown);
    assert_eq!(encode(&loaded), bytes);
}

#[test]
fn round_trip_preserves_talents_loadout_and_cooldowns() {
    let mut state = DungeonState::new_with_seed(0x7a1e);
    state.class = CharacterClass::Warrior;
    state.level = 10;
    state.talent_points = 3;
    state.talent_ranks[0] = 2;
    state.talent_ranks[1] = 2;
    state.talent_ranks[3] = 1;
    state.prepared_actives = vec![1, 3, 250];
    state.talent_cooldowns[1] = 7;
    state.talent_cooldowns[3] = 4;
    let bytes = encode(&state);
    let loaded = decode(&bytes).expect("talents survive save");
    assert_eq!(loaded.talent_points, 3);
    assert_eq!(loaded.talent_ranks, state.talent_ranks);
    assert_eq!(loaded.talent_cooldowns, state.talent_cooldowns);
    // Unknown prepared ids are filtered out defensively on load.
    assert_eq!(loaded.prepared_actives, vec![1, 3]);
    assert!(!loaded.talent_screen);
    assert_eq!(encode(&loaded), encode(&loaded));
}

#[test]
fn round_trip_preserves_level_notes_on_current_and_previous_levels() {
    let mut state = DungeonState::new_with_seed(0x9abc);
    state.notes.push(Note {
        x: 4,
        y: 5,
        text: b"remember the trap".to_vec(),
    });
    state.notes.push(Note {
        x: 4,
        y: 5,
        text: b"second note".to_vec(),
    });
    state.descend();
    state.notes.push(Note {
        x: 9,
        y: 8,
        text: b"stairs home".to_vec(),
    });
    let bytes = encode(&state);
    let loaded = decode(&bytes).expect("valid save with notes");
    assert_eq!(loaded.notes, state.notes);
    assert_eq!(loaded.levels, state.levels);
    let first = loaded.levels[0].as_ref().expect("first floor snapshot");
    assert_eq!(first.notes.len(), 2);
    assert_eq!(first.notes[0].text, b"remember the trap");

    let mut corrupted = bytes.clone();
    let mut note_bytes = 0usize;
    for index in 0..corrupted.len() {
        if corrupted[index..].starts_with(b"stairs home") {
            note_bytes = index;
            break;
        }
    }
    assert!(note_bytes > 0);
    corrupted[note_bytes] = 0x01;
    // The header checksum rejects raw corruption before parsing.
    assert!(decode(&corrupted).is_none());
}
}
