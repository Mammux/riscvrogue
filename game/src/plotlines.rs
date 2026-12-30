//! Optional multi-floor stories ("threads").
//!
//! Threads are deliberately small and self-contained: a pure depth schedule
//! derived from the run seed, a compact persistent state, and transient sites
//! and opponents reconstructed with the current floor. A thread never owns a
//! stair, a required item, or a unique-item slot.

use alloc::vec;
use alloc::vec::Vec;

use rand_core::RngCore;

use crate::dungeon::MonsterKind;
use crate::rng::GameRng;

pub(crate) const LAST_SURVEY_ID: u8 = 1;
pub(crate) const MAX_THREADS: usize = 2;

/// The survey camp has been found and the half-drawn chart taken.
pub(crate) const STAGE_CHART_TAKEN: u8 = 1;
/// The cairn choice has been made; the blank spot is the next site.
pub(crate) const STAGE_CAIRN_RESOLVED: u8 = 2;
/// The thread's opponent has been defeated and its boon is active.
pub(crate) const STAGE_COMPLETE: u8 = 3;

pub(crate) const BRANCH_KIT: u8 = 1;
pub(crate) const BRANCH_BEARINGS: u8 = 2;

/// `Monster::name_id` values at or above this are plot opponents rather than
/// entries in `NAMED_MONSTERS` (whose bitmask is nearly exhausted).
pub(crate) const PLOT_NAME_ID_BASE: u8 = 0x80;
pub(crate) const UNMAPPED_NAME_ID: u8 = PLOT_NAME_ID_BASE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ThreadSlot {
    pub(crate) id: u8,
    pub(crate) stage: u8,
    pub(crate) branch: u8,
    pub(crate) start_depth: u8,
    pub(crate) cairn_depth: u8,
    pub(crate) final_depth: u8,
}

impl ThreadSlot {
    pub(crate) fn is_complete(&self) -> bool {
        self.id == LAST_SURVEY_ID && self.stage == STAGE_COMPLETE
    }

    pub(crate) fn is_valid(&self) -> bool {
        if self.id != LAST_SURVEY_ID || self.stage > STAGE_COMPLETE {
            return false;
        }
        if !(1..=3).contains(&self.start_depth)
            || self.start_depth >= self.cairn_depth
            || self.cairn_depth >= self.final_depth
            || self.final_depth > 10
        {
            return false;
        }
        match self.stage {
            0 | STAGE_CHART_TAKEN => self.branch == 0,
            STAGE_CAIRN_RESOLVED | STAGE_COMPLETE => {
                matches!(self.branch, BRANCH_KIT | BRANCH_BEARINGS)
            }
            _ => false,
        }
    }

    /// The thread site due on this floor, if any. A missed site never
    /// reappears on a later floor: descending is the only clock.
    pub(crate) fn site_for_depth(&self, depth: u32) -> Option<PlotSiteKind> {
        if self.id != LAST_SURVEY_ID || depth > u8::MAX as u32 {
            return None;
        }
        let depth = depth as u8;
        match self.stage {
            0 if depth == self.start_depth => Some(PlotSiteKind::SurveyCamp),
            STAGE_CHART_TAKEN if depth == self.cairn_depth => Some(PlotSiteKind::SurveyCairn),
            STAGE_CAIRN_RESOLVED if depth == self.final_depth => Some(PlotSiteKind::BlankSpot),
            _ => None,
        }
    }

    /// Short lead text for the Help overlay. Undiscovered threads have none.
    pub(crate) fn lead_text(&self) -> Option<(&'static str, &'static str)> {
        if self.id != LAST_SURVEY_ID {
            return None;
        }
        match self.stage {
            0 => None,
            STAGE_CHART_TAKEN => Some((
                "The Last Survey",
                "Find the surveyor's missing cairn.",
            )),
            STAGE_CAIRN_RESOLVED => Some((
                "The Last Survey",
                "Find the blank spot below.",
            )),
            STAGE_COMPLETE => Some((
                "The Last Survey",
                "Complete. New stairs are charted.",
            )),
            _ => None,
        }
    }
}

/// Select this run's threads and their depth schedules. Depths are stored in
/// the thread slots so loading never needs to redo this decision.
pub(crate) fn initial_threads<F>(seed: u64, mut is_normal: F) -> Vec<ThreadSlot>
where
    F: FnMut(u32) -> bool,
{
    let mut rng = GameRng::new(seed ^ 0x7468_7265_6164_7301);
    let start_pref = 1 + rng.next_u32() % 3;
    let start_depth = pick_normal(&mut is_normal, start_pref, 1, 3);
    let cairn_pref = 4 + rng.next_u32() % 3;
    let cairn_depth = pick_normal(&mut is_normal, cairn_pref, 4, 9);
    let final_pref = (6 + rng.next_u32() % 3).max(cairn_depth + 1);
    let final_depth = pick_normal(&mut is_normal, final_pref, cairn_depth + 1, 10);
    vec![ThreadSlot {
        id: LAST_SURVEY_ID,
        stage: 0,
        branch: 0,
        start_depth: start_depth as u8,
        cairn_depth: cairn_depth as u8,
        final_depth: final_depth as u8,
    }]
}

