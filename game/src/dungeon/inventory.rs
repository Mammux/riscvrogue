//! Picking up, dropping, wearing, using, and examining items.

use super::*;

impl DungeonState {
    pub(super) fn pickup_item_label(&self, item: &Item) -> alloc::string::String {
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

    pub(super) fn is_scroll_identified(&self, kind: ItemKind) -> bool {
        kind.scroll_index()
            .is_some_and(|index| self.scrolls_identified & (1 << index) != 0)
    }

    pub(crate) fn scroll_label(&self, kind: ItemKind) -> &'static str {
        let label = kind.scroll_index().map_or(0, |index| self.scroll_labels[index]);
        SCROLL_LABELS
            .get(label as usize)
            .copied()
            .unwrap_or(SCROLL_LABELS[0])
    }

    pub(super) fn scroll_display_name(&self, kind: ItemKind, identified: bool) -> alloc::string::String {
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

    pub(super) fn mark_scroll_identified(&mut self, kind: ItemKind) {
        if let Some(index) = kind.scroll_index() {
            self.scrolls_identified |= 1 << index;
        }
    }

    /// Handle the `,` command. Returns true when a single item was picked up
    /// immediately (the caller should consume a turn). Multiple items open the
    /// pickup chooser instead.
    pub(super) fn start_pickup(&mut self) -> bool {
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

    #[cfg(test)]
    pub(super) fn pick_item_at_player(&mut self) -> bool {
        let Some(index) = self.items.iter().position(|i| i.x == self.px && i.y == self.py) else {
            return false;
        };
        self.pick_item_at(index)
    }

    pub(super) fn auto_pickup_at_player(&mut self) -> bool {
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

    /// Pick up one item from the floor. Returns false, leaving it there, when
    /// the pack has no room.
    pub(super) fn pick_item_at(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        let item = self.items.remove(index);
        let stored = if item.kind == ItemKind::Gold {
            self.money = self.money.saturating_add(self.gold_value(&item));
            Ok(())
        } else if item.is_myth_food() || item.kind.is_food() {
            self.add_food(&item)
        } else if item.kind.is_potion() {
            self.add_potion(&item)
        } else if item.kind.is_scroll() {
            self.add_scroll(&item)
        } else {
            self.free_letter().map(|letter| {
                let mut gear = item.gear().expect("non-consumable item is gear");
                gear.letter = letter;
                self.inventory.push(gear);
            })
        };
        if let Err(reason) = stored {
            self.items.push(item);
            self.set_message(reason);
            return false;
        }
        // The action log leaves out some articles that the message has.
        let label = self.pickup_item_label(&item);
        let (shown, logged) = if item.kind == ItemKind::Gold {
            let label = alloc::format!("{} gold.", self.gold_value(&item));
            (label.clone(), label)
        } else if let Some(gear) = item.gear() {
            (alloc::format!("{}.", gear.name_with_article()), alloc::format!("{label}."))
        } else if item.myth_def().is_some() {
            (alloc::format!("{label}."), alloc::format!("{label}."))
        } else if item.kind.is_scroll() {
            (alloc::format!("a {label}."), alloc::format!("{label}."))
        } else {
            let text = alloc::format!("{} {label}.", item.kind.article());
            (text.clone(), text)
        };
        self.set_message(&alloc::format!("You pick up {shown}"));
        self.record_debug(alloc::format!("Player picked up {logged}"));
        true
    }

    /// The letter for a new pack entry, or why there is no room for one.
    fn free_letter(&self) -> Result<u8, &'static str> {
        if self.carried_len() >= MAX_CARRY {
            return Err("Your pack is full.");
        }
        self.allocate_letter().ok_or("No free inventory letter.")
    }

    fn add_food(&mut self, item: &Item) -> Result<(), &'static str> {
        if let Some(stack) = self
            .food_stacks
            .iter_mut()
            .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
        {
            stack.count = stack.count.saturating_add(1);
            return Ok(());
        }
        let letter = self.free_letter()?;
        self.food_stacks.push(FoodStack { kind: item.kind, count: 1, letter, myth_id: item.myth_id });
        Ok(())
    }

    pub(super) fn add_potion(&mut self, item: &Item) -> Result<(), &'static str> {
        if let Some(stack) = self
            .potion_stacks
            .iter_mut()
            .find(|stack| stack.kind == item.kind && stack.myth_id == item.myth_id)
        {
            stack.count = stack.count.saturating_add(1);
            return Ok(());
        }
        let letter = self.free_letter()?;
        self.potion_stacks.push(PotionStack { kind: item.kind, count: 1, letter, myth_id: item.myth_id });
        Ok(())
    }

