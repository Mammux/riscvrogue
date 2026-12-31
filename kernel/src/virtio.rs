//! What all VirtIO drivers share: DMA memory and finding devices.

use core::ptr::NonNull;

use virtio_drivers::transport::mmio::{MmioTransport, VirtIOHeader};
use virtio_drivers::transport::DeviceType;
use virtio_drivers::{BufferDirection, Hal, PhysAddr};

use crate::paging::{self, KERNEL_OFFSET};

// QEMU `virt` has eight MMIO slots, each with an interrupt of its own.
const MMIO_BASE: usize = 0x1000_1000;
const MMIO_STEP: usize = 0x1000;
// rvemu only maps the first VirtIO MMIO slot.
#[cfg(not(feature = "rvemu"))]
const MMIO_COUNT: usize = 8;
#[cfg(feature = "rvemu")]
const MMIO_COUNT: usize = 1;
const FIRST_IRQ: u32 = 1;

const REG_DEVICE_ID: usize = 0x08;
const REG_INTERRUPT_STATUS: usize = 0x60;
const REG_INTERRUPT_ACK: usize = 0x64;

pub struct KernelHal;

// SAFETY: frames come from the frame allocator, which hands out each one only
// once and zeroes it. RAM is identity-mapped, so their physical addresses are
// also valid pointers.
unsafe impl Hal for KernelHal {
    fn dma_alloc(pages: usize, _direction: BufferDirection) -> (PhysAddr, NonNull<u8>) {
        let address = paging::alloc_frames(pages);
        let pointer = NonNull::new(address as *mut u8).expect("no frame at address zero");
        (address as PhysAddr, pointer)
    }

    unsafe fn dma_dealloc(paddr: PhysAddr, _vaddr: NonNull<u8>, pages: usize) -> i32 {
        paging::free_frames(paddr as usize, pages);
        0
    }

    unsafe fn mmio_phys_to_virt(paddr: PhysAddr, _size: usize) -> NonNull<u8> {
        NonNull::new(paddr as *mut u8).expect("mmio address is null")
    }

    /// Buffers are either in DMA memory, which is identity-mapped, or in the
    /// kernel image, stack or heap, which are mapped at a fixed offset.
    unsafe fn share(buffer: NonNull<[u8]>, _direction: BufferDirection) -> PhysAddr {
        let address = buffer.cast::<u8>().as_ptr() as usize;
        address.checked_sub(KERNEL_OFFSET).unwrap_or(address) as PhysAddr
    }

    unsafe fn unshare(_paddr: PhysAddr, _buffer: NonNull<[u8]>, _direction: BufferDirection) {}
}

/// The register block of a device and its interrupt.
#[derive(Clone, Copy)]
pub struct Slot {
    base: usize,
    pub irq: u32,
}

/// Find the first device of a kind.
pub fn find_device(kind: DeviceType) -> Option<(MmioTransport<'static>, Slot)> {
    (0..MMIO_COUNT).find_map(|index| {
        let base = MMIO_BASE + index * MMIO_STEP;
        // Look before creating a transport: dropping one resets its device,
        // which another driver may be using.
        // SAFETY: this is the register block of a VirtIO slot. An empty slot
        // has device ID 0.
        let device_id = unsafe { ((base + REG_DEVICE_ID) as *const u32).read_volatile() };
        if device_id != kind as u32 {
            return None;
        }
        let header = NonNull::new(base as *mut VirtIOHeader)?;
        // SAFETY: as above. `new` checks the magic number and version.
        let transport = unsafe { MmioTransport::new(header, MMIO_STEP) }.ok()?;
        Some((transport, Slot { base, irq: FIRST_IRQ + index as u32 }))
    })
}

/// Tell the device that its interrupt has been seen, so that it lowers it.
pub fn acknowledge_interrupt(slot: Slot) {
    // SAFETY: `slot` comes from `find_device`.
    unsafe {
        let status = ((slot.base + REG_INTERRUPT_STATUS) as *const u32).read_volatile();
        ((slot.base + REG_INTERRUPT_ACK) as *mut u32).write_volatile(status);
    }
}
