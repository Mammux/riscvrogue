//! Physical frame allocation and Sv39 paging.
//!
//! The boot stub enables a coarse identity + high-half mapping. This module
//! replaces it with a detailed table: the low identity map stays available
//! for DMA/MMIO, while the kernel image is mapped in the higher half with
//! W^X permissions and unmapped stack guard pages.

use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicUsize, Ordering};

use spin::Mutex;

use crate::fdt;

pub const KERNEL_OFFSET: usize = 0xffff_ffff_0000_0000;
pub const PAGE_SIZE: usize = 4096;

const RAM_BASE: usize = 0x8000_0000;
const LARGE_PAGE_SIZE: usize = 0x20_0000;
/// One level-1 table covers 1 GiB. RAM beyond that is left unused.
const IDENTITY_MAX: usize = 512 * LARGE_PAGE_SIZE;

const PTE_V: u64 = 1 << 0;
const PTE_R: u64 = 1 << 1;
const PTE_W: u64 = 1 << 2;
const PTE_X: u64 = 1 << 3;
const PTE_A: u64 = 1 << 6;
const PTE_D: u64 = 1 << 7;

const FLAGS_RW: u64 = PTE_V | PTE_R | PTE_W | PTE_A | PTE_D;
const FLAGS_RX: u64 = PTE_V | PTE_R | PTE_X | PTE_A | PTE_D;
const FLAGS_RO: u64 = PTE_V | PTE_R | PTE_A | PTE_D;

#[repr(C, align(4096))]
struct PageTable([u64; 512]);

static mut ROOT: PageTable = PageTable([0; 512]);

struct Frames {
    next: usize,
    end: usize,
}

static FRAMES: Mutex<Frames> = Mutex::new(Frames { next: 0, end: 0 });
static FRAME_BYTES: AtomicUsize = AtomicUsize::new(0);

