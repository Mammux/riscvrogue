//! Small, bounds-checked Flattened Device Tree reader.
//!
//! We only need a handful of properties during boot: usable RAM, the timer
//! frequency, and the addresses of the UART and PLIC. Keeping the parser
//! intentionally narrow avoids pulling a full DT binding model into the
//! kernel while still making device addresses runtime-discovered.

use core::sync::atomic::{AtomicBool, Ordering};

use spin::Mutex;

pub const MAX_MEMORY_REGIONS: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct MemoryRegion {
    pub base: usize,
    pub size: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Platform {
    pub memory: [MemoryRegion; MAX_MEMORY_REGIONS],
    pub memory_count: usize,
    pub timebase_hz: u64,
    pub uart_base: usize,
    pub uart_size: usize,
    pub uart_reg_shift: usize,
    pub uart_clock_hz: u32,
    pub uart_irq: u32,
    pub plic_base: usize,
    pub plic_size: usize,
    pub plic_s_context: u32,
    pub from_fdt: bool,
}

/// Defaults matching QEMU `virt`; used only when parsing fails.
pub const QEMU_VIRT: Platform = Platform {
    memory: [
        MemoryRegion { base: 0x8000_0000, size: 128 * 1024 * 1024 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
        MemoryRegion { base: 0, size: 0 },
    ],
    memory_count: 1,
    timebase_hz: 10_000_000,
    uart_base: 0x1000_0000,
    uart_size: 0x100,
    uart_reg_shift: 0,
    uart_clock_hz: 3_686_400,
    uart_irq: 10,
    plic_base: 0x0c00_0000,
    plic_size: 0x60_0000,
    plic_s_context: 1,
    from_fdt: false,
};

static PLATFORM: Mutex<Platform> = Mutex::new(QEMU_VIRT);
static DISCOVERED: AtomicBool = AtomicBool::new(false);

pub fn platform() -> Platform {
    *PLATFORM.lock()
}

fn update_platform(f: impl FnOnce(&mut Platform)) {
    f(&mut PLATFORM.lock());
    DISCOVERED.store(true, Ordering::Release);
}

pub fn discovered() -> bool {
    DISCOVERED.load(Ordering::Acquire)
}

const FDT_MAGIC: u32 = 0xd00d_feed;
const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;
const FDT_END: u32 = 9;

fn be32(bytes: &[u8], offset: usize) -> Option<u32> {
    let b = bytes.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn be64(bytes: &[u8], offset: usize) -> Option<u64> {
    let hi = be32(bytes, offset)? as u64;
    let lo = be32(bytes, offset + 4)? as u64;
    Some((hi << 32) | lo)
}

fn cstr(bytes: &[u8], offset: usize) -> Option<&[u8]> {
    let end = bytes.get(offset..)?.iter().position(|&b| b == 0)? + offset;
    bytes.get(offset..end)
}

fn align4(value: usize) -> usize {
    (value + 3) & !3
}

/// Parse the DTB at `dtb` and publish the discovered platform description.
/// Returns the parsed description, or the QEMU defaults after reporting why
/// parsing failed.
pub fn probe(dtb: usize) -> Platform {
    if dtb == 0 {
        update_platform(|p| p.from_fdt = false);
        return QEMU_VIRT;
    }
    match unsafe { parse(dtb) } {
        Ok(parsed) => {
            *PLATFORM.lock() = parsed;
            DISCOVERED.store(true, Ordering::Release);
            parsed
        }
        Err(_) => {
            *PLATFORM.lock() = QEMU_VIRT;
            DISCOVERED.store(false, Ordering::Release);
            QEMU_VIRT
        }
    }
}

unsafe fn parse(dtb: usize) -> Result<Platform, ()> {
    let header = unsafe { core::slice::from_raw_parts(dtb as *const u8, 40) };
    if be32(header, 0).ok_or(())? != FDT_MAGIC {
        return Err(());
    }
    let total_size = be32(header, 4).ok_or(())? as usize;
    if total_size < 40 || total_size > 16 * 1024 * 1024 {
        return Err(());
    }
    let bytes = unsafe { core::slice::from_raw_parts(dtb as *const u8, total_size) };
    let struct_off = be32(bytes, 8).ok_or(())? as usize;
    let strings_off = be32(bytes, 12).ok_or(())? as usize;
    let struct_size = be32(bytes, 36).ok_or(())? as usize;
    let strings_size = be32(bytes, 32).ok_or(())? as usize;
    if struct_off.checked_add(struct_size).ok_or(())? > total_size
        || strings_off.checked_add(strings_size).ok_or(())? > total_size
    {
        return Err(());
    }
    let structure = &bytes[struct_off..struct_off + struct_size];
    let strings = &bytes[strings_off..strings_off + strings_size];

    let mut platform = Platform {
        memory: [MemoryRegion { base: 0, size: 0 }; MAX_MEMORY_REGIONS],
        memory_count: 0,
        timebase_hz: 0,
        uart_base: 0,
        uart_size: 0,
        uart_reg_shift: 0,
        uart_clock_hz: 0,
        uart_irq: 0,
        plic_base: 0,
        plic_size: 0,
        plic_s_context: 1,
        from_fdt: true,
    };

    let mut offset = 0usize;
    let mut depth = 0usize;
    let mut names = [[0u8; 64]; 12];
    let mut name_lens = [0usize; 12];
    let mut memory_node = [false; 12];
    let mut uart_node = [false; 12];
    let mut plic_node = [false; 12];
    let mut regs: [Option<(usize, usize)>; 12] = [None; 12];
    let mut clocks = [0u32; 12];
    let mut shifts = [0u32; 12];
    let mut irqs = [0u32; 12];

    while offset + 4 <= structure.len() {
        let token = be32(structure, offset).ok_or(())?;
        offset += 4;
        match token {
            FDT_BEGIN_NODE => {
                if depth >= names.len() {
                    return Err(());
                }
                let name = cstr(structure, offset).ok_or(())?;
                offset = align4(offset + name.len() + 1);
                let len = name.len().min(64);
                names[depth][..len].copy_from_slice(&name[..len]);
                name_lens[depth] = len;
                memory_node[depth] = name.starts_with(b"memory@");
                uart_node[depth] = false;
                plic_node[depth] = false;
                regs[depth] = None;
                clocks[depth] = 0;
                shifts[depth] = 0;
                irqs[depth] = 0;
                depth += 1;
            }
            FDT_END_NODE => {
                if depth == 0 {
                    return Err(());
                }
                depth -= 1;
                if uart_node[depth] {
                    if let Some((base, size)) = regs[depth] {
                        if platform.uart_base == 0 {
                            platform.uart_base = base;
                            platform.uart_size = size;
                            platform.uart_reg_shift = shifts[depth] as usize;
                            platform.uart_clock_hz = clocks[depth];
                            platform.uart_irq = irqs[depth];
                        }
                    }
                }
                if plic_node[depth] {
                    if let Some((base, size)) = regs[depth] {
                        if platform.plic_base == 0 {
                            platform.plic_base = base;
                            platform.plic_size = size;
                        }
                    }
                }
            }
            FDT_PROP => {
                if depth == 0 {
                    return Err(());
                }
                let len = be32(structure, offset).ok_or(())? as usize;
                offset += 4;
                let name_off = be32(structure, offset).ok_or(())? as usize;
                offset += 4;
                let value = structure.get(offset..offset + len).ok_or(())?;
                offset = align4(offset + len);
                let name = cstr(strings, name_off).ok_or(())?;
                let d = depth - 1;
                let node = &names[d][..name_lens[d]];

                if node.starts_with(b"memory@") && name == b"reg" {
                    let mut pos = 0;
                    while pos + 16 <= value.len() && platform.memory_count < MAX_MEMORY_REGIONS {
                        let base = be64(value, pos).ok_or(())? as usize;
                        let size = be64(value, pos + 8).ok_or(())? as usize;
                        if size != 0 {
                            platform.memory[platform.memory_count] = MemoryRegion { base, size };
                            platform.memory_count += 1;
                        }
                        pos += 16;
                    }
                } else if node == b"cpus" && name == b"timebase-frequency" {
                    platform.timebase_hz = be32(value, 0).ok_or(())? as u64;
                } else {
                    if name == b"compatible" {
                        if value.starts_with(b"ns16550a") {
                            uart_node[d] = true;
                        }
                        if value.starts_with(b"riscv,plic0")
                            || value.starts_with(b"sifive,plic-1.0.0")
                        {
                            plic_node[d] = true;
                        }
                    }
                    match name {
                        b"reg" if value.len() >= 16 => {
                            regs[d] = Some((
                                be64(value, 0).ok_or(())? as usize,
                                be64(value, 8).ok_or(())? as usize,
                            ));
                        }
                        b"reg-shift" if value.len() >= 4 => {
                            shifts[d] = be32(value, 0).ok_or(())?;
                        }
                        b"clock-frequency" if value.len() >= 4 => {
                            clocks[d] = be32(value, 0).ok_or(())?;
                        }
                        b"interrupts" if value.len() >= 4 => {
                            irqs[d] = be32(value, 0).ok_or(())?;
                        }
                        _ => {}
                    }
                }
            }
            FDT_NOP => {}
            FDT_END => break,
            _ => return Err(()),
        }
    }

    if platform.memory_count == 0
        || platform.timebase_hz == 0
        || platform.uart_base == 0
        || platform.plic_base == 0
    {
        return Err(());
    }
    if platform.uart_clock_hz == 0 {
        platform.uart_clock_hz = 3_686_400;
    }
    Ok(platform)
}
