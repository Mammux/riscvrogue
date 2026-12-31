//! riscvrogue kernel entry point.
//!
//! This is a *very* small S-mode kernel that boots on top of OpenSBI
//! (the default firmware used by the QEMU `virt` machine). It:
//!
//! 1. Provides its own `_start` that sets up a stack, zeroes `.bss`
//!    and initialises the heap.
//! 2. Sets up traps, memory and devices. Early messages go through the
//!    SBI console, later ones directly to the UART.
//! 3. Hands control to the `game` crate which implements the actual
//!    roguelike on top of the tiny `Console` abstraction.
//!
//! The code is deliberately dependency-light and single-hart.

#![no_std]
#![no_main]

extern crate alloc;

#[macro_use]
extern crate game;

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use linked_list_allocator::LockedHeap;

mod console;
mod fdt;
mod gfx_console;
mod paging;
mod plic;
#[cfg(feature = "rvemu")]
mod rvemu_boot;
mod sbi;
mod storage;
mod timer;
mod trap;
mod uart;
mod virtio;

use console::SbiConsole;
use game::io::Console;

/// Global kernel heap. Backed by the `__heap_start`/`__heap_end`
/// region carved out by `linker.ld`.
#[global_allocator]
static HEAP: LockedHeap = LockedHeap::empty();

// -----------------------------------------------------------------------------
// Boot shim
// -----------------------------------------------------------------------------
//
// OpenSBI jumps here in S-mode with:
//   a0 = hart id
//   a1 = pointer to device tree blob
//
// We set the stack pointer to the top of the reserved boot stack and
// tail-call into `kmain` written in Rust. The assembly lives in its
// own section (`.text.init`) so the linker script can guarantee it is
// placed first.
global_asm!(
    r#"
    .section .text.init, "ax"
    .globl _start
    _start:
        // Secondary harts must not share the boot stack or clear `.bss`.
        bnez    a0, park
        // Before paging is enabled, use the physical alias of the boot stack.
        lla     sp, __stack_top

        // Build the minimal Sv39 root table used during the transition:
        //   VPN2 0   -> PA 0x00000000, 1 GiB, RW (MMIO)
        //   VPN2 2   -> PA 0x80000000, 1 GiB, RWX (identity boot/RAM)
        //   VPN2 510 -> PA 0x80000000, 1 GiB, RWX (high kernel alias)
        lla     t0, boot_root
        sd      zero, 0(t0)
        li      t1, 0x00000000000000c7
        sd      t1, 0(t0)
        li      t1, 0x00000000200000cf
        sd      t1, 16(t0)
        li      t2, 4080
        add     t2, t0, t2
        sd      t1, 0(t2)
        lla     t2, __stack_top
        lla     t3, kmain

        srli    t0, t0, 12
        li      t1, 0x8000000000000000
        or      t0, t0, t1
        csrw    satp, t0
        sfence.vma

        // Switch to the high-half stack and virtual entry point.
        li      t1, -1
        slli    t1, t1, 32
        add     sp, t2, t1
        add     t0, t3, t1
        jr      t0
    park:
        wfi
        j       park

    .section .data.boot, "aw", @progbits
    .align 12
    .globl boot_root
    boot_root:
        .zero 4096
    "#
);

// -----------------------------------------------------------------------------
// Rust entry point
// -----------------------------------------------------------------------------

