use alloc::vec;
use alloc::vec::Vec;

use crate::input::{decode_escape, decode_key, GameKey};
use crate::io::Console;

pub enum TickResult {
    Continue,
    Quit,
}

pub trait GameState {
    fn tick<C: Console + ?Sized>(&mut self, ctx: &mut BTerm<'_, C>) -> TickResult;

    /// Optional next time (in milliseconds on the console clock) at which the
    /// state needs to run even without input. Returning `None` sleeps until
    /// input arrives.
    fn next_deadline(&self, _now_ms: u64) -> Option<u64> {
        None
    }
}

/// A terminal screen that the game draws on. Drawing only changes a copy in
/// memory; [`BTerm::present`] then sends the cells that differ from what the
/// console already shows.
pub struct BTerm<'a, C: Console + ?Sized> {
    console: &'a mut C,
    cells: Vec<Cell>,
    /// What the console shows, or `None` when it has to be painted afresh.
    shown: Option<Vec<Cell>>,
    row: usize,
    col: usize,
    color: u8,
    font: u8,
    /// Not yet sent to the console.
    new_font: Option<u8>,
}

const COLS: usize = 80;
/// Rows on a screen with 8x8 characters. The larger fonts have fewer.
const MAX_ROWS: usize = 50;
/// First kernel font index whose grid is 80x40 instead of 80x50.
const LARGE_FONT: u8 = 2;
const LARGE_FONT_ROWS: usize = 40;

/// Unchanged cells between two changes are sent again when there are at most
/// this many, because moving the cursor past them takes more bytes.
const MAX_GAP: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    byte: u8,
    /// SGR colour code, or 0 for the default. Always 0 for a space.
    color: u8,
}

const BLANK: Cell = Cell { byte: b' ', color: 0 };

impl<'a, C: Console + ?Sized> BTerm<'a, C> {
    pub fn new(console: &'a mut C) -> Self {
        Self {
            console,
            cells: vec![BLANK; COLS * MAX_ROWS],
            shown: None,
            row: 0,
            col: 0,
            color: 0,
            font: 0,
            new_font: None,
        }
    }

    fn rows(&self) -> usize {
        if self.font >= LARGE_FONT {
            LARGE_FONT_ROWS
        } else {
            MAX_ROWS
        }
    }

    pub fn cls(&mut self) {
        self.cells.fill(BLANK);
        self.row = 0;
        self.col = 0;
    }

    pub fn print(&mut self, text: &str) {
        for &byte in text.as_bytes() {
            self.put_char(byte);
        }
    }

