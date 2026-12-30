//! Minimal PLIC support for the single boot hart's S-mode context.

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use crate::fdt;

static BASE: AtomicUsize = AtomicUsize::new(0);
static CONTEXT: AtomicU32 = AtomicU32::new(1);
static CLAIM: AtomicUsize = AtomicUsize::new(0);
static COMPLETE: AtomicUsize = AtomicUsize::new(0);
static ENABLE: AtomicUsize = AtomicUsize::new(0);

pub fn init() {
    let p = fdt::platform();
    BASE.store(p.plic_base, Ordering::Relaxed);
    CONTEXT.store(p.plic_s_context, Ordering::Relaxed);
    let base = p.plic_base;
    let ctx = p.plic_s_context as usize;
    ENABLE.store(base + 0x2000 + ctx * 0x80, Ordering::Relaxed);
    let threshold = base + 0x20_0000 + ctx * 0x1000;
    CLAIM.store(threshold + 4, Ordering::Relaxed);
    COMPLETE.store(threshold + 4, Ordering::Relaxed);

    if base != 0 {
        unsafe {
            // Source 0 does not exist; writing it is harmless and ignored.
            write_volatile((base + 0x20_0000 + ctx * 0x1000) as *mut u32, 0);
            // Enable supervisor external interrupts (sie.SEIE).
            core::arch::asm!("csrs sie, {bit}", bit = in(reg) 1usize << 9, options(nomem, nostack));
        }
    }
}

/// Let a device interrupt this hart. Returns whether that is possible.
pub fn enable_irq(irq: u32) -> bool {
    let base = BASE.load(Ordering::Relaxed);
    if base == 0 || irq == 0 || irq >= 1024 {
        return false;
    }
    unsafe {
        write_volatile((base + 4 * irq as usize) as *mut u32, 1);
        let enable = ENABLE.load(Ordering::Relaxed) as *mut u32;
        let word = (irq / 32) as usize;
        let bit = 1u32 << (irq % 32);
        let address = enable.add(word);
        write_volatile(address, read_volatile(address) | bit);
    }
    true
}

pub fn claim() -> u32 {
    let address = CLAIM.load(Ordering::Relaxed) as *mut u32;
    if address.is_null() {
        return 0;
    }
    unsafe { read_volatile(address) }
}

pub fn complete(irq: u32) {
    let address = COMPLETE.load(Ordering::Relaxed) as *mut u32;
    if !address.is_null() {
        unsafe { write_volatile(address, irq) };
    }
}
