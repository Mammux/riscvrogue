//! Optional multi-floor stories ("threads").
//!
//! Threads are deliberately small and self-contained: a pure depth schedule
//! derived from the run seed, a compact persistent state, and transient sites
//! and opponents reconstructed with the current floor. A thread never owns a
//! stair, a required item, or a unique-item slot.

use alloc::vec::Vec;

use rand_core::RngCore;

use crate::dungeon::MonsterKind;
use crate::rng::GameRng;

pub(crate) const LAST_SURVEY_ID: u8 = 1;
pub(crate) const UNPAID_TOLL_ID: u8 = 2;
pub(crate) const EMPTY_SEAT_ID: u8 = 3;
/// Each run carries two of the three threads.
pub(crate) const MAX_THREADS: usize = 2;

/// A site has been found and the thread is active.
pub(crate) const STAGE_STARTED: u8 = 1;
/// The middle choice has been resolved (or, for The Empty Seat, an extra
/// proof of invitation has been earned).
pub(crate) const STAGE_MIDDLE: u8 = 2;
/// The final opponent is dead and the boon is active.
pub(crate) const STAGE_COMPLETE: u8 = 3;

pub(crate) const SURVEY_BRANCH_KIT: u8 = 1;
pub(crate) const SURVEY_BRANCH_BEARINGS: u8 = 2;
pub(crate) const TOLL_BRANCH_PAID: u8 = 1;
pub(crate) const TOLL_BRANCH_REFUSED: u8 = 2;
pub(crate) const TOLL_PRICE: u32 = 60;

pub(crate) const SEAT_PROOF_LARDER: u8 = 1;
pub(crate) const SEAT_PROOF_CELLAR: u8 = 2;
pub(crate) const SEAT_BOON_SPENT: u8 = 4;

/// `Monster::name_id` values at or above this are plot opponents rather than
/// entries in `NAMED_MONSTERS` (whose bitmask is nearly exhausted).
pub(crate) const PLOT_NAME_ID_BASE: u8 = 0x80;
pub(crate) const UNMAPPED_NAME_ID: u8 = PLOT_NAME_ID_BASE;
pub(crate) const TALLYMAN_NAME_ID: u8 = PLOT_NAME_ID_BASE + 1;
pub(crate) const COOK_NAME_ID: u8 = PLOT_NAME_ID_BASE + 2;
pub(crate) const STEWARD_NAME_ID: u8 = PLOT_NAME_ID_BASE + 3;
pub(crate) const HOST_NAME_ID: u8 = PLOT_NAME_ID_BASE + 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ThreadSlot {
    pub(crate) id: u8,
    pub(crate) stage: u8,
    pub(crate) branch: u8,
    pub(crate) flags: u8,
    /// Site depths in narrative order. Three-site threads leave slot 3 zero.
    pub(crate) sites: [u8; 4],
}

impl ThreadSlot {
    pub(crate) fn is_complete(&self) -> bool {
        matches!(
            self.id,
            LAST_SURVEY_ID | UNPAID_TOLL_ID | EMPTY_SEAT_ID
        ) && self.stage == STAGE_COMPLETE
    }

    fn site_count(&self) -> usize {
        match self.id {
            LAST_SURVEY_ID | UNPAID_TOLL_ID => 3,
            EMPTY_SEAT_ID => 4,
            _ => 0,
        }
    }

