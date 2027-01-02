//! Procedural world chronicle, factions, reputation, and player deeds.

use super::*;

pub(crate) const WORLD_FACTION_COUNT: usize = 4;
pub(crate) const DEED_CAP: usize = 64;

pub(crate) const DEED_KILL: u8 = 1;
pub(crate) const DEED_DEPTH: u8 = 2;
pub(crate) const DEED_MYTHIC: u8 = 3;
pub(crate) const DEED_LEGEND_KILL: u8 = 4;
pub(crate) const DEED_NAMED_KILL: u8 = 5;
pub(crate) const DEED_BETRAYAL: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum WorldFaction {
    Order = 0,
    Shadow = 1,
    Wild = 2,
    Deep = 3,
}

impl WorldFaction {
    pub(crate) const ALL: [Self; WORLD_FACTION_COUNT] = [
        Self::Order,
        Self::Shadow,
        Self::Wild,
        Self::Deep,
    ];

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Order => "Order",
            Self::Shadow => "Shadow",
            Self::Wild => "Wild",
            Self::Deep => "Deep",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Deed {
    pub(crate) kind: u8,
    pub(crate) id: u16,
    pub(crate) depth: u16,
    pub(crate) turn: u32,
}

pub(crate) fn world_faction_for_monster(kind: MonsterKind) -> WorldFaction {
    match kind {
        MonsterKind::Goblin
        | MonsterKind::Orc
        | MonsterKind::Ogre
        | MonsterKind::Hobgoblin
        | MonsterKind::Bugbear
        | MonsterKind::GoblinArcher
        | MonsterKind::OrcArcher
        | MonsterKind::Zealot
        | MonsterKind::Minotaur
        | MonsterKind::Rakshasa
        | MonsterKind::Oni => WorldFaction::Order,
        MonsterKind::Wraith
        | MonsterKind::Skeleton
        | MonsterKind::Lich
        | MonsterKind::Jiangshi
        | MonsterKind::Dullahan
        | MonsterKind::Banshee
        | MonsterKind::Draugr
        | MonsterKind::Rusalka => WorldFaction::Shadow,
        MonsterKind::Rat
        | MonsterKind::Bat
        | MonsterKind::Snake
        | MonsterKind::Wolf
        | MonsterKind::GiantSpider
        | MonsterKind::Griffin
        | MonsterKind::Manticore
        | MonsterKind::Taniwha
        | MonsterKind::Bunyip
        | MonsterKind::Troll
        | MonsterKind::FrostTroll
        | MonsterKind::FeatheredSerpent => WorldFaction::Wild,
        MonsterKind::DragonWhelp
        | MonsterKind::FireImp
        | MonsterKind::Kitsune
        | MonsterKind::Sphinx
        | MonsterKind::Ifrit
        | MonsterKind::Wendigo => WorldFaction::Deep,
    }
}

pub(crate) fn world_faction_for_item(kind: ItemKind) -> WorldFaction {
    if kind.is_scroll() || kind.is_jewelry() || kind == ItemKind::Lantern {
        WorldFaction::Deep
    } else if kind.is_potion()
        || kind.is_food()
        || kind.is_jar()
        || kind.is_raw_meat()
        || kind.is_cooked_meat()
    {
        WorldFaction::Wild
    } else {
        WorldFaction::Order
    }
}

const CHRONICLE_AGES: [&str; 4] = [
    "Age of Ash",
    "Age of Broken Crowns",
    "Age of Silent Bells",
    "Age of the Long Dark",
];

const CHRONICLE_THEMES: [&str; 6] = [
    "gallery",
    "maze",
    "crypt",
    "burrow",
    "forge",
    "sanctum",
];

pub(crate) fn world_chronicle(seed: u64) -> Vec<alloc::string::String> {
    let mut events = Vec::new();
    if LEGENDS.is_empty() || MYTH_ITEMS.is_empty() {
        return events;
    }
    let mut rng = GameRng::new(seed ^ 0x4348_524F_4E49_434C);
    let legend_count = LEGENDS.len();
    let myth_count = MYTH_ITEMS.len();
    for index in 0..10usize {
        let legend_a = (rng.next_u32() as usize) % legend_count;
        let offset = 1 + (rng.next_u32() as usize) % legend_count.saturating_sub(1).max(1);
        let legend_b = (legend_a + offset) % legend_count;
        let myth = (rng.next_u32() as usize) % myth_count;
        let faction = WorldFaction::ALL[(rng.next_u32() as usize) % WORLD_FACTION_COUNT];
        let age = CHRONICLE_AGES[(rng.next_u32() as usize) % CHRONICLE_AGES.len()];
        let text = match index % 4 {
            0 => alloc::format!(
                "{} stole {} from {} in the {}.",
                LEGENDS[legend_a].name,
                MYTH_ITEMS[myth].name,
                LEGENDS[legend_b].name,
                age
            ),
            1 => {
                let depth = 1 + (rng.next_u32() % 12);
                let theme =
                    CHRONICLE_THEMES[(rng.next_u32() as usize) % CHRONICLE_THEMES.len()];
                alloc::format!(
                    "{} slew {} beneath depth {} in a {} during the {}.",
                    LEGENDS[legend_a].name,
                    LEGENDS[legend_b].name,
                    depth,
                    theme,
                    age
                )
            }
            2 => alloc::format!(
                "{} raised {} as its champion.",
                faction.label(),
                LEGENDS[legend_a].name
            ),
            _ => alloc::format!(
                "{} was forged for {} in the {}.",
                MYTH_ITEMS[myth].name,
                faction.label(),
                age
            ),
        };
        events.push(text);
    }
    events
}

impl DungeonState {
    pub(crate) fn reputation(&self, faction: WorldFaction) -> i16 {
        self.reputation
            .get(faction.index())
            .copied()
            .unwrap_or(0)
    }

