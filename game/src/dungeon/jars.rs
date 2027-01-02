//! Alchemy recipes and carried jars.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum JarKind {
    Healing = 0,
    Holding = 1,
    Synthesis = 2,
}

impl JarKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Healing),
            1 => Some(Self::Holding),
            2 => Some(Self::Synthesis),
            _ => None,
        }
    }

    pub(crate) fn capacity(self) -> u8 {
        match self {
            JarKind::Healing => 3,
            JarKind::Holding => 5,
            JarKind::Synthesis => 2,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            JarKind::Healing => "Healing",
            JarKind::Holding => "Holding",
            JarKind::Synthesis => "Synthesis",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StoredStack {
    pub(crate) kind: ItemKind,
    pub(crate) count: u16,
    pub(crate) myth_id: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Jar {
    pub(crate) kind: JarKind,
    pub(crate) capacity: u8,
    pub(crate) contents: Vec<StoredStack>,
    pub(crate) timer: u8,
    pub(crate) letter: u8,
}

impl Jar {
    pub(crate) fn new(kind: JarKind, letter: u8) -> Self {
        Self {
            kind,
            capacity: kind.capacity(),
            contents: Vec::new(),
            timer: 0,
            letter,
        }
    }

    pub(crate) fn used_units(&self) -> u16 {
        self.contents
            .iter()
            .fold(0u16, |sum, stack| sum.saturating_add(stack.count))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.contents.is_empty()
    }
}

pub(crate) struct Recipe {
    pub(crate) inputs: &'static [(ItemKind, u16)],
    pub(crate) output: ItemKind,
}

pub(crate) const RECIPES: [Recipe; 3] = [
    Recipe {
        inputs: &[(ItemKind::Potion, 2)],
        output: ItemKind::GreaterHealingPotion,
    },
    Recipe {
        inputs: &[(ItemKind::CurePoisonPotion, 2)],
        output: ItemKind::AntidoteDraught,
    },
    Recipe {
        inputs: &[(ItemKind::FoodRation, 2)],
        output: ItemKind::HeartyStew,
    },
];

pub(crate) const SYNTHESIS_TURNS: u8 = 20;

impl DungeonState {
    pub(crate) fn recipe_label(&self, index: usize) -> alloc::string::String {
        let Some(recipe) = RECIPES.get(index) else {
            return alloc::string::String::new();
        };
        let mut text = alloc::string::String::new();
        for (position, &(kind, count)) in recipe.inputs.iter().enumerate() {
            if position > 0 {
                text.push_str(" + ");
            }
            text.push_str(&alloc::format!("{} {}", count, kind.plural_name()));
        }
        text.push_str(" -> ");
        text.push_str(recipe.output.name());
        text
    }

    fn brewable_stack_count(&self, kind: ItemKind) -> u32 {
        let mut total = 0u32;
        for stack in &self.potion_stacks {
            if stack.kind == kind && stack.myth_id == 0 {
                total += stack.count as u32;
            }
        }
        for stack in &self.scroll_stacks {
            if stack.kind == kind {
                total += stack.count as u32;
            }
        }
        for stack in &self.food_stacks {
            if stack.kind == kind && stack.myth_id == 0 {
                total += stack.count as u32;
            }
        }
        total
    }

    pub(super) fn brewable_recipes(&self) -> Vec<usize> {
        let mut choices = Vec::new();
        for (index, recipe) in RECIPES.iter().enumerate() {
            let ok = recipe.inputs.iter().all(|&(kind, count)| {
                self.brewable_stack_count(kind) >= count as u32
            });
            if ok {
                choices.push(index);
            }
        }
        choices
    }

    fn consume_brewing_inputs(&mut self, inputs: &[(ItemKind, u16)]) -> bool {
        for &(kind, count) in inputs {
            if self.brewable_stack_count(kind) < count as u32 {
                return false;
            }
        }
        for &(kind, mut count) in inputs {
            for stack in &mut self.potion_stacks {
                if stack.kind == kind && stack.myth_id == 0 && count > 0 {
                    let take = stack.count.min(count);
                    stack.count -= take;
                    count -= take;
                }
            }
            self.potion_stacks.retain(|stack| stack.count > 0);
            for stack in &mut self.scroll_stacks {
                if stack.kind == kind && count > 0 {
                    let take = stack.count.min(count);
                    stack.count -= take;
                    count -= take;
                }
            }
            self.scroll_stacks.retain(|stack| stack.count > 0);
            for stack in &mut self.food_stacks {
                if stack.kind == kind && stack.myth_id == 0 && count > 0 {
                    let take = stack.count.min(count);
                    stack.count -= take;
                    count -= take;
                }
            }
            self.food_stacks.retain(|stack| stack.count > 0);
        }
        true
    }

    pub(super) fn can_add_carried_stack(
        &self,
        kind: ItemKind,
        myth_id: u16,
    ) -> bool {
        if kind.is_potion() {
            self.potion_stacks
                .iter()
                .any(|stack| stack.kind == kind && stack.myth_id == myth_id)
                || self.carried_len() < MAX_CARRY
        } else if kind.is_scroll() {
            self.scroll_stacks.iter().any(|stack| stack.kind == kind)
                || self.carried_len() < MAX_CARRY
        } else if kind.is_food() {
            self.food_stacks
                .iter()
                .any(|stack| stack.kind == kind && stack.myth_id == myth_id)
                || self.carried_len() < MAX_CARRY
        } else {
            false
        }
    }

    pub(super) fn add_carried_stack(
        &mut self,
        kind: ItemKind,
        myth_id: u16,
        count: u16,
    ) -> bool {
        if count == 0 {
            return true;
        }
        if kind.is_potion() {
            if let Some(stack) = self
                .potion_stacks
                .iter_mut()
                .find(|stack| stack.kind == kind && stack.myth_id == myth_id)
            {
                stack.count = stack.count.saturating_add(count);
                return true;
            }
            let Some(letter) = self.allocate_letter() else {
                return false;
            };
            self.potion_stacks.push(PotionStack {
                kind,
                count,
                letter,
                myth_id,
            });
            true
        } else if kind.is_scroll() {
            if let Some(stack) = self
                .scroll_stacks
                .iter_mut()
                .find(|stack| stack.kind == kind)
            {
                stack.count = stack.count.saturating_add(count);
                return true;
            }
            let Some(letter) = self.allocate_letter() else {
                return false;
            };
            self.scroll_stacks.push(ScrollStack { kind, count, letter });
            true
        } else if kind.is_food() {
            if let Some(stack) = self
                .food_stacks
                .iter_mut()
                .find(|stack| stack.kind == kind && stack.myth_id == myth_id)
            {
                stack.count = stack.count.saturating_add(count);
                return true;
            }
            let Some(letter) = self.allocate_letter() else {
                return false;
            };
            self.food_stacks.push(FoodStack {
                kind,
                count,
                letter,
                myth_id,
            });
            true
        } else {
            false
        }
    }

    pub(super) fn brew_recipe(&mut self, recipe_index: usize) -> bool {
        let Some(recipe) = RECIPES.get(recipe_index) else {
            return false;
        };
        let inputs = recipe.inputs;
        let output = recipe.output;
        if !self.consume_brewing_inputs(inputs) {
            return false;
        }
        if !self.add_carried_stack(output, 0, 1) {
            // Put the inputs back if the pack somehow cannot hold the result.
            for &(kind, count) in inputs {
                let _ = self.add_carried_stack(kind, 0, count);
            }
            self.set_message("Your pack is too full to hold the brew.");
            return false;
        }
        let msg = alloc::format!("You brew {}.", output.name());
        self.set_message(&msg);
        self.record_debug(alloc::format!("Player brewed {}.", output.name()));
        true
    }

    pub(super) fn jar_index_for_letter(&self, letter: u8) -> Option<usize> {
        self.jars.iter().position(|jar| jar.letter == letter)
    }

    pub(super) fn add_jar_from_item(&mut self, item: &Item) -> Result<(), &'static str> {
        if self.carried_len() >= MAX_CARRY {
            return Err("Your pack is full.");
        }
        let letter = self.free_letter()?;
        let kind = JarKind::from_u8((item.amount % 3) as u8).unwrap_or(JarKind::Holding);
        self.jars.push(Jar::new(kind, letter));
        Ok(())
    }

    pub(super) fn jar_item_label(item: &Item) -> alloc::string::String {
        let kind = JarKind::from_u8((item.amount % 3) as u8).unwrap_or(JarKind::Holding);
        alloc::format!("{} jar", kind.label().to_ascii_lowercase())
    }

    pub(super) fn put_item_in_jar(&mut self, jar_letter: u8, item_letter: u8) -> bool {
        let Some(jar_index) = self.jar_index_for_letter(jar_letter) else {
            self.set_message("No jar with that letter.");
            return false;
        };
        if jar_letter == item_letter {
            self.set_message("You cannot put a jar inside another jar.");
            return false;
        }
        let jar_kind = self.jars[jar_index].kind;
        let capacity = self.jars[jar_index].capacity;
        if self.jars[jar_index].used_units() >= capacity as u16 {
            self.set_message("The jar is full.");
            return false;
        }
        // Find one unit in potion, scroll, or food stacks.
        let mut source: Option<(ItemKind, u16)> = None;
        if let Some(index) = self.potion_stack_for_letter(item_letter) {
            let stack = self.potion_stacks[index];
            if jar_kind == JarKind::Healing
                && (stack.myth_id != 0 || stack.kind != ItemKind::Potion)
            {
                self.set_message("A healing jar only holds healing potions.");
                return false;
            }
            source = Some((stack.kind, stack.myth_id));
            self.potion_stacks[index].count -= 1;
            if self.potion_stacks[index].count == 0 {
                self.potion_stacks.remove(index);
            }
        } else if let Some(index) = self.scroll_stack_for_letter(item_letter) {
            if jar_kind == JarKind::Healing {
                self.set_message("A healing jar only holds healing potions.");
                return false;
            }
            let stack = self.scroll_stacks[index];
            source = Some((stack.kind, 0));
            self.scroll_stacks[index].count -= 1;
            if self.scroll_stacks[index].count == 0 {
                self.scroll_stacks.remove(index);
            }
        } else if let Some(index) = self.food_stack_for_letter(item_letter) {
            if jar_kind == JarKind::Healing {
                self.set_message("A healing jar only holds healing potions.");
                return false;
            }
            let stack = self.food_stacks[index];
            source = Some((stack.kind, stack.myth_id));
            self.food_stacks[index].count -= 1;
            if self.food_stacks[index].count == 0 {
                self.food_stacks.remove(index);
            }
        }
        let Some((kind, myth_id)) = source else {
            self.set_message("That cannot be put in a jar.");
            return false;
        };
        let jar = &mut self.jars[jar_index];
        if let Some(stack) = jar
            .contents
            .iter_mut()
            .find(|stack| stack.kind == kind && stack.myth_id == myth_id)
        {
            stack.count = stack.count.saturating_add(1);
        } else {
            jar.contents.push(StoredStack {
                kind,
                count: 1,
                myth_id,
            });
        }
        if jar.kind == JarKind::Synthesis && jar.used_units() >= jar.capacity as u16 {
            jar.timer = SYNTHESIS_TURNS;
        }
        let kind_name = kind.name();
        self.set_message(&alloc::format!(
            "You put a {} into the {} jar.",
            kind_name,
            jar_kind.label().to_ascii_lowercase()
        ));
        self.record_debug(alloc::format!(
            "Player put {} into the {} jar ({} units).",
            kind_name,
            jar_kind.label().to_ascii_lowercase(),
            self.jars[jar_index].used_units()
        ));
        true
    }

    pub(super) fn get_item_from_jar(&mut self, jar_letter: u8, slot_letter: u8) -> bool {
        let Some(jar_index) = self.jar_index_for_letter(jar_letter) else {
            self.set_message("No jar with that letter.");
            return false;
        };
        if self.jars[jar_index].contents.is_empty() {
            self.set_message("The jar is empty.");
            return false;
        }
        if !(b'a'..=b'z').contains(&slot_letter) {
            self.set_message("No such item in the jar.");
            return false;
        }
        let slot = (slot_letter - b'a') as usize;
        let Some(stored) = self.jars[jar_index].contents.get(slot).copied() else {
            self.set_message("No such item in the jar.");
            return false;
        };
        if !self.can_add_carried_stack(stored.kind, stored.myth_id) {
            self.set_message("Your pack is full.");
            return false;
        }
        if !self.add_carried_stack(stored.kind, stored.myth_id, 1) {
            self.set_message("Your pack is full.");
            return false;
        }
        let jar = &mut self.jars[jar_index];
        if let Some(stack) = jar.contents.get_mut(slot) {
            if stack.count <= 1 {
                jar.contents.remove(slot);
            } else {
                stack.count -= 1;
            }
        }
        if self.jars[jar_index].kind == JarKind::Synthesis {
            self.jars[jar_index].timer = 0;
        }
        let name = stored.kind.name();
        self.set_message(&alloc::format!("You take a {} from the jar.", name));
        self.record_debug(alloc::format!(
            "Player took {} from the {} jar.",
            name,
            self.jars[jar_index].kind.label().to_ascii_lowercase()
        ));
        true
    }

    pub(super) fn try_quaff_jar(&mut self, letter: u8) -> Option<bool> {
        let jar_index = self.jar_index_for_letter(letter)?;
        let jar = self.jars[jar_index].clone();
        if jar.kind != JarKind::Healing {
            self.set_message("That jar cannot be quaffed.");
            return Some(false);
        }
        if jar.contents.is_empty() {
            self.set_message("The healing jar is empty.");
            return Some(false);
        }
        let mut healed = 0i32;
        let mut cured_poison = false;
        let mut cured_disease = false;
        for stack in &jar.contents {
            for _ in 0..stack.count {
                match stack.kind {
                    ItemKind::GreaterHealingPotion => {
                        healed += self.heal_player(16 + self.wisdom.max(0));
                    }
                    ItemKind::CurePoisonPotion => {
                        if self.poisoned_turns > 0 {
                            self.poisoned_turns = 0;
                        }
                        cured_poison = true;
                    }
                    ItemKind::CureDiseasePotion => {
                        if self.diseased {
                            self.diseased = false;
                        }
                        cured_disease = true;
                    }
                    ItemKind::AntidoteDraught => {
                        if self.poisoned_turns > 0 {
                            self.poisoned_turns = 0;
                        }
                        if self.diseased {
                            self.diseased = false;
                        }
                        cured_poison = true;
                        cured_disease = true;
                    }
                    _ => {
                        healed += self.heal_player(8 + self.wisdom.max(0) / 2);
                    }
                }
            }
        }
        self.jars[jar_index].contents.clear();
        self.jars[jar_index].timer = 0;
        let mut msg = alloc::format!(
            "You empty the healing jar, restoring {} hit points.",
            healed
        );
        if cured_poison || cured_disease {
            msg.push_str(" Its cures settle in your blood.");
        }
        self.set_message(&msg);
        self.record_debug(alloc::format!(
            "Player emptied a healing jar ({} charges, {} HP restored).",
            jar.contents.iter().map(|stack| stack.count).sum::<u16>(),
            healed
        ));
        Some(true)
    }

    pub(super) fn drop_jar(&mut self, letter: u8) -> bool {
        let Some(index) = self.jar_index_for_letter(letter) else {
            return false;
        };
        if !self.jars[index].is_empty() {
            self.set_message("Empty the jar before dropping it.");
            return false;
        }
        let jar = self.jars.remove(index);
        self.items.push(Item {
            x: self.px,
            y: self.py,
            kind: ItemKind::Jar,
            amount: jar.kind as u16,
            bonus: 0,
            bonus_known: false,
            unique: 0,
            myth_id: 0,
            blessing: Blessing::Uncursed,
        });
        let msg = alloc::format!(
            "You drop the {} jar.",
            jar.kind.label().to_ascii_lowercase()
        );
        self.set_message(&msg);
        self.record_debug(msg);
        true
    }

    fn synthesis_recipe(contents: &[StoredStack]) -> Option<usize> {
        if contents.iter().any(|stack| stack.myth_id != 0) {
            return None;
        }
        for (index, recipe) in RECIPES.iter().enumerate() {
            let required_total: u16 = recipe.inputs.iter().map(|&(_, count)| count).sum();
            let available_total: u16 = contents
                .iter()
                .fold(0u16, |sum, stack| sum.saturating_add(stack.count));
            if required_total != available_total {
                continue;
            }
            let mut matched = true;
            for &(kind, need) in recipe.inputs {
                let have: u16 = contents
                    .iter()
                    .filter(|stack| stack.kind == kind)
                    .fold(0u16, |sum, stack| sum.saturating_add(stack.count));
                if have < need {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some(index);
            }
        }
        None
    }

    pub(super) fn tick_jars(&mut self) {
        for index in 0..self.jars.len() {
            if self.jars[index].timer == 0 {
                continue;
            }
            self.jars[index].timer -= 1;
            if self.jars[index].timer > 0 {
                continue;
            }
            if self.jars[index].kind != JarKind::Synthesis {
                continue;
            }
            let contents = self.jars[index].contents.clone();
            if let Some(recipe_index) = Self::synthesis_recipe(&contents) {
                let output = RECIPES[recipe_index].output;
                self.jars[index].contents = vec![StoredStack {
                    kind: output,
                    count: 1,
                    myth_id: 0,
                }];
                self.set_message(&alloc::format!(
                    "The synthesis jar combines its contents into {}.",
                    output.name()
                ));
                self.record_debug(alloc::format!(
                    "Synthesis jar combined contents into {}.",
                    output.name()
                ));
            } else {
                self.set_message(
                    "The synthesis jar cannot combine its contents; they remain unchanged.",
                );
                self.record_debug(alloc::string::String::from(
                    "Synthesis jar failed to combine its contents.",
                ));
            }
        }
    }

    pub(super) fn jar_display_line(&self, jar: &Jar) -> alloc::string::String {
        let used = jar.used_units();
        match jar.kind {
            JarKind::Healing => alloc::format!(
                "{} - Healing jar [{}/{} healing]",
                jar.letter as char,
                used,
                jar.capacity
            ),
            JarKind::Holding => alloc::format!(
                "{} - Holding jar [{}/{} items]",
                jar.letter as char,
                used,
                jar.capacity
            ),
            JarKind::Synthesis => {
                if jar.timer > 0 {
                    alloc::format!(
                        "{} - Synthesis jar [{}/{}, {}t]",
                        jar.letter as char,
                        used,
                        jar.capacity,
                        jar.timer
                    )
                } else {
                    alloc::format!(
                        "{} - Synthesis jar [{}/{}]",
                        jar.letter as char,
                        used,
                        jar.capacity
                    )
                }
            }
        }
    }

    /// Display name for one stored stack inside a jar.
    pub(super) fn stored_stack_name(&self, stack: &StoredStack) -> alloc::string::String {
        if let Some(def) = myth_def(stack.myth_id) {
            return alloc::string::String::from(def.name);
        }
        if stack.kind.is_scroll() {
            return self.scroll_display_name(
                stack.kind,
                self.is_scroll_identified(stack.kind),
            );
        }
        alloc::string::String::from(stack.kind.name())
    }

    /// Prose description of a carried jar and everything inside it.
    pub(super) fn jar_examine_text(&self, jar: &Jar) -> alloc::string::String {
        let used = jar.used_units();
        let heading = match jar.kind {
            JarKind::Healing => alloc::format!(
                "Healing jar [{}/{} healing]",
                used,
                jar.capacity
            ),
            JarKind::Holding => alloc::format!(
                "Holding jar [{}/{} items]",
                used,
                jar.capacity
            ),
            JarKind::Synthesis => {
                if jar.timer > 0 {
                    alloc::format!(
                        "Synthesis jar [{}/{}, {} turns]",
                        used,
                        jar.capacity,
                        jar.timer
                    )
                } else {
                    alloc::format!("Synthesis jar [{}/{}]", used, jar.capacity)
                }
            }
        };
        if jar.contents.is_empty() {
            return alloc::format!("{}: empty.", heading);
        }
        let mut text = alloc::format!("{}: ", heading);
        for (index, stack) in jar.contents.iter().enumerate() {
            if index > 0 {
                text.push_str(", ");
            }
            text.push_str(&self.stored_stack_name(stack));
            if stack.count > 1 {
                text.push_str(&alloc::format!(" x{}", stack.count));
            }
        }
        text.push('.');
        text
    }
}
