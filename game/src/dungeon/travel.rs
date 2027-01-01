//! Auto-explore, travel, and user level notes.

use super::*;

const MAX_AUTO_STEPS: usize = 512;
const DIRS4: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const DIRS8: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PathGoal {
    Tile(usize),
    Frontier,
}

struct StepState {
    hp: i32,
    hunger: HungerStage,
    status: u16,
    pois: Vec<(u8, usize)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TravelMode {
    Explore,
    Travel((usize, usize)),
}

impl DungeonState {
    fn path_coord(index: usize) -> (usize, usize) {
        (index % W, index / W)
    }

    fn known_trap_at(&self, x: usize, y: usize) -> bool {
        trap_from_tile(self.tiles[y * W + x])
            .map(|(_, hidden)| !hidden)
            .unwrap_or(false)
    }

    fn path_tile_passable(&self, x: usize, y: usize) -> bool {
        let index = y * W + x;
        if !self.explored[index] {
            return false;
        }
        let tile = self.tiles[index];
        tile == TILE_DOOR || is_walkable_tile(tile)
    }

    fn path_tile_allowed(&self, x: usize, y: usize, avoid_traps: bool) -> bool {
        if !self.path_tile_passable(x, y) {
            return false;
        }
        !avoid_traps || !self.known_trap_at(x, y)
    }

    fn is_frontier_index(&self, index: usize) -> bool {
        let x = index % W;
        let y = index / W;
        for (dx, dy) in DIRS8 {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                continue;
            }
            if !self.explored[(ny as usize) * W + nx as usize] {
                return true;
            }
        }
        false
    }

