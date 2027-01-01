//! Legacy renown, perks, seeded runs, and featured challenge records.

use super::*;

pub(crate) fn parse_seed(text: &str) -> Option<u64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        if hex.is_empty() || hex.len() > 16 {
            return None;
        }
        u64::from_str_radix(hex, 16).ok()
    } else {
        if trimmed.len() > 20 {
            return None;
        }
        trimmed.parse::<u64>().ok()
    }
}

pub(crate) fn renown_for_run(depth: u32, level: u32, gold: u32) -> u32 {
    depth
        .saturating_mul(10)
        .saturating_add(level.saturating_mul(5))
        .saturating_add(gold / 100)
}

impl DungeonState {
    pub(crate) fn perk_active_mask(&self, index: usize) -> bool {
        index < PERK_COUNT && (self.active_perks & (1 << index)) != 0
    }

    pub(crate) fn buy_perk(&mut self, index: usize) -> bool {
        let Some(def) = PERKS.get(index) else {
            return false;
        };
        if self.options.perk_ranks[index] >= def.max_rank {
            return false;
        }
        if self.options.renown < def.cost {
            return false;
        }
        self.options.renown -= def.cost;
        self.options.perk_ranks[index] += 1;
        if self.options.perk_ranks[index] == 1 {
            let active_count = (0..PERK_COUNT)
                .filter(|&slot| self.options.active_perks & (1 << slot) != 0)
                .count();
            if active_count < 2 {
                self.options.active_perks |= 1 << index;
            }
        }
        true
    }

    pub(crate) fn toggle_active_perk(&mut self, index: usize) -> bool {
        if index >= PERK_COUNT || self.options.perk_ranks[index] == 0 {
            return false;
        }
        let bit = 1u8 << index;
        if self.options.active_perks & bit != 0 {
            self.options.active_perks &= !bit;
            return true;
        }
        let active_count = (0..PERK_COUNT)
            .filter(|&slot| self.options.active_perks & (1 << slot) != 0)
            .count();
        if active_count >= 2 {
            return false;
        }
        self.options.active_perks |= bit;
        true
    }

    pub(crate) fn apply_starting_perks(&mut self) {
        self.perk_ranks = self.options.perk_ranks;
        self.active_perks = self.options.active_perks;
        self.second_wind_used = false;
        if self.perk_active_mask(PERK_HEIRLOOM) {
            let rank = self.perk_ranks[PERK_HEIRLOOM].min(3) as u32;
            self.money = self.money.saturating_add(20 * rank);
        }
        if self.perk_active_mask(PERK_FIELD_KIT) {
            let _ = self.add_carried_stack(ItemKind::Potion, 0, 1);
        }
        if self.perk_active_mask(PERK_WELL_READ) {
            let _ = self.add_carried_stack(ItemKind::ScrollIdentify, 0, 1);
        }
        if self.perk_active_mask(PERK_PRODIGY) {
            self.talent_points = self.talent_points.saturating_add(1);
        }
    }

    pub(crate) fn grant_run_renown(&mut self) -> u32 {
        let renown = renown_for_run(self.depth, self.level, self.money);
        self.options.renown = self.options.renown.saturating_add(renown);
        if self.challenge_seed != 0 {
            if let Some(index) = FEATURED_CHALLENGES
                .iter()
                .position(|&(_, seed)| seed == self.challenge_seed)
            {
                let record = &mut self.options.challenge_records[index];
                record.seed = self.challenge_seed;
                if self.depth > record.best_depth {
                    record.best_depth = self.depth;
                }
                if self.level > record.best_level {
                    record.best_level = self.level;
                }
                let turns = self.turn.min(u32::MAX as u64) as u32;
                if turns > 0 && (record.best_turns == 0 || turns < record.best_turns) {
                    record.best_turns = turns;
                }
                if self.depth >= 10 {
                    record.completed = true;
                }
            }
        }
        renown
    }

    pub(crate) fn restart_with_seed(&mut self, seed: u64) {
        let mut options = self.options;
        options.menu_open = false;
        options.inventory_open = false;
        options.help_open = false;
        options.debug_open = false;
        options.history_open = false;
        let font_dirty = self.font_dirty;
        let keymap_dirty = self.keymap_dirty;
        let mut fresh = DungeonState::new_with_seed(seed);
        fresh.options = options;
        fresh.font_dirty = font_dirty;
        fresh.keymap_dirty = keymap_dirty;
        *self = fresh;
    }

    pub(crate) fn start_featured_challenge(&mut self, index: usize) -> bool {
        let Some(&(_, seed)) = FEATURED_CHALLENGES.get(index) else {
            return false;
        };
        self.restart_with_seed(seed);
        self.challenge_seed = seed;
        true
    }

    pub(super) fn handle_seed_entry_key(&mut self, key: GameKey) {
        let Some(mut buf) = self.seed_input.take() else {
            return;
        };
        let Some(ch) = Self::command_char(key) else {
            self.seed_input = Some(buf);
            return;
        };
        if ch == 0x1b {
            self.seed_input = None;
            return;
        }
        if ch == b'\n' || ch == b'\r' {
            let text = core::str::from_utf8(&buf).unwrap_or("");
            if buf.is_empty() {
                self.seed_input = None;
                return;
            }
            if let Some(seed) = parse_seed(text) {
                self.restart_with_seed(seed);
                self.challenge_seed = seed;
            } else {
                self.set_message("Invalid seed. Use decimal or 0x hex.");
                self.seed_input = Some(buf);
            }
            return;
        }
        if ch == 0x08 || ch == 0x7f {
            buf.pop();
        } else if buf.len() < 18
            && (ch.is_ascii_alphanumeric() || ch == b'x' || ch == b'X')
        {
            buf.push(ch);
        }
        self.seed_input = Some(buf);
    }

    pub(super) fn handle_perk_key(&mut self, key: GameKey) -> bool {
        match key {
            GameKey::Char(0x1b) | GameKey::Char(b'q') | GameKey::Char(b'Q') => {
                self.perk_screen = false;
                false
            }
            GameKey::Char(ch) if ch.is_ascii_lowercase() => {
                let index = (ch - b'a') as usize;
                self.buy_perk(index)
            }
            GameKey::Char(ch) if ch.is_ascii_uppercase() => {
                let index = (ch - b'A') as usize;
                self.toggle_active_perk(index)
            }
            _ => false,
        }
    }

    pub(super) fn render_perk_screen<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        write!(ctx, " LEGACY PERKS   Renown: {}\n\n", self.options.renown);
        ctx.reset_style();
        let active_count = (0..PERK_COUNT)
            .filter(|&index| self.options.active_perks & (1 << index) != 0)
            .count();
        for (index, def) in PERKS.iter().enumerate() {
            let rank = self.options.perk_ranks[index];
            let active = self.options.active_perks & (1 << index) != 0;
            let state = if rank >= def.max_rank {
                "max"
            } else {
                "buy"
            };
            ctx.set_sgr(if active { 93 } else { 97 });
            write!(
                ctx,
                " {} {} rank {}/{} {} cost {}  {}\n",
                (b'a' + index as u8) as char,
                def.name,
                rank,
                def.max_rank,
                if active { "[active]" } else { "[off]" },
                def.cost,
                state
            );
            ctx.reset_style();
            ctx.set_sgr(90);
            write!(ctx, "    {}\n", def.description);
            ctx.reset_style();
        }
        ctx.put_char(b'\n');
        ctx.set_sgr(90);
        write!(
            ctx,
            " Active perks: {}/2. a-e buy/upgrade; A-E toggle active; Esc closes.\n",
            active_count
        );
        ctx.reset_style();
    }
}
