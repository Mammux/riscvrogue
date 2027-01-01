//! Looking at squares and describing encountered monsters.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EncounteredMonster {
    Kind(MonsterKind),
    Named(u8),
    Legend(u16),
}

impl DungeonState {
    pub(super) fn note_visible_monsters(&mut self, visibility: &[bool]) {
        let mut new_legends = Vec::new();
        let mut undead_horror = false;
        for monster in &self.monsters {
            if !monster.is_alive() {
                continue;
            }
            let index = monster.y * W + monster.x;
            if visibility.get(index).copied().unwrap_or(false) {
                let new_kind = self.encountered_kinds & (1u64 << (monster.kind as u32)) == 0;
                self.encountered_kinds |= 1u64 << (monster.kind as u32);
                if named_def(monster.name_id).is_some() {
                    self.encountered_names |= 1u16 << (monster.name_id as u32 - 1);
                }
                if monster.legend_id > 0
                    && !self.encountered_legends.contains(&monster.legend_id)
                {
                    self.encountered_legends.push(monster.legend_id);
                    if !monster.friendly {
                        new_legends.push(monster.legend_id);
                    }
                }
                if new_kind && !monster.friendly && monster.kind.is_undead() {
                    undead_horror = true;
                }
            }
        }
        for _ in new_legends {
            self.change_sanity(-2, "legendary horror");
        }
        if undead_horror {
            self.change_sanity(-1, "undead horror");
        }
    }

    pub(super) fn encountered_monsters(&self) -> Vec<EncounteredMonster> {
        let mut entries = Vec::new();
        for index in 0..MONSTERS.len() {
            if self.encountered_kinds & (1u64 << index as u32) != 0 {
                if let Some(kind) = MonsterKind::from_u8(index as u8) {
                    entries.push(EncounteredMonster::Kind(kind));
                }
            }
        }
        for def in NAMED_MONSTERS {
            if self.encountered_names & (1u16 << (def.id - 1)) != 0 {
                entries.push(EncounteredMonster::Named(def.id));
            }
        }
        for id in &self.encountered_legends {
            entries.push(EncounteredMonster::Legend(*id));
        }
        entries
    }

