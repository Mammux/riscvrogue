//! Drawing the map, HUD, side panel, and full-screen views.

use super::*;

/// Frame interval for gentle ambient animations such as firelight.
pub(super) const FLICKER_FRAME_MS: u64 = 160;

/// A dimmer palette used for explored tiles and objects currently out of
/// sight, inspired by the memory shading in Brogue and Dungeon Crawl.
pub(super) fn dim_color(color: u8) -> u8 {
    match color {
        33 | 37 => 90,
        91..=96 => color - 60,
        97 => 37,
        other => other,
    }
}

/// A mostly red ember color with an occasional yellow flicker, shifted by
/// position so nearby fires do not blink in lockstep.
pub(super) fn flame_color(x: usize, y: usize, phase: u64) -> u8 {
    let flicker = phase
        .wrapping_add((x as u64).wrapping_mul(7))
        .wrapping_add((y as u64).wrapping_mul(13));
    if flicker % 6 == 0 {
        93
    } else {
        91
    }
}

fn message_color(_age: usize, current_turn: bool) -> u8 {
    if current_turn {
        // Every line of a message produced by this action stays bright; a
        // wrapped description should not have a gray first line.
        97
    } else {
        // Outdated messages fade uniformly to gray, including a wrapped
        // message's final line.
        90
    }
}

impl DungeonState {
    /// Whether timed visual polish should run at all.
    pub(super) fn animations_active(&self) -> bool {
        self.options.color
            && !self.choosing_class
            && !self.choosing_path
            && !self.is_dead()
            && self.boon_choice.is_none()
            && !self.options.debug_open
            && !self.talent_screen
            && !self.world_history_open
            && !self.stash_open
            && !self.options.history_open
            && !self.spell_help_open
            && !self.save_quit_prompt
            && self.startup_reload_prompt.is_none()
    }

    /// Whether anything on the current map actually changes between frames.
    pub(super) fn has_animated_visuals(&self) -> bool {
        if !self.animations_active() {
            return false;
        }
        let max_hp = self.max_hp().max(1);
        let low_hp = self.hit_points > 0 && self.hit_points * 4 <= max_hp;
        low_hp || self.tiles.iter().any(|&tile| tile == TILE_CAMPFIRE)
    }

