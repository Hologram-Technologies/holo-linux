//! Guest-physical memory: a low region from 0 and a high region from 4 GiB,
//! held as one host buffer. The rule is the kernel's `Kernel.Ram`.

pub const FOUR_GIB: u64 = 1 << 32;
pub const LOW_MAXIMUM: u64 = 3 << 30;
pub const HIGH_MAXIMUM: u64 = 60 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    InvalidMap,
    NotRam,
    Ram(u64),
}

pub fn map_valid(low: u64, high: u64) -> bool {
    low >= 1 && low <= LOW_MAXIMUM && high <= HIGH_MAXIMUM
}

/// 1 for low RAM, 2 for high RAM, 0 for anything else. The kernel adds
/// without a bound; here a sum past 64 bits is past every region.
pub fn region(address: u64, length: u64, low: u64, high: u64) -> u8 {
    if length == 0 {
        return 0;
    }
    let Some(end) = address.checked_add(length) else {
        return 0;
    };
    if end <= low {
        1
    } else if address >= FOUR_GIB && end <= FOUR_GIB + high {
        2
    } else {
        0
    }
}

pub fn host_offset(address: u64, low: u64) -> u64 {
    if address < FOUR_GIB {
        address
    } else {
        low + (address - FOUR_GIB)
    }
}

pub fn decide(address: u64, length: u64, low: u64, high: u64) -> Decision {
    if !map_valid(low, high) {
        Decision::InvalidMap
    } else if region(address, length, low, high) == 0 {
        Decision::NotRam
    } else {
        Decision::Ram(host_offset(address, low))
    }
}