/// First Rust function executed after the assembly shim.
///
/// # Safety
/// Must only be called once, from `_start`, with the firmware-provided
/// `hartid` / `dtb` arguments.
#[no_mangle]
pub extern "C" fn kmain(hartid: usize, dtb: usize) -> ! {
    unsafe {
        clear_bss();
        init_heap();
    }

    let mut sbi_console = SbiConsole::new();
    // Install the trap vector first so that a fault during boot is reported.
    trap::init();
    // Read the device tree while the boot page table still maps the first
    // 1 GiB of RAM: the frame allocator and final mappings depend on it.
    let platform = fdt::probe(dtb);
    paging::init_frames(dtb);
    let mapped = paging::init();
    timer::set_frequency(platform.timebase_hz);
    timer::init();

    cprintln!(&mut sbi_console, "\n[riscvrogue] kernel booted");
    cprintln!(&mut sbi_console, "[riscvrogue]   hartid = {}", hartid);
    cprintln!(&mut sbi_console, "[riscvrogue]   dtb    = {:#x}", dtb);
    cprintln!(&mut sbi_console, "[riscvrogue] Sv39 online: {} kernel pages, {} free frames", mapped, paging::frame_count());
    if platform.from_fdt {
        cprintln!(&mut sbi_console, "[riscvrogue] device tree parsed");
    } else {
        cprintln!(&mut sbi_console, "[riscvrogue] device tree unavailable, using QEMU virt defaults");
    }
    for region in &platform.memory[..platform.memory_count] {
        cprintln!(&mut sbi_console, "[riscvrogue]   ram    = {:#x}..{:#x}", region.base, region.base + region.size);
    }
    cprintln!(&mut sbi_console, "[riscvrogue]   timer  = {} Hz", platform.timebase_hz);
    cprintln!(&mut sbi_console, "[riscvrogue]   uart   = {:#x} irq {}", platform.uart_base, platform.uart_irq);
    cprintln!(&mut sbi_console, "[riscvrogue]   plic   = {:#x}", platform.plic_base);

    let dungeon_seed = boot_seed(hartid, dtb);
    cprintln!(&mut sbi_console, "[riscvrogue]   seed   = {:#x}", dungeon_seed);

    plic::init();
    uart::init();
    let mut uart_console = uart::UartConsole::new();
    cprintln!(&mut uart_console, "[riscvrogue] UART console online");
    let storage_ok = storage::init();
    if storage_ok {
        cprintln!(&mut uart_console, "[riscvrogue] block storage online");
    } else {
        cprintln!(&mut uart_console, "[riscvrogue] no block storage; saves disabled");
    }

    let mut gfx_console = match gfx_console::FramebufferConsole::new() {
        Ok(console) => {
            cprintln!(&mut uart_console, "[riscvrogue] framebuffer console online");
            Some(console)
        }
        Err(error) => {
            cprintln!(&mut uart_console, "[riscvrogue] framebuffer init failed: {}", error);
            cprintln!(&mut uart_console, "[riscvrogue] falling back to UART serial console");
            None
        }
    };

    cprintln!(&mut uart_console, "[riscvrogue] starting game...\n");

    // Hand off to the roguelike. It runs forever; when the player
    // chooses to quit we shut the machine down via SBI.
    if let Some(console) = gfx_console.as_mut() {
        let console: &mut dyn Console = console;
        game::run_dungeon_with_seed(console, dungeon_seed);
    } else {
        let console: &mut dyn Console = &mut uart_console;
        game::run_dungeon_with_seed(console, dungeon_seed);
    }

    cprintln!(&mut uart_console, "\n[riscvrogue] game exited, shutting down");
    sbi::shutdown();
}

// -----------------------------------------------------------------------------
// Early boot helpers
// -----------------------------------------------------------------------------

unsafe fn clear_bss() {
    extern "C" {
        static mut __bss_start: u8;
        static mut __bss_end: u8;
    }
    let start = &raw mut __bss_start;
    let end = &raw mut __bss_end;
    let len = end.offset_from(start) as usize;
    core::ptr::write_bytes(start, 0, len);
}

unsafe fn init_heap() {
    extern "C" {
        static mut __heap_start: u8;
        static mut __heap_end: u8;
    }
    let start = &raw mut __heap_start;
    let end = &raw mut __heap_end;
    let size = end.offset_from(start) as usize;
    HEAP.lock().init(start, size);
}

fn boot_seed(hartid: usize, dtb: usize) -> u64 {
    let time = read_time_counter();
    mix64(time ^ ((hartid as u64) << 32) ^ (dtb as u64))
}

fn read_time_counter() -> u64 {
    let value: u64;
    unsafe {
        asm!("rdtime {}", out(reg) value);
    }
    value
}

fn mix64(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

// -----------------------------------------------------------------------------
// Panic handler
// -----------------------------------------------------------------------------

#[panic_handler]
fn on_panic(info: &PanicInfo) -> ! {
    let mut console = SbiConsole::new();
    cprintln!(&mut console, "\n[riscvrogue] *** KERNEL PANIC ***");
    if let Some(loc) = info.location() {
        cprintln!(
            &mut console,
            "  at {}:{}:{}",
            loc.file(),
            loc.line(),
            loc.column()
        );
    }
    cprintln!(&mut console, "  {}", info.message());
    sbi::shutdown();
}
