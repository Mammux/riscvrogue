//! Display and auto-pickup options.

use super::*;

pub(crate) const RUN_HISTORY_MAX: usize = 20;
pub(crate) const PERK_COUNT: usize = 5;
pub(crate) const PERK_HEIRLOOM: usize = 0;
pub(crate) const PERK_FIELD_KIT: usize = 1;
pub(crate) const PERK_WELL_READ: usize = 2;
pub(crate) const PERK_SECOND_WIND: usize = 3;
pub(crate) const PERK_PRODIGY: usize = 4;

pub(crate) struct PerkDef {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) max_rank: u8,
    pub(crate) cost: u32,
}

pub(crate) const PERKS: [PerkDef; PERK_COUNT] = [
    PerkDef {
        name: "Heirloom",
        description: "Start each run with 20 extra gold per rank.",
        max_rank: 3,
        cost: 25,
    },
    PerkDef {
        name: "Field Kit",
        description: "Start each run with an extra healing potion.",
        max_rank: 1,
        cost: 40,
    },
    PerkDef {
        name: "Well Read",
        description: "Start each run with an extra scroll of identify.",
        max_rank: 1,
        cost: 40,
    },
    PerkDef {
        name: "Second Wind",
        description: "Once per run, survive an otherwise lethal blow at 1 HP.",
        max_rank: 1,
        cost: 60,
    },
    PerkDef {
        name: "Prodigy",
        description: "Start each run with +1 talent point.",
        max_rank: 1,
        cost: 50,
    },
];