    /// Lets `write!` print to the screen.
    pub fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) {
        match args.as_str() {
            Some(text) => self.print(text),
            None => self.print(&alloc::fmt::format(args)),
        }
    }

    pub fn put_char(&mut self, byte: u8) {
        if byte == b'\n' {
            self.newline();
        } else if byte >= b' ' {
            if self.col == COLS {
                self.newline();
            }
            let color = if byte == b' ' { 0 } else { self.color };
            self.cells[self.row * COLS + self.col] = Cell { byte, color };
            self.col += 1;
        }
    }

    fn newline(&mut self) {
        self.col = 0;
        self.row += 1;
        let rows = self.rows();
        if self.row == rows {
            self.row -= 1;
            self.cells.copy_within(COLS..rows * COLS, 0);
            self.cells[(rows - 1) * COLS..].fill(BLANK);
        }
    }

    /// Set the text colour: 0 for the default, 30-37 or 90-97.
    pub fn set_sgr(&mut self, code: u8) {
        self.color = code;
    }

    pub fn reset_style(&mut self) {
        self.set_sgr(0);
    }

    /// Move the cursor to a zero-based screen cell (for side-panel overlays).
    pub fn goto(&mut self, row: usize, col: usize) {
        self.row = row.min(self.rows() - 1);
        self.col = col.min(COLS - 1);
    }

    /// Select a font of the kernel's framebuffer console: 0 = 8x8, 1 = bold
    /// 8x8 (50 rows), or 2 = 9x14, 3 = 16x16, 4 = 18x28 (40 rows). This
    /// clears the screen when the font changes.
    pub fn set_font(&mut self, font: u8) {
        if self.font != font {
            self.font = font;
            self.cls();
        }
        self.new_font = Some(font);
    }

    /// Select the keyboard layout understood by the input driver:
    /// 0 = Norwegian, 1 = US English.
    pub fn set_keymap(&mut self, keymap_index: u8) {
        crate::cprint!(self.console, "\x1b[{}k", keymap_index);
    }

    /// Show what has been drawn since the last call.
    pub fn present(&mut self) {
        if let Some(font) = self.new_font.take() {
            // The console may clear its screen when the font changes.
            crate::cprint!(self.console, "\x1b[{}z", font);
            self.shown = None;
        }
        let mut shown = self.shown.take().unwrap_or_else(|| {
            self.console.write_str("\x1b[2J");
            vec![BLANK; self.cells.len()]
        });
        // The colour in use is not known after a restart of the console.
        let mut color = None;
        for row in 0..self.rows() {
            let range = row * COLS..(row + 1) * COLS;
            let (new, old) = (&self.cells[range.clone()], &mut shown[range]);
            let mut cursor = None;
            for col in 0..COLS {
                if new[col] == old[col] {
                    continue;
                }
                let start = match cursor {
                    Some(cursor) if col - cursor <= MAX_GAP => cursor,
                    _ => {
                        crate::cprint!(self.console, "\x1b[{};{}H", row + 1, col + 1);
                        col
                    }
                };
                for cell in &new[start..=col] {
                    if cell.byte != b' ' && color != Some(cell.color) {
                        crate::cprint!(self.console, "\x1b[{}m", cell.color);
                        color = Some(cell.color);
                    }
                    self.console.write_byte(cell.byte);
                }
                cursor = Some(col + 1);
            }
            old.copy_from_slice(new);
        }
        // Leave a visible cursor where the text ends.
        let col = self.col.min(COLS - 1);
        crate::cprint!(self.console, "\x1b[0m\x1b[{};{}H", self.row + 1, col + 1);
        self.shown = Some(shown);
    }

    pub fn console_mut(&mut self) -> &mut C {
        self.console
    }

    /// Read one ANSI arrow-key sequence after its leading Escape byte.
    ///
    /// Serial terminals deliver Escape and the rest of a cursor-key sequence
    /// as separate bytes. Wait briefly for the remaining bytes, then fall back
    /// to a plain Escape if nothing follows.
    fn read_escape(&mut self) -> GameKey {
        const ESCAPE_TIMEOUT_MS: u64 = 20;
        const ESCAPE_MAX_SPINS: u32 = 50_000;

        let start = self.console.now_ms();
        let mut sequence = [0u8; 8];
        sequence[0] = 0x1b;
        let mut len = 1usize;
        let mut spins = 0u32;

        loop {
            if let Some(byte) = self.console.poll_byte() {
                if len >= sequence.len() {
                    return GameKey::Unknown;
                }
                sequence[len] = byte;
                len += 1;

                if len == 2 {
                    if byte != b'[' && byte != b'O' {
                        return GameKey::Char(0x1b);
                    }
                } else if sequence[1] == b'O' {
                    if len == 3 {
                        return decode_escape(&sequence[..len]).unwrap_or(GameKey::Unknown);
                    }
                } else if (0x40..=0x7e).contains(&byte) {
                    return decode_escape(&sequence[..len]).unwrap_or(GameKey::Unknown);
                } else if !(0x20..=0x3f).contains(&byte) {
                    return GameKey::Unknown;
                }
            } else {
                spins += 1;
                let elapsed = self.console.now_ms().wrapping_sub(start);
                if elapsed >= ESCAPE_TIMEOUT_MS || spins >= ESCAPE_MAX_SPINS {
                    return if len == 1 {
                        GameKey::Char(0x1b)
                    } else {
                        GameKey::Unknown
                    };
                }
                core::hint::spin_loop();
            }
        }
    }

    /// Return one pending key, or `None` if no input is available.
    pub fn poll_key(&mut self) -> Option<GameKey> {
        let byte = self.console.poll_byte()?;
        if byte == CTRL_L {
            self.shown = None;
            return None;
        }
        if byte == 0x1b {
            return Some(self.read_escape());
        }
        Some(decode_key(byte))
    }

    /// Monotonic milliseconds supplied by the platform.
    pub fn now_ms(&mut self) -> u64 {
        self.console.now_ms()
    }

    /// The screen as text, with an SGR code wherever the colour changes
    /// within a row.
    #[cfg(test)]
    pub(crate) fn screen_text(&self) -> alloc::string::String {
        let mut text = alloc::string::String::new();
        for row in self.cells.chunks(COLS) {
            let mut color = 0;
            for cell in row {
                if cell.byte != b' ' && cell.color != color {
                    color = cell.color;
                    text.push_str(&alloc::format!("\x1b[{color}m"));
                }
                text.push(cell.byte as char);
            }
            text.push('\n');
        }
        text
    }
}

