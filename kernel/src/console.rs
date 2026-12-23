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
        timer::wait_until_ms(deadline_ms.unwrap_or(u64::MAX));
    }
}