    fn add_scroll(&mut self, item: &Item) -> Result<(), &'static str> {
        if let Some(stack) = self.scroll_stacks.iter_mut().find(|stack| stack.kind == item.kind) {
            stack.count = stack.count.saturating_add(1);
            return Ok(());
        }
        let letter = self.free_letter()?;
        self.scroll_stacks.push(ScrollStack { kind: item.kind, count: 1, letter });
        Ok(())
    }

    pub(super) fn carried_len(&self) -> usize {
        self.inventory.len()
            + self.potion_stacks.len()
            + self.scroll_stacks.len()
            + self.food_stacks.len()
    }

    pub(super) fn drop_inventory_index(&mut self, index: usize) -> bool {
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

    pub(super) fn money_drop_prompt(buf: &[u8]) -> alloc::string::String {
        if buf.is_empty() {
            alloc::string::String::from(
                "Drop how many coins? [0-9, Enter confirms, Esc cancels]",
            )
        } else {
            let amount = core::str::from_utf8(buf).unwrap_or("");
            alloc::format!(
                "Drop how many coins? {}_ [Enter confirms, Esc cancels]",
                amount
            )
        }
    }

    pub(super) fn drop_money(&mut self, amount: u32) -> bool {
        if amount == 0 || amount > self.money {
            return false;
        }
        self.money -= amount;
        let mut remaining = amount;
        while remaining > 0 {
            let chunk = remaining.min(u16::MAX as u32) as u16;
            self.items.push(Item {
                blessing: None,
                x: self.px,
                y: self.py,
                kind: ItemKind::Gold,
                amount: chunk,
                bonus: 0,
                bonus_known: false,
                unique: 0,
                myth_id: 0,
            });
            remaining -= chunk as u32;
        }
        self.set_message(&alloc::format!("You drop {} gold.", amount));
        self.record_debug(alloc::format!("Player dropped {} gold.", amount));
        true
    }

    pub(super) fn handle_money_drop_input(&mut self, key: GameKey) {
        let Some(mut buf) = self.money_drop_input.take() else {
            return;
        };
        match key {
            GameKey::Char(b'\n') | GameKey::Char(b'\r') => {
                let mut amount = 0u32;
                for &byte in &buf {
                    amount = amount
                        .saturating_mul(10)
                        .saturating_add((byte - b'0') as u32);
                }
                if amount == 0 {
                    self.replace_message("Enter at least 1 gold to drop.");
                    self.money_drop_input = Some(buf);
                    return;
                }
                if amount > self.money {
                    self.replace_message(&alloc::format!(
                        "You only have {} gold.",
                        self.money
                    ));
                    self.money_drop_input = Some(buf);
                    return;
                }
                if self.drop_money(amount) {
                    self.end_turn();
                }
            }
            GameKey::Char(0x08) | GameKey::Char(0x7f) => {
                buf.pop();
                let prompt = Self::money_drop_prompt(&buf);
                self.replace_message(&prompt);
                self.money_drop_input = Some(buf);
            }
            GameKey::Char(ch) if ch.is_ascii_digit() => {
                if buf.len() < 10 {
                    buf.push(ch);
                }
                let prompt = Self::money_drop_prompt(&buf);
                self.replace_message(&prompt);
                self.money_drop_input = Some(buf);
            }
            _ => {
                self.money_drop_input = Some(buf);
            }
        }
    }

    pub(super) fn drop_one_potion(&mut self, letter: u8) -> bool {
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

    pub(super) fn drop_one_scroll(&mut self, letter: u8) -> bool {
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

    pub(super) fn drop_one_food(&mut self, letter: u8) -> bool {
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

    pub(super) fn occupied_slots(&self) -> Vec<usize> {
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

    pub(super) fn potion_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.potion_stacks.iter().position(|stack| stack.letter == letter)
    }

    pub(super) fn scroll_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.scroll_stacks.iter().position(|stack| stack.letter == letter)
    }

    pub(super) fn food_stack_for_letter(&self, letter: u8) -> Option<usize> {
        self.food_stacks.iter().position(|stack| stack.letter == letter)
    }

    pub(super) fn total_potions(&self) -> u16 {
        self.potion_stacks
            .iter()
            .fold(0u16, |sum, stack| sum.saturating_add(stack.count))
    }

    fn allocate_letter(&self) -> Option<u8> {
        (b'a'..=b'z').find(|letter| !self.letter_in_use(*letter))
    }

    pub(super) fn carried_index_for_letter(&self, letter: u8) -> Option<usize> {
        self.inventory.iter().position(|gear| gear.letter == letter)
    }

    pub(super) fn slot_for_letter(&self, letter: u8) -> Option<usize> {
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

    pub(super) fn equip_carried(&mut self, inventory_index: usize) -> bool {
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

    pub(super) fn unequip_slot(&mut self, slot_index: usize) -> bool {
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

    pub(super) fn equip_turn_cost(kind: ItemKind) -> u8 {
        if kind.can_be_enchanted_armor() {
            2
        } else {
            1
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

    pub(super) fn examine_item(&self, letter: u8) -> Option<alloc::string::String> {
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
                if let Some(tool) = myth_tool(stack.myth_id) {
                    return Some(alloc::format!(
                        "{} It is the {}. {}",
                        def.description,
                        def.name,
                        Self::myth_tool_use_text(tool)
                    ));
                }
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

    pub(super) fn eat_food(&mut self, letter: u8) -> bool {
        let Some(index) = self.food_stack_for_letter(letter) else {
            if self.potion_stack_for_letter(letter).is_some() {
                self.set_message("That is a potion; quaff it with q.");
            } else {
                self.set_message("No food with that letter.");
            }
            return false;
        };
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

    pub(super) fn read_scroll(&mut self, letter: u8) -> bool {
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

    pub(super) fn has_unidentified_targets(&self) -> bool {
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

    pub(super) fn identify_item(&mut self, letter: u8) -> bool {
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

    pub(super) fn enchant_destruction_chance(bonus: u8) -> u32 {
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

    pub(super) fn myth_tool_use_text(tool: MythTool) -> &'static str {
        match tool {
            MythTool::Whetstone => {
                "Apply it with a to raise your wielded weapon's enchantment by 2, up to +5, without breaking it."
            }
            MythTool::CauldronOfHymir => {
                "Use it with a to drink a heroic draught that heals, fills you, blesses you, and permanently raises maximum HP by 1-3."
            }
            MythTool::Cornucopia => "Use it with a to spill a feast of three foods.",
            MythTool::MagicLamp => "Rub it with a to summon a friendly ifrit for this floor.",
            MythTool::Shamir => {
                "Use it with a, then choose a direction, to cut through up to three wall or rock tiles."
            }
            MythTool::PotOfGold => "Use it with a to pour its gold into your purse.",
        }
    }

    fn consume_potion_at(&mut self, index: usize) {
        if let Some(stack) = self.potion_stacks.get_mut(index) {
            stack.count = stack.count.saturating_sub(1);
            if stack.count == 0 {
                self.potion_stacks.remove(index);
            }
        }
    }

    fn adjacent_free_floor_for_summon(&self) -> Option<(usize, usize)> {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let x = self.px as i32 + dx;
                let y = self.py as i32 + dy;
                if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                    continue;
                }
                let (x, y) = (x as usize, y as usize);
                let index = y * W + x;
                if !is_walkable_tile(self.tiles[index]) {
                    continue;
                }
                if self.monsters.iter().any(|m| m.is_alive() && m.x == x && m.y == y) {
                    continue;
                }
                return Some((x, y));
            }
        }
        None
    }

    fn whetstone_weapon_slot(&self) -> Option<usize> {
        let right = GearSlot::RightHand.index();
        let left = GearSlot::LeftHand.index();
        for slot in [right, left] {
            if self.equipment[slot]
                .map(|gear| gear.kind.is_weapon() && !gear.kind.is_ranged_weapon())
                .unwrap_or(false)
            {
                return Some(slot);
            }
        }
        for slot in [right, left] {
            if self.equipment[slot]
                .map(|gear| gear.kind.is_weapon())
                .unwrap_or(false)
            {
                return Some(slot);
            }
        }
        None
    }

    pub(super) fn apply_carried_item(&mut self, letter: u8) -> bool {
        let Some(index) = self.potion_stack_for_letter(letter) else {
            self.set_message("That item cannot be applied.");
            return false;
        };
        let myth_id = self.potion_stacks[index].myth_id;
        let Some(tool) = myth_tool(myth_id) else {
            self.set_message("That item cannot be applied.");
            return false;
        };
        match tool {
            MythTool::Whetstone => {
                let Some(slot) = self.whetstone_weapon_slot() else {
                    self.set_message("You must wield a weapon to apply the whetstone.");
                    return false;
                };
                let Some(gear) = self.equipment.get(slot).copied().flatten() else {
                    self.set_message("You must wield a weapon to apply the whetstone.");
                    return false;
                };
                if gear.bonus >= 5 {
                    self.set_message("That weapon is already enchanted to +5.");
                    return false;
                }
                let old_name = gear.name_with_article();
                let new_bonus = (gear.bonus.saturating_add(2)).min(5);
                let mut updated = gear;
                updated.bonus = new_bonus;
                updated.bonus_known = true;
                self.equipment[slot] = Some(updated);
                self.consume_potion_at(index);
                let def = myth_def(myth_id).unwrap();
                let msg = alloc::format!(
                    "You apply the {} to {}. Its enchantment becomes +{}; the whetstone crumbles away.",
                    def.name,
                    old_name,
                    new_bonus
                );
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Player applied {} to {} (new bonus +{}), consuming it.",
                    def.name,
                    old_name,
                    new_bonus
                ));
                true
            }
            MythTool::CauldronOfHymir => {
                let bonus = (self.rng.next_u32() % 3 + 1) as u8;
                self.bonus_max_hp = self.bonus_max_hp.saturating_add(bonus);
                let heal = 12 + self.level as i32;
                let before = self.hit_points;
                self.hit_points = (self.hit_points + heal + bonus as i32).min(self.max_hp());
                self.satiety = MAX_SATIETY;
                self.bless_turns = self.bless_turns.max(10);
                self.consume_potion_at(index);
                let restored = self.hit_points - before;
                let msg = alloc::format!(
                    "You drink from Hymir's cauldron. You recover {restored} HP, your maximum HP rises by {bonus}, and you feel blessed."
                );
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Player used Cauldron of Hymir: +{} max HP (now {}), restored {} HP, blessed for 10 turns.",
                    bonus,
                    self.max_hp(),
                    restored
                ));
                true
            }
            MythTool::Cornucopia => {
                for _ in 0..3 {
                    let kind = random_food_kind(&mut self.rng);
                    self.items.push(Item {
                        blessing: None,
                        x: self.px,
                        y: self.py,
                        kind,
                        amount: 0,
                        bonus: 0,
                        bonus_known: false,
                        unique: 0,
                        myth_id: 0,
                    });
                }
                self.consume_potion_at(index);
                self.set_message(
                    "The cornucopia spills out a feast of three foods and crumbles to dust.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player used the Cornucopia, spilling three foods.",
                ));
                true
            }
            MythTool::MagicLamp => {
                let Some((x, y)) = self.adjacent_free_floor_for_summon() else {
                    self.set_message("There is no room for the ifrit to appear.");
                    return false;
                };
                let mut companion = Monster::new(MonsterKind::Ifrit, x, y, self.depth);
                companion.friendly = true;
                let (hp, max_hp) = (companion.hp, companion.max_hp);
                self.monsters.push(companion);
                self.consume_potion_at(index);
                self.set_message(
                    "Smoke pours from the Magic Lamp and a friendly ifrit rises before you!",
                );
                self.record_debug(alloc::format!(
                    "Player rubbed the Magic Lamp, summoning a friendly ifrit at ({}, {}) with {}/{} HP.",
                    x,
                    y,
                    hp,
                    max_hp
                ));
                true
            }
            MythTool::Shamir => {
                self.options.inventory_open = false;
                self.item_prompt = Some(ItemPrompt::ShamirTarget(letter));
                self.replace_message("Cut which direction? [direction, Esc cancels]");
                false
            }
            MythTool::PotOfGold => {
                let amount = 150 + 50 * self.depth;
                self.money = self.money.saturating_add(amount);
                self.consume_potion_at(index);
                let msg = alloc::format!("You pour {amount} gold from the pot into your purse.");
                self.set_message(&msg);
                self.record_debug(alloc::format!(
                    "Player used the Pot of Gold, adding {} gold ({} total).",
                    amount,
                    self.money
                ));
                true
            }
        }
    }

    pub(super) fn apply_shamir_direction(&mut self, letter: u8, ch: u8) -> bool {
        let Some(index) = self.potion_stack_for_letter(letter) else {
            self.replace_message("Cancelled.");
            return false;
        };
        if myth_tool(self.potion_stacks[index].myth_id) != Some(MythTool::Shamir) {
            self.replace_message("Cancelled.");
            return false;
        }
        let Some((dx, dy)) = Self::command_direction(ch) else {
            self.replace_message("Cancelled.");
            return false;
        };
        let mut x = self.px as i32 + dx;
        let mut y = self.py as i32 + dy;
        let mut carved = 0usize;
        for _ in 0..3 {
            if x <= 0 || y <= 0 || x >= W as i32 - 1 || y >= H as i32 - 1 {
                break;
            }
            let tile_index = y as usize * W + x as usize;
            if !matches!(self.tiles[tile_index], TILE_ROCK | TILE_WALL) {
                break;
            }
            self.tiles[tile_index] = TILE_CORRIDOR;
            self.explored[tile_index] = true;
            carved += 1;
            x += dx;
            y += dy;
        }
        if carved == 0 {
            self.set_message("Solomon's shamir finds no wall or rock to cut there.");
            return false;
        }
        self.consume_potion_at(index);
        self.set_message("Solomon's shamir cuts through the stone and crumbles to dust.");
        self.record_debug(alloc::format!(
            "Player used Solomon's shamir to cut {} stone tile(s).",
            carved
        ));
        true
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

    pub(super) fn quaff_potion(&mut self, letter: u8) -> bool {
        let Some(index) = self.potion_stack_for_letter(letter) else {
            if self.food_stack_for_letter(letter).is_some() {
                self.set_message("That is food; eat it with e.");
            } else {
                self.set_message("No potion with that letter.");
            }
            return false;
        };
        let kind = self.potion_stacks[index].kind;
        let myth_id = self.potion_stacks[index].myth_id;
        if let Some(tool) = myth_tool(myth_id) {
            if tool == MythTool::Whetstone {
                self.set_message("That is a whetstone; apply it with a.");
            } else {
                let name = myth_def(myth_id).map(|def| def.name).unwrap_or("legendary tool");
                let msg = alloc::format!("That is the {name}; use it with a.");
                self.set_message(&msg);
            }
            return false;
        }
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

    pub(super) fn loot_chest(&mut self) -> bool {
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

    pub(crate) fn max_carry_weight(&self) -> i32 {
        let base = (self.strength.max(0) * 2 * 110) / 100;
        base.max(1) + self.level.saturating_sub(1) as i32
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
}
