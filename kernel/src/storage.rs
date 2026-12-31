//! Raw VirtIO block storage with two alternating save slots.
//!
//! No filesystem is involved: each slot has a small commit header (magic,
//! sequence number, length, checksum) followed by the game's save payload.
//! Writes always target the older slot, so a torn write leaves the previous
//! save selectable on the next boot.

use core::ptr::NonNull;
use core::sync::atomic::{AtomicUsize, Ordering};

use alloc::vec;
use alloc::vec::Vec;
use spin::Mutex;
use virtio_drivers::device::blk::VirtIOBlk;
use virtio_drivers::transport::mmio::{MmioTransport, VirtIOHeader};
use virtio_drivers::transport::{DeviceType, Transport};
use virtio_drivers::{BufferDirection, Hal, PhysAddr, PAGE_SIZE};

use crate::paging::KERNEL_OFFSET;

const MMIO_BASE: usize = 0x1000_1000;
const MMIO_STEP: usize = 0x1000;
const MMIO_COUNT: usize = 8;
const MMIO_SIZE: usize = 0x1000;
const VIRTIO_MAGIC: u32 = 0x7472_6976;
const DEVICE_ID_BLOCK: u32 = 2;

const SECTOR: usize = 512;
const OPTIONS_SECTOR: usize = 8;
const OPTIONS_MAGIC: &[u8; 8] = b"RSVOPT01";
const OPTIONS_MAX: usize = SECTOR - 16;
const BONES_SECTOR: usize = 9;
const BONES_MAGIC: &[u8; 8] = b"RSVBONE1";
const SCORES_SECTOR: usize = 10;
const SCORES_MAGIC: &[u8; 8] = b"RSVSCR01";
const SLOT_A_SECTOR: usize = 16;
const SLOT_B_SECTOR: usize = 96;
const SLOT_SECTORS: usize = 64;
const SLOT_PAYLOAD_MAX: usize = (SLOT_SECTORS - 1) * SECTOR;
const SLOT_MAGIC: &[u8; 8] = b"RSVSLOT1";

const DMA_POOL_SIZE: usize = 256 * 1024;

#[repr(align(4096))]
struct DmaPool([u8; DMA_POOL_SIZE]);
static DMA_NEXT: AtomicUsize = AtomicUsize::new(0);
static mut DMA_POOL: DmaPool = DmaPool([0; DMA_POOL_SIZE]);

struct StorageHal;

unsafe impl Hal for StorageHal {
    fn dma_alloc(pages: usize, _direction: BufferDirection) -> (PhysAddr, NonNull<u8>) {
        let bytes = pages * PAGE_SIZE;
        let start = DMA_NEXT.fetch_add(bytes, Ordering::SeqCst);
        assert!(start + bytes <= DMA_POOL_SIZE, "storage DMA pool exhausted");
        let ptr = unsafe { core::ptr::addr_of_mut!(DMA_POOL.0).cast::<u8>().add(start) };
        unsafe { core::ptr::write_bytes(ptr, 0, bytes) };
        let vaddr = NonNull::new(ptr).expect("dma pointer is null");
        let paddr = (vaddr.as_ptr() as usize - KERNEL_OFFSET) as u64;
        (paddr, vaddr)
    }

    unsafe fn dma_dealloc(_paddr: PhysAddr, _vaddr: NonNull<u8>, _pages: usize) -> i32 {
        0
    }

    unsafe fn mmio_phys_to_virt(paddr: PhysAddr, _size: usize) -> NonNull<u8> {
        NonNull::new(paddr as *mut u8).expect("mmio address is null")
    }

    unsafe fn share(buffer: NonNull<[u8]>, _direction: BufferDirection) -> PhysAddr {
        (buffer.as_ptr() as *mut u8 as usize - KERNEL_OFFSET) as u64
    }

    unsafe fn unshare(_paddr: PhysAddr, _buffer: NonNull<[u8]>, _direction: BufferDirection) {}
}

type BlockDevice = VirtIOBlk<StorageHal, MmioTransport<'static>>;

struct Storage {
    device: Option<BlockDevice>,
}

unsafe impl Send for Storage {}

static STORAGE: Mutex<Storage> = Mutex::new(Storage { device: None });