fn align_up(value: usize) -> usize {
    (value + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
}

fn align_down(value: usize) -> usize {
    value & !(PAGE_SIZE - 1)
}

/// Initialize the frame allocator from discovered RAM, starting after the
/// kernel heap and stopping before the device tree blob.
pub fn init_frames(dtb: usize) {
    let p = fdt::platform();
    let region = p.memory[0];
    let heap_end = {
        extern "C" {
            static mut __heap_end: u8;
        }
        addr_of_mut!(__heap_end) as usize
    };
    let mut start = align_up(heap_end.saturating_sub(KERNEL_OFFSET));
    let mut end = align_down(region.base + region.size).min(RAM_BASE + IDENTITY_MAX);
    if dtb > start && dtb < end {
        end = align_down(dtb);
    }
    if end <= start {
        // Fall back to a small reserved range that still works on QEMU.
        start = align_up(0x8800_0000 - 2 * 1024 * 1024);
        end = start;
    }
    let mut frames = FRAMES.lock();
    frames.next = start;
    frames.end = end;
    FRAME_BYTES.store((end - start) / PAGE_SIZE * PAGE_SIZE, Ordering::Relaxed);
}

pub fn frame_count() -> usize {
    FRAME_BYTES.load(Ordering::Relaxed) / PAGE_SIZE
}

/// Bytes that `alloc_frames` can still hand out.
pub fn free_bytes() -> usize {
    let frames = FRAMES.lock();
    frames.end - frames.next
}

/// Allocate zeroed, contiguous physical pages, returning the address of the
/// first. The low identity mapping makes that address directly accessible.
pub fn alloc_frames(count: usize) -> usize {
    let mut frames = FRAMES.lock();
    let bytes = count * PAGE_SIZE;
    if bytes > frames.end - frames.next {
        panic!("out of physical frames");
    }
    let address = frames.next;
    frames.next += bytes;
    drop(frames);
    unsafe { core::ptr::write_bytes(address as *mut u8, 0, bytes) };
    address
}

/// Return pages from `alloc_frames`. They can only be used again if they were
/// the last ones handed out, which is enough for a framebuffer that turns out
/// to be too large for the device.
pub fn free_frames(address: usize, count: usize) {
    let mut frames = FRAMES.lock();
    if address + count * PAGE_SIZE == frames.next {
        frames.next = address;
    }
}

fn alloc_frame() -> usize {
    alloc_frames(1)
}

fn pte(pa: usize, flags: u64) -> u64 {
    ((pa as u64 >> 12) << 10) | flags
}

/// Build and activate the detailed kernel page table. Returns the number of
/// pages mapped for the kernel image.
pub fn init() -> usize {
    let root = unsafe { &mut *addr_of_mut!(ROOT) };

    // Low 1 GiB: MMIO (UART/PLIC/VirtIO), read/write but never executable.
    root.0[0] = pte(0, FLAGS_RW);
    // Low RAM identity map in 2 MiB pages, readable and writable, no execute.
    let l1_pa = alloc_frame();
    root.0[2] = pte(l1_pa, PTE_V);
    let l1 = unsafe { &mut *(l1_pa as *mut PageTable) };
    let ram = fdt::platform().memory[0];
    let ram_bytes = (ram.base + ram.size).saturating_sub(RAM_BASE);
    let large_pages = ram_bytes.min(IDENTITY_MAX).div_ceil(LARGE_PAGE_SIZE);
    for i in 0..large_pages {
        let pa = RAM_BASE + i * LARGE_PAGE_SIZE;
        l1.0[i] = pte(pa, FLAGS_RW);
    }

    extern "C" {
        static __text_start: u8;
        static __text_end: u8;
        static __rodata_start: u8;
        static __rodata_end: u8;
        static __data_start: u8;
        static __bss_end: u8;
        static __stack_bottom: u8;
        static __stack_top: u8;
        static __heap_start: u8;
        static __heap_end: u8;
    }
    let sym = |s: &u8| s as *const u8 as usize;
    let mut pages = 0;
    pages += map_range(root, sym(unsafe { &__text_start }), sym(unsafe { &__text_end }), FLAGS_RX);
    pages += map_range(root, sym(unsafe { &__rodata_start }), sym(unsafe { &__rodata_end }), FLAGS_RO);
    pages += map_range(root, sym(unsafe { &__data_start }), sym(unsafe { &__bss_end }), FLAGS_RW);
    pages += map_range(root, sym(unsafe { &__stack_bottom }), sym(unsafe { &__stack_top }), FLAGS_RW);
    pages += map_range(root, sym(unsafe { &__heap_start }), sym(unsafe { &__heap_end }), FLAGS_RW);

    let root_pa = (root as *const PageTable as usize) - KERNEL_OFFSET;
    let satp = (8usize << 60) | (root_pa >> 12);
    unsafe {
        core::arch::asm!(
            "csrw satp, {satp}",
            "sfence.vma",
            satp = in(reg) satp,
            options(nomem, nostack)
        );
    }
    pages
}

fn map_range(root: &mut PageTable, start: usize, end: usize, flags: u64) -> usize {
    if end <= start {
        return 0;
    }
    let start = align_down(start);
    let end = align_up(end);
    let mut pages = 0;
    let mut va = start;
    while va < end {
        map_page(root, va, flags);
        va += PAGE_SIZE;
        pages += 1;
    }
    pages
}

fn map_page(root: &mut PageTable, va: usize, flags: u64) {
    let vpn2 = (va >> 30) & 0x1ff;
    let vpn1 = (va >> 21) & 0x1ff;
    let vpn0 = (va >> 12) & 0x1ff;

    let l1_pa = ensure_child(&mut root.0[vpn2]);
    let l1 = unsafe { &mut *(l1_pa as *mut PageTable) };
    let l0_pa = ensure_child(&mut l1.0[vpn1]);
    let l0 = unsafe { &mut *(l0_pa as *mut PageTable) };
    l0.0[vpn0] = pte(va - KERNEL_OFFSET, flags);
}

fn ensure_child(entry: &mut u64) -> usize {
    let ppn = (*entry >> 10) & 0x0fff_ffff_ffff;
    if *entry & PTE_V != 0 && *entry & (PTE_R | PTE_W | PTE_X) == 0 {
        return (ppn as usize) << 12;
    }
    let pa = alloc_frame();
    *entry = pte(pa, PTE_V);
    pa
}
