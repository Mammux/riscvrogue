//! Corpses, butchering, and cooking.

use super::*;

pub(crate) const CORPSE_FRESH_TURNS: u64 = 200;
pub(crate) const CORPSE_ROTTEN_TURNS: u64 = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Corpse {
    pub(crate) x: u8,
    pub(crate) y: u8,
    pub(crate) kind: MonsterKind,
    pub(crate) meat: ItemKind,
    pub(crate) rot_turn: u64,
}

pub(crate) fn raw_meat_for_monster(kind: MonsterKind) -> Option<ItemKind> {
    if kind.is_undead() || matches!(kind.faction(), Faction::Undead) {
        return None;
    }
    Some(match kind {
        MonsterKind::Rat | MonsterKind::Bat => ItemKind::MeatRodent,
        MonsterKind::Snake
        | MonsterKind::Wolf
        | MonsterKind::GiantSpider
        | MonsterKind::Griffin
        | MonsterKind::Manticore
        | MonsterKind::Taniwha
        | MonsterKind::Bunyip
        | MonsterKind::Troll
        | MonsterKind::FrostTroll => ItemKind::MeatBeast,
        MonsterKind::DragonWhelp | MonsterKind::FeatheredSerpent => ItemKind::MeatDrake,
        MonsterKind::Goblin
        | MonsterKind::Hobgoblin
        | MonsterKind::Orc
        | MonsterKind::Ogre
        | MonsterKind::Bugbear
        | MonsterKind::GoblinArcher
        | MonsterKind::OrcArcher
        | MonsterKind::Zealot
        | MonsterKind::Minotaur
        | MonsterKind::Rakshasa
        | MonsterKind::Oni
        | MonsterKind::Wendigo => ItemKind::MeatHumanoid,
        _ => ItemKind::MeatAberration,
    })
}

impl DungeonState {
    pub(super) fn spawn_corpse(&mut self, x: usize, y: usize, kind: MonsterKind) {
        let Some(meat) = raw_meat_for_monster(kind) else {
            return;
        };
        self.corpses.push(Corpse {
            x: x as u8,
            y: y as u8,
            kind,
            meat,
            rot_turn: self.world_turn.saturating_add(CORPSE_FRESH_TURNS),
        });
    }

    pub(super) fn corpse_rotten(&self, corpse: &Corpse) -> bool {
        self.world_turn >= corpse.rot_turn
    }

    pub(super) fn tick_corpses(&mut self) {
        let world_turn = self.world_turn;
        self.corpses.retain(|corpse| {
            world_turn
                < corpse
                    .rot_turn
                    .saturating_add(CORPSE_ROTTEN_TURNS)
        });
    }

    pub(super) fn corpse_description(&self, corpse: &Corpse) -> alloc::string::String {
        let state = if self.corpse_rotten(corpse) {
            "rotten"
        } else {
            "fresh"
        };
        alloc::format!("{} {} corpse", state, corpse.kind.def().name)
    }

    pub(super) fn corpse_look_text(&self, x: usize, y: usize) -> alloc::string::String {
        let mut text = alloc::string::String::new();
        for corpse in self
            .corpses
            .iter()
            .filter(|corpse| corpse.x as usize == x && corpse.y as usize == y)
        {
            text.push_str(" A ");
            text.push_str(&self.corpse_description(corpse));
            text.push('.');
        }
        text
    }

    pub(super) fn has_bladed_weapon(&self) -> bool {
        self.equipment.iter().flatten().any(|gear| {
            gear.kind.is_weapon()
                && !gear.kind.is_ranged_weapon()
                && matches!(
                    gear.kind.damage_type(),
                    DamageType::Slashing | DamageType::Piercing
                )
        })
    }

    pub(super) fn has_blunt_weapon(&self) -> bool {
        self.equipment.iter().flatten().any(|gear| {
            gear.kind.is_weapon()
                && !gear.kind.is_ranged_weapon()
                && gear.kind.damage_type() == DamageType::Bludgeoning
        })
    }

    pub(super) fn corpse_candidates(&self) -> Vec<usize> {
        let mut result = Vec::new();
        for (index, corpse) in self.corpses.iter().enumerate() {
            let dx = (corpse.x as i32 - self.px as i32).abs();
            let dy = (corpse.y as i32 - self.py as i32).abs();
            if dx.max(dy) <= 1 {
                result.push(index);
            }
        }
        result
    }

