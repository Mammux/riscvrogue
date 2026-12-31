//! I/O abstractions used by the game.
//!
//! The game never touches hardware directly – it only knows how to
//! read and write bytes through a [`Console`] implementor. On QEMU
//! this is backed by SBI; on real hardware it will be backed by a
//! 16550 UART (or whatever the board provides).

use core::fmt;

/// A byte-oriented console with non-blocking input and a monotonic clock.
///
/// The game loop owns waiting: implementations only report whether input is
/// available and sleep until a deadline. This keeps the same interface usable
/// with polled early boot consoles and interrupt-driven drivers.
pub trait Console {
    /// Write a single byte. Implementations may translate line
    /// endings if it makes sense for the underlying transport.
    fn write_byte(&mut self, byte: u8);

    /// Return one available input byte without blocking.
    fn poll_byte(&mut self) -> Option<u8>;

    /// Whether input can be read without blocking. Implementations backed by
    /// a device FIFO should poll the device here without consuming a byte.
    fn has_input(&mut self) -> bool {
        false
    }

    /// Whether the implementation needs periodic calls to `wait_until` to
    /// notice input (true for polled devices, false for interrupt-driven ones).
    fn needs_polling(&self) -> bool {
        true
    }

    /// Monotonic time in milliseconds. Early boot platforms without a clock
    /// can leave this at zero.
    fn now_ms(&mut self) -> u64 {
        0
    }

    /// Idle until input arrives or the optional deadline (on the `now_ms`
    /// clock) has passed. `None` means no deadline.
    fn wait_until(&mut self, _deadline_ms: Option<u64>) {
        core::hint::spin_loop();
    }

    /// Optional persistent save slot supplied by the platform.
    fn save_slot(&mut self, _bytes: &[u8]) -> bool {
        false
    }

    /// Load the most recent valid save slot, if storage is available.
    fn load_slot(&mut self) -> Option<alloc::vec::Vec<u8>> {
        None
    }

    /// Delete any stored save slots, if storage is available.
    fn delete_slot(&mut self) -> bool {
        false
    }

    /// Persist the small options blob independently from game saves.
    fn save_options(&mut self, _bytes: &[u8]) -> bool {
        false
    }

    /// Load persistent options, if any have been stored.
    fn load_options(&mut self) -> Option<alloc::vec::Vec<u8>> {
        None
    }

    /// Persist a bones record from the most recent death.
    fn save_bones(&mut self, _bytes: &[u8]) -> bool {
        false
    }

    /// Load a bones record, if storage is available.
    fn load_bones(&mut self) -> Option<alloc::vec::Vec<u8>> {
        None
    }

    /// Persist the scoreboard blob.
    fn save_scores(&mut self, _bytes: &[u8]) -> bool {
        false
    }

    /// Load the scoreboard blob, if storage is available.
    fn load_scores(&mut self) -> Option<alloc::vec::Vec<u8>> {
        None
    }

    /// Convenience: write a whole string.
    fn write_str(&mut self, s: &str) {
        for &b in s.as_bytes() {
            self.write_byte(b);
        }
    }

    /// Convenience: format arguments into the console.
    ///
    /// Any errors from `core::fmt` are silently swallowed, which
    /// matches how a serial console behaves in practice.
    fn write_fmt(&mut self, args: fmt::Arguments<'_>) {
        let mut adapter = Adapter { inner: self };
        let _ = fmt::Write::write_fmt(&mut adapter, args);
    }
}

/// Private bridge from [`Console`] to [`core::fmt::Write`].
struct Adapter<'a, C: Console + ?Sized> {
    inner: &'a mut C,
}

impl<'a, C: Console + ?Sized> fmt::Write for Adapter<'a, C> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        Console::write_str(self.inner, s);
        Ok(())
    }
}

/// Write formatted text to a `Console`.
#[macro_export]
macro_rules! cprint {
    ($console:expr, $($arg:tt)*) => {{
        $crate::io::Console::write_fmt($console, core::format_args!($($arg)*));
    }};
}

/// Like [`cprint!`] but appends a newline.
#[macro_export]
macro_rules! cprintln {
    ($console:expr $(,)?) => {{
        $crate::io::Console::write_byte($console, b'\n');
    }};
    ($console:expr, $($arg:tt)*) => {{
        $crate::io::Console::write_fmt($console, core::format_args!($($arg)*));
        $crate::io::Console::write_byte($console, b'\n');
    }};
}
