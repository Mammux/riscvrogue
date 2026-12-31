//! Small C-ABI wrapper around the rvemu core for the browser frontend.
//!
//! The wasm module exports plain functions and imports the UART callbacks
//! `env.rvemu_uart_write(byte)` and `env.rvemu_uart_read() -> i32`. This avoids
//! a wasm-bindgen dependency; the JavaScript page drives emulation in slices
//! with `rvemu_step` so the browser stays responsive.

use std::cell::RefCell;
use rvemu_core::bus::DRAM_BASE;
use rvemu_core::emulator::Emulator;
use rvemu_core::exception::Trap;

thread_local! {
    static EMU: RefCell<Option<Emulator>> = const { RefCell::new(None) };
}

/// Allocate a byte buffer in wasm linear memory for JavaScript to fill.
///
/// `rvemu_init` takes ownership and frees both buffers.
#[no_mangle]
pub extern "C" fn rvemu_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let mut buffer = Vec::<u8>::with_capacity(len);
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

/// Initialise the emulator with a kernel image and disk image.
#[no_mangle]
pub extern "C" fn rvemu_init(
    kernel_ptr: *mut u8,
    kernel_len: usize,
    disk_ptr: *mut u8,
    disk_len: usize,
) -> u32 {
    let kernel = if kernel_ptr.is_null() || kernel_len == 0 {
        Vec::new()
    } else {
        unsafe { Vec::from_raw_parts(kernel_ptr, kernel_len, kernel_len) }
    };
    let disk = if disk_ptr.is_null() || disk_len == 0 {
        Vec::new()
    } else {
        unsafe { Vec::from_raw_parts(disk_ptr, disk_len, disk_len) }
    };

    let mut emu = Emulator::new();
    emu.initialize_dram(kernel);
    emu.initialize_disk(disk);
    emu.initialize_pc(DRAM_BASE);
    EMU.with(|cell| {
        *cell.borrow_mut() = Some(emu);
    });
    1
}

/// Run up to `max_steps` instructions. Returns 0 when the emulator halts.
#[no_mangle]
pub extern "C" fn rvemu_step(max_steps: u32) -> u32 {
    EMU.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(emu) = guard.as_mut() else {
            return 0;
        };

        for _ in 0..max_steps {
            emu.cpu.devices_increment();
            if let Some(interrupt) = emu.cpu.check_pending_interrupt() {
                interrupt.take_trap(&mut emu.cpu);
            }
            let trap = match emu.cpu.execute() {
                Ok(_) => Trap::Requested,
                Err(exception) => exception.take_trap(&mut emu.cpu),
            };
            if matches!(trap, Trap::Fatal) {
                return 0;
            }
        }
        1
    })
}

/// Pointer to the current virtio disk bytes, for browser persistence.
#[no_mangle]
pub extern "C" fn rvemu_disk_ptr() -> *const u8 {
    EMU.with(|cell| {
        let guard = cell.borrow();
        match guard.as_ref() {
            Some(emu) => emu.cpu.bus.virtio.disk_data().as_ptr(),
            None => std::ptr::null(),
        }
    })
}

/// Length of the current virtio disk image in bytes.
#[no_mangle]
pub extern "C" fn rvemu_disk_len() -> usize {
    EMU.with(|cell| {
        let guard = cell.borrow();
        match guard.as_ref() {
            Some(emu) => emu.cpu.bus.virtio.disk_data().len(),
            None => 0,
        }
    })
}
