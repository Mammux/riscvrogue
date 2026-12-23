use crate::input::{decode_key, GameKey};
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

pub struct BTerm<'a, C: Console + ?Sized> {
    console: &'a mut C,
}

impl<'a, C: Console + ?Sized> BTerm<'a, C> {
    pub fn new(console: &'a mut C) -> Self {
        Self { console }
    }

    pub fn cls(&mut self) {
        self.console.write_str("\x1b[2J\x1b[H");
    }

    pub fn print(&mut self, text: &str) {
        self.console.write_str(text);
    }

    pub fn put_char(&mut self, byte: u8) {
        self.console.write_byte(byte);
    }

    pub fn set_sgr(&mut self, code: u8) {
        crate::cprint!(self.console, "\x1b[{}m", code);
    }

    pub fn reset_style(&mut self) {
        self.set_sgr(0);
    }

    /// Move the cursor to a zero-based screen cell (for side-panel overlays).
    pub fn goto(&mut self, row: usize, col: usize) {
        crate::cprint!(self.console, "\x1b[{};{}H", row + 1, col + 1);
    }

    /// Send a private font-select escape understood by the kernel's
    /// framebuffer console parser.
    pub fn set_font(&mut self, font_index: u8) {
        crate::cprint!(self.console, "\x1b[{}z", font_index);
    }

    /// Select the keyboard layout understood by the input driver:
    /// 0 = Norwegian, 1 = US English.
    pub fn set_keymap(&mut self, keymap_index: u8) {
        crate::cprint!(self.console, "\x1b[{}k", keymap_index);
    }

    pub fn console_mut(&mut self) -> &mut C {
        self.console
    }

    /// Return one pending key, or `None` if no input is available.
    pub fn poll_key(&mut self) -> Option<GameKey> {
        self.console.poll_byte().map(decode_key)
    }

    /// Monotonic milliseconds supplied by the platform.
    pub fn now_ms(&mut self) -> u64 {
        self.console.now_ms()
    }
}

/// Maximum interval between polls for platforms without input interrupts.
const INPUT_POLL_MS: u64 = 10;

pub fn main_loop<C: Console + ?Sized, S: GameState>(console: &mut C, state: &mut S) {
    let mut first = true;

    loop {
        let now = console.now_ms();
        let deadline = state.next_deadline(now);
        let input_ready = console.has_input();
        let deadline_due = deadline.is_some_and(|d| d <= now);

        if !first && !input_ready && !deadline_due {
            let poll = if console.needs_polling() {
                Some(now.saturating_add(INPUT_POLL_MS))
            } else {
                None
            };
            let wait = match (deadline, poll) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            console.wait_until(wait);
            continue;
        }

        first = false;
        let mut ctx = BTerm::new(console);
        if matches!(state.tick(&mut ctx), TickResult::Quit) {
            return;
        }
    }
}