    pub(super) fn hp_color(&self) -> u8 {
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
            " STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {} | {} P{}",
            strength,
            dex,
            con,
            int,
            wis,
            cha,
            self.alignment.label(),
            self.piety.clamp(0, 100)
        );
        (hp_part, rest_part, ability_line)
    }

    #[allow(dead_code)]
    pub(super) fn format_hud(&self) -> alloc::string::String {
        let (hp, rest, abilities) = self.format_hud_parts();
        alloc::format!("{}{}\n{}", hp, rest, abilities)
    }

    fn hunger_status_text(&self) -> Option<&'static str> {
        match self.hunger_stage() {
            HungerStage::Hungry => Some("Hungry"),
            HungerStage::VeryHungry => Some("Very Hungry"),
            HungerStage::Starving => Some("Starving"),
            HungerStage::WellFed | HungerStage::Normal => None,
        }
    }

    pub(super) fn condition_status(&self) -> Option<alloc::string::String> {
        let overweight = self.is_overweight();
        let hunger = self.hunger_status_text();
        let troubled_mind = self.sanity < 100 || self.madness_turns > 0;
        if self.poisoned_turns == 0
            && !self.diseased
            && self.confused_turns == 0
            && self.blinded_turns == 0
            && self.stunned_turns == 0
            && !overweight
            && hunger.is_none()
            && !troubled_mind
        {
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
        if self.confused_turns > 0 {
            if any {
                text.push(',');
            }
            text.push_str(" Confused");
            any = true;
        }
        if self.blinded_turns > 0 {
            if any {
                text.push(',');
            }
            text.push_str(" Blinded");
            any = true;
        }
        if self.stunned_turns > 0 {
            if any {
                text.push(',');
            }
            text.push_str(" Stunned");
            any = true;
        }
        if let Some(hunger) = hunger {
            if any {
                text.push(',');
            }
            text.push(' ');
            text.push_str(hunger);
            any = true;
        }
        if troubled_mind {
            if any {
                text.push(',');
            }
            if self.madness_turns > 0 {
                text.push_str(&alloc::format!(
                    " Madness ({} turn{})",
                    self.madness_turns,
                    if self.madness_turns == 1 { "" } else { "s" }
                ));
            } else {
                text.push_str(&alloc::format!(
                    " Sanity {} ({})",
                    self.sanity,
                    self.sanity_tier()
                ));
            }
        }
        Some(text)
    }

    pub(super) fn render<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>, visibility: &[bool]) {
        let visual_phase = ctx.now_ms() / FLICKER_FRAME_MS;
        ctx.cls();
        // Leave the top row blank so text stays clear of rounded/scaled
        // display corners, then draw a fixed-height message panel: three
        // message rows plus one prompt row. The constant height means the
        // map never shifts as messages change.
        ctx.put_char(b'\n');
        let (lines, more) = self.wrapped_message_page();
        let visible_lines = lines.len().min(MESSAGE_LINES);
        for row in 0..MESSAGE_LINES {
            if let Some(line) = lines.get(row) {
                let age = visible_lines.saturating_sub(1).saturating_sub(row);
                ctx.set_sgr(message_color(age, line.current_turn));
                ctx.print(&line.text);
                ctx.reset_style();
            }
            ctx.put_char(b'\n');
        }
        if more {
            ctx.set_sgr(93);
            ctx.print("--more--");
            ctx.reset_style();
        } else if self.message_history_page > 0 {
            ctx.set_sgr(93);
            ctx.print("--history--");
            ctx.reset_style();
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
                    let def = monster.kind.def();
                    self.draw_tile(ctx, def.glyph, def.color);
                } else if let Some(item) = self.items.iter().find(|i| i.x == x && i.y == y) {
                    let base = if item.is_myth_food() {
                        33
                    } else if item.unique > 0 || item.myth_id > 0 {
                        93
                    } else if item.bonus > 0 {
                        95
                    } else {
                        item.kind.color()
                    };
                    let color = if visible { base } else { dim_color(base) };
                    self.draw_tile(ctx, item.glyph(), color);
                } else if let Some(site) = self.plot_site_at(x, y) {
                    let color = if visible { 93 } else { dim_color(93) };
                    self.draw_tile(ctx, site.kind.glyph(), color);
                } else if self
                    .corpses
                    .iter()
                    .any(|corpse| corpse.x as usize == x && corpse.y as usize == y)
                {
                    let rotten = self
                        .corpses
                        .iter()
                        .filter(|corpse| corpse.x as usize == x && corpse.y as usize == y)
                        .all(|corpse| self.corpse_rotten(corpse));
                    let color = if !visible || rotten { 90 } else { 37 };
                    self.draw_tile(ctx, b'%', color);
                } else {
                    self.draw_map_tile(ctx, x, y, self.tile(x, y), visible, visual_phase);
                }
            }
            ctx.put_char(b'\n');
        }

        ctx.put_char(b'\n');
        let (hp_part, rest_part, ability_line) = self.format_hud_parts();
        let max_hp = self.max_hp().max(1);
        let low_hp_pulse = self.hit_points > 0
            && self.hit_points * 4 <= max_hp
            && (visual_phase / 2) % 2 == 1;
        ctx.set_sgr(if low_hp_pulse { 31 } else { self.hp_color() });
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

    pub(super) fn render_side_panel<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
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
        let item_line = |ctx: &mut BTerm<'_, C>,
                         row: usize,
                         text: &str,
                         muted: bool,
                         color: Option<u8>| {
            ctx.goto(row, COL);
            if muted {
                ctx.set_sgr(90);
            } else if let Some(color) = color {
                ctx.set_sgr(color);
            }
            ctx.print(text);
            if muted || color.is_some() {
                ctx.reset_style();
            }
        };
        let muting_eat = matches!(self.item_prompt, Some(ItemPrompt::Eat));
        let muting_quaff = matches!(self.item_prompt, Some(ItemPrompt::Quaff));
        let muting_equip = matches!(self.item_prompt, Some(ItemPrompt::Equip));
        let muting_drop = matches!(self.item_prompt, Some(ItemPrompt::Drop));
        let muting_apply = matches!(self.item_prompt, Some(ItemPrompt::Apply));
        let muting_read = matches!(self.item_prompt, Some(ItemPrompt::ReadScroll));
        let muting_identify = matches!(self.item_prompt, Some(ItemPrompt::IdentifyTarget));
        let muting_cook = matches!(self.item_prompt, Some(ItemPrompt::Cook));

        if matches!(self.item_prompt, Some(ItemPrompt::Brew)) {
            line(ctx, row, 96, "BREW");
            row += 1;
            let choices = self.brewable_recipes();
            for (index, &recipe_index) in choices.iter().enumerate() {
                if row > 25 {
                    break;
                }
                let text = alloc::format!(
                    "{} - {}",
                    (b'a' + index as u8) as char,
                    self.recipe_label(recipe_index)
                );
                let shown: alloc::string::String = text.chars().take(38).collect();
                line(ctx, row, 97, &shown);
                row += 1;
            }
            if row > 5 {
                row += 1;
            }
            line(ctx, row, 90, "Esc cancel");
            return;
        }
        if matches!(self.item_prompt, Some(ItemPrompt::Butcher)) {
            line(ctx, row, 96, "BUTCHER");
            row += 1;
            if let Some(choices) = &self.butcher_choices {
                for (index, &corpse_index) in choices.iter().enumerate() {
                    if row > 25 || corpse_index >= self.corpses.len() {
                        break;
                    }
                    let text = alloc::format!(
                        "{} - {}",
                        (b'a' + index as u8) as char,
                        self.corpse_description(&self.corpses[corpse_index])
                    );
                    line(ctx, row, 97, &text);
                    row += 1;
                }
            }
            if row > 5 {
                row += 1;
            }
            line(ctx, row, 90, "Esc cancel");
            return;
        }
        if let Some(ItemPrompt::GetJarItem(jar_letter)) = self.item_prompt {
            if let Some(jar) = self.jars.iter().find(|jar| jar.letter == jar_letter) {
                let title = alloc::format!(
                    "{} JAR [{}/{}]",
                    jar.kind.label().to_ascii_uppercase(),
                    jar.used_units(),
                    jar.capacity
                );
                line(ctx, row, 96, &title);
                row += 1;
                for (index, stack) in jar.contents.iter().enumerate() {
                    if row > 30 {
                        break;
                    }
                    let letter = (b'a' + index as u8) as char;
                    let name = self.stored_stack_name(stack);
                    let text = if stack.count > 1 {
                        alloc::format!("{} - {} x{}", letter, name, stack.count)
                    } else {
                        alloc::format!("{} - {}", letter, name)
                    };
                    let shown: alloc::string::String = text.chars().take(38).collect();
                    line(ctx, row, 97, &shown);
                    row += 1;
                }
                if jar.contents.is_empty() {
                    line(ctx, row, 90, "(empty)");
                    row += 1;
                }
                row += 1;
                line(ctx, row, 90, "Esc cancel");
                row += 1;
                let prompt_text = Self::item_prompt_text(
                    ItemPrompt::GetJarItem(jar_letter),
                    self.item_prompt_count,
                );
                line(ctx, row, 93, &prompt_text);
                return;
            }
        }
        if let Some(choices) = &self.travel_choices {
            line(ctx, row, 96, "TRAVEL");
            row += 1;
            for (index, choice) in choices.iter().enumerate() {
                if row > 25 {
                    break;
                }
                let label = alloc::string::String::from_utf8_lossy(&choice.label);
                let shown: alloc::string::String = label.chars().take(30).collect();
                let text = alloc::format!("{} {}", (b'a' + index as u8) as char, shown);
                line(ctx, row, 97, &text);
                row += 1;
            }
            if row > 5 {
                row += 1;
            }
            line(ctx, row, 90, "Esc cancel");
            return;
        }
        if self.options.help_open {
            // The panel is 38 columns wide and ends above the HUD at row 36.
            // Clip text defensively and never draw below the assigned area.
            let help_line = |ctx: &mut BTerm<'_, C>, row: usize, sgr: u8, text: &str| {
                if row > 35 {
                    return;
                }
                let shown: alloc::string::String = text.chars().take(80 - COL).collect();
                line(ctx, row, sgr, &shown);
            };
            help_line(ctx, row, 96, "HELP");
            row += 1;
            for text in [
                "Move: hjkl/yubn/arrows/1-9",
                "Run: Shift+arrows",
                "Explore o  Travel t  Wait .",
                "Get ,  Look : or /  Search s",
                "Loot #loot  Notes #note",
                "Look mode: t travel  N note",
                "Inventory i  Equip w  Unequip T",
                "Apply a  Fire f  Drop d",
                "Eat e  Quaff q  Read r  Cast c",
                "Stairs >/<  #down #up",
                "Talents v/#talents  Skills #skills",
                "Train #train  Jars p put, g get",
                "Brew #brew  Boons #boons",
                "Butcher B  Cook #cook  Pray #pray",
                "Monster #monster  Examine #examine",
                "Conducts #conduct  Shop #shop",
                "Recruit #recruit",
                "Companions #companions",
                "History #history  Stash #stash (D1)",
                "Save S  Load L  Options O  Help ?",
                "Debug D  Quit #quit  Esc close",
            ] {
                help_line(ctx, row, 97, text);
                row += 1;
            }
            row += 1;
            help_line(ctx, row, 96, "THREADS");
            row += 1;
            let mut any_lead = false;
            for thread in &self.threads {
                if let Some((title, lead)) = thread.lead_text() {
                    help_line(ctx, row, 93, title);
                    row += 1;
                    help_line(ctx, row, 97, lead);
                    row += 1;
                    any_lead = true;
                }
            }
            if !any_lead {
                help_line(ctx, row, 90, "None discovered yet.");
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

        if let Some(shop_index) = self.shop_at {
            if matches!(self.item_prompt, Some(ItemPrompt::ShopSell)) {
                // Selling needs the player's own inventory, so fall through to
                // the normal inventory panel below.
            } else {
                if let Some(shop) = self.shops.get(shop_index) {
                    line(ctx, row, 96, &alloc::format!("SHOP - {}", shop.kind.name()));
                    row += 1;
                    line(ctx, row, 93, &alloc::format!("Gold: {}", self.money));
                    row += 1;
                    for (index, item) in shop.stock.iter().enumerate().take(10) {
                        let letter = (b'a' + index as u8) as char;
                        let price = self.shop_price(item);
                        let label = self.pickup_item_label(item);
                        let text = alloc::format!("{} - {} ({}g)", letter, label, price);
                        let short: alloc::string::String = text.chars().take(38).collect();
                        line(ctx, row, 97, &short);
                        row += 1;
                    }
                    line(ctx, row, 93, "Buy: letter  Sell: s");
                    row += 1;
                    line(ctx, row, 90, "Esc: leave shop");
                }
                return;
            }
        }
        if self.options.inventory_open {
            line(ctx, row, 96, "INVENTORY");
            row += 1;
            ctx.goto(row, COL);
            write!(
                ctx,
                "Weight: {}/{}",
                self.carried_weight(),
                self.max_carry_weight()
            );
            row += 1;
            line(ctx, row, 96, "Carried:");
            row += 1;
            let money_muted = muting_eat
                || muting_quaff
                || muting_equip
                || muting_apply
                || muting_read
                || muting_identify
                || muting_cook
                || (muting_drop && self.money == 0);
            let money_text = alloc::format!("$ - {} gold", self.money);
            item_line(ctx, row, &money_text, money_muted, None);
            row += 1;
            if self.inventory.is_empty()
                && self.potion_stacks.is_empty()
                && self.scroll_stacks.is_empty()
                && self.food_stacks.is_empty()
                && self.jars.is_empty()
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
                    let whetstone = is_whetstone_myth(stack.myth_id);
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_eat
                            || muting_equip
                            || muting_read
                            || muting_identify
                            || muting_cook
                            || (muting_quaff && whetstone)
                            || (muting_apply && !whetstone),
                        None,
                    );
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
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_eat
                            || muting_quaff
                            || muting_equip
                            || muting_apply
                            || muting_cook
                            || (muting_identify && self.is_scroll_identified(stack.kind)),
                        None,
                    );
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
                        muting_quaff
                            || muting_equip
                            || muting_apply
                            || muting_read
                            || muting_identify
                            || (muting_cook && !stack.kind.is_raw_meat()),
                        None,
                    );
                    row += 1;
                }
                if let Some(jar) = self.jars.iter().find(|jar| jar.letter == letter) {
                    let text = self.jar_display_line(jar);
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_eat
                            || muting_equip
                            || muting_apply
                            || muting_read
                            || muting_identify
                            || muting_cook,
                        None,
                    );
                    row += 1;
                }
                if let Some(gear) = self.inventory.iter().find(|gear| gear.letter == letter) {
                    let text = alloc::format!("{} - {}", letter as char, gear.inventory_name());
                    let color = if gear.has_known_blessing() {
                        Some(93)
                    } else {
                        None
                    };
                    item_line(
                        ctx,
                        row,
                        &text,
                        muting_eat
                            || muting_quaff
                            || muting_apply
                            || muting_read
                            || muting_cook
                            || (muting_equip && !gear.kind.is_gear())
                            || (muting_identify && !gear.needs_identification()),
                        color,
                    );
                    row += 1;
                }
            }
            line(ctx, row, 96, "Equipped:");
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
                let text = alloc::format!(
                    "{} - {}: {}",
                    gear.letter as char,
                    label,
                    gear.inventory_name()
                );
                let color = if gear.has_known_blessing() {
                    Some(93)
                } else {
                    None
                };
                item_line(
                    ctx,
                    row,
                    &text,
                    muting_eat
                        || muting_quaff
                        || muting_equip
                        || muting_drop
                        || muting_apply
                        || muting_read
                        || muting_cook
                        || (muting_identify && !gear.needs_identification()),
                    color,
                );
                row += 1;
            }
            if let Some(prompt) = self.item_prompt {
                let prompt_text = Self::item_prompt_text(prompt, self.item_prompt_count);
                line(ctx, row, 93, &prompt_text);
                row += 1;
            }
            if let Some(buf) = &self.money_drop_input {
                let amount = core::str::from_utf8(buf).unwrap_or("");
                let text = alloc::format!("Drop how many coins? {}_", amount);
                line(ctx, row, 93, &text);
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
            let history_line = alloc::format!(
                "R Hall of Legends ({} run{})",
                self.options.run_history.count,
                if self.options.run_history.count == 1 { "" } else { "s" }
            );
            line(ctx, row, 97, &history_line);
            row += 1;
            line(ctx, row, 90, "O Close options");
        }
    }

    pub(super) fn render_history<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        ctx.print(" HALL OF LEGENDS\n\n");
        ctx.reset_style();
        let records = self.options.run_history.records();
        if records.is_empty() {
            ctx.print(" No runs recorded yet.\n");
        } else {
            for (index, record) in records.iter().enumerate() {
                let path = record
                    .path
                    .map(|path| path.label())
                    .unwrap_or("no path");
                ctx.set_sgr(93);
                write!(
                    ctx,
                    " {}. {} - {} level {} depth {} turns {} gold {}\n",
                    index + 1,
                    record.class.label(),
                    path,
                    record.level,
                    record.depth,
                    compact_count(record.turns),
                    compact_count(record.gold as u64)
                );
                ctx.reset_style();
                write!(
                    ctx,
                    "    Cause: {}  Seed: 0x{:016x}\n",
                    death_cause_label(record.cause),
                    record.seed
                );
            }
        }
        ctx.put_char(b'\n');
        ctx.set_sgr(90);
        ctx.print(" Press R, Enter, Space, or Esc to close.\n");
        ctx.reset_style();
    }

    pub(super) fn render_boon_draft<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        let Some(draft) = &self.boon_choice else {
            return;
        };
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        write!(ctx, " Choose a boon from {}\n\n", self.god.label());
        ctx.reset_style();
        for (index, &id) in draft.offered.iter().enumerate() {
            let Some(def) = boon_def(id) else {
                continue;
            };
            let letter = (b'a' + index as u8) as char;
            ctx.set_sgr(93);
            write!(
                ctx,
                " {} - {} [{}] rank {}/{}\n",
                letter,
                def.name,
                def.rarity.label(),
                self.boon_rank(id),
                def.max_rank
            );
            ctx.reset_style();
            for line in wrap_message_text(def.description, 68) {
                write!(ctx, "     {}\n", line);
            }
            if !def.prereqs.is_empty() {
                let mut prereq_text = alloc::string::String::new();
                for prereq in def.prereqs {
                    if let Some(pre) = boon_def(*prereq) {
                        if !prereq_text.is_empty() {
                            prereq_text.push_str(", ");
                        }
                        prereq_text.push_str(pre.name);
                    }
                }
                ctx.set_sgr(90);
                write!(ctx, "     Requires: {}\n", prereq_text);
                ctx.reset_style();
            }
            ctx.put_char(b'\n');
        }
        ctx.set_sgr(90);
        ctx.print(" Press a, b, or c to choose. Esc declines.\n");
        ctx.reset_style();
    }

    pub(super) fn render_reload_prompt<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        ctx.print(" Saved game found\n\n");
        ctx.reset_style();
        ctx.print(" Reload the saved game? [y/n]\n");
        ctx.set_sgr(93);
        ctx.print("\n Reloading will delete the save file.\n");
        ctx.reset_style();
        ctx.set_sgr(90);
        ctx.print(" y - reload and delete save   n - start a new game\n");
        ctx.reset_style();
    }

    pub(super) fn render_spell_help<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        let mana = if self.max_mana() > 0 {
            alloc::format!("  MP {}/{}", self.mana, self.max_mana())
        } else {
            alloc::string::String::new()
        };
        write!(
            ctx,
            " SPELLS -- {} level {}{}\n",
            self.class_title(),
            self.level,
            mana
        );
        ctx.set_sgr(97);
        ctx.print(" White: castable   Grey: unlocks later\n\n");
        ctx.reset_style();
        for spell in self.spells() {
            let locked = self.level < spell.level;
            let cost = self.spell_cost_label(spell);
            ctx.set_sgr(if locked { 90 } else { 97 });
            if locked {
                write!(
                    ctx,
                    " {} {:<20} Lv{} {} (locked)\n",
                    spell.key as char, spell.name, spell.level, cost
                );
            } else {
                write!(
                    ctx,
                    " {} {:<20} Lv{} {}\n",
                    spell.key as char, spell.name, spell.level, cost
                );
            }
            ctx.set_sgr(if locked { 90 } else { 93 });
            for line in wrap_message_text(spell.description, 72) {
                ctx.print("    ");
                ctx.print(&line);
                ctx.put_char(b'\n');
            }
            ctx.reset_style();
        }
        ctx.put_char(b'\n');
        ctx.set_sgr(90);
        ctx.print(" Press ? or Esc to return to casting.\n");
        ctx.reset_style();
    }

    pub(super) fn render_class_select<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        let title = "CHOOSE A CHARACTER CLASS";
        ctx.goto(1, (80 - title.len()) / 2);
        ctx.set_sgr(96);
        ctx.print(title);
        ctx.reset_style();

        let class_entry = |ctx: &mut BTerm<'_, C>,
                           row: usize,
                           col: usize,
                           color: u8,
                           key: char,
                           name: &str,
                           desc: &str| {
            ctx.goto(row, col);
            ctx.set_sgr(color);
            write!(ctx, "  {} - {}", key, name);
            ctx.reset_style();
            ctx.goto(row + 1, col + 2);
            ctx.print(desc);
        };
        let left = 2usize;
        let right = 42usize;
        class_entry(
            ctx, 3, left, 93, 'W', "Warrior", "Strength gives extra melee damage.",
        );
        class_entry(
            ctx, 6, left, 92, 'R', "Rogue", "Finesse, Sneak Attack; dagger.",
        );
        class_entry(
            ctx, 9, left, 95, 'P', "Paladin", "WIS adds damage, AC, Heal, Smite.",
        );
        class_entry(
            ctx, 12, left, 94, 'C', "Cleric", "WIS fuels Heal, cures, and Smite.",
        );
        class_entry(
            ctx, 3, right, 96, 'Z', "Wizard", "INT fuels mana for spells.",
        );
        class_entry(
            ctx, 6, right, 92, 'A', "Ranger", "DEX sharpens ranged weapons; bow.",
        );
        class_entry(
            ctx, 9, right, 95, 'M', "Bard", "CHA fuels songs and spells.",
        );
        class_entry(
            ctx, 12, right, 93, 'D', "Druid", "WIS fuels nature magic; wild shape.",
        );

        ctx.goto(15, 2);
        ctx.set_sgr(90);
        ctx.print("Press W, R, P, C, Z, A, M, or D to begin.");
        ctx.reset_style();

        ctx.goto(17, 1);
        ctx.set_sgr(96);
        ctx.print("LEGACY & CHALLENGES");
        ctx.reset_style();

        ctx.goto(18, 1);
        ctx.set_sgr(93);
        write!(ctx, "Renown: {}", self.options.renown);
        ctx.set_sgr(97);
        ctx.print("  Earned once per death: depth*10 + level*5 + gold/100.");
        ctx.reset_style();

        let active_perks = (0..PERK_COUNT)
            .filter(|&index| self.options.active_perks & (1 << index) != 0)
            .count();
        ctx.goto(19, 1);
        ctx.set_sgr(93);
        ctx.print("Perks (K):");
        ctx.set_sgr(97);
        write!(
            ctx,
            " spend renown on permanent upgrades; {} of 2 active.",
            active_perks
        );
        ctx.reset_style();

        ctx.goto(20, 1);
        ctx.set_sgr(93);
        ctx.print("Seed (E):");
        ctx.set_sgr(97);
        ctx.print(" enter decimal or 0x hex; Enter starts, Esc cancels.");
        ctx.reset_style();

        ctx.goto(21, 1);
        ctx.set_sgr(93);
        ctx.print("Challenges (1-4):");
        ctx.set_sgr(97);
        ctx.print(" fixed seeds; best depth, level, and turns below.");
        ctx.reset_style();

        ctx.goto(23, 1);
        if let Some(buf) = &self.seed_input {
            ctx.set_sgr(96);
            write!(
                ctx,
                "Seed: {}_",
                core::str::from_utf8(buf).unwrap_or("")
            );
        } else if self.challenge_seed != 0 {
            ctx.set_sgr(96);
            write!(ctx, "Seed: 0x{:016x}", self.challenge_seed);
        } else {
            ctx.set_sgr(90);
            ctx.print("Seed: random");
        }
        ctx.reset_style();

        for (index, &(name, seed)) in FEATURED_CHALLENGES.iter().enumerate() {
            let record = self.options.challenge_records[index];
            ctx.goto(24 + index, 1);
            ctx.set_sgr(90);
            write!(
                ctx,
                "{} {} (0x{:08x}) best D{} L{} T{}",
                index + 1,
                name,
                seed as u32,
                record.best_depth,
                record.best_level,
                record.best_turns
            );
            ctx.reset_style();
        }
    }

    pub(super) fn render_path_select<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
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

    pub(super) fn render_dead<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        // Keep the top row clear of rounded display corners.
        ctx.put_char(b'\n');
        ctx.set_sgr(91);
        ctx.print(" You are dead.\n");
        ctx.reset_style();
        if let Some(recap) = &self.death_recap {
            let cause: alloc::string::String = recap.killer.chars().take(70).collect();
            writeln!(ctx, " Killed by {} on depth {}", cause, recap.depth);
            write!(
                ctx,
                " {} Piety {}   Conducts intact {}/5   Score {}\n",
                recap.alignment.label(),
                recap.piety,
                recap.conducts_intact,
                compact_count(recap.score as u64)
            );
            write!(
                ctx,
                " Seed 0x{:016x}   Deepest depth {}\n",
                self.seed, self.deepest_depth
            );
            if self.challenge_seed != 0 {
                if let Some(index) = FEATURED_CHALLENGES
                    .iter()
                    .position(|&(_, seed)| seed == self.challenge_seed)
                {
                    let record = self.options.challenge_records[index];
                    write!(
                        ctx,
                        " Challenge: {} best D{} L{} T{}\n",
                        FEATURED_CHALLENGES[index].0,
                        record.best_depth,
                        record.best_level,
                        record.best_turns
                    );
                }
            }
            ctx.put_char(b'\n');
        } else {
            write!(
                ctx,
                " Score: {}\n\n",
                compact_count(self.current_score() as u64)
            );
        }
        let max_hp = compact_count(self.max_hp().max(0) as u64);
        write!(
            ctx,
            " {} level {}   Depth {}   Turns {}\n",
            self.class_title(),
            compact_count(self.level as u64),
            compact_count(self.depth as u64),
            compact_count(self.turn)
        );
        write!(
            ctx,
            " HP 0/{}   AC {}   XP {}   Gold {}\n",
            max_hp,
            compact_count(self.armor_class().max(0) as u64),
            compact_count(self.xp.max(0) as u64),
            compact_count(self.money as u64)
        );
        write!(
            ctx,
            " STR {}  DEX {}  CON {}  INT {}  WIS {}  CHA {}\n\n",
            compact_count(self.strength.max(0) as u64),
            compact_count(self.dexterity.max(0) as u64),
            compact_count(self.constitution.max(0) as u64),
            compact_count(self.intelligence.max(0) as u64),
            compact_count(self.wisdom.max(0) as u64),
            compact_count(self.charisma.max(0) as u64)
        );
        if !self.recap_log.is_empty() {
            ctx.print(" Final moments:\n");
            let start = self.recap_log.len().saturating_sub(8);
            for entry in &self.recap_log[start..] {
                let text = alloc::string::String::from_utf8_lossy(entry);
                for line in wrap_message_text(&text, 70) {
                    write!(ctx, "  {}\n", line);
                }
            }
            ctx.put_char(b'\n');
        }
        let mut any_thread = false;
        for thread in &self.threads {
            if let Some((title, lead)) = thread.lead_text() {
                if !any_thread {
                    ctx.print(" Threads:\n");
                    any_thread = true;
                }
                write!(ctx, "  {} - {}\n", title, lead);
            }
        }
        if any_thread {
            ctx.put_char(b'\n');
        }
        if !self.scoreboard.is_empty() {
            ctx.print(" High scores:\n");
            for (index, entry) in self.scoreboard.iter().take(5).enumerate() {
                let cause: alloc::string::String = entry.killer.chars().take(28).collect();
                write!(
                    ctx,
                    "  {}. {}  {} L{} D{}  {}\n",
                    index + 1,
                    compact_count(entry.score as u64),
                    entry.class.short_label(),
                    entry.level,
                    entry.depth,
                    cause
                );
            }
            ctx.put_char(b'\n');
        }
        ctx.print(" Press q to return to class selection.\n");
    }

    fn draw_map_tile<C: Console + ?Sized>(
        &self,
        ctx: &mut BTerm<'_, C>,
        x: usize,
        y: usize,
        tile: u8,
        visible: bool,
        visual_phase: u64,
    ) {
        let shade = |color: u8| if visible { color } else { dim_color(color) };
        if let Some((kind, hidden)) = trap_from_tile(tile) {
            if hidden {
                if self.options.graphical_tiles {
                    self.draw_tile(ctx, 0xFA, shade(92));
                } else {
                    self.draw_tile(ctx, b'.', shade(92));
                }
            } else {
                self.draw_tile(ctx, kind.glyph(), shade(91));
            }
            return;
        }
        if self.options.graphical_tiles {
            match tile {
                TILE_WALL | TILE_HIDDEN_DOOR => {
                    self.draw_tile(ctx, self.wall_glyph(x, y), shade(37))
                }
                TILE_ROOM => self.draw_tile(ctx, 0xFA, shade(92)),
                TILE_DOOR => self.draw_tile(ctx, b'+', shade(33)),
                TILE_DOOR_OPEN => self.draw_tile(ctx, 0xFE, shade(33)),
                TILE_CHEST => self.draw_tile(ctx, b'(', shade(33)),
                TILE_STAIRS => self.draw_tile(ctx, b'>', shade(97)),
                TILE_STAIRS_UP => self.draw_tile(ctx, b'<', shade(97)),
                TILE_SHOPKEEPER => self.draw_tile(ctx, b'@', shade(93)),
                TILE_STATUE => self.draw_tile(ctx, b'&', shade(37)),
                TILE_BONES => self.draw_tile(ctx, b'%', shade(37)),
                TILE_GRAVE => self.draw_tile(ctx, b'|', shade(37)),
                TILE_WEB => self.draw_tile(ctx, b'~', if visible { 97 } else { 90 }),
                TILE_CAMPFIRE => {
                    let color = if visible {
                        flame_color(x, y, visual_phase)
                    } else {
                        90
                    };
                    self.draw_tile(ctx, b'^', color)
                }
                TILE_CORRIDOR => {
                    let glyph = if visible { 0xB1 } else { 0xB0 };
                    self.draw_tile(ctx, glyph, shade(96))
                }
                TILE_ROCK => self.draw_tile(ctx, b' ', 37),
                _ => self.draw_tile(ctx, tile, shade(37)),
            }
        } else {
            match tile {
                TILE_WALL | TILE_HIDDEN_DOOR => self.draw_tile(ctx, b'#', shade(37)),
                TILE_ROOM => self.draw_tile(ctx, b'.', shade(92)),
                TILE_DOOR => self.draw_tile(ctx, b'+', shade(33)),
                TILE_DOOR_OPEN => self.draw_tile(ctx, b'-', shade(33)),
                TILE_CHEST => self.draw_tile(ctx, b'(', shade(33)),
                TILE_STAIRS => self.draw_tile(ctx, b'>', shade(97)),
                TILE_STAIRS_UP => self.draw_tile(ctx, b'<', shade(97)),
                TILE_SHOPKEEPER => self.draw_tile(ctx, b'@', shade(93)),
                TILE_STATUE => self.draw_tile(ctx, b'&', shade(37)),
                TILE_BONES => self.draw_tile(ctx, b'%', shade(37)),
                TILE_GRAVE => self.draw_tile(ctx, b'|', shade(37)),
                TILE_WEB => self.draw_tile(ctx, b'~', if visible { 97 } else { 90 }),
                TILE_CAMPFIRE => {
                    let color = if visible {
                        flame_color(x, y, visual_phase)
                    } else {
                        90
                    };
                    self.draw_tile(ctx, b'^', color)
                }
                TILE_CORRIDOR => self.draw_tile(ctx, b',', shade(96)),
                TILE_ROCK => self.draw_tile(ctx, b' ', 37),
                _ => self.draw_tile(ctx, tile, shade(37)),
            }
        }
    }

    pub(super) fn wall_glyph(&self, x: usize, y: usize) -> u8 {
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

    pub(super) fn apply_options<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) {
        if self.font_dirty {
            ctx.set_font(self.options.font.kernel_index());
            self.font_dirty = false;
        }
        if self.keymap_dirty {
            ctx.set_keymap(self.options.keymap.kernel_index());
            self.keymap_dirty = false;
        }
    }

    pub(super) fn render_debug<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        write!(
            ctx,
            " DEBUG -- {} level {}\n",
            self.class_title(),
            self.level
        );
        ctx.reset_style();
        write!(
            ctx,
            " Patron: {}  Standing: {}  Prayer ready in {} turns\n",
            self.god.label(),
            self.god_standing,
            self.pray_cooldown
        );
        write!(
            ctx,
            " Patron relations: {}\n",
            self.god.relation_summary()
        );
        write!(
            ctx,
            " Prayer: {}\n",
            self.god.prayer_help()
        );
        write!(
            ctx,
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
        write!(
            ctx,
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
        write!(
            ctx,
            " Speed {}.{}  Gear AC +{}  DEX AC cap +{}  Potions {}  Poison {}\n",
            self.effective_speed() / 10,
            self.effective_speed() % 10,
            gear_ac,
            self.armor_weight_cap(),
            self.total_potions(),
            self.poisoned_turns
        );
        write!(
            ctx,
            " Status: {}{}\n",
            if self.diseased { "diseased" } else { "healthy" },
            if self.poisoned_turns > 0 { ", poisoned" } else { "" }
        );
        if self.max_mana() > 0 {
            write!(
                ctx,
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
            write!(
                ctx,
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
            write!(
                ctx,
                " {} {}: to-hit d20 + {} magic + {} bless; AC {} (body {} + bonus {})\n",
                label,
                weapon_desc,
                weapon.map(|gear| gear.to_hit_bonus()).unwrap_or(0),
                parts.bless,
                weapon.map(|gear| gear.kind.gear_ac() + gear.ac_bonus()).unwrap_or(0),
                weapon.map(|gear| gear.kind.gear_ac()).unwrap_or(0),
                weapon.map(|gear| gear.ac_bonus()).unwrap_or(0)
            );
            write!(
                ctx,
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
            write!(
                ctx,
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

    pub(super) fn render_current<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) {
        if self.options.debug_open {
            self.render_debug(ctx);
            return;
        }
        if self.talent_screen {
            self.render_talents(ctx);
            return;
        }
        if self.world_history_open {
            self.render_world_history(ctx);
            return;
        }
        if self.stash_open {
            self.render_stash(ctx);
            return;
        }
        if self.options.history_open {
            self.render_history(ctx);
            return;
        }
        if self.spell_help_open {
            self.render_spell_help(ctx);
            return;
        }
        let visibility = self.compute_visibility();
        self.update_explored(&visibility);
        self.note_visible_monsters(&visibility);
        self.render(ctx, &visibility);
        if self.options.inventory_open
            || self.options.menu_open
            || self.options.help_open
            || self.pickup_list
            || self.monster_list
            || self.travel_choices.is_some()
            || self.note_edit.is_some()
            || self.butcher_choices.is_some()
        {
            self.render_side_panel(ctx);
        }
    }
}
