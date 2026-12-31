//! NS16550-compatible UART driver with interrupt-driven receive.
//!
//! Transmit is polled: output is short and keeping the interrupt handler free
//! of console work makes it safe to use for early diagnostics. Received bytes
//! go into a fixed ring buffer filled by the external-interrupt handler.

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicUsize, Ordering};

use spin::Mutex;

use crate::{fdt, plic, timer, trap};

const REG_RBR: usize = 0;
const REG_THR: usize = 0;
const REG_IER: usize = 1;
const REG_FCR: usize = 2;
const REG_LCR: usize = 3;
const REG_MCR: usize = 4;
const REG_LSR: usize = 5;
const REG_DLL: usize = 0;
const REG_DLM: usize = 1;

const LSR_DATA_READY: u8 = 0x01;
const LSR_THR_EMPTY: u8 = 0x20;

static BASE: AtomicUsize = AtomicUsize::new(0);
static SHIFT: AtomicUsize = AtomicUsize::new(0);

struct Ring {
    bytes: [u8; 128],
    head: usize,
    tail: usize,
}

/// Shared with the receive interrupt: outside the handler, only lock this
/// inside `trap::without_interrupts`.
static RX: Mutex<Ring> = Mutex::new(Ring {
    bytes: [0; 128],
    head: 0,
    tail: 0,
});

#[inline]
unsafe fn reg(offset: usize) -> *mut u8 {
    let base = BASE.load(Ordering::Relaxed);
    let shift = SHIFT.load(Ordering::Relaxed);
    (base + (offset << shift)) as *mut u8
}

unsafe fn read_reg(offset: usize) -> u8 {
    read_volatile(reg(offset))
}

unsafe fn write_reg(offset: usize, value: u8) {
    write_volatile(reg(offset), value);
}

/// Initialize the UART and route its interrupt through the PLIC.
pub fn init() {
    let p = fdt::platform();
    BASE.store(p.uart_base, Ordering::Relaxed);
    SHIFT.store(p.uart_reg_shift, Ordering::Relaxed);
    if p.uart_base == 0 {
        return;
    }

    unsafe {
        write_reg(REG_IER, 0x00); // disable all UART interrupts
        write_reg(REG_LCR, 0x80); // DLAB on
        let divisor = (p.uart_clock_hz / (16 * 115_200)).max(1) as u16;
        write_reg(REG_DLL, divisor as u8);
        write_reg(REG_DLM, (divisor >> 8) as u8);
        write_reg(REG_LCR, 0x03); // 8 data bits, no parity, one stop bit
        write_reg(REG_FCR, 0x07); // enable and clear FIFOs
        write_reg(REG_MCR, 0x03); // DTR + RTS
        write_reg(REG_IER, 0x01); // received-data-available interrupt
    }

    plic::enable_irq(p.uart_irq);
}

pub fn write_byte(byte: u8) {
    if BASE.load(Ordering::Relaxed) == 0 {
        return;
    }
    if byte == b'\n' {
        write_byte_raw(b'\r');
    }
    write_byte_raw(byte);
}

fn write_byte_raw(byte: u8) {
    unsafe {
        let mut spins = 0usize;
        while read_reg(REG_LSR) & LSR_THR_EMPTY == 0 {
            spins += 1;
            if spins > 1_000_000 {
                return;
            }
            core::hint::spin_loop();
        }
        write_reg(REG_THR, byte);
    }
}

/// Drain the receive FIFO into the software ring. Called from IRQ context.
pub fn handle_interrupt() {
    if BASE.load(Ordering::Relaxed) == 0 {
        return;
    }
    loop {
        unsafe {
            if read_reg(REG_LSR) & LSR_DATA_READY == 0 {
                break;
            }
            let byte = read_reg(REG_RBR);
            let mut rx = RX.lock();
            let next = (rx.tail + 1) % 128;
            if next != rx.head {
                let tail = rx.tail;
                rx.bytes[tail] = byte;
                rx.tail = next;
            }
        }
    }
}

pub fn poll_byte() -> Option<u8> {
    trap::without_interrupts(|| {
        let mut rx = RX.lock();
        if rx.head == rx.tail {
            return None;
        }
        let byte = rx.bytes[rx.head];
        rx.head = (rx.head + 1) % rx.bytes.len();
        Some(byte)
    })
}

pub fn has_input() -> bool {
    trap::without_interrupts(|| {
        let rx = RX.lock();
        rx.head != rx.tail
    })
}

/// Direct UART console used once the driver is online and as the graphical
/// console's fallback.
pub struct UartConsole;

impl UartConsole {
    pub const fn new() -> Self {
        Self
    }
}

impl game::io::Console for UartConsole {
    fn write_byte(&mut self, byte: u8) {
        if byte >= 0x80 {
            // The game's screen uses CP437 bytes. Terminals (and the browser
            // console) expect UTF-8, so expand the glyph before sending it.
            let mut buf = [0u8; 4];
            let encoded = crate::console::cp437_char(byte).encode_utf8(&mut buf);
            for &part in encoded.as_bytes() {
                write_byte(part);
            }
        } else {
            write_byte(byte);
        }
    }

    fn poll_byte(&mut self) -> Option<u8> {
        poll_byte()
    }

    fn has_input(&mut self) -> bool {
        has_input()
    }

    fn needs_polling(&self) -> bool {
        false
    }

    fn now_ms(&mut self) -> u64 {
        timer::now_ms()
    }

    fn wait_until(&mut self, deadline_ms: Option<u64>) {
        timer::wait_for_interrupt(deadline_ms, has_input);
    }

    fn save_slot(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_save(bytes)
    }

    fn load_slot(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_save()
    }

    fn delete_slot(&mut self) -> bool {
        crate::storage::delete_save()
    }

    fn save_options(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_options(bytes)
    }

    fn load_options(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_options()
    }

    fn save_bones(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_bones(bytes)
    }

    fn load_bones(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_bones()
    }

    fn save_scores(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_scores(bytes)
    }

    fn load_scores(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_scores()
    }
}