    fn find_path(
        &self,
        start: (usize, usize),
        goal: PathGoal,
        avoid_traps: bool,
    ) -> Option<Vec<(usize, usize)>> {
        let start_index = start.1 * W + start.0;
        if !self.path_tile_allowed(start.0, start.1, avoid_traps) {
            return None;
        }
        if let PathGoal::Tile(target) = goal {
            if target == start_index {
                return Some(vec![start]);
            }
        }
        let mut previous = vec![usize::MAX; W * H];
        let mut visited = vec![false; W * H];
        let mut queue: Vec<usize> = Vec::new();
        visited[start_index] = true;
        previous[start_index] = start_index;
        queue.push(start_index);
        let mut head = 0usize;
        while head < queue.len() {
            let current = queue[head];
            head += 1;
            let cx = current % W;
            let cy = current / W;
            for (dx, dy) in DIRS4 {
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                let next = ny * W + nx;
                if visited[next] || !self.path_tile_allowed(nx, ny, avoid_traps) {
                    continue;
                }
                visited[next] = true;
                previous[next] = current;
                let reached = match goal {
                    PathGoal::Tile(target) => next == target,
                    PathGoal::Frontier => self.is_frontier_index(next),
                };
                if reached {
                    let mut path = Vec::new();
                    let mut at = next;
                    loop {
                        path.push(Self::path_coord(at));
                        if at == start_index {
                            break;
                        }
                        at = previous[at];
                        if at == usize::MAX {
                            return None;
                        }
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push(next);
            }
        }
        None
    }

    fn status_presence_bits(&self) -> u16 {
        let mut bits = 0u16;
        if self.poisoned_turns > 0 {
            bits |= 1 << 0;
        }
        if self.diseased {
            bits |= 1 << 1;
        }
        if self.confused_turns > 0 {
            bits |= 1 << 2;
        }
        if self.blinded_turns > 0 {
            bits |= 1 << 3;
        }
        if self.stunned_turns > 0 {
            bits |= 1 << 4;
        }
        if self.shield_turns > 0 {
            bits |= 1 << 5;
        }
        if self.divine_ward_turns > 0 {
            bits |= 1 << 6;
        }
        if self.bless_turns > 0 {
            bits |= 1 << 7;
        }
        if self.light_spell_turns > 0 {
            bits |= 1 << 8;
        }
        if self.path_buff_turns > 0 {
            bits |= 1 << 9;
        }
        bits
    }

    fn visible_pois(&self, visibility: &[bool]) -> Vec<(u8, usize)> {
        let mut keys = Vec::new();
        let player_index = self.py * W + self.px;
        for index in 0..W * H {
            let seen = visibility[index] || index == player_index;
            if !seen {
                continue;
            }
            let x = index % W;
            let y = index / W;
            if self.items.iter().any(|item| item.x == x && item.y == y) {
                keys.push((1, index));
            }
            if self.chests.iter().any(|chest| chest.x == x && chest.y == y) {
                keys.push((2, index));
            }
            match self.tiles[index] {
                TILE_SHOPKEEPER => keys.push((3, index)),
                TILE_STAIRS => keys.push((4, index)),
                TILE_STAIRS_UP => keys.push((5, index)),
                _ => {}
            }
            if self
                .plot_sites
                .iter()
                .any(|site| site.x == x && site.y == y)
            {
                keys.push((6, index));
            }
        }
        keys
    }

    fn capture_step_state(&self) -> StepState {
        let visibility = self.compute_visibility();
        StepState {
            hp: self.hit_points,
            hunger: self.hunger_stage(),
            status: self.status_presence_bits(),
            pois: self.visible_pois(&visibility),
        }
    }

    fn prompt_is_open(&self) -> bool {
        self.item_prompt.is_some()
            || self.pickup_list
            || self.monster_list
            || self.note_edit.is_some()
            || self.travel_choices.is_some()
            || self.fire_mode
            || self.look_cursor.is_some()
            || self.choosing_path
            || self.choosing_class
            || self.boon_choice.is_some()
            || self.options.menu_open
            || self.options.history_open
    }

    fn step_interrupted(&self, before: &StepState) -> bool {
        if self.is_dead()
            || self.hit_points < before.hp
            || self.hunger_stage() != before.hunger
            || self.status_presence_bits() != before.status
            || self.monster_in_sight()
            || self.prompt_is_open()
        {
            return true;
        }
        let visibility = self.compute_visibility();
        let pois = self.visible_pois(&visibility);
        pois.iter().any(|key| !before.pois.contains(key))
    }

    fn poi_on_tile(&self, x: usize, y: usize) -> bool {
        self.items.iter().any(|item| item.x == x && item.y == y)
            || self.chests.iter().any(|chest| chest.x == x && chest.y == y)
            || matches!(
                self.tiles[y * W + x],
                TILE_CHEST | TILE_SHOPKEEPER | TILE_STAIRS | TILE_STAIRS_UP
            )
            || self
                .plot_sites
                .iter()
                .any(|site| site.x == x && site.y == y)
    }

    pub(super) fn start_auto_explore(&mut self) {
        if self.prompt_is_open() {
            self.replace_message("Cancelled.");
            return;
        }
        if self.monster_in_sight() {
            self.replace_message("You cannot auto-explore with enemies in sight.");
            return;
        }
        let start = (self.px, self.py);
        if self.find_path(start, PathGoal::Frontier, true).is_none() {
            if self.find_path(start, PathGoal::Frontier, false).is_some() {
                self.replace_message("A known trap blocks the only path.");
            } else {
                self.replace_message("Nothing left to explore here.");
            }
            return;
        }
        self.run_travel_mode(TravelMode::Explore);
    }

    fn run_travel_mode(&mut self, mode: TravelMode) {
        self.autorunning = true;
        let mut steps = 0usize;
        loop {
            if steps >= MAX_AUTO_STEPS || self.is_dead() || self.monster_in_sight() {
                break;
            }
            if let TravelMode::Travel(destination) = mode {
                if (self.px, self.py) == destination {
                    break;
                }
            }
            let start = (self.px, self.py);
            let goal = match mode {
                TravelMode::Explore => PathGoal::Frontier,
                TravelMode::Travel((x, y)) => PathGoal::Tile(y * W + x),
            };
            let Some(path) = self.find_path(start, goal, true) else {
                let fallback = self.find_path(start, goal, false).is_some();
                match mode {
                    TravelMode::Explore => {
                        if fallback {
                            self.set_message("A known trap blocks the only path.");
                        } else {
                            self.set_message("Nothing left to explore here.");
                        }
                    }
                    TravelMode::Travel(_) => {
                        if fallback {
                            self.set_message("A known trap blocks the way.");
                        } else {
                            self.set_message("Travel stopped.");
                        }
                    }
                }
                break;
            };
            if path.len() < 2 {
                break;
            }
            let (nx, ny) = path[1];
            if self.find_monster_at(nx, ny).is_some() {
                break;
            }
            let dx = nx as i32 - self.px as i32;
            let dy = ny as i32 - self.py as i32;
            let landed_poi = self.poi_on_tile(nx, ny);
            let before = self.capture_step_state();
            let turn_before = self.turn;
            self.player_move(dx, dy);
            if self.turn == turn_before {
                break;
            }
            let visibility = self.compute_visibility();
            self.update_explored(&visibility);
            self.note_visible_monsters(&visibility);
            steps += 1;
            if let TravelMode::Travel(destination) = mode {
                if (self.px, self.py) == destination {
                    break;
                }
            }
            if matches!(mode, TravelMode::Explore)
                && matches!(self.tile(self.px, self.py), TILE_STAIRS | TILE_STAIRS_UP)
            {
                break;
            }
            if landed_poi || self.step_interrupted(&before) || steps >= MAX_AUTO_STEPS {
                break;
            }
        }
        self.autorunning = false;
    }

    fn adjacent_known_passable(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        for (dx, dy) in DIRS8 {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                continue;
            }
            let nx = nx as usize;
            let ny = ny as usize;
            if self.path_tile_passable(nx, ny)
                && !self.known_trap_at(nx, ny)
                && self.find_monster_at(nx, ny).is_none()
            {
                return Some((nx, ny));
            }
        }
        None
    }

    pub(super) fn travel_to(&mut self, x: usize, y: usize) {
        if x >= W || y >= H {
            self.replace_message("You cannot travel there.");
            return;
        }
        let index = y * W + x;
        if !self.explored[index] {
            self.replace_message("You cannot travel into unexplored territory.");
            return;
        }
        if self.known_trap_at(x, y) {
            self.replace_message("You cannot travel onto a known trap.");
            return;
        }
        let target = if self.path_tile_passable(x, y) {
            Some((x, y))
        } else if matches!(self.tiles[index], TILE_CHEST | TILE_SHOPKEEPER) {
            self.adjacent_known_passable(x, y)
        } else {
            None
        };
        let Some(target) = target else {
            self.replace_message("You cannot travel there.");
            return;
        };
        if target == (self.px, self.py) {
            self.replace_message("You are already there.");
            return;
        }
        if self.monster_in_sight() {
            self.replace_message("You cannot travel with enemies in sight.");
            return;
        }
        let start = (self.px, self.py);
        if self
            .find_path(start, PathGoal::Tile(target.1 * W + target.0), true)
            .is_none()
        {
            if self
                .find_path(start, PathGoal::Tile(target.1 * W + target.0), false)
                .is_some()
            {
                self.replace_message("A known trap blocks the way.");
            } else {
                self.replace_message("There is no path to that destination.");
            }
            return;
        }
        self.run_travel_mode(TravelMode::Travel(target));
    }

    pub(super) fn open_travel_chooser(&mut self) {
        let mut choices = Vec::new();
        for y in 0..H {
            for x in 0..W {
                let index = y * W + x;
                if !self.explored[index] {
                    continue;
                }
                let label = match self.tiles[index] {
                    TILE_STAIRS => Some("Stairs down"),
                    TILE_STAIRS_UP => Some("Stairs up"),
                    TILE_SHOPKEEPER => Some("Shop"),
                    TILE_CHEST => Some("Chest"),
                    _ => None,
                };
                if let Some(label) = label {
                    choices.push(TravelChoice {
                        x,
                        y,
                        label: label.as_bytes().to_vec(),
                    });
                }
                if let Some(site) = self.plot_site_at(x, y) {
                    choices.push(TravelChoice {
                        x,
                        y,
                        label: alloc::format!("Site: {}", site.kind.look_text())
                            .as_bytes()
                            .to_vec(),
                    });
                }
            }
        }
        for note in &self.notes {
            let prefix = alloc::format!("Note: ");
            let mut label = prefix.into_bytes();
            label.extend_from_slice(&note.text);
            choices.push(TravelChoice {
                x: note.x as usize,
                y: note.y as usize,
                label,
            });
        }
        if choices.is_empty() {
            self.replace_message("No known points of interest on this level.");
            return;
        }
        choices.truncate(26);
        self.travel_choices = Some(choices);
        self.replace_message("Travel to which point? [a-z, Esc cancels]");
    }

    pub(super) fn handle_travel_chooser(&mut self, key: GameKey) {
        let Some(ch) = Self::command_char(key) else {
            return;
        };
        if ch == 0x1b {
            self.travel_choices = None;
            self.replace_message("Cancelled.");
            return;
        }
        if ch == b'\n' || ch == b'\r' {
            return;
        }
        let lower = ch.to_ascii_lowercase();
        if !lower.is_ascii_lowercase() {
            return;
        }
        let slot = (lower - b'a') as usize;
        let Some(choices) = self.travel_choices.take() else {
            return;
        };
        let Some(choice) = choices.get(slot) else {
            self.replace_message("No such destination.");
            return;
        };
        let (x, y) = (choice.x, choice.y);
        self.begin_action();
        self.travel_to(x, y);
        self.finish_action();
    }

    pub(super) fn start_note_at(&mut self, x: usize, y: usize) {
        self.note_edit = Some((x, y, Vec::new()));
        self.replace_message("Note: _");
    }

    pub(super) fn handle_note_edit(&mut self, key: GameKey) {
        let Some((x, y, mut buf)) = self.note_edit.take() else {
            return;
        };
        let Some(ch) = Self::command_char(key) else {
            self.replace_message("Cancelled.");
            return;
        };
        if ch == b'\n' || ch == b'\r' {
            if buf.is_empty() {
                self.replace_message("No note added.");
                return;
            }
            self.notes.push(Note {
                x: x as u8,
                y: y as u8,
                text: buf,
            });
            self.replace_message("Note added.");
            return;
        }
        if ch == 0x1b {
            self.replace_message("Cancelled.");
            return;
        }
        if ch == 0x08 {
            buf.pop();
        } else if (ch == b' ' || ch.is_ascii_graphic()) && buf.len() < NOTE_MAX {
            buf.push(ch);
        }
        let shown = alloc::string::String::from_utf8_lossy(&buf);
        self.replace_message(&alloc::format!("Note: {}_", shown));
        self.note_edit = Some((x, y, buf));
    }

    pub(super) fn notes_look_text(&self, x: usize, y: usize) -> alloc::string::String {
        let mut text = alloc::string::String::new();
        for note in self.notes.iter().filter(|note| {
            note.x as usize == x && note.y as usize == y
        }) {
            text.push_str(" Note: ");
            text.push_str(&alloc::string::String::from_utf8_lossy(&note.text));
            text.push('.');
        }
        text
    }
}