    pub(super) fn encountered_monster_name(entry: EncounteredMonster) -> &'static str {
        match entry {
            EncounteredMonster::Kind(kind) => kind.def().name,
            EncounteredMonster::Named(id) => named_def(id).map(|d| d.name).unwrap_or("unknown"),
            EncounteredMonster::Legend(id) => LEGENDS
                .get(id as usize - 1)
                .map(|def| def.name)
                .unwrap_or("unknown"),
        }
    }

    pub(super) fn monster_info(&self, entry: EncounteredMonster) -> Vec<alloc::string::String> {
        let (kind, description) = match entry {
            EncounteredMonster::Kind(kind) => (kind, kind.def().description),
            EncounteredMonster::Named(id) => {
                let def = named_def(id).unwrap();
                (def.kind, def.description)
            }
            EncounteredMonster::Legend(id) => {
                let def = LEGENDS.get(id as usize - 1).unwrap();
                (def.base, def.description)
            }
        };
        let name = Self::encountered_monster_name(entry);
        let mut prose = match entry {
            EncounteredMonster::Legend(_) => {
                alloc::format!("{} is {}", name, lowercase_first(description))
            }
            _ => alloc::string::String::from(description),
        };
        let lower = description.to_ascii_lowercase();
        let mut sentences: Vec<alloc::string::String> = Vec::new();

        let fast = kind.speed() >= 13;
        let slow = kind.speed() <= 9;
        let speed_described = lower.contains("quick")
            || lower.contains("fast")
            || lower.contains("slow")
            || lower.contains("speed")
            || lower.contains("swift");
        let regen = kind.regeneration() > 0;
        let regen_described = lower.contains("regenerat")
            || lower.contains("knit")
            || lower.contains("heal");
        if !speed_described && (fast || slow) && !regen_described && regen {
            if fast {
                sentences.push(alloc::string::String::from(
                    "It moves quickly, and regenerates damage.",
                ));
            } else {
                sentences.push(alloc::string::String::from(
                    "It moves slowly, and regenerates damage.",
                ));
            }
        } else {
            if !speed_described && fast {
                sentences.push(alloc::string::String::from("It moves quickly."));
            } else if !speed_described && slow {
                sentences.push(alloc::string::String::from("It moves slowly."));
            }
            if !regen_described && regen {
                if kind.regeneration_period() <= 2 {
                    sentences.push(alloc::string::String::from(
                        "It regenerates damage quickly.",
                    ));
                } else {
                    sentences.push(alloc::string::String::from("It regenerates damage."));
                }
            }
        }

        if kind.is_goblinoid()
            && !lower.contains("warband")
            && !lower.contains("pack")
            && !lower.contains("raid")
        {
            sentences.push(alloc::string::String::from(
                "It fights in goblinoid warbands.",
            ));
        }
        if kind.ranged_range() > 0
            && !lower.contains("shoot")
            && !lower.contains("arrow")
            && !lower.contains("marksman")
            && !lower.contains("ranged")
            && !lower.contains("distance")
        {
            sentences.push(alloc::string::String::from(
                "It attacks from a distance.",
            ));
        }
        if kind.venom_damage() > 0
            && !lower.contains("poison")
            && !lower.contains("venom")
            && !lower.contains("toxic")
        {
            sentences.push(alloc::string::String::from(
                "Its attacks carry venom.",
            ));
        }
        if kind.life_drain()
            && !lower.contains("drain")
            && !lower.contains("steals")
            && !lower.contains("steal")
        {
            sentences.push(alloc::string::String::from(
                "It drains life from its victims.",
            ));
        }
        if kind.damage_soak() > 0
            && !lower.contains("bone")
            && !lower.contains("blunt")
        {
            sentences.push(alloc::string::String::from(
                "Its bones absorb the impact of blows.",
            ));
        }

        let mut immune: Vec<&str> = Vec::new();
        let mut vulnerable: Vec<&str> = Vec::new();
        for damage_type in ALL_DAMAGE_TYPES {
            match kind.damage_multiplier(damage_type) {
                0 => immune.push(damage_type.label()),
                2 => vulnerable.push(damage_type.label()),
                _ => {}
            }
        }
        if !immune.is_empty() && !vulnerable.is_empty() {
            sentences.push(alloc::format!(
                "It is immune to {} damage, but vulnerable to {} damage.",
                join_prose_list(&immune),
                join_prose_list(&vulnerable)
            ));
        } else if !immune.is_empty() {
            sentences.push(alloc::format!(
                "It is immune to {} damage.",
                join_prose_list(&immune)
            ));
        } else if !vulnerable.is_empty() {
            sentences.push(alloc::format!(
                "It is vulnerable to {} damage.",
                join_prose_list(&vulnerable)
            ));
        }

        if matches!(entry, EncounteredMonster::Legend(_)) && !sentences.is_empty() {
            prose.push(' ');
            prose.push_str(&join_prose_clauses(&sentences));
        } else {
            for sentence in sentences {
                prose.push(' ');
                prose.push_str(&sentence);
            }
        }
        if let EncounteredMonster::Legend(id) = entry {
            prose.push(' ');
            prose.push_str(&self.legend_history_line(id));
        }
        vec![prose]
    }

    pub(super) fn describe_current_space(&mut self) {
        let items: Vec<&Item> = self
            .items
            .iter()
            .filter(|i| i.x == self.px && i.y == self.py)
            .collect();
        let corpse_text = self.corpse_look_text(self.px, self.py);
        if items.is_empty() {
            if let Some(site) = self.plot_site_at(self.px, self.py) {
                let mut text = alloc::string::String::from(site.kind.look_text());
                text.push_str(&corpse_text);
                self.set_message(&text);
                return;
            }
            let tile = self.tile(self.px, self.py);
            let mut text = alloc::string::String::from(match tile {
                TILE_STAIRS => "You are standing on a staircase leading down.",
                TILE_STAIRS_UP => "You are standing on a staircase leading up.",
                TILE_SHOPKEEPER => "A shopkeeper waits here, ready to trade.",
                TILE_DOOR => "You are standing at a closed door.",
                TILE_DOOR_OPEN => "You are standing in an open doorway.",
                TILE_CHEST => "You are standing beside a chest.",
                TILE_CORRIDOR => "You are standing in a corridor.",
                TILE_BONES => "You are standing among old bones.",
                TILE_WEB => "You are standing in sticky spider webs.",
                _ if !corpse_text.is_empty() => "You are standing on the floor.",
                _ => "The floor here is empty.",
            });
            text.push_str(&corpse_text);
            self.set_message(&text);
            return;
        }
        let mut msg = alloc::string::String::from("On the ground here: ");
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                msg.push_str(", ");
            }
            if item.kind == ItemKind::Gold {
                msg.push_str(&alloc::format!("{} gold", item.amount.max(1)));
            } else if item.kind.is_scroll() {
                msg.push_str(&self.pickup_item_label(item));
            } else if let Some(gear) = item.gear() {
                msg.push_str(&gear.name_with_article());
            } else if let Some(def) = item.myth_def() {
                msg.push_str(def.name);
            } else {
                msg.push_str(item.kind.article());
                msg.push(' ');
                msg.push_str(item.kind.name());
            }
        }
        msg.push('.');
        msg.push_str(&corpse_text);
        if self.tile(self.px, self.py) == TILE_STAIRS {
            msg.push_str(" A staircase leads down here.");
        } else if self.tile(self.px, self.py) == TILE_STAIRS_UP {
            msg.push_str(" A staircase leads up here.");
        }
        self.set_message(&msg);
    }

    pub(super) fn start_look_mode(&mut self) {
        self.look_cursor = Some((self.px, self.py));
        let description = self.describe_look_at(self.px, self.py);
        self.replace_message(&description);
    }

    fn move_look_cursor(&mut self, dx: i32, dy: i32) {
        let Some((cx, cy)) = self.look_cursor else {
            return;
        };
        let nx = (cx as i32 + dx).clamp(0, W as i32 - 1) as usize;
        let ny = (cy as i32 + dy).clamp(0, H as i32 - 1) as usize;
        self.look_cursor = Some((nx, ny));
        let description = self.describe_look_at(nx, ny);
        self.replace_message(&description);
    }

    pub(super) fn handle_look_cursor(&mut self, key: GameKey) {
        match key {
            GameKey::Move { dx, dy } | GameKey::Run { dx, dy } => {
                self.move_look_cursor(dx, dy);
            }
            GameKey::Char(ch) => {
                if let Some((dx, dy)) = DungeonState::command_direction(ch) {
                    self.move_look_cursor(dx, dy);
                } else if ch == b't' {
                    if let Some((x, y)) = self.look_cursor.take() {
                        self.begin_action();
                        self.travel_to(x, y);
                        self.finish_action();
                    }
                } else if ch == b'N' {
                    if let Some((x, y)) = self.look_cursor.take() {
                        self.start_note_at(x, y);
                    }
                } else if matches!(ch, 0x1b | b'/' | b'\n' | b'\r' | b' ') {
                    self.look_cursor = None;
                }
            }
            GameKey::Quit => {
                self.look_cursor = None;
                self.confirm_quit = true;
                self.replace_message("Really quit? [yn]");
            }
            _ => {}
        }
    }

    pub(super) fn monster_look_text(monster: &Monster) -> alloc::string::String {
        let (name, description, kind) = if let Some(legend) = monster.legend() {
            (legend.name, legend.description, legend.base)
        } else if let Some(def) = named_def(monster.name_id) {
            (def.name, def.description, def.kind)
        } else if let Some(def) = plotlines::opponent_by_name_id(monster.name_id) {
            (def.name, def.description, def.kind)
        } else {
            let def = monster.kind.def();
            (def.name, def.description, monster.kind)
        };
        let spell = kind
            .special_ability()
            .map(|spell| alloc::format!(" It can cast {}.", spell.name()))
            .unwrap_or_default();
        let intent = if monster.intent != 0 {
            MonsterSpell::from_id(monster.intent - 1)
                .map(|spell| {
                    if monster.windup > 0 {
                        alloc::format!(
                            " It is gathering power for {} (casts in {} turn(s)).",
                            spell.name(),
                            monster.windup
                        )
                    } else {
                        alloc::format!(" It is gathering power for {}.", spell.name())
                    }
                })
                .unwrap_or_default()
        } else {
            alloc::string::String::new()
        };
        alloc::format!(
            "{}: {} (HP {}/{}, attack {}, AC {}, {} faction).{}{}",
            name,
            description,
            monster.hp.max(0),
            monster.max_hp,
            monster.attack,
            kind.def().ac,
            monster.faction().label(),
            spell,
            intent
        )
    }

    fn items_look_text(&self, x: usize, y: usize) -> alloc::string::String {
        let mut labels: Vec<alloc::string::String> = Vec::new();
        for item in self.items.iter().filter(|item| item.x == x && item.y == y) {
            labels.push(self.pickup_item_label(item));
        }
        if labels.is_empty() {
            return alloc::string::String::new();
        }
        let mut text = alloc::string::String::from(" On the ground: ");
        let shown = labels.len().min(3);
        for (index, label) in labels.iter().take(shown).enumerate() {
            if index > 0 {
                text.push_str(", ");
            }
            text.push_str(label);
        }
        if labels.len() > shown {
            text.push_str(&alloc::format!(", and {} more", labels.len() - shown));
        }
        text.push('.');
        text
    }

    pub(super) fn terrain_look_text(tile: u8) -> &'static str {
        if let Some((kind, hidden)) = trap_from_tile(tile) {
            if hidden {
                return "An open dungeon floor.";
            }
            return match kind {
                TrapKind::Spike => "A spike trap is here.",
                TrapKind::PoisonNeedle => "A poison needle trap is here.",
                TrapKind::Teleport => "A teleport trap is here.",
                TrapKind::Alarm => "An alarm trap is here.",
                TrapKind::Pit => "A pit trap is here.",
                TrapKind::FireVent => "A fire vent trap is here.",
            };
        }
        match tile {
            TILE_WALL | TILE_HIDDEN_DOOR => "A rough stone wall.",
            TILE_ROCK => "Solid unworked rock.",
            TILE_ROOM => "An open dungeon floor.",
            TILE_CORRIDOR => "A narrow corridor.",
            TILE_DOOR => "A closed door.",
            TILE_DOOR_OPEN => "An open doorway.",
            TILE_CHEST => "A sturdy wooden chest.",
            TILE_STAIRS => "A staircase leading down.",
            TILE_STAIRS_UP => "A staircase leading up.",
            TILE_SHOPKEEPER => "A shopkeeper waits here, ready to trade.",
            TILE_STATUE => "A weathered stone statue, perhaps a petrified adventurer.",
            TILE_BONES => "Old bones scattered across the floor.",
            TILE_GRAVE => "A cold stone gravestone.",
            TILE_WEB => "Thick, sticky spider webs.",
            TILE_CAMPFIRE => "A crackling campfire.",
            _ => "Unremarkable ground.",
        }
    }

    pub(super) fn describe_look_at(&self, x: usize, y: usize) -> alloc::string::String {
        let index = y * W + x;
        let prefix = alloc::format!("({}, {}) ", x + 1, y + 1);
        if !self.explored[index] {
            return alloc::format!(
                "{}Unexplored darkness.{}",
                prefix,
                self.notes_look_text(x, y)
            );
        }
        let visibility = self.compute_visibility();
        let visible = visibility[index];
        if x == self.px && y == self.py {
            let mut text = alloc::format!("{}You are here.", prefix);
            if let Some(site) = self.plot_site_at(x, y) {
                text.push(' ');
                text.push_str(site.kind.look_text());
            }
            let terrain = Self::terrain_look_text(self.tile(x, y));
            if self.tile(x, y) != TILE_ROOM {
                text.push(' ');
                text.push_str(terrain);
            }
            text.push_str(&self.items_look_text(x, y));
            text.push_str(&self.corpse_look_text(x, y));
            text.push_str(&self.notes_look_text(x, y));
            return text;
        }
        if visible {
            if let Some(monster) = self
                .monsters
                .iter()
                .find(|m| m.is_alive() && m.x == x && m.y == y)
            {
                let mut text = alloc::format!("{}{}", prefix, Self::monster_look_text(monster));
                text.push_str(&self.items_look_text(x, y));
                text.push_str(&self.corpse_look_text(x, y));
                text.push_str(&self.notes_look_text(x, y));
                return text;
            }
            if let Some(site) = self.plot_site_at(x, y) {
                let mut text = alloc::format!("{}{}", prefix, site.kind.look_text());
                text.push_str(&self.items_look_text(x, y));
                text.push_str(&self.corpse_look_text(x, y));
                text.push_str(&self.notes_look_text(x, y));
                return text;
            }
        } else if let Some(site) = self.plot_site_at(x, y) {
            return alloc::format!(
                "{}{} (remembered, out of sight){}{}",
                prefix,
                site.kind.look_text(),
                self.corpse_look_text(x, y),
                self.notes_look_text(x, y)
            );
        }
        let mut text = alloc::format!("{}{}", prefix, Self::terrain_look_text(self.tile(x, y)));
        if visible {
            text.push_str(&self.items_look_text(x, y));
            text.push_str(&self.corpse_look_text(x, y));
            text.push_str(&self.notes_look_text(x, y));
        } else {
            text.push_str(" (remembered, out of sight)");
            text.push_str(&self.corpse_look_text(x, y));
            text.push_str(&self.notes_look_text(x, y));
        }
        text
    }
}
