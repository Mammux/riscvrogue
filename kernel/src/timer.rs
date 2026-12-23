//! Timer and idle support built on the SBI timer extension and the
//! architectural `time` counter.
//!
//! The QEMU `virt` machine has a 10 MHz timebase. Discovery replaces this
//! default with the value reported by the device tree; keeping the frequency
//! here means early boot code can already use a clock.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::trap;

/// Interval between timer interrupts. This acts as the maximum wake-up
/// latency while input devices are still polled.
const TICK_INTERVAL_MS: u64 = 5;

static FREQUENCY_HZ: AtomicU64 = AtomicU64::new(10_000_000);
static TICKS: AtomicU64 = AtomicU64::new(0);
static TICK_INTERVAL_CYCLES: AtomicU64 = AtomicU64::new(50_000);

#[inline]
pub fn read_time() -> u64 {
    let value: u64;
    unsafe {
        asm!("rdtime {}", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

pub fn set_frequency(hz: u64) {
    if hz == 0 {
        return;
    }
    FREQUENCY_HZ.store(hz, Ordering::Relaxed);
    TICK_INTERVAL_CYCLES.store(hz / 200, Ordering::Relaxed);
}

/// Configure the timer interrupt and enable interrupts on this hart.
pub fn init() {
    trap::init();
    schedule_next();
    unsafe {
        // sie.STIE (bit 5) and sstatus.SIE (bit 1).
        asm!("csrs sie, {stie}", "csrs sstatus, {sie}",
            stie = in(reg) 1usize << 5,
            sie = in(reg) 1usize << 1,
            options(nomem, nostack));
    }
}

fn schedule_next() {
    let next = read_time().saturating_add(TICK_INTERVAL_CYCLES.load(Ordering::Relaxed));
    let _ = sbi_rt::set_timer(next);
}

/// Called from the trap handler to acknowledge a timer interrupt.
pub fn on_timer_interrupt() {
    TICKS.fetch_add(1, Ordering::Relaxed);
    schedule_next();
}

pub fn now_ms() -> u64 {
    let hz = FREQUENCY_HZ.load(Ordering::Relaxed);
    read_time().saturating_mul(1000) / hz
}

/// Sleep until `deadline_ms` on the monotonic millisecond clock.
///
/// Timer interrupts provide periodic wake-ups; `wfi` keeps the hart idle in
/// between. `u64::MAX` waits indefinitely (until another interrupt).
pub fn wait_until_ms(deadline_ms: u64) {
    while deadline_ms != u64::MAX && now_ms() < deadline_ms {
        // Interrupts are enabled, so a pending timer trap interrupts `wfi`.
        unsafe { asm!("wfi", options(nomem, nostack)) };
    }
}