/// Prefer the first normal floor at or after `preferred`; wrap once within
/// the window so an unlucky run of cave levels cannot lose a chapter.
fn pick_normal<F>(is_normal: &mut F, preferred: u32, low: u32, high: u32) -> u32
where
    F: FnMut(u32) -> bool,
{
    for depth in preferred..=high {
        if is_normal(depth) {
            return depth;
        }
    }
    for depth in low..preferred {
        if is_normal(depth) {
            return depth;
        }
    }
    high
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum PlotSiteKind {
    SurveyCamp = 1,
    SurveyCairn = 2,
    BlankSpot = 3,
}

impl PlotSiteKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SurveyCamp),
            2 => Some(Self::SurveyCairn),
            3 => Some(Self::BlankSpot),
            _ => None,
        }
    }

    pub(crate) fn glyph(self) -> u8 {
        match self {
            Self::SurveyCamp => b'^',
            Self::SurveyCairn => b'&',
            Self::BlankSpot => b'?',
        }
    }

    pub(crate) fn is_interactive(self) -> bool {
        !matches!(self, Self::BlankSpot)
    }

    pub(crate) fn look_text(self) -> &'static str {
        match self {
            Self::SurveyCamp => {
                "A long-cold survey camp. A chart weighted down with stones is still legible."
            }
            Self::SurveyCairn => {
                "A cairn of stacked stones topped by a surveyor's marker. A wrapped kit lies beside it."
            }
            Self::BlankSpot => {
                "A blank patch of floor, as if this part of the dungeon had been rubbed from a map."
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct PlotSite {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) kind: PlotSiteKind,
}

pub(crate) struct PlotOpponentDef {
    pub(crate) name_id: u8,
    pub(crate) name: &'static str,
    pub(crate) kind: MonsterKind,
    pub(crate) hp_bonus: i32,
    pub(crate) attack_bonus: i32,
    pub(crate) description: &'static str,
}

const PLOT_OPPONENTS: [PlotOpponentDef; 1] = [PlotOpponentDef {
    name_id: UNMAPPED_NAME_ID,
    name: "The Unmapped",
    kind: MonsterKind::Rakshasa,
    hp_bonus: 22,
    attack_bonus: 2,
    description: "The Unmapped is a shape-changing scavenger that has been eating the surveyor's landmarks one by one.",
}];

pub(crate) fn opponent_by_name_id(name_id: u8) -> Option<&'static PlotOpponentDef> {
    PLOT_OPPONENTS.iter().find(|def| def.name_id == name_id)
}

pub(crate) fn opponent_by_name(name: &str) -> Option<&'static PlotOpponentDef> {
    PLOT_OPPONENTS.iter().find(|def| def.name == name)
}

pub(crate) fn unmapped_def() -> &'static PlotOpponentDef {
    &PLOT_OPPONENTS[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_are_ordered_and_within_depth_windows() {
        for seed in 0..200u64 {
            let threads = initial_threads(seed, |_| true);
            assert_eq!(threads.len(), 1);
            let thread = threads[0];
            assert!(thread.is_valid());
            assert!((1..=3).contains(&thread.start_depth));
            assert!((4..=6).contains(&thread.cairn_depth));
            assert!((6..=8).contains(&thread.final_depth));
            assert!(thread.start_depth < thread.cairn_depth);
            assert!(thread.cairn_depth < thread.final_depth);
            assert_eq!(thread.site_for_depth(thread.start_depth as u32), Some(PlotSiteKind::SurveyCamp));
        }
    }

    #[test]
    fn schedules_skip_cave_floors_and_keep_a_fallback() {
        let threads = initial_threads(7, |_| true);
        assert!(threads[0].is_valid());

        let threads = initial_threads(0, |depth| depth == 1 || depth >= 9);
        let thread = threads[0];
        assert_eq!(thread.start_depth, 1);
        assert_eq!(thread.cairn_depth, 9);
        assert_eq!(thread.final_depth, 10);
        assert!(thread.is_valid());
    }

    #[test]
    fn stage_transitions_gate_sites_and_validate() {
        let mut thread = ThreadSlot {
            id: LAST_SURVEY_ID,
            stage: 0,
            branch: 0,
            start_depth: 2,
            cairn_depth: 5,
            final_depth: 7,
        };
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(2), Some(PlotSiteKind::SurveyCamp));
        assert_eq!(thread.site_for_depth(5), None);
        thread.stage = STAGE_CHART_TAKEN;
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(2), None);
        assert_eq!(thread.site_for_depth(5), Some(PlotSiteKind::SurveyCairn));
        thread.stage = STAGE_CAIRN_RESOLVED;
        thread.branch = BRANCH_KIT;
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(5), None);
        assert_eq!(thread.site_for_depth(7), Some(PlotSiteKind::BlankSpot));
        thread.stage = STAGE_COMPLETE;
        assert!(thread.is_complete());
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(7), None);
        assert_eq!(thread.lead_text().unwrap().1, "Complete. New stairs are charted.");

        thread.branch = 0;
        assert!(!thread.is_valid());
    }

    #[test]
    fn plot_opponents_use_the_reserved_name_range() {
        let def = opponent_by_name("The Unmapped").unwrap();
        assert_eq!(def.name_id, UNMAPPED_NAME_ID);
        assert_eq!(opponent_by_name_id(UNMAPPED_NAME_ID).unwrap().name, "The Unmapped");
        assert!(opponent_by_name_id(1).is_none());
        assert!(UNMAPPED_NAME_ID > 14);
    }
}
