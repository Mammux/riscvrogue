//! Display and auto-pickup options.

use super::*;

pub(crate) const RUN_HISTORY_MAX: usize = 20;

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
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            font: FontChoice::Regular8x8,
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
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FontChoice {
    Regular8x8,
    Bold8x8,
    Regular9x14,
}

impl FontChoice {
    pub(super) fn next(self) -> Self {
        match self {
            FontChoice::Regular8x8 => FontChoice::Bold8x8,
            FontChoice::Bold8x8 => FontChoice::Regular9x14,
            FontChoice::Regular9x14 => FontChoice::Regular8x8,
        }
    }

    pub(super) fn short_label(self) -> &'static str {
        match self {
            FontChoice::Regular8x8 => "8x8",
            FontChoice::Bold8x8 => "8x8 bold",
            FontChoice::Regular9x14 => "9x14",
        }
    }

    pub(super) fn kernel_index(self) -> u8 {
        match self {
            FontChoice::Regular8x8 => 0,
            FontChoice::Bold8x8 => 1,
            FontChoice::Regular9x14 => 2,
        }
    }
}

impl FontChoice {
    pub(crate) fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Regular8x8),
            1 => Some(Self::Bold8x8),
            2 => Some(Self::Regular9x14),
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