    fn adjust_reputation(&mut self, faction: WorldFaction, delta: i16) {
        if delta == 0 {
            return;
        }
        let index = faction.index();
        let before = self.reputation[index];
        let after = (before as i32 + delta as i32).clamp(-100, 100) as i16;
        self.reputation[index] = after;
        let thresholds = [-25i16, -50, -75, -100, 25, 50, 75, 100];
        let crossed = thresholds.iter().any(|&threshold| {
            if delta < 0 {
                before > threshold && after <= threshold
            } else {
                before < threshold && after >= threshold
            }
        });
        if crossed {
            if delta < 0 {
                self.set_message(&alloc::format!(
                    "The {} will remember that.",
                    faction.label()
                ));
            } else {
                self.set_message(&alloc::format!(
                    "The {} take note of your deeds.",
                    faction.label()
                ));
            }
        }
    }

    pub(crate) fn record_deed(&mut self, kind: u8, id: u16, depth: u16, turn: u32) {
        self.deeds.push(Deed {
            kind,
            id,
            depth,
            turn,
        });
        if self.deeds.len() > DEED_CAP {
            let drop = self.deeds.len() - DEED_CAP;
            self.deeds.drain(0..drop);
        }
    }

    fn named_kill_entry(name: &str) -> Option<(u16, u8)> {
        for def in NAMED_MONSTERS {
            if def.name == name {
                return Some((def.id as u16, DEED_NAMED_KILL));
            }
        }
        for (index, def) in LEGENDS.iter().enumerate() {
            if def.name == name {
                return Some(((index + 1) as u16, DEED_LEGEND_KILL));
            }
        }
        None
    }

    pub(super) fn record_kill_standing(&mut self, kind: MonsterKind, monster_name: &str) {
        let named = Self::named_kill_entry(monster_name);
        let faction = world_faction_for_monster(kind);
        let delta = if named.is_some() { -8 } else { -2 };
        self.adjust_reputation(faction, delta);
        let turn = self.turn.min(u32::MAX as u64) as u32;
        if let Some((id, deed_kind)) = named {
            self.record_deed(deed_kind, id, self.depth.min(u16::MAX as u32) as u16, turn);
        } else {
            self.record_deed(
                DEED_KILL,
                kind as u16,
                self.depth.min(u16::MAX as u32) as u16,
                turn,
            );
        }
        self.record_debug(alloc::format!(
            "Killed {} ({}); {} reputation now {}.",
            monster_name,
            faction.label(),
            faction.label(),
            self.reputation(faction)
        ));
    }