fn find_block_transport() -> Option<MmioTransport<'static>> {
    for index in 0..MMIO_COUNT {
        let base = MMIO_BASE + index * MMIO_STEP;
        let magic = unsafe { (base as *const u32).read_volatile() };
        if magic != VIRTIO_MAGIC {
            continue;
        }
        let device_id = unsafe { ((base + 0x008) as *const u32).read_volatile() };
        if device_id != DEVICE_ID_BLOCK {
            continue;
        }
        let header = NonNull::new(base as *mut VirtIOHeader)?;
        let transport = unsafe { MmioTransport::new(header, MMIO_SIZE) }.ok()?;
        if transport.device_type() == DeviceType::Block {
            return Some(transport);
        }
    }
    None
}

/// Probe for a VirtIO block device. Absence is not an error: the game runs
/// without persistence, it simply reports that saving is unavailable.
pub fn init() -> bool {
    let Some(transport) = find_block_transport() else {
        return false;
    };
    match VirtIOBlk::<StorageHal, _>::new(transport) {
        Ok(device) => {
            STORAGE.lock().device = Some(device);
            true
        }
        Err(_) => false,
    }
}


fn checksum(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for &byte in bytes {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

struct SlotHeader {
    sequence: u64,
    len: usize,
    checksum: u32,
}

fn parse_header(sector: &[u8; SECTOR]) -> Option<SlotHeader> {
    if &sector[..8] != SLOT_MAGIC {
        return None;
    }
    let sequence = u64::from_le_bytes(sector[8..16].try_into().ok()?);
    let len = u32::from_le_bytes(sector[16..20].try_into().ok()?) as usize;
    let sum = u32::from_le_bytes(sector[20..24].try_into().ok()?);
    if len == 0 || len > SLOT_PAYLOAD_MAX || sequence == 0 {
        return None;
    }
    Some(SlotHeader { sequence, len, checksum: sum })
}

fn read_slot(device: &mut BlockDevice, start: usize) -> Option<(SlotHeader, Vec<u8>)> {
    let mut header_sector = [0u8; SECTOR];
    device.read_blocks(start, &mut header_sector).ok()?;
    let header = parse_header(&header_sector)?;
    let sectors = (header.len + SECTOR - 1) / SECTOR;
    let mut data = vec![0u8; sectors * SECTOR];
    device.read_blocks(start + 1, &mut data).ok()?;
    data.truncate(header.len);
    if checksum(&data) != header.checksum {
        return None;
    }
    Some((header, data))
}

/// Load the newest valid slot, if the block device is present.
pub fn load_save() -> Option<Vec<u8>> {
    let mut storage = STORAGE.lock();
    let device = storage.device.as_mut()?;
    let a = read_slot(device, SLOT_A_SECTOR);
    let b = read_slot(device, SLOT_B_SECTOR);
    match (a, b) {
        (Some((ha, da)), Some((hb, db))) => {
            if ha.sequence >= hb.sequence {
                Some(da)
            } else {
                Some(db)
            }
        }
        (Some((_, data)), None) | (None, Some((_, data))) => Some(data),
        (None, None) => None,
    }
}

/// Save a payload into the older of the two slots.
pub fn store_save(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > SLOT_PAYLOAD_MAX {
        return false;
    }
    let mut storage = STORAGE.lock();
    let Some(device) = storage.device.as_mut() else {
        return false;
    };

    let a = read_slot(device, SLOT_A_SECTOR).map(|(h, _)| h.sequence);
    let b = read_slot(device, SLOT_B_SECTOR).map(|(h, _)| h.sequence);
    let (target, sequence) = match (a, b) {
        (Some(sa), Some(sb)) => {
            if sa >= sb {
                (SLOT_B_SECTOR, sa + 1)
            } else {
                (SLOT_A_SECTOR, sb + 1)
            }
        }
        (Some(sa), None) => (SLOT_B_SECTOR, sa + 1),
        (None, Some(sb)) => (SLOT_A_SECTOR, sb + 1),
        (None, None) => (SLOT_A_SECTOR, 1),
    };

    let sectors = (bytes.len() + SECTOR - 1) / SECTOR;
    let mut data = vec![0u8; sectors * SECTOR];
    data[..bytes.len()].copy_from_slice(bytes);
    if device.write_blocks(target + 1, &data).is_err() {
        return false;
    }

    let mut header_sector = [0u8; SECTOR];
    header_sector[..8].copy_from_slice(SLOT_MAGIC);
    header_sector[8..16].copy_from_slice(&sequence.to_le_bytes());
    header_sector[16..20].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    header_sector[20..24].copy_from_slice(&checksum(bytes).to_le_bytes());
    device.write_blocks(target, &header_sector).is_ok()
}

/// Store the options blob in its own single-sector record, separate from
/// game saves so preferences survive starting a new game.
pub fn store_options(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > OPTIONS_MAX {
        return false;
    }
    let mut storage = STORAGE.lock();
    let Some(device) = storage.device.as_mut() else {
        return false;
    };
    let mut sector = [0u8; SECTOR];
    sector[..8].copy_from_slice(OPTIONS_MAGIC);
    sector[8..12].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    sector[12..16].copy_from_slice(&checksum(bytes).to_le_bytes());
    sector[16..16 + bytes.len()].copy_from_slice(bytes);
    device.write_blocks(OPTIONS_SECTOR, &sector).is_ok()
}

/// Load the options blob if present and intact.
pub fn load_options() -> Option<Vec<u8>> {
    let mut storage = STORAGE.lock();
    let device = storage.device.as_mut()?;
    let mut sector = [0u8; SECTOR];
    device.read_blocks(OPTIONS_SECTOR, &mut sector).ok()?;
    if &sector[..8] != OPTIONS_MAGIC {
        return None;
    }
    let len = u32::from_le_bytes(sector[8..12].try_into().ok()?) as usize;
    let expected = u32::from_le_bytes(sector[12..16].try_into().ok()?);
    if len == 0 || len > OPTIONS_MAX {
        return None;
    }
    let data = &sector[16..16 + len];
    if checksum(data) != expected {
        return None;
    }
    Some(data.to_vec())
}

fn store_sector(sector_index: usize, magic: &[u8; 8], bytes: &[u8]) -> bool {
    let max = SECTOR - 16;
    if bytes.is_empty() || bytes.len() > max {
        return false;
    }
    let mut storage = STORAGE.lock();
    let Some(device) = storage.device.as_mut() else {
        return false;
    };
    let mut sector = [0u8; SECTOR];
    sector[..8].copy_from_slice(magic);
    sector[8..12].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    sector[12..16].copy_from_slice(&checksum(bytes).to_le_bytes());
    sector[16..16 + bytes.len()].copy_from_slice(bytes);
    device.write_blocks(sector_index, &sector).is_ok()
}

fn load_sector(sector_index: usize, magic: &[u8; 8]) -> Option<Vec<u8>> {
    let mut storage = STORAGE.lock();
    let device = storage.device.as_mut()?;
    let mut sector = [0u8; SECTOR];
    device.read_blocks(sector_index, &mut sector).ok()?;
    if &sector[..8] != magic {
        return None;
    }
    let len = u32::from_le_bytes(sector[8..12].try_into().ok()?) as usize;
    let expected = u32::from_le_bytes(sector[12..16].try_into().ok()?);
    if len == 0 || len > SECTOR - 16 {
        return None;
    }
    let data = &sector[16..16 + len];
    if checksum(data) != expected {
        return None;
    }
    Some(data.to_vec())
}

/// Store the bones record from a death in its own sector.
pub fn store_bones(bytes: &[u8]) -> bool {
    store_sector(BONES_SECTOR, BONES_MAGIC, bytes)
}

/// Load the stored bones record if present and intact.
pub fn load_bones() -> Option<Vec<u8>> {
    load_sector(BONES_SECTOR, BONES_MAGIC)
}

/// Store the scoreboard record in its own sector.
pub fn store_scores(bytes: &[u8]) -> bool {
    store_sector(SCORES_SECTOR, SCORES_MAGIC, bytes)
}

/// Load the stored scoreboard record if present and intact.
pub fn load_scores() -> Option<Vec<u8>> {
    load_sector(SCORES_SECTOR, SCORES_MAGIC)
}
