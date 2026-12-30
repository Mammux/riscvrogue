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

    #[allow(dead_code)]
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

    pub(super) fn pick_item_at(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        let item = self.items.remove(index);
        if item.kind == ItemKind::Gold {
            let amount = item.amount.max(1) as u32;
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
}
