//! A minimal text console backed by the SBI legacy console extension.

use crate::{sbi, timer};

/// Console that talks to the firmware via SBI. Used for early boot output and
/// as the serial fallback before a direct UART driver is available.
pub struct SbiConsole {
    pending: Option<u8>,
}

impl SbiConsole {
    pub const fn new() -> Self {
        Self { pending: None }
    }
}

impl game::io::Console for SbiConsole {
    fn write_byte(&mut self, byte: u8) {
        if byte == b'\n' {
            sbi::putchar(b'\r');
        }
        sbi::putchar(byte);
    }

    fn poll_byte(&mut self) -> Option<u8> {
        self.pending.take().or_else(sbi::getchar)
    }

    fn has_input(&mut self) -> bool {
        if self.pending.is_none() {
            self.pending = sbi::getchar();
        }
        self.pending.is_some()
    }

    fn now_ms(&mut self) -> u64 {
        timer::now_ms()
    }

    fn wait_until(&mut self, deadline_ms: Option<u64>) {
        timer::wait_for_interrupt(deadline_ms, || false);
    }
}

/// Map a CP437 screen byte to the Unicode glyph the game expects.
///
/// The game stores roguelike tiles and box-drawing characters as CP437 bytes.
/// The framebuffer console draws them as glyphs, while the serial console
/// encodes them as UTF-8 so terminals and the browser display them correctly.
pub fn cp437_char(byte: u8) -> char {
    match byte {
        // Box-drawing and block chars commonly used by roguelikes.
        0xB0 => '\u{2591}', // ░
        0xB1 => '\u{2592}', // ▒
        0xB2 => '\u{2593}', // ▓
        0xB3 => '\u{2502}', // │
        0xB4 => '\u{2524}', // ┤
        0xBF => '\u{2510}', // ┐
        0xC0 => '\u{2514}', // └
        0xC1 => '\u{2534}', // ┴
        0xC2 => '\u{252C}', // ┬
        0xC3 => '\u{251C}', // ├
        0xC4 => '\u{2500}', // ─
        0xC5 => '\u{253C}', // ┼
        0xD9 => '\u{2518}', // ┘
        0xDA => '\u{250C}', // ┌
        0xDB => '\u{2588}', // █
        0xDC => '\u{2584}', // ▄
        0xDD => '\u{258C}', // ▌
        0xDE => '\u{2590}', // ▐
        0xDF => '\u{2580}', // ▀
        0xFA => '\u{00B7}', // ·
        0xFE => '\u{25A0}', // ■
        0xFF => '\u{00A0}', // non-breaking space
        _ => byte as char,
    }
}