    pub(super) fn start_butcher(&mut self) -> bool {
        let candidates = self.corpse_candidates();
        if candidates.is_empty() {
            self.replace_message("There is no corpse here to butcher.");
            return false;
        }
        if !self.has_bladed_weapon() {
            if self.has_blunt_weapon() {
                self.replace_message("A blunt weapon cannot butcher a corpse; you need a blade.");
            } else {
                self.replace_message("You need a bladed weapon to butcher a corpse.");
            }
            return false;
        }
        if candidates.len() == 1 {
            return self.butcher_corpse(candidates[0]);
        }
        self.butcher_choices = Some(candidates);
        self.options.inventory_open = true;
        self.item_prompt = Some(ItemPrompt::Butcher);
        self.replace_message("Butcher which corpse? [a-z, Esc cancels]");
        false
    }

    pub(super) fn butcher_corpse(&mut self, corpse_index: usize) -> bool {
        if corpse_index >= self.corpses.len() {
            self.replace_message("That corpse is gone.");
            return false;
        }
        if !self.has_bladed_weapon() {
            self.replace_message("You need a bladed weapon to butcher a corpse.");
            return false;
        }
        if self.corpse_rotten(&self.corpses[corpse_index]) {
            self.replace_message("The corpse is too rotten to butcher.");
            return false;
        }
        let corpse = self.corpses.remove(corpse_index);
        let description = self.corpse_description(&corpse);
        let yield_count = 2u16;
        for _ in 0..yield_count {
            self.items.push(Item {
                x: self.px,
                y: self.py,
                kind: corpse.meat,
                amount: 0,
                bonus: 0,
                bonus_known: false,
                unique: 0,
                myth_id: 0,
                blessing: Blessing::Uncursed,
            });
        }
        self.set_message(&alloc::format!(
            "You butcher the {} and obtain {} portions of {}.",
            description,
            yield_count,
            corpse.meat.name()
        ));
        // Butchered meat is always taken, even when auto-pickup is off or
        // filters out food; other ground items still follow the option.
        let mut index = 0usize;
        while index < self.items.len() {
            let item = &self.items[index];
            if item.x == self.px && item.y == self.py && item.kind == corpse.meat {
                if !self.pick_item_at(index) {
                    break;
                }
            } else {
                index += 1;
            }
        }
        let _ = self.auto_pickup_at_player();
        self.record_debug(alloc::format!(
            "Player butchered the {} for {} portions of {}.",
            description,
            yield_count,
            corpse.meat.name()
        ));
        let radius = self.noise_radius(4);
        self.make_noise((self.px, self.py), radius);
        true
    }

    pub(super) fn has_heat_source(&self) -> bool {
        if self.tinderbox {
            return true;
        }
        for dy in -1..=1i32 {
            for dx in -1..=1i32 {
                let x = self.px as i32 + dx;
                let y = self.py as i32 + dy;
                if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                    continue;
                }
                if self.tiles[(y as usize) * W + x as usize] == TILE_CAMPFIRE {
                    return true;
                }
            }
        }
        false
    }

    fn has_raw_meat(&self) -> bool {
        self.food_stacks
            .iter()
            .any(|stack| stack.kind.is_raw_meat())
    }

    pub(super) fn start_cook(&mut self) -> bool {
        if !self.has_heat_source() {
            self.replace_message("You need a tinderbox or a nearby campfire to cook.");
            return false;
        }
        if !self.has_raw_meat() {
            self.replace_message("You have no raw meat to cook.");
            return false;
        }
        self.item_prompt_count = 0;
        self.options.inventory_open = true;
        self.item_prompt = Some(ItemPrompt::Cook);
        let text = Self::item_prompt_text(ItemPrompt::Cook, 0);
        self.replace_message(&text);
        false
    }

    pub(super) fn cook_raw_meat_count(&mut self, letter: u8, count: u32) -> bool {
        let Some(index) = self.food_stack_for_letter(letter) else {
            self.replace_message("No food with that letter.");
            return false;
        };
        let kind = self.food_stacks[index].kind;
        let Some(cooked) = kind.cooked_meat() else {
            self.replace_message("That is not raw meat.");
            return false;
        };
        if !self.has_heat_source() {
            self.replace_message("You need a tinderbox or a nearby campfire to cook.");
            return false;
        }
        let amount = count
            .max(1)
            .min(self.food_stacks[index].count as u32) as u16;
        self.food_stacks[index].count -= amount;
        if self.food_stacks[index].count == 0 {
            self.food_stacks.remove(index);
        }
        if !self.add_carried_stack(cooked, 0, amount) {
            let _ = self.add_carried_stack(kind, 0, amount);
            self.replace_message("Your pack is too full to hold the cooked meat.");
            return false;
        }
        if amount == 1 {
            self.set_message(&alloc::format!("You cook the {}.", kind.name()));
        } else {
            self.set_message(&alloc::format!(
                "You cook {} portions of {}.",
                amount,
                kind.name()
            ));
        }
        self.record_debug(alloc::format!(
            "Player cooked {} {} into {}.",
            amount,
            kind.name(),
            cooked.name()
        ));
        true
    }
}
