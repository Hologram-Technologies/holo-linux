//! The holo-linux engine. Nothing here is proved: the rules in `ram` and
//! `paging` restate the kernel's (`app/src/Kernel/`), and
//! `tests/kernel-diff.mjs` holds them to the built kernel holo.

pub mod cpu;
pub mod paging;
pub mod ram;

/// The kernel's RAM question, for the differential test. `u64::MAX` is
/// "invalid memory map", `u64::MAX - 1` is "not ram", anything else is the
/// host offset.
#[no_mangle]
pub extern "C" fn hl_ram(address: u64, length: u64, low: u64, high: u64) -> u64 {
    match ram::decide(address, length, low, high) {
        ram::Decision::InvalidMap => u64::MAX,
        ram::Decision::NotRam => u64::MAX - 1,
        ram::Decision::Ram(offset) => offset,
    }
}

/// The kernel's page question. Bit `i` of `flags` is the kernel request's
/// flag `i`. The answer is 256 for "allowed", else the fault's error code.
#[no_mangle]
pub extern "C" fn hl_page(flags: u32) -> u32 {
    let access = paging::Access::from_bits(flags);
    if access.allowed() {
        256
    } else {
        access.error_code()
    }
}