    pub(super) fn record_depth_standing(&mut self, depth: u32) {
        let turn = self.turn.min(u32::MAX as u64) as u32;
        self.record_deed(
            DEED_DEPTH,
            depth.min(u16::MAX as u32) as u16,
            depth.min(u16::MAX as u32) as u16,
            turn,
        );
    }

    pub(super) fn record_mythic_deed(&mut self, myth_id: u16) {
        if myth_id == 0 || myth_id as usize > MYTH_ITEMS.len() {
            return;
        }
        let turn = self.turn.min(u32::MAX as u64) as u32;
        self.record_deed(
            DEED_MYTHIC,
            myth_id,
            self.depth.min(u16::MAX as u32) as u16,
            turn,
        );
    }

    pub(super) fn shift_reputation_from_prayer(&mut self) {
        let faction = match self.god {
            God::Dawnmother | God::Amaterasu | God::Ra | God::Brigid | God::Zeus => {
                WorldFaction::Order
            }
            God::Duskfather | God::Shango | God::Odin | God::Ishtar => WorldFaction::Shadow,
            God::Hanuman | God::Quetzalcoatl | God::Maui => WorldFaction::Wild,
        };
        self.adjust_reputation(faction, 1);
    }

    pub(crate) fn shop_price(&self, item: &Item) -> u32 {
        let base = Self::item_value(item) as i32;
        let faction = world_faction_for_item(item.kind);
        let reputation = self.reputation(faction).clamp(-100, 100) as i32;
        let percent = 100 - reputation * 15 / 100;
        ((base * percent) / 100).max(1) as u32
    }

    pub(crate) fn shop_greeting(&self) -> &'static str {
        let mut best_faction = WorldFaction::Order;
        let mut best = 0i16;
        for faction in WorldFaction::ALL {
            let rep = self.reputation(faction);
            if rep.abs() > best.abs() {
                best = rep;
                best_faction = faction;
            }
        }
        if best >= 25 {
            match best_faction {
                WorldFaction::Order => "The shopkeeper greets you warmly. Buy [a-z], s to sell, Esc to leave.",
                WorldFaction::Shadow => "The shopkeeper nods in quiet understanding. Buy [a-z], s to sell, Esc to leave.",
                WorldFaction::Wild => "The shopkeeper shares a traveller's tale. Buy [a-z], s to sell, Esc to leave.",
                WorldFaction::Deep => "The shopkeeper lowers their voice respectfully. Buy [a-z], s to sell, Esc to leave.",
            }
        } else if best <= -25 {
            "The shopkeeper watches you warily. Buy [a-z], s to sell, Esc to leave."
        } else {
            "Buy an item [a-z], s to sell, Esc to leave."
        }
    }

    pub(crate) fn legend_history_line(&self, legend_id: u16) -> alloc::string::String {
        let Some(def) = LEGENDS.get(legend_id as usize - 1) else {
            return alloc::string::String::from("Chronicle: no record survives.");
        };
        let mut rng = GameRng::new(
            self.seed ^ 0x4C45_4745_4E44_0000 ^ legend_id as u64,
        );
        let legend_count = LEGENDS.len();
        let faction = WorldFaction::ALL[(rng.next_u32() as usize) % WORLD_FACTION_COUNT];
        let age = CHRONICLE_AGES[(rng.next_u32() as usize) % CHRONICLE_AGES.len()];
        let rival = LEGENDS[(rng.next_u32() as usize) % legend_count].name;
        match rng.next_u32() % 3 {
            0 => alloc::format!(
                "Chronicle: {} once bested {} during the {}.",
                def.name,
                rival,
                age
            ),
            1 => alloc::format!(
                "Chronicle: {} was named champion of the {} in the {}.",
                def.name,
                faction.label(),
                age
            ),
            _ => alloc::format!(
                "Chronicle: {} guarded a forgotten vault for the {} in the {}.",
                def.name,
                faction.label(),
                age
            ),
        }
    }

