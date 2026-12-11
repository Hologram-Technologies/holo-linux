//! Holds the vsock-addr unit's projected words to the documented behaviour of a
//! vsock address, stated here a second time, by hand, in plain Rust. Nothing
//! here is kernel code: the behaviour is the vsock(7) manual page's and the
//! comments of the public header linux/vm_sockets.h.
//!
//! The documented behaviour. An address has a family, a reserved number, a
//! port, a context id, a byte of flags and three bytes of fill. The family of
//! a vsock address is 40. 4294967295 means "any", for a port and for a context
//! id. One flag is defined, bit 0. A fresh address has the family, the two
//! numbers it was given, and zero everywhere else. An address is valid when it
//! is there, its family is 40 and no undefined flag is set; the answers
//! otherwise are the error numbers 14 (no address), 97 (another family) and 22
//! (an undefined flag), negated. An address is bound when its port is not
//! "any". Two addresses are the same when their context ids and their ports
//! are. An address handed in with a length is looked at only if the length is
//! at least the 16 bytes of an address; a shorter one is answered with -14.
//!
//! Compiled with `--cfg planted` the second statement is wrong in one place
//! (it takes two flags for defined), and this program must then fail.
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_cast_admits.rs"]
mod cast_admits;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_cast_verdict.rs"]
mod cast_verdict;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_fresh.rs"]
mod fresh;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_is_bound.rs"]
mod is_bound;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_same_address.rs"]
mod same_address;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_unbound.rs"]
mod unbound;
#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "vsock_addr_verdict.rs"]
mod verdict;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Address {
    family: u16,
    reserved: u16,
    port: u32,
    cid: u32,
    flags: u8,
    fill: [u8; 3],
}

const FAMILY: u16 = 40;
const ANY: u32 = u32::MAX;
const DEFINED_FLAGS: u8 = if cfg!(planted) { 0b11 } else { 0b01 };
const ADDRESS_BYTES: u64 = 16;
const NO_ADDRESS: i32 = -14;
const ANOTHER_FAMILY: i32 = -97;
const UNDEFINED_FLAG: i32 = -22;

fn documented_fresh(cid: u32, port: u32) -> Address {
    Address { family: FAMILY, reserved: 0, port, cid, flags: 0, fill: [0; 3] }
}

fn documented_verdict(address: Option<&Address>) -> i32 {
    match address {
        None => NO_ADDRESS,
        Some(address) if address.family != FAMILY => ANOTHER_FAMILY,
        Some(address) if address.flags & !DEFINED_FLAGS != 0 => UNDEFINED_FLAG,
        Some(_) => 0,
    }
}

fn documented_bound(address: &Address) -> bool {
    address.port != ANY
}

fn documented_same(address: &Address, other: &Address) -> bool {
    address.cid == other.cid && address.port == other.port
}

fn documented_cast(length: u64, address: Option<&Address>) -> (bool, i32) {
    if length < ADDRESS_BYTES {
        (false, NO_ADDRESS)
    } else {
        (true, documented_verdict(address))
    }
}

/// The address as a projected package spells the model's record.
macro_rules! give {
    ($package:ident, $a:expr) => {
        $package::Adt0::C0($a.family, $a.reserved, $a.port, $a.cid, $a.flags, $a.fill[0], $a.fill[1], $a.fill[2])
    };
}

/// A projected package's record as the address.
macro_rules! take {
    ($package:ident, $value:expr) => {{
        let $package::Adt0::C0(family, reserved, port, cid, flags, one, two, three) = $value;
        Address { family, reserved, port, cid, flags, fill: [one, two, three] }
    }};
}

struct Tally {
    compared: u64,
    differ: u64,
}

impl Tally {
    fn hold<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, got: T, want: T) {
        self.compared += 1;
        if got != want {
            if self.differ < 8 {
                println!("differs: {what}: the model {got:?}, documented {want:?}");
            }
            self.differ += 1;
        }
    }
}

fn main() {
    let mut numbers: Vec<u32> = vec![0, 1, 2, 3, 40, 1023, 1024, 5000, 0x7fff_ffff, 0x8000_0000, ANY - 1, ANY];
    let mut x: u32 = 0x1234_5678;
    for _ in 0..52 {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        numbers.push(x);
    }
    let families: [u16; 9] = [0, 1, 2, 39, 40, 41, 0x28ff, 0xff28, 0xffff];
    let fills: [[u8; 3]; 4] = [[0, 0, 0], [1, 0, 0], [0, 0, 0xff], [0xff, 0xff, 0xff]];
    let mut lengths: Vec<u64> = (0..=40).collect();
    lengths.extend([255, 256, 65_535, 1 << 31, 1 << 32, u64::MAX - 1, u64::MAX]);
    let mut t = Tally { compared: 0, differ: 0 };

    // A fresh address, and the unbound one, for every pair of numbers.
    for &cid in &numbers {
        for &port in &numbers {
            let fresh = take!(fresh, fresh::run(cid, port));
            t.hold("fresh", fresh, documented_fresh(cid, port));
            t.hold("a fresh address is valid", verdict::run(true, give!(verdict, fresh)), 0);
            t.hold("bound", is_bound::run(give!(is_bound, fresh)), port != ANY);
        }
    }
    let unbound = take!(unbound, unbound::run());
    t.hold("unbound", unbound, documented_fresh(ANY, ANY));

    // Valid or not, bound or not, and the cast: every family here, every flags byte, some fill.
    for &family in &families {
        for flags in 0..=255u8 {
            for &fill in &fills {
                for (index, &port) in numbers.iter().enumerate().step_by(7) {
                    let a = Address { family, reserved: (index as u16).wrapping_mul(0x1111), port, cid: numbers[numbers.len() - 1 - index], flags, fill };
                    t.hold("verdict", verdict::run(true, give!(verdict, a)), documented_verdict(Some(&a)));
                    t.hold("verdict, no address", verdict::run(false, give!(verdict, a)), documented_verdict(None));
                    t.hold("bound", is_bound::run(give!(is_bound, a)), documented_bound(&a));
                }
            }
            let a = Address { family, reserved: 0, port: 1024, cid: 3, flags, fill: [0; 3] };
            for &length in &lengths {
                let (admitted, answer) = documented_cast(length, Some(&a));
                t.hold("cast admits", cast_admits::run(length), admitted);
                t.hold("cast", cast_verdict::run(length, true, give!(cast_verdict, a)), answer);
                t.hold("cast, no address", cast_verdict::run(length, false, give!(cast_verdict, a)), documented_cast(length, None).1);
            }
        }
    }

    // The same or not: every pair of context ids with ports that agree and that do not, and
    // everything else in the two addresses different.
    for &cid in &numbers {
        for &other_cid in numbers.iter().chain([&cid]) {
            for (port, other_port) in [(1024u32, 1024u32), (1024, 1025), (ANY, ANY), (ANY, 0), (cid, other_cid), (other_cid, cid)] {
                let a = Address { family: FAMILY, reserved: 0, port, cid, flags: 0, fill: [0; 3] };
                let b = Address { family: 2, reserved: 7, port: other_port, cid: other_cid, flags: 0xff, fill: [9; 3] };
                t.hold("same", same_address::run(give!(same_address, a), give!(same_address, b)), documented_same(&a, &b));
                t.hold("same, turned round", same_address::run(give!(same_address, b), give!(same_address, a)), documented_same(&b, &a));
            }
        }
    }

    println!("answers compared with the documented behaviour: {}; differing: {}", t.compared, t.differ);
    if t.differ != 0 {
        std::process::exit(1);
    }
}
