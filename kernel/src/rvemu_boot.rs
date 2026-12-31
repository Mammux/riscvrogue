//! Minimal M-mode firmware for the rvemu emulator.
//!
//! rvemu starts execution in M-mode at `0x8000_0000` and does not ship an
//! OpenSBI image. This tiny shim takes the place of OpenSBI for the subset of
//! the SBI that riscvrogue uses:
//!
//! * drop to S-mode at `0x8020_0000` with the device tree pointer preserved,
//! * delegate exceptions and supervisor interrupts,
//! * implement the timer extension using the CLINT `mtimecmp` register,
//! * implement the legacy UART console calls,
//! * turn `system_reset` into a fatal trap so the rvemu CLI exits.
//!
//! It is only linked when the kernel is built with the `rvemu` feature (see
//! `linker-rvemu.ld`); normal QEMU builds still rely on OpenSBI.

use core::arch::global_asm;

global_asm!(
    r#"
    .section .text.rvemu_boot, "ax"
    .align 4
    .globl _rvemu_start
_rvemu_start:
    // a0 = hart id, a1 = pointer to the DTB at 0x1020 in rvemu's ROM.
    csrw    mie, zero
    csrw    mip, zero

    // Direct-mode machine trap handler.
    lla     t0, rvemu_trap
    csrw    mtvec, t0

    // Delegate synchronous exceptions (except ecall from S/M, which are SBI
    // calls) to S-mode. Interrupts: SSI, STI and SEI are handled in S-mode.
    li      t0, 0xF5FF
    csrw    medeleg, t0
    li      t0, 0x222
    csrw    mideleg, t0

    // Let S-mode read time/cycle/instret.
    li      t0, 7
    csrw    mcounteren, t0

    // Dedicated machine-mode stack used while servicing SBI calls.
    lla     t0, rvemu_stack_top
    csrw    mscratch, t0

    // Machine timer interrupts are taken in M-mode and forwarded to S-mode as
    // a pending supervisor timer interrupt (STIP).
    li      t0, 0x80
    csrw    mie, t0

    // mstatus.MPP = S-mode; keep interrupts off until the kernel enables them.
    li      t0, 0x800
    csrw    mstatus, t0

    // Enter the kernel at its physical load address. a0/a1 are still intact.
    li      t0, 0x80200000
    csrw    mepc, t0
    csrw    satp, zero
    sfence.vma zero, zero
    mret

    .align 4
rvemu_trap:
    // Swap in the machine-mode trap stack; mscratch holds the old sp.
    csrrw   sp, mscratch, sp
    addi    sp, sp, -256

    // Save all general-purpose registers (slot i is x<i> * 8).
    sd      ra,    8(sp)
    sd      gp,   24(sp)
    sd      tp,   32(sp)
    sd      t0,   40(sp)
    sd      t1,   48(sp)
    sd      t2,   56(sp)
    sd      s0,   64(sp)
    sd      s1,   72(sp)
    sd      a0,   80(sp)
    sd      a1,   88(sp)
    sd      a2,   96(sp)
    sd      a3,  104(sp)
    sd      a4,  112(sp)
    sd      a5,  120(sp)
    sd      a6,  128(sp)
    sd      a7,  136(sp)
    sd      s2,  144(sp)
    sd      s3,  152(sp)
    sd      s4,  160(sp)
    sd      s5,  168(sp)
    sd      s6,  176(sp)
    sd      s7,  184(sp)
    sd      s8,  192(sp)
    sd      s9,  200(sp)
    sd      s10, 208(sp)
    sd      s11, 216(sp)
    sd      t3,  224(sp)
    sd      t4,  232(sp)
    sd      t5,  240(sp)
    sd      t6,  248(sp)

    // The interrupted sp was swapped into mscratch before we clobbered it.
    csrr    t0, mscratch
    sd      t0,   16(sp)

    csrr    t0, mcause
    bltz    t0, rvemu_interrupt

    // Synchronous trap. Only S-mode ecall (SBI) is expected here; every other
    // exception was delegated to S-mode above.
    li      t1, 9
    bne     t0, t1, rvemu_fatal

    ld      t0, 136(sp)          // a7 = SBI extension id
    li      t1, 0x54494D45       // TIME
    beq     t0, t1, rvemu_sbi_time
    li      t1, 0x53525354       // SRST
    beq     t0, t1, rvemu_sbi_reset
    li      t1, 1                // legacy console putchar
    beq     t0, t1, rvemu_sbi_putchar
    li      t1, 2                // legacy console getchar
    beq     t0, t1, rvemu_sbi_getchar
    beq     t0, zero, rvemu_sbi_time  // legacy set_timer

    // Unsupported extension: SBI_ERR_NOT_SUPPORTED (-2), value 0.
    li      t0, -2
    sd      t0, 80(sp)
    sd      zero, 88(sp)
    j       rvemu_sbi_return

rvemu_sbi_time:
    ld      t0, 80(sp)           // a0 = absolute time
    li      t1, 0x02004000       // CLINT mtimecmp
    sd      t0, 0(t1)
    // Clear the pending supervisor timer interrupt bit (STIP, bit 5).
    li      t0, 32
    csrc    mip, t0
    sd      zero, 80(sp)
    sd      zero, 88(sp)
    j       rvemu_sbi_return

rvemu_sbi_putchar:
    ld      t0, 80(sp)           // a0 = byte
    li      t1, 0x10000005       // UART LSR
1:
    lbu     t2, 0(t1)
    andi    t2, t2, 0x20         // THR empty
    beqz    t2, 1b
    li      t1, 0x10000000       // UART THR
    sb      t0, 0(t1)
    sd      zero, 80(sp)
    j       rvemu_sbi_return

rvemu_sbi_getchar:
    li      t1, 0x10000005       // UART LSR
    lbu     t0, 0(t1)
    andi    t0, t0, 1            // data ready
    beqz    t0, 2f
    li      t1, 0x10000000       // UART RHR
    lbu     t0, 0(t1)
    sd      t0, 80(sp)
    j       rvemu_sbi_return
2:
    li      t0, -1
    sd      t0, 80(sp)
    j       rvemu_sbi_return

rvemu_sbi_reset:
    // rvemu has no shutdown device. Returning to M-mode at address zero makes
    // the next fetch a fatal instruction-access fault, which ends the CLI.
    csrw    satp, zero
    sfence.vma zero, zero
    csrw    mepc, zero
    li      t0, 0x1800           // mstatus.MPP = M-mode
    csrw    mstatus, t0
    mret

rvemu_sbi_return:
    csrr    t0, mepc
    addi    t0, t0, 4            // skip the 4-byte ecall
    csrw    mepc, t0
    j       rvemu_trap_exit

rvemu_interrupt:
    // Machine timer interrupt (code 7): stop the CLINT timer and raise STIP.
    andi    t0, t0, 0xff
    li      t1, 7
    bne     t0, t1, rvemu_trap_exit
    li      t0, 0x02004000
    li      t1, -1
    sd      t1, 0(t0)
    li      t0, 32
    csrs    mip, t0
    j       rvemu_trap_exit

rvemu_fatal:
    // Unexpected machine trap: exit the emulator with a fatal exception.
    csrw    mepc, zero
    li      t0, 0x1800
    csrw    mstatus, t0
    mret

rvemu_trap_exit:
    // Stash the interrupted sp in mscratch, restore everything, then swap
    // sp and mscratch back and return to S-mode.
    ld      t0, 16(sp)
    csrw    mscratch, t0
    ld      ra,    8(sp)
    ld      gp,   24(sp)
    ld      tp,   32(sp)
    ld      t0,   40(sp)
    ld      t1,   48(sp)
    ld      t2,   56(sp)
    ld      s0,   64(sp)
    ld      s1,   72(sp)
    ld      a0,   80(sp)
    ld      a1,   88(sp)
    ld      a2,   96(sp)
    ld      a3,  104(sp)
    ld      a4,  112(sp)
    ld      a5,  120(sp)
    ld      a6,  128(sp)
    ld      a7,  136(sp)
    ld      s2,  144(sp)
    ld      s3,  152(sp)
    ld      s4,  160(sp)
    ld      s5,  168(sp)
    ld      s6,  176(sp)
    ld      s7,  184(sp)
    ld      s8,  192(sp)
    ld      s9,  200(sp)
    ld      s10, 208(sp)
    ld      s11, 216(sp)
    ld      t3,  224(sp)
    ld      t4,  232(sp)
    ld      t5,  240(sp)
    ld      t6,  248(sp)
    addi    sp, sp, 256
    csrrw   sp, mscratch, sp
    mret

    .section .bss.rvemu_boot, "aw", @nobits
    .align 4
rvemu_stack_bottom:
    .space 16384
rvemu_stack_top:
    "#
);