pub(crate) const CHALLENGE_COUNT: usize = 4;
pub(crate) const FEATURED_CHALLENGES: [(&str, u64); CHALLENGE_COUNT] = [
    ("Weekly Challenge #1", 0x0D01_5EED_0001),
    ("Weekly Challenge #2", 0x0D01_5EED_0002),
    ("Weekly Challenge #3", 0x0D01_5EED_0003),
    ("Weekly Challenge #4", 0x0D01_5EED_0004),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChallengeRecord {
    pub(crate) seed: u64,
    pub(crate) best_depth: u32,
    pub(crate) best_level: u32,
    pub(crate) best_turns: u32,
    pub(crate) completed: bool,
}

impl Default for ChallengeRecord {
    fn default() -> Self {
        Self {
            seed: 0,
            best_depth: 0,
            best_level: 0,
            best_turns: 0,
            completed: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunRecord {
    pub(crate) class: CharacterClass,
    pub(crate) path: Option<ClassPath>,
    pub(crate) level: u32,
    pub(crate) depth: u32,
    pub(crate) turns: u64,
    pub(crate) gold: u32,
    pub(crate) cause: u8,
    pub(crate) seed: u64,
}

impl Default for RunRecord {
    fn default() -> Self {
        Self {
            class: CharacterClass::Warrior,
            path: None,
            level: 1,
            depth: 1,
            turns: 0,
            gold: 0,
            cause: 0,
            seed: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunHistory {
    pub(crate) records: [RunRecord; RUN_HISTORY_MAX],
    pub(crate) count: usize,
}

impl Default for RunHistory {
    fn default() -> Self {
        Self {
            records: [RunRecord::default(); RUN_HISTORY_MAX],
            count: 0,
        }
    }
}

impl RunHistory {
    pub(crate) fn push(&mut self, record: RunRecord) {
        let count = self.count.min(RUN_HISTORY_MAX);
        let limit = (count + 1).min(RUN_HISTORY_MAX);
        for index in (1..limit).rev() {
            self.records[index] = self.records[index - 1];
        }
        self.records[0] = record;
        self.count = limit;
    }

    pub(crate) fn records(&self) -> &[RunRecord] {
        &self.records[..self.count.min(RUN_HISTORY_MAX)]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DisplayOptions {
    pub(crate) font: FontChoice,
    pub(crate) graphical_tiles: bool,
    pub(crate) color: bool,
    pub(crate) menu_open: bool,
    pub(crate) inventory_open: bool,
    pub(crate) keymap: Keymap,
    pub(crate) autopickup: AutoPickup,
    pub(crate) help_open: bool,
    pub(crate) debug_open: bool,
    pub(crate) history_open: bool,
    pub(crate) run_history: RunHistory,
    pub(crate) renown: u32,
    pub(crate) perk_ranks: [u8; PERK_COUNT],
    pub(crate) active_perks: u8,
    pub(crate) challenge_records: [ChallengeRecord; CHALLENGE_COUNT],
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            font: FontChoice::Large8x8,
            graphical_tiles: true,
            color: true,
            menu_open: false,
            inventory_open: false,
            keymap: Keymap::No,
            autopickup: AutoPickup::Off,
            help_open: false,
            debug_open: false,
            history_open: false,
            run_history: RunHistory::default(),
            renown: 0,
            perk_ranks: [0; PERK_COUNT],
            active_perks: 0,
            challenge_records: [ChallengeRecord::default(); CHALLENGE_COUNT],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FontChoice {
    Regular8x8,
    Bold8x8,
    Regular9x14,
    Large8x8,
    Large9x14,
}

impl FontChoice {
    pub(super) fn next(self) -> Self {
        match self {
            FontChoice::Regular8x8 => FontChoice::Bold8x8,
            FontChoice::Bold8x8 => FontChoice::Regular9x14,
            FontChoice::Regular9x14 => FontChoice::Large8x8,
            FontChoice::Large8x8 => FontChoice::Large9x14,
            FontChoice::Large9x14 => FontChoice::Regular8x8,
        }
    }

    pub(super) fn short_label(self) -> &'static str {
        match self {
            FontChoice::Regular8x8 => "8x8",
            FontChoice::Bold8x8 => "8x8 bold",
            FontChoice::Regular9x14 => "9x14",
            FontChoice::Large8x8 => "16x16",
            FontChoice::Large9x14 => "18x28",
        }
    }

    pub(super) fn kernel_index(self) -> u8 {
        match self {
            FontChoice::Regular8x8 => 0,
            FontChoice::Bold8x8 => 1,
            FontChoice::Regular9x14 => 2,
            FontChoice::Large8x8 => 3,
            FontChoice::Large9x14 => 4,
        }
    }
}

impl FontChoice {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Regular8x8),
            1 => Some(Self::Bold8x8),
            2 => Some(Self::Regular9x14),
            3 => Some(Self::Large8x8),
            4 => Some(Self::Large9x14),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Keymap {
    No,
    En,
}

impl Keymap {
    pub(super) fn next(self) -> Self {
        match self {
            Keymap::No => Keymap::En,
            Keymap::En => Keymap::No,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Keymap::No => "no",
            Keymap::En => "en",
        }
    }

    pub(super) fn kernel_index(self) -> u8 {
        match self {
            Keymap::No => 0,
            Keymap::En => 1,
        }
    }

    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::No),
            1 => Some(Self::En),
            _ => None,
        }
    }
}

pub(crate) const AUTOPICKUP_MAX: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AutoPickup {
    Off,
    All,
    Chars { chars: [u8; AUTOPICKUP_MAX], len: u8 },
}

impl AutoPickup {
    pub(crate) fn from_text(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return AutoPickup::Off;
        }
        if bytes.eq_ignore_ascii_case(b"all") {
            return AutoPickup::All;
        }
        let mut chars = [0u8; AUTOPICKUP_MAX];
        let mut len = 0usize;
        for &byte in bytes {
            if byte.is_ascii_graphic() && !chars[..len].contains(&byte) && len < AUTOPICKUP_MAX {
                chars[len] = byte;
                len += 1;
            }
        }
        if len == 0 {
            AutoPickup::Off
        } else {
            AutoPickup::Chars { chars, len: len as u8 }
        }
    }

    pub(crate) fn from_parts(mode: u8, bytes: &[u8]) -> Option<Self> {
        match mode {
            0 => Some(AutoPickup::Off),
            1 => Some(AutoPickup::All),
            2 => {
                if bytes.is_empty() || bytes.len() > AUTOPICKUP_MAX {
                    return None;
                }
                let mut chars = [0u8; AUTOPICKUP_MAX];
                chars[..bytes.len()].copy_from_slice(bytes);
                Some(AutoPickup::Chars { chars, len: bytes.len() as u8 })
            }
            _ => None,
        }
    }

    pub(crate) fn mode(self) -> u8 {
        match self {
            AutoPickup::Off => 0,
            AutoPickup::All => 1,
            AutoPickup::Chars { .. } => 2,
        }
    }

    pub(crate) fn chars(&self) -> &[u8] {
        match self {
            AutoPickup::Chars { chars, len } => &chars[..*len as usize],
            _ => &[],
        }
    }

    pub(super) fn matches(self, glyph: u8) -> bool {
        match self {
            AutoPickup::Off => false,
            AutoPickup::All => true,
            AutoPickup::Chars { chars, len } => chars[..len as usize].contains(&glyph),
        }
    }

    pub(super) fn display(self) -> alloc::string::String {
        match self {
            AutoPickup::Off => alloc::string::String::from("off"),
            AutoPickup::All => alloc::string::String::from("All"),
            AutoPickup::Chars { .. } => {
                alloc::string::String::from_utf8_lossy(self.chars()).into_owned()
            }
        }
    }
}
