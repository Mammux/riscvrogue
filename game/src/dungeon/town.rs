//! Reduced-scope home vault (depth 1) and Word of Recall support.

use super::*;

pub(crate) const STASH_PAGE_SIZE: usize = 20;

impl DungeonState {
    pub(super) fn open_stash(&mut self) {
        if self.depth != 1 {
            self.replace_message("The home vault is on depth 1.");
            return;
        }
        self.stash_open = true;
        self.stash_page = 0;
        self.options.inventory_open = false;
        self.options.menu_open = false;
        self.options.help_open = false;
        self.item_prompt = None;
        self.replace_message("Home vault: lowercase deposits, uppercase withdraws, Esc closes.");
    }

    pub(super) fn stash_label(item: &Item) -> alloc::string::String {
        let base = if item.kind.is_scroll() {
            alloc::string::String::from(item.kind.name())
        } else if let Some(gear) = item.gear() {
            gear.name()
        } else if let Some(def) = item.myth_def() {
            alloc::string::String::from(def.name)
        } else {
            alloc::string::String::from(item.kind.name())
        };
        if (item.kind.is_potion() || item.kind.is_food() || item.kind.is_scroll())
            && item.amount > 1
        {
            alloc::format!("{} x {}", item.amount, base)
        } else {
            base
        }
    }

    fn carried_lines(&self) -> Vec<(char, alloc::string::String)> {
        let mut lines = Vec::new();
        for letter in b'a'..=b'z' {
            if let Some(stack) = self
                .potion_stacks
                .iter()
                .find(|stack| stack.letter == letter)
            {
                lines.push((letter as char, stack.name()));
            } else if let Some(stack) = self
                .scroll_stacks
                .iter()
                .find(|stack| stack.letter == letter)
            {
                lines.push((letter as char, self.scroll_stack_name(*stack)));
            } else if let Some(stack) = self
                .food_stacks
                .iter()
                .find(|stack| stack.letter == letter)
            {
                lines.push((letter as char, stack.name()));
            } else if let Some(jar) = self.jars.iter().find(|jar| jar.letter == letter) {
                lines.push((letter as char, self.jar_display_line(jar)));
            } else if let Some(gear) = self.inventory.iter().find(|gear| gear.letter == letter) {
                lines.push((letter as char, gear.name()));
            }
        }
        lines
    }