    pub(crate) fn is_valid(&self) -> bool {
        let count = self.site_count();
        if count == 0 || self.stage > STAGE_COMPLETE {
            return false;
        }
        for index in 0..4 {
            if index < count {
                if self.sites[index] == 0 || self.sites[index] > 10 {
                    return false;
                }
                if index > 0 && self.sites[index] <= self.sites[index - 1] {
                    return false;
                }
            } else if self.sites[index] != 0 {
                return false;
            }
        }
        match self.id {
            LAST_SURVEY_ID => {
                self.flags == 0
                    && match self.stage {
                        0 | STAGE_STARTED => self.branch == 0,
                        STAGE_MIDDLE | STAGE_COMPLETE => matches!(
                            self.branch,
                            SURVEY_BRANCH_KIT | SURVEY_BRANCH_BEARINGS
                        ),
                        _ => false,
                    }
            }
            UNPAID_TOLL_ID => {
                self.flags == 0
                    && match self.stage {
                        0 | STAGE_STARTED => self.branch == 0,
                        STAGE_MIDDLE | STAGE_COMPLETE => matches!(
                            self.branch,
                            TOLL_BRANCH_PAID | TOLL_BRANCH_REFUSED
                        ),
                        _ => false,
                    }
            }
            EMPTY_SEAT_ID => {
                let proofs = self.flags & (SEAT_PROOF_LARDER | SEAT_PROOF_CELLAR);
                match self.stage {
                    0 | STAGE_STARTED => self.branch == 0 && self.flags == 0,
                    STAGE_MIDDLE => {
                        self.branch == 0
                            && proofs != 0
                            && self.flags & !(SEAT_PROOF_LARDER | SEAT_PROOF_CELLAR) == 0
                    }
                    STAGE_COMPLETE => {
                        self.branch == 0
                            && proofs != 0
                            && self.flags
                                & !(SEAT_PROOF_LARDER | SEAT_PROOF_CELLAR | SEAT_BOON_SPENT)
                                == 0
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    pub(crate) fn seat_proofs(&self) -> u8 {
        if self.id != EMPTY_SEAT_ID || self.stage == 0 {
            return 0;
        }
        1 + u8::from(self.flags & SEAT_PROOF_LARDER != 0)
            + u8::from(self.flags & SEAT_PROOF_CELLAR != 0)
    }

    /// The thread site due on this floor, if any. A missed site never
    /// reappears on a later floor: descending is the only clock.
    pub(crate) fn site_for_depth(&self, depth: u32) -> Option<PlotSiteKind> {
        if depth == 0 || depth > 10 {
            return None;
        }
        let depth = depth as u8;
        let sites = self.sites;
        match self.id {
            LAST_SURVEY_ID => match self.stage {
                0 if depth == sites[0] => Some(PlotSiteKind::SurveyCamp),
                STAGE_STARTED if depth == sites[1] => Some(PlotSiteKind::SurveyCairn),
                STAGE_MIDDLE if depth == sites[2] => Some(PlotSiteKind::BlankSpot),
                _ => None,
            },
            UNPAID_TOLL_ID => match self.stage {
                0 if depth == sites[0] => Some(PlotSiteKind::WreckedWagon),
                STAGE_STARTED if depth == sites[1] => Some(PlotSiteKind::TollHouse),
                STAGE_MIDDLE if depth == sites[2] => Some(PlotSiteKind::CountingHouse),
                _ => None,
            },
            EMPTY_SEAT_ID => {
                if self.stage == 0 && depth == sites[0] {
                    return Some(PlotSiteKind::LaidTable);
                }
                if !matches!(self.stage, STAGE_STARTED | STAGE_MIDDLE) {
                    return None;
                }
                if depth == sites[1] && self.flags & SEAT_PROOF_LARDER == 0 {
                    Some(PlotSiteKind::Larder)
                } else if depth == sites[2] && self.flags & SEAT_PROOF_CELLAR == 0 {
                    Some(PlotSiteKind::Cellar)
                } else if self.stage == STAGE_MIDDLE && depth == sites[3] {
                    Some(PlotSiteKind::HeadOfTable)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Short lead text for the Help overlay. Undiscovered threads have none.
    pub(crate) fn lead_text(&self) -> Option<(&'static str, &'static str)> {
        match (self.id, self.stage) {
            (LAST_SURVEY_ID, 0) => None,
            (LAST_SURVEY_ID, STAGE_STARTED) => Some((
                "The Last Survey",
                "Find the surveyor's missing cairn.",
            )),
            (LAST_SURVEY_ID, STAGE_MIDDLE) => {
                Some(("The Last Survey", "Find the blank spot below."))
            }
            (LAST_SURVEY_ID, STAGE_COMPLETE) => Some((
                "The Last Survey",
                "Complete. New stairs are charted.",
            )),
            (UNPAID_TOLL_ID, 0) => None,
            (UNPAID_TOLL_ID, STAGE_STARTED) => Some((
                "The Unpaid Toll",
                "Find Nib's toll house below.",
            )),
            (UNPAID_TOLL_ID, STAGE_MIDDLE) if self.branch == TOLL_BRANCH_PAID => Some((
                "The Unpaid Toll",
                "Paid. Find Nib's counting house.",
            )),
            (UNPAID_TOLL_ID, STAGE_MIDDLE) => Some((
                "The Unpaid Toll",
                "Unpaid. Find Nib's counting house.",
            )),
            (UNPAID_TOLL_ID, STAGE_COMPLETE) => Some((
                "The Unpaid Toll",
                "Complete. Gold finds are worth more.",
            )),
            (EMPTY_SEAT_ID, 0) => None,
            (EMPTY_SEAT_ID, STAGE_STARTED) => Some((
                "The Empty Seat",
                "Earn one more proof of invitation.",
            )),
            (EMPTY_SEAT_ID, STAGE_MIDDLE) => {
                if self.seat_proofs() >= 3 {
                    Some(("The Empty Seat", "Three proofs. Find the Host below."))
                } else {
                    Some(("The Empty Seat", "Two proofs. Find the Host below."))
                }
            }
            (EMPTY_SEAT_ID, STAGE_COMPLETE) => {
                Some(("The Empty Seat", "Complete. Death will wait once."))
            }
            _ => None,
        }
    }
}

/// Select this run's two threads and schedule their sites. Depths are stored
/// in the slots so loading never needs to redo this decision.
pub(crate) fn initial_threads<F>(seed: u64, mut is_normal: F) -> Vec<ThreadSlot>
where
    F: FnMut(u32) -> bool,
{
    let mut select_rng = GameRng::new(seed ^ 0x7468_7265_6164_7302);
    let mut ids = [LAST_SURVEY_ID, UNPAID_TOLL_ID, EMPTY_SEAT_ID];
    for index in (1..ids.len()).rev() {
        let swap = (select_rng.next_u32() as usize) % (index + 1);
        ids.swap(index, swap);
    }
    let mut chosen = [ids[0], ids[1]];
    chosen.sort_unstable();
    chosen
        .into_iter()
        .filter_map(|id| build_thread(seed, id, &mut is_normal))
        .collect()
}

fn build_thread<F>(seed: u64, id: u8, is_normal: &mut F) -> Option<ThreadSlot>
where
    F: FnMut(u32) -> bool,
{
    let mut rng = GameRng::new(
        seed ^ 0x7363_6865_6475_6c65 ^ (id as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
    );
    let sites = match id {
        LAST_SURVEY_ID => {
            let prefs = [
                1 + rng.next_u32() % 3,
                4 + rng.next_u32() % 3,
                6 + rng.next_u32() % 3,
            ];
            schedule_depths(is_normal, &prefs[..3])
        }
        UNPAID_TOLL_ID => {
            let prefs = [
                2 + rng.next_u32() % 3,
                4 + rng.next_u32() % 3,
                7 + rng.next_u32() % 3,
            ];
            schedule_depths(is_normal, &prefs[..3])
        }
        EMPTY_SEAT_ID => {
            let prefs = [
                4 + rng.next_u32() % 2,
                5 + rng.next_u32() % 2,
                6 + rng.next_u32() % 2,
                8 + rng.next_u32() % 3,
            ];
            schedule_depths(is_normal, &prefs[..4])
        }
        _ => return None,
    };
    Some(ThreadSlot {
        id,
        stage: 0,
        branch: 0,
        flags: 0,
        sites,
    })
}

/// Choose one normal depth per preference while keeping every site ordered
/// and leaving enough floors for the remaining sites. The fallback below the
/// preference handles an unlucky run of cave floors.
fn schedule_depths<F>(is_normal: &mut F, prefs: &[u32]) -> [u8; 4]
where
    F: FnMut(u32) -> bool,
{
    let count = prefs.len().min(4);
    let normal: Vec<u32> = (1..=10).filter(|&depth| is_normal(depth)).collect();
    if normal.len() >= count {
        let mut sites = [0u8; 4];
        let mut next = 0usize;
        for index in 0..count {
            // Leave one normal floor for every remaining site.
            let last = normal.len() - (count - index);
            let mut best = next;
            let mut best_distance = u32::MAX;
            for candidate in next..=last {
                let distance = normal[candidate].abs_diff(prefs[index]);
                if distance < best_distance {
                    best_distance = distance;
                    best = candidate;
                }
            }
            sites[index] = normal[best] as u8;
            next = best + 1;
        }
        return sites;
    }

    // Ultra-rare fallback: fewer normal floors exist than this thread needs.
    // Preserve ordering and remaining space rather than dropping a chapter.
    let mut sites = [0u8; 4];
    for index in 0..count {
        let min_depth = if index == 0 {
            1
        } else {
            sites[index - 1] as u32 + 1
        };
        let max_depth = 10 - (count - 1 - index) as u32;
        let preferred = prefs[index].clamp(min_depth, max_depth);
        let mut chosen = None;
        for depth in preferred..=max_depth {
            if is_normal(depth) {
                chosen = Some(depth);
                break;
            }
        }
        if chosen.is_none() {
            for depth in min_depth..preferred {
                if is_normal(depth) {
                    chosen = Some(depth);
                    break;
                }
            }
        }
        sites[index] = chosen.unwrap_or(preferred) as u8;
    }
    sites
}

pub(crate) fn gold_with_toll_bonus(base: u32) -> u32 {
    base.saturating_mul(6).saturating_add(4) / 5
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(crate) enum PlotSiteKind {
    SurveyCamp = 1,
    SurveyCairn = 2,
    BlankSpot = 3,
    WreckedWagon = 4,
    TollHouse = 5,
    CountingHouse = 6,
    LaidTable = 7,
    Larder = 8,
    Cellar = 9,
    HeadOfTable = 10,
}

impl PlotSiteKind {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::SurveyCamp),
            2 => Some(Self::SurveyCairn),
            3 => Some(Self::BlankSpot),
            4 => Some(Self::WreckedWagon),
            5 => Some(Self::TollHouse),
            6 => Some(Self::CountingHouse),
            7 => Some(Self::LaidTable),
            8 => Some(Self::Larder),
            9 => Some(Self::Cellar),
            10 => Some(Self::HeadOfTable),
            _ => None,
        }
    }

    pub(crate) fn glyph(self) -> u8 {
        match self {
            Self::SurveyCamp => b'^',
            Self::SurveyCairn => b'&',
            Self::BlankSpot => b'?',
            Self::WreckedWagon => b'x',
            Self::TollHouse | Self::CountingHouse => b'$',
            Self::LaidTable | Self::HeadOfTable => b'=',
            Self::Larder => b'!',
            Self::Cellar => b'"',
        }
    }

    pub(crate) fn is_interactive(self) -> bool {
        !matches!(
            self,
            Self::BlankSpot
                | Self::CountingHouse
                | Self::Larder
                | Self::HeadOfTable
        )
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
            Self::WreckedWagon => {
                "A wrecked toll wagon lies on its side, its waybill still nailed to a split crate."
            }
            Self::TollHouse => {
                "A roadside toll booth, absurdly far underground. A strongbox sits behind its barred window."
            }
            Self::CountingHouse => {
                "A counting house of iron strongboxes. Chained to the largest is a ledger full of names."
            }
            Self::LaidTable => {
                "A long table set for one more guest. A place card bears your name."
            }
            Self::Larder => {
                "A larder of hanging stores. A heavy key ring hangs just beyond the Cook's reach."
            }
            Self::Cellar => {
                "A cellar table holds a full glass and an uncorked bottle. The Steward sits waiting."
            }
            Self::HeadOfTable => {
                "The head of a long table, laid for a guest who never left."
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

const PLOT_OPPONENTS: [PlotOpponentDef; 5] = [
    PlotOpponentDef {
        name_id: UNMAPPED_NAME_ID,
        name: "The Unmapped",
        kind: MonsterKind::Rakshasa,
        hp_bonus: 22,
        attack_bonus: 2,
        description: "The Unmapped is a shape-changing scavenger that has been eating the surveyor's landmarks one by one.",
    },
    PlotOpponentDef {
        name_id: TALLYMAN_NAME_ID,
        name: "Nib the Tallyman",
        kind: MonsterKind::Bugbear,
        hp_bonus: 38,
        attack_bonus: 3,
        description: "Nib is a bugbear accountant with a strongbox chained to his back and a receipt for everything.",
    },
    PlotOpponentDef {
        name_id: COOK_NAME_ID,
        name: "The Cook",
        kind: MonsterKind::Ogre,
        hp_bonus: 18,
        attack_bonus: 1,
        description: "The Cook is an ogre who guards the larder key and has never forgiven a guest who left hungry.",
    },
    PlotOpponentDef {
        name_id: STEWARD_NAME_ID,
        name: "The Steward",
        kind: MonsterKind::Wraith,
        hp_bonus: 10,
        attack_bonus: 1,
        description: "The Steward is a wraith who has been waiting at the cellar table for someone to take the bottle.",
    },
    PlotOpponentDef {
        name_id: HOST_NAME_ID,
        name: "The Host",
        kind: MonsterKind::Jiangshi,
        hp_bonus: 32,
        attack_bonus: 3,
        description: "The Host has been dead for centuries and still will not let the dinner end.",
    },
];

pub(crate) fn opponent_by_name_id(name_id: u8) -> Option<&'static PlotOpponentDef> {
    PLOT_OPPONENTS.iter().find(|def| def.name_id == name_id)
}

pub(crate) fn opponent_by_name(name: &str) -> Option<&'static PlotOpponentDef> {
    PLOT_OPPONENTS.iter().find(|def| def.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread_named(threads: &[ThreadSlot], id: u8) -> Option<ThreadSlot> {
        threads.iter().copied().find(|thread| thread.id == id)
    }

    #[test]
    fn every_run_selects_two_distinct_valid_threads() {
        let mut seen_combinations = 0u8;
        for seed in 0..300u64 {
            let threads = initial_threads(seed, |_| true);
            assert_eq!(threads.len(), MAX_THREADS);
            assert_ne!(threads[0].id, threads[1].id);
            let mut mask = 0u8;
            for thread in &threads {
                assert!(thread.is_valid(), "seed {seed}: {thread:?}");
                assert_eq!(thread.stage, 0);
                mask |= 1 << (thread.id - 1);
            }
            seen_combinations |= 1 << (mask / 2);
        }
        assert_eq!(seen_combinations.count_ones(), 3);
    }

    #[test]
    fn preferred_windows_hold_when_every_floor_is_normal() {
        for seed in 0..200u64 {
            let threads = initial_threads(seed, |_| true);
            if let Some(thread) = thread_named(&threads, LAST_SURVEY_ID) {
                assert!((1..=3).contains(&thread.sites[0]));
                assert!((4..=6).contains(&thread.sites[1]));
                assert!((6..=8).contains(&thread.sites[2]));
            }
            if let Some(thread) = thread_named(&threads, UNPAID_TOLL_ID) {
                assert!((2..=4).contains(&thread.sites[0]));
                assert!((4..=6).contains(&thread.sites[1]));
                assert!((7..=9).contains(&thread.sites[2]));
            }
            if let Some(thread) = thread_named(&threads, EMPTY_SEAT_ID) {
                assert!((4..=5).contains(&thread.sites[0]));
                assert!((5..=6).contains(&thread.sites[1]));
                assert!((6..=7).contains(&thread.sites[2]));
                assert!((8..=10).contains(&thread.sites[3]));
            }
        }
    }

    #[test]
    fn schedules_keep_their_order_when_only_late_floors_are_normal() {
        for seed in 0..100u64 {
            let threads = initial_threads(seed, |depth| depth == 1 || depth >= 9);
            for thread in &threads {
                assert!(thread.is_valid());
                assert_eq!(thread.stage, 0);
                assert!(thread.is_valid(), "seed {seed}: {thread:?}");
            }
        }
    }

    #[test]
    fn last_survey_stage_transitions_gate_sites_and_validate() {
        let mut thread = ThreadSlot {
            id: LAST_SURVEY_ID,
            stage: 0,
            branch: 0,
            flags: 0,
            sites: [2, 5, 7, 0],
        };
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(2), Some(PlotSiteKind::SurveyCamp));
        assert_eq!(thread.site_for_depth(5), None);
        thread.stage = STAGE_STARTED;
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(2), None);
        assert_eq!(thread.site_for_depth(5), Some(PlotSiteKind::SurveyCairn));
        thread.stage = STAGE_MIDDLE;
        thread.branch = SURVEY_BRANCH_KIT;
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
    fn unpaid_toll_branches_gate_the_final_site() {
        let mut thread = ThreadSlot {
            id: UNPAID_TOLL_ID,
            stage: 0,
            branch: 0,
            flags: 0,
            sites: [3, 5, 8, 0],
        };
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(3), Some(PlotSiteKind::WreckedWagon));
        thread.stage = STAGE_STARTED;
        assert_eq!(thread.site_for_depth(5), Some(PlotSiteKind::TollHouse));
        thread.stage = STAGE_MIDDLE;
        assert!(!thread.is_valid());
        thread.branch = TOLL_BRANCH_PAID;
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(8), Some(PlotSiteKind::CountingHouse));
        thread.branch = TOLL_BRANCH_REFUSED;
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(8), Some(PlotSiteKind::CountingHouse));
        thread.stage = STAGE_COMPLETE;
        assert!(thread.is_complete());
        assert_eq!(thread.site_for_depth(8), None);
    }

    #[test]
    fn empty_seat_needs_one_extra_proof_and_counts_both() {
        let mut thread = ThreadSlot {
            id: EMPTY_SEAT_ID,
            stage: 0,
            branch: 0,
            flags: 0,
            sites: [4, 5, 6, 9],
        };
        assert!(thread.is_valid());
        assert_eq!(thread.site_for_depth(4), Some(PlotSiteKind::LaidTable));
        thread.stage = STAGE_STARTED;
        assert_eq!(thread.site_for_depth(5), Some(PlotSiteKind::Larder));
        assert_eq!(thread.site_for_depth(6), Some(PlotSiteKind::Cellar));
        assert_eq!(thread.site_for_depth(9), None);
        assert_eq!(thread.seat_proofs(), 1);

        thread.flags = SEAT_PROOF_LARDER;
        thread.stage = STAGE_MIDDLE;
        assert!(thread.is_valid());
        assert_eq!(thread.seat_proofs(), 2);
        assert_eq!(thread.site_for_depth(5), None);
        assert_eq!(thread.site_for_depth(6), Some(PlotSiteKind::Cellar));
        assert_eq!(thread.site_for_depth(9), Some(PlotSiteKind::HeadOfTable));

        thread.flags |= SEAT_PROOF_CELLAR;
        assert!(thread.is_valid());
        assert_eq!(thread.seat_proofs(), 3);
        thread.stage = STAGE_COMPLETE;
        thread.flags |= SEAT_BOON_SPENT;
        assert!(thread.is_valid());
        assert!(thread.is_complete());
        assert_eq!(thread.site_for_depth(9), None);

        thread.flags = SEAT_BOON_SPENT;
        assert!(!thread.is_valid());
    }

    #[test]
    fn plot_opponents_use_the_reserved_name_range() {
        let def = opponent_by_name("The Unmapped").unwrap();
        assert_eq!(def.name_id, UNMAPPED_NAME_ID);
        assert_eq!(opponent_by_name_id(UNMAPPED_NAME_ID).unwrap().name, "The Unmapped");
        assert_eq!(opponent_by_name("Nib the Tallyman").unwrap().name_id, TALLYMAN_NAME_ID);
        assert_eq!(opponent_by_name("The Cook").unwrap().name_id, COOK_NAME_ID);
        assert_eq!(opponent_by_name("The Steward").unwrap().name_id, STEWARD_NAME_ID);
        assert_eq!(opponent_by_name("The Host").unwrap().name_id, HOST_NAME_ID);
        assert!(opponent_by_name_id(1).is_none());
        assert!(UNMAPPED_NAME_ID > 14);
    }

    #[test]
    fn toll_gold_bonus_rounds_up() {
        assert_eq!(gold_with_toll_bonus(1), 2);
        assert_eq!(gold_with_toll_bonus(5), 6);
        assert_eq!(gold_with_toll_bonus(12), 15);
        assert_eq!(gold_with_toll_bonus(17), 21);
    }
}
