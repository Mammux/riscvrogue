//! Sanity, shock drains, and madness episodes.

use super::*;

const HALLUCINATIONS: [&str; 5] = [
    "You hear whispers from just behind the wall.",
    "The shadows seem to lean toward you.",
    "For a moment the floor looks like water.",
    "A voice you do not know calls your name.",
    "Something skitters at the edge of your sight.",
];

impl DungeonState {
    pub(crate) fn sanity_tier(&self) -> &'static str {
        if self.madness_turns > 0 || self.sanity <= 0 {
            "Madness"
        } else if self.sanity < 25 {
            "Broken"
        } else if self.sanity < 50 {
            "Disturbed"
        } else if self.sanity < 75 {
            "Shaken"
        } else if self.sanity < 100 {
            "Uneasy"
        } else {
            "Calm"
        }
    }

    pub(crate) fn sanity_to_hit_penalty(&self) -> i32 {
        if self.sanity >= 75 {
            0
        } else if self.sanity >= 50 {
            -1
        } else if self.sanity >= 25 {
            -2
        } else {
            -3
        }
    }

    pub(crate) fn sanity_ac_penalty(&self) -> i32 {
        if self.sanity >= 75 {
            0
        } else if self.sanity >= 50 {
            -1
        } else if self.sanity >= 25 {
            -1
        } else {
            -2
        }
    }

    pub(crate) fn sanity_mana_percent(&self) -> i32 {
        if self.sanity < 50 {
            90
        } else {
            100
        }
    }

    pub(crate) fn change_sanity(&mut self, delta: i32, reason: &str) -> i32 {
        if delta == 0 {
            return 0;
        }
        let before = self.sanity;
        let after = (before + delta).clamp(0, 100);
        if after == before {
            return 0;
        }
        self.sanity = after;
        let changed = after - before;
        if changed < 0 {
            self.set_message(&alloc::format!(
                "You lose {} sanity ({}).",
                -changed,
                reason
            ));
            self.record_recap(alloc::format!(
                "Sanity -{} ({}): {}.",
                -changed,
                reason,
                after
            ));
        } else {
            self.record_recap(alloc::format!(
                "Sanity +{} ({}): {}.",
                changed,
                reason,
                after
            ));
        }
        self.record_debug(alloc::format!(
            "Sanity {} -> {} ({}).",
            before,
            after,
            reason
        ));
        let thresholds = [75, 50, 25];
        let crossed = thresholds.iter().any(|&threshold| {
            (before > threshold && after <= threshold)
                || (before < threshold && after >= threshold)
        });
        if crossed && self.madness_turns == 0 {
            self.set_message("Your mind reels.");
        }
        if after == 0 && self.madness_turns == 0 {
            self.start_madness();
        }
        changed
    }

    fn start_madness(&mut self) {
        let turns = 3 + (self.rng.next_u32() % 3) as u8;
        self.madness_turns = turns;
        let msg = alloc::format!(
            "Your mind shatters! You lose control for {} turn(s).",
            turns
        );
        self.set_message(&msg);
        self.record_debug(alloc::format!(
            "Madness episode started for {} turn(s) at sanity 0.",
            turns
        ));
    }

    pub(super) fn handle_madness_turn(&mut self) {
        self.begin_action();
        let roll = self.rng.next_u32() % 5;
        let turn_before = self.turn;
        match roll {
            0..=3 => {
                const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                let (dx, dy) = DIRS[roll as usize];
                self.player_move(dx, dy);
            }
            _ => {
                self.set_message("You stand frozen by madness.");
            }
        }
        if self.turn == turn_before {
            self.end_turn();
        }
        if self.item_prompt.is_some()
            || self.pickup_list
            || self.monster_list
            || self.fire_mode
            || self.note_edit.is_some()
            || self.travel_choices.is_some()
        {
            self.item_prompt = None;
            self.pickup_list = false;
            self.monster_list = false;
            self.fire_mode = false;
            self.note_edit = None;
            self.travel_choices = None;
            self.replace_message("Your fractured thoughts refuse to focus.");
        }
        self.finish_action();
    }

    pub(super) fn tick_madness_episode(&mut self) {
        if self.madness_turns == 0 {
            return;
        }
        self.madness_turns -= 1;
        if self.madness_turns == 0 {
            self.sanity = 15;
            self.set_message("The madness passes, leaving your mind frayed.");
            self.record_debug(alloc::string::String::from(
                "Madness episode ended; sanity reset to 15.",
            ));
        }
    }

    pub(super) fn trigger_mythic_horror(&mut self, myth_id: u16) {
        if myth_id == 0 || myth_id as usize > MYTH_ITEMS.len() {
            return;
        }
        let index = (myth_id - 1) as usize;
        let word = index / 64;
        let bit = 1u64 << (index % 64);
        if word >= self.horror_seen.len() {
            self.horror_seen.resize(word + 1, 0);
        }
        if self.horror_seen[word] & bit != 0 {
            return;
        }
        self.horror_seen[word] |= bit;
        let drain = 1 + (myth_id as i32 % 3);
        self.change_sanity(-drain, "mythic item");
    }

    pub(super) fn maybe_hallucinate(&mut self) {
        if self.sanity < 100 && self.sanity >= 75 && self.rng.next_u32() % 100 < 3 {
            let line = HALLUCINATIONS[(self.rng.next_u32() as usize) % HALLUCINATIONS.len()];
            self.set_message(line);
        }
    }
}