    pub(crate) fn mythic_lore_line(&self, myth_id: u16) -> alloc::string::String {
        let Some(def) = MYTH_ITEMS.get(myth_id as usize - 1) else {
            return alloc::string::String::from("Chronicle: its origin is lost.");
        };
        let mut rng = GameRng::new(
            self.seed ^ 0x4D59_5448_4943_0000 ^ myth_id as u64,
        );
        let faction = WorldFaction::ALL[(rng.next_u32() as usize) % WORLD_FACTION_COUNT];
        let legend = LEGENDS[(rng.next_u32() as usize) % LEGENDS.len()].name;
        alloc::format!(
            "Chronicle: {} passed through the hands of {} and the {}.",
            def.name,
            legend,
            faction.label()
        )
    }

    pub(crate) fn deed_line(&self, deed: Deed) -> alloc::string::String {
        match deed.kind {
            DEED_KILL => {
                let name = MonsterKind::from_u8(deed.id as u8)
                    .map(|kind| kind.def().name)
                    .unwrap_or("creature");
                alloc::format!(
                    "You slew a {} on depth {} (turn {}).",
                    name,
                    deed.depth,
                    deed.turn
                )
            }
            DEED_LEGEND_KILL => {
                let name = LEGENDS
                    .get(deed.id as usize - 1)
                    .map(|def| def.name)
                    .unwrap_or("a legend");
                alloc::format!(
                    "You slew {} on depth {} (turn {}).",
                    name,
                    deed.depth,
                    deed.turn
                )
            }
            DEED_NAMED_KILL => {
                let name = named_def(deed.id as u8)
                    .map(|def| def.name)
                    .unwrap_or("a named foe");
                alloc::format!(
                    "You slew {} on depth {} (turn {}).",
                    name,
                    deed.depth,
                    deed.turn
                )
            }
            DEED_DEPTH => alloc::format!("You reached depth {}.", deed.id),
            DEED_MYTHIC => {
                let name = MYTH_ITEMS
                    .get(deed.id as usize - 1)
                    .map(|def| def.name)
                    .unwrap_or("a mythic object");
                alloc::format!("You found {} on depth {}.", name, deed.depth)
            }
            DEED_BETRAYAL => alloc::format!(
                "A betrayal was recorded on depth {}.",
                deed.depth
            ),
            _ => alloc::string::String::from("An unrecorded deed."),
        }
    }

    pub(crate) fn world_history_lines(&self) -> Vec<alloc::string::String> {
        let mut lines = Vec::new();
        lines.push(alloc::string::String::from("CHRONICLE"));
        for event in world_chronicle(self.seed) {
            lines.push(alloc::format!("  {}", event));
        }
        lines.push(alloc::string::String::new());
        lines.push(alloc::string::String::from("YOUR DEEDS"));
        if self.deeds.is_empty() {
            lines.push(alloc::string::String::from("  (none yet)"));
        } else {
            let start = self.deeds.len().saturating_sub(16);
            for &deed in &self.deeds[start..] {
                lines.push(alloc::format!("  {}", self.deed_line(deed)));
            }
        }
        lines.push(alloc::string::String::new());
        lines.push(alloc::string::String::from("FACTION STANDING"));
        for faction in WorldFaction::ALL {
            let rep = self.reputation(faction);
            let label = if rep <= -25 {
                "hated"
            } else if rep < 0 {
                "disliked"
            } else if rep == 0 {
                "neutral"
            } else if rep < 25 {
                "liked"
            } else {
                "honored"
            };
            lines.push(alloc::format!(
                "  {}: {:+} ({})",
                faction.label(),
                rep,
                label
            ));
        }
        lines
    }