/// Paints the whole screen again, for a serial terminal that was connected
/// late or shows something else.
const CTRL_L: u8 = 0x0c;

/// Maximum interval between polls for platforms without input interrupts.
const INPUT_POLL_MS: u64 = 10;

pub fn main_loop<C: Console + ?Sized, S: GameState>(console: &mut C, state: &mut S) {
    let mut ctx = BTerm::new(console);
    loop {
        let result = state.tick(&mut ctx);
        ctx.present();
        if matches!(result, TickResult::Quit) {
            return;
        }

        loop {
            if ctx.console.has_input() {
                break;
            }
            let now = ctx.console.now_ms();
            let deadline = state.next_deadline(now);
            if deadline.is_some_and(|deadline| deadline <= now) {
                break;
            }
            let poll = ctx.console.needs_polling().then(|| now.saturating_add(INPUT_POLL_MS));
            let wait = match (deadline, poll) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            ctx.console.wait_until(wait);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log(Vec<u8>, Vec<u8>);

    impl Console for Log {
        fn write_byte(&mut self, byte: u8) {
            self.0.push(byte);
        }
        fn poll_byte(&mut self) -> Option<u8> {
            self.1.pop()
        }
    }

    /// Present the screen and return what that sent, without the final reset.
    fn sent(ctx: &mut BTerm<'_, Log>) -> alloc::string::String {
        ctx.console.0.clear();
        ctx.present();
        let text = core::str::from_utf8(&ctx.console.0).unwrap();
        text[..text.rfind("\x1b[0m").unwrap()].into()
    }

    #[test]
    fn only_changed_cells_are_sent() {
        let mut log = Log::default();
        let mut ctx = BTerm::new(&mut log);
        write!(ctx, "HP {}", 10);
        assert_eq!(sent(&mut ctx), "\x1b[2J\x1b[1;1H\x1b[0mHP 10");
        assert_eq!(sent(&mut ctx), "");

        ctx.cls();
        ctx.print("HP 19");
        ctx.goto(2, 4);
        ctx.set_sgr(91);
        ctx.print("rat");
        assert_eq!(sent(&mut ctx), "\x1b[1;5H\x1b[0m9\x1b[3;5H\x1b[91mrat");

        ctx.cls();
        assert_eq!(sent(&mut ctx), "\x1b[1;1H     \x1b[3;5H   ");
    }

    #[test]
    fn ctrl_l_and_a_new_font_paint_everything() {
        let mut log = Log::default();
        let mut ctx = BTerm::new(&mut log);
        ctx.print("map");
        ctx.present();
        ctx.console.1.push(CTRL_L);
        assert!(ctx.poll_key().is_none());
        assert_eq!(sent(&mut ctx), "\x1b[2J\x1b[1;1H\x1b[0mmap");
        ctx.set_font(LARGE_FONT);
        ctx.print("map");
        assert_eq!(sent(&mut ctx), "\x1b[2z\x1b[2J\x1b[1;1H\x1b[0mmap");
    }

    #[test]
    fn large_font_modes_match_the_kernel_row_count() {
        let mut log = Log::default();
        let mut ctx = BTerm::new(&mut log);
        assert_eq!(ctx.rows(), MAX_ROWS);
        ctx.set_font(1);
        assert_eq!(ctx.rows(), MAX_ROWS);
        for font in [2, 3, 4] {
            ctx.set_font(font);
            assert_eq!(ctx.rows(), LARGE_FONT_ROWS, "font {font}");
            ctx.goto(49, 0);
            assert_eq!(ctx.row, LARGE_FONT_ROWS - 1);
        }
        ctx.set_font(0);
        assert_eq!(ctx.rows(), MAX_ROWS);
    }

    #[test]
    fn long_lines_wrap_and_a_full_screen_scrolls() {
        let mut log = Log::default();
        let mut ctx = BTerm::new(&mut log);
        for _ in 0..COLS {
            ctx.print("-");
        }
        ctx.print("wrapped");
        for _ in 0..MAX_ROWS - 1 {
            ctx.print("\n");
        }
        ctx.print("last");
        let text = ctx.screen_text();
        assert!(text.starts_with("wrapped "));
        assert!(text.lines().last().unwrap().starts_with("last"));
    }
}