    pub(super) fn stash_deposit(&mut self, letter: u8) -> bool {
        if let Some(index) = self.potion_stack_for_letter(letter) {
            let stack = self.potion_stacks.remove(index);
            self.stash.push(Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: stack.count,
                bonus: 0,
                bonus_known: false,
                unique: 0,
                myth_id: stack.myth_id,
                blessing: Blessing::Uncursed,
            });
            self.set_message("Deposited potions into the home vault.");
            return true;
        }
        if let Some(index) = self.scroll_stack_for_letter(letter) {
            let stack = self.scroll_stacks.remove(index);
            self.stash.push(Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: stack.count,
                bonus: 0,
                bonus_known: false,
                unique: 0,
                myth_id: 0,
                blessing: Blessing::Uncursed,
            });
            self.set_message("Deposited scrolls into the home vault.");
            return true;
        }
        if let Some(index) = self.food_stack_for_letter(letter) {
            let stack = self.food_stacks.remove(index);
            self.stash.push(Item {
                x: 0,
                y: 0,
                kind: stack.kind,
                amount: stack.count,
                bonus: 0,
                bonus_known: false,
                unique: 0,
                myth_id: stack.myth_id,
                blessing: Blessing::Uncursed,
            });
            self.set_message("Deposited food into the home vault.");
            return true;
        }
        let Some(index) = self.inventory.iter().position(|gear| gear.letter == letter) else {
            self.set_message("No carried item with that letter.");
            return false;
        };
        let gear = self.inventory.remove(index);
        self.stash.push(Item {
            x: 0,
            y: 0,
            kind: gear.kind,
            amount: 0,
            bonus: gear.bonus,
            bonus_known: gear.bonus_known,
            unique: gear.unique,
            myth_id: gear.myth_id,
            blessing: gear.blessing,
        });
        self.set_message(&alloc::format!(
            "Deposited {} into the home vault.",
            gear.message_name()
        ));
        true
    }

    pub(super) fn stash_withdraw(&mut self, index: usize) -> bool {
        if index >= self.stash.len() {
            self.set_message("No item in that vault slot.");
            return false;
        }
        let item = self.stash[index].clone();
        if item.kind.is_potion() || item.kind.is_scroll() || item.kind.is_food() {
            let count = item.amount.max(1);
            if !self.can_add_carried_stack(item.kind, item.myth_id) {
                self.set_message("Your pack is full.");
                return false;
            }
            if !self.add_carried_stack(item.kind, item.myth_id, count) {
                self.set_message("Your pack is full.");
                return false;
            }
        } else if item.kind.is_jar() {
            if self.add_jar_from_item(&item).is_err() {
                self.set_message("Your pack is full.");
                return false;
            }
        } else {
            let Some(mut gear) = item.gear() else {
                self.set_message("That item cannot be withdrawn.");
                return false;
            };
            if self.carried_len() >= MAX_CARRY {
                self.set_message("Your pack is full.");
                return false;
            }
            let Some(letter) = self.allocate_letter() else {
                self.set_message("No free inventory letter.");
                return false;
            };
            gear.letter = letter;
            self.inventory.push(gear);
        }
        self.stash.remove(index);
        let label = Self::stash_label(&item);
        self.set_message(&alloc::format!("Withdrew {} from the home vault.", label));
        true
    }

    pub(super) fn handle_stash_key(&mut self, key: GameKey) {
        match key {
            GameKey::Char(0x1b) | GameKey::Char(b'q') => {
                self.stash_open = false;
            }
            GameKey::Char(b'>') => {
                let pages = (self.stash.len() + STASH_PAGE_SIZE - 1) / STASH_PAGE_SIZE;
                self.stash_page = (self.stash_page + 1).min(pages.saturating_sub(1));
            }
            GameKey::Char(b'<') => {
                self.stash_page = self.stash_page.saturating_sub(1);
            }
            GameKey::Char(ch) if ch.is_ascii_lowercase() => {
                let _ = self.stash_deposit(ch);
            }
            GameKey::Char(ch) if ch.is_ascii_uppercase() => {
                let slot = (ch - b'A') as usize;
                let index = self.stash_page * STASH_PAGE_SIZE + slot;
                let _ = self.stash_withdraw(index);
            }
            _ => {}
        }
    }

    pub(super) fn render_stash<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        let pages = ((self.stash.len() + STASH_PAGE_SIZE - 1) / STASH_PAGE_SIZE).max(1);
        write!(
            ctx,
            " HOME VAULT  (page {}/{})  unlimited storage\n\n",
            self.stash_page.min(pages - 1) + 1,
            pages
        );
        ctx.reset_style();
        let start = self.stash_page * STASH_PAGE_SIZE;
        ctx.goto(5, 2);
        ctx.set_sgr(93);
        ctx.print("STASH (uppercase to withdraw)");
        ctx.reset_style();
        let mut row = 6usize;
        for (slot, item) in self.stash.iter().skip(start).take(STASH_PAGE_SIZE).enumerate() {
            ctx.goto(row, 2);
            write!(
                ctx,
                "{} - {}",
                (b'A' + slot as u8) as char,
                Self::stash_label(item)
            );
            row += 1;
        }
        if self.stash.is_empty() {
            ctx.goto(row, 2);
            ctx.set_sgr(90);
            ctx.print("(empty)");
            ctx.reset_style();
        }
        ctx.goto(5, 42);
        ctx.set_sgr(93);
        ctx.print("CARRIED (lowercase to deposit)");
        ctx.reset_style();
        let carried = self.carried_lines();
        let mut row = 6usize;
        for (letter, label) in carried.iter().take(22) {
            ctx.goto(row, 42);
            let text = alloc::format!("{} - {}", letter, label);
            let short: alloc::string::String = text.chars().take(38).collect();
            ctx.print(&short);
            row += 1;
        }
        if carried.is_empty() {
            ctx.goto(row, 42);
            ctx.set_sgr(90);
            ctx.print("(empty)");
            ctx.reset_style();
        }
        ctx.goto(30, 2);
        ctx.set_sgr(90);
        ctx.print(" Lowercase deposits a carried stack/gear; uppercase withdraws. </> page, Esc/q close.\n");
        ctx.reset_style();
    }

    pub(super) fn jump_to_depth(&mut self, target: u32) -> bool {
        if target == 0 || target == self.depth {
            return false;
        }
        let target_index = target.saturating_sub(1) as usize;
        let exists = self
            .levels
            .get(target_index)
            .and_then(|slot| slot.as_ref())
            .is_some();
        if !exists {
            return false;
        }
        let companions = self.take_companions();
        let old_depth = self.depth;
        self.store_current_level();
        self.depth = target;
        self.house_door_slam_shown = false;
        let snapshot = self
            .levels
            .get_mut(target_index)
            .and_then(|slot| slot.take())
            .expect("checked snapshot exists");
        let marker = if target > old_depth {
            TILE_STAIRS_UP
        } else {
            TILE_STAIRS
        };
        self.restore_level_snapshot(snapshot, marker);
        self.place_companions(companions);
        self.tick_corpses();
        true
    }

    pub(super) fn read_recall_scroll(&mut self, index: usize) -> bool {
        if index >= self.scroll_stacks.len() {
            return false;
        }
        let target = if self.depth > 1 {
            self.recall_depth = self.depth;
            1u32
        } else {
            self.recall_target_in_town()
        };
        if target == 0 || target == self.depth {
            self.set_message("The recall magic has no destination yet.");
            return false;
        }
        let kind = self.scroll_stacks[index].kind;
        self.break_conduct(CONDUCT_ILLITERATE);
        let was_identified = self.is_scroll_identified(kind);
        let old_name = self.scroll_display_name(kind, was_identified);
        let new_name = self.scroll_display_name(kind, true);
        self.scroll_stacks[index].count -= 1;
        if self.scroll_stacks[index].count == 0 {
            self.scroll_stacks.remove(index);
        }
        if !was_identified {
            self.change_sanity(-1, "forbidden scroll");
            self.mark_scroll_identified(kind);
            self.set_message(&alloc::format!(
                "You read the {}. It is a {}!",
                old_name, new_name
            ));
        } else {
            self.set_message(&alloc::format!("You read the {}.", new_name));
        }
        self.record_debug(alloc::format!("Player read {}.", new_name));
        let from = self.depth;
        if self.jump_to_depth(target) {
            self.set_message(&alloc::format!(
                "The word of recall carries you to depth {}.",
                target
            ));
            self.record_recap(alloc::format!(
                "Recalled from depth {} to depth {}.",
                from,
                target
            ));
            true
        } else {
            self.set_message("The word of recall cannot find its destination.");
            false
        }
    }

    pub(super) fn recall_target_in_town(&self) -> u32 {
        if self.recall_depth > 1 {
            self.recall_depth
        } else if self.deepest_depth > 1 {
            self.deepest_depth
        } else {
            0
        }
    }
}