    pub(super) fn open_world_history(&mut self) {
        self.world_history_open = true;
        self.world_history_page = 0;
    }

    pub(super) fn handle_world_history_key(&mut self, key: GameKey) {
        match key {
            GameKey::Char(0x1b) | GameKey::Char(b'q') | GameKey::Char(b'Q') => {
                self.world_history_open = false;
            }
            GameKey::Char(b'>') | GameKey::Move { dx: 0, dy: 1 } => {
                let pages = (self.world_history_lines().len() + 27) / 28;
                self.world_history_page = (self.world_history_page + 1).min(pages.saturating_sub(1));
            }
            GameKey::Char(b'<') | GameKey::Move { dx: 0, dy: -1 } => {
                self.world_history_page = self.world_history_page.saturating_sub(1);
            }
            _ => {}
        }
    }

    pub(super) fn render_world_history<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        ctx.print(" HISTORY\n\n");
        ctx.reset_style();
        let lines = self.world_history_lines();
        let page_size = 28usize;
        let pages = (lines.len() + page_size - 1) / page_size;
        let page = self.world_history_page.min(pages.saturating_sub(1));
        for line in lines.iter().skip(page * page_size).take(page_size) {
            if line == "CHRONICLE" || line == "YOUR DEEDS" || line == "FACTION STANDING" {
                ctx.set_sgr(93);
                write!(ctx, " {}\n", line);
                ctx.reset_style();
            } else {
                for wrapped in wrap_message_text(line, 76) {
                    write!(ctx, " {}\n", wrapped);
                }
            }
        }
        ctx.put_char(b'\n');
        ctx.set_sgr(90);
        write!(
            ctx,
            " Page {}/{}  </> change page  Esc/q close\n",
            page + 1,
            pages.max(1)
        );
        ctx.reset_style();
    }

    /// Post-spawn adjustment from world reputation. With all reputations at 0
    /// this is a no-op so seeded layouts stay unchanged.
    pub(super) fn apply_reputation_spawn_weighting(&mut self) {
        if self.tiles.len() < W * H || self.reputation.iter().all(|&rep| rep == 0) {
            return;
        }
        let mut rng = GameRng::new(
            self.seed ^ 0x5245_5055_5441_5445 ^ (self.depth as u64) << 8,
        );
        let mut remove = Vec::new();
        let mut extra = Vec::new();
        for (index, monster) in self.monsters.iter().enumerate() {
            if monster.friendly || monster.name_id > 0 || monster.legend_id > 0 {
                continue;
            }
            let faction = world_faction_for_monster(monster.kind);
            let rep = self.reputation(faction) as i32;
            if rep > 25 {
                let chance = ((rep - 25) * 30 / 75).clamp(0, 30) as u32;
                if rng.next_u32() % 100 < chance {
                    remove.push(index);
                }
            } else if rep < -25 {
                let chance = ((-rep - 25) * 30 / 75).clamp(0, 30) as u32;
                if rng.next_u32() % 100 < chance {
                    extra.push(*monster);
                }
            }
        }
        if remove.is_empty() && extra.is_empty() {
            return;
        }
        for index in remove.into_iter().rev() {
            if index < self.monsters.len() {
                self.monsters.remove(index);
            }
        }
        for blueprint in extra {
            let mut spawned = blueprint;
            let mut placed = false;
            for radius in 1..=4i32 {
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        let x = blueprint.x as i32 + dx;
                        let y = blueprint.y as i32 + dy;
                        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                            continue;
                        }
                        let (x, y) = (x as usize, y as usize);
                        if !self.is_walkable(x as i32, y as i32)
                            || self.find_monster_at(x, y).is_some()
                            || (x == self.px && y == self.py)
                        {
                            continue;
                        }
                        spawned.x = x;
                        spawned.y = y;
                        spawned.awareness = AWARENESS_AWARE;
                        spawned.last_noise = None;
                        self.monsters.push(spawned);
                        placed = true;
                        break;
                    }
                    if placed {
                        break;
                    }
                }
                if placed {
                    break;
                }
            }
        }
    }
}
