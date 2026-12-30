//! Timer and idle support built on the SBI timer extension and the
//! architectural `time` counter.
//!
//! The QEMU `virt` machine has a 10 MHz timebase. Discovery replaces this
//! default with the value reported by the device tree; keeping the frequency
//! here means early boot code can already use a clock.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::trap;

static FREQUENCY_HZ: AtomicU64 = AtomicU64::new(10_000_000);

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
}

/// Configure the timer interrupt and enable interrupts on this hart. The trap
/// vector must already be installed.
pub fn init() {
    cancel();
    unsafe {
        // sie.STIE (bit 5) and sstatus.SIE (bit 1).
        asm!("csrs sie, {stie}", "csrs sstatus, {sie}",
            stie = in(reg) 1usize << 5,
            sie = in(reg) 1usize << 1,
            options(nomem, nostack));
    }
}

/// Also clears a pending timer interrupt.
fn cancel() {
    let _ = sbi_rt::set_timer(u64::MAX);
}

/// Called from the trap handler to acknowledge a timer interrupt.
pub fn on_timer_interrupt() {
    cancel();
}

pub fn now_ms() -> u64 {
    let hz = FREQUENCY_HZ.load(Ordering::Relaxed);
    read_time().saturating_mul(1000) / hz
}

/// Sleep until an interrupt arrives or `deadline_ms` on the `now_ms` clock has
/// passed. Returns at once if `ready` says that there is something to do.
///
/// `ready` must report what interrupt handlers have done. It is called with
/// interrupts masked, so nothing can arrive unnoticed between that check and
/// falling asleep: `wfi` also wakes up for an interrupt that is masked.
pub fn wait_for_interrupt(deadline_ms: Option<u64>, ready: impl FnOnce() -> bool) {
    trap::without_interrupts(|| {
        if ready() {
            return;
        }
        if let Some(deadline) = deadline_ms {
            let hz = FREQUENCY_HZ.load(Ordering::Relaxed);
            let cycles = (deadline as u128 * hz as u128).div_ceil(1000);
            let _ = sbi_rt::set_timer(cycles.min(u64::MAX as u128) as u64);
        }
        unsafe { asm!("wfi", options(nomem, nostack)) };
    });
}
