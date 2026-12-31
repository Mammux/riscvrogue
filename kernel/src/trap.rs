//! Supervisor trap entry and dispatch.
//!
//! Timer, UART and keyboard interrupts are handled. Synchronous exceptions and
//! unexpected interrupts produce a diagnostic and stop the machine.

use core::arch::global_asm;

use crate::console::SbiConsole;
use crate::sbi;
use crate::timer;
use crate::{fdt, gfx_console, plic, uart};

const INTERRUPT_BIT: usize = 1 << (usize::BITS as usize - 1);
const SUPERVISOR_TIMER_INTERRUPT: usize = 5;
const SUPERVISOR_EXTERNAL_INTERRUPT: usize = 9;

global_asm!(
    r#"
    .section .text, "ax"
    .align 4
    .globl trap_entry
    trap_entry:
        addi sp, sp, -272
        sd ra,   0(sp)
        sd gp,   8(sp)
        sd tp,  16(sp)
        sd t0,  24(sp)
        sd t1,  32(sp)
        sd t2,  40(sp)
        sd s0,  48(sp)
        sd s1,  56(sp)
        sd a0,  64(sp)
        sd a1,  72(sp)
        sd a2,  80(sp)
        sd a3,  88(sp)
        sd a4,  96(sp)
        sd a5, 104(sp)
        sd a6, 112(sp)
        sd a7, 120(sp)
        sd s2, 128(sp)
        sd s3, 136(sp)
        sd s4, 144(sp)
        sd s5, 152(sp)
        sd s6, 160(sp)
        sd s7, 168(sp)
        sd s8, 176(sp)
        sd s9, 184(sp)
        sd s10, 192(sp)
        sd s11, 200(sp)
        sd t3, 208(sp)
        sd t4, 216(sp)
        sd t5, 224(sp)
        sd t6, 232(sp)
        addi t0, sp, 272
        sd t0, 240(sp)          # original sp

        csrr a0, scause
        csrr a1, sepc
        csrr a2, stval
        call rust_trap_handler
        csrw sepc, a0

        ld t0, 240(sp)          # original sp
        ld ra,   0(sp)
        ld gp,   8(sp)
        ld tp,  16(sp)
        ld t1,  32(sp)
        ld t2,  40(sp)
        ld s0,  48(sp)
        ld s1,  56(sp)
        ld a0,  64(sp)
        ld a1,  72(sp)
        ld a2,  80(sp)
        ld a3,  88(sp)
        ld a4,  96(sp)
        ld a5, 104(sp)
        ld a6, 112(sp)
        ld a7, 120(sp)
        ld s2, 128(sp)
        ld s3, 136(sp)
        ld s4, 144(sp)
        ld s5, 152(sp)
        ld s6, 160(sp)
        ld s7, 168(sp)
        ld s8, 176(sp)
        ld s9, 184(sp)
        ld s10, 192(sp)
        ld s11, 200(sp)
        ld t3, 208(sp)
        ld t4, 216(sp)
        ld t5, 224(sp)
        ld t6, 232(sp)
        mv sp, t0
        ld t0, -248(sp)         # restore t0 relative to the original sp
        sret
    "#
);

extern "C" {
    fn trap_entry();
}

pub fn init() {
    unsafe {
        // Direct mode, four-byte aligned entry point.
        core::arch::asm!("csrw stvec, {}", in(reg) trap_entry as *const () as usize, options(nomem, nostack));
    }
}

/// Run `f` with supervisor interrupts masked on this hart, then restore the
/// previous state. Use it around any lock that an interrupt handler also takes:
/// there is only one hart, so a handler waiting for the interrupted code to
/// release the lock would wait forever.
pub fn without_interrupts<T>(f: impl FnOnce() -> T) -> T {
    const SSTATUS_SIE: usize = 1 << 1;
    let previous: usize;
    // No `nomem`: the compiler must not move memory accesses across these.
    unsafe {
        core::arch::asm!("csrrc {}, sstatus, {}", out(reg) previous, in(reg) SSTATUS_SIE, options(nostack));
    }
    let result = f();
    unsafe {
        core::arch::asm!("csrs sstatus, {}", in(reg) previous & SSTATUS_SIE, options(nostack));
    }
    result
}

#[no_mangle]
extern "C" fn rust_trap_handler(cause: usize, sepc: usize, tval: usize) -> usize {
    if cause & INTERRUPT_BIT != 0 {
        let code = cause & !INTERRUPT_BIT;
        if code == SUPERVISOR_TIMER_INTERRUPT {
            timer::on_timer_interrupt();
            return sepc;
        }
        if code == SUPERVISOR_EXTERNAL_INTERRUPT {
            loop {
                let irq = plic::claim();
                if irq == 0 {
                    break;
                }
                if irq == fdt::platform().uart_irq {
                    uart::handle_interrupt();
                } else {
                    gfx_console::handle_interrupt(irq);
                }
                plic::complete(irq);
            }
            return sepc;
        }
        fatal("unexpected interrupt", cause, sepc, tval);
    }

    fatal("unexpected exception", cause, sepc, tval);
}

fn fatal(kind: &str, cause: usize, sepc: usize, tval: usize) -> ! {
    let mut console = SbiConsole::new();
    cprintln!(&mut console, "\n[riscvrogue] *** TRAP: {} ***", kind);
    cprintln!(&mut console, "  scause = {:#x}", cause);
    cprintln!(&mut console, "  sepc   = {:#x}", sepc);
    cprintln!(&mut console, "  stval  = {:#x}", tval);
    sbi::shutdown();
}
