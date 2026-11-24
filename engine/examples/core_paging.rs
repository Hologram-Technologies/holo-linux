//! Hologram's x86-64 core against the kernel's page-access rule.
//!
//! For every question the kernel answers that a guest can pose, this boots a
//! small guest in the core: it builds page tables with one test page of the
//! asked permissions, sets the asked control bits, and reads, writes or
//! fetches that page from ring 0 or ring 3. A page fault lands in a handler
//! that keeps the error code; an access that goes through runs into UD2.
//! The outcome is compared with `paging::Access`, the engine's copy of the
//! kernel rule, which `tests/kernel-diff.mjs` holds to the kernel holo.
//!
//! The core is driven only through its public interface. Not asked: implicit
//! supervisor accesses, and a no-execute bit with no-execute disabled, which
//! the kernel does not model (a processor faults on the reserved bit).
//!
//! Exit 1 when anything differed.

use hologram_emulator::emulator::x64::{Cpu, Halt};
use holo_linux_engine::paging::Access;
use std::collections::BTreeMap;

const PML4: u64 = 0x1000;
const PDPT: u64 = 0x2000;
const PD: u64 = 0x3000;
const PT: u64 = 0x4000;
const GDT: u64 = 0x5000;
const IDT: u64 = 0x6000;
const KERNEL: u64 = 0x7000;
const TABLES: u64 = 0x7800;
const KERNEL_STACK_TOP: u64 = 0x9000;
const USER: u64 = 0x9000;
const USER_STACK_TOP: u64 = 0xb000;
const TEST: u64 = 0xb000;
const TSS: u64 = 0xc000;
const HANDLERS: u64 = 0xd000;

const FAULTED: u64 = 0xfa17;
const WENT_THROUGH: u64 = 0x600d;

fn put64(cpu: &mut Cpu, at: u64, v: u64) {
    cpu.vv_ram_write(at, &v.to_le_bytes());
}

/// The instructions that make the access, ending in UD2.
fn access_code(a: &Access) -> Vec<u8> {
    let mut c = Vec::new();
    if a.fetch {
        c.extend_from_slice(&[0xb8]);
        c.extend_from_slice(&(TEST as u32).to_le_bytes());
        c.extend_from_slice(&[0xff, 0xe0]);
    } else {
        c.extend_from_slice(&[0x48, if a.write { 0x89 } else { 0x8b }, 0x04, 0x25]);
        c.extend_from_slice(&(TEST as u32).to_le_bytes());
    }
    c.extend_from_slice(&[0x0f, 0x0b]);
    c
}

/// What the core did with the access: "allowed", "fault N", or what went
/// wrong with the guest itself.
fn ask_core(a: &Access) -> String {
    let mut cpu = Cpu::new(4 << 20);

    // Page tables: the first 2 MiB, one to one. Upper levels allow
    // everything, so the leaf decides.
    put64(&mut cpu, PML4, PDPT | 7);
    put64(&mut cpu, PDPT, PD | 7);
    put64(&mut cpu, PD, PT | 7);
    for i in 0..512u64 {
        let at = i << 12;
        let flags = match at {
            USER => 5,
            0xa000 => 7,
            TEST => (a.present as u64) | (a.writable as u64) << 1 | (a.user as u64) << 2 | (a.nx as u64) << 63,
            _ => 3,
        };
        put64(&mut cpu, PT + i * 8, at | flags);
    }

    // Segments: kernel code and data, user data and code, and a task state
    // segment for the stack a ring 3 fault lands on.
    let gdt = [0, 0x0020_9a00_0000_0000, 0x0000_9200_0000_0000, 0x0000_f200_0000_0000, 0x0020_fa00_0000_0000, 0x0000_8900_0000_0067 | TSS << 16, 0];
    for (i, d) in gdt.iter().enumerate() {
        put64(&mut cpu, GDT + i as u64 * 8, *d);
    }
    put64(&mut cpu, TSS + 4, KERNEL_STACK_TOP);

    // Handlers: page fault, invalid opcode, general protection, anything else.
    let handlers: [(u64, &[u8]); 4] = [
        (HANDLERS, &[0x58, 0xb9, 0x17, 0xfa, 0, 0, 0xf4]),
        (HANDLERS + 0x10, &[0xb9, 0x0d, 0x60, 0, 0, 0xf4]),
        (HANDLERS + 0x20, &[0x58, 0xb9, 0x0d, 0x0b, 0, 0, 0xf4]),
        (HANDLERS + 0x30, &[0xb9, 0xad, 0x0b, 0, 0, 0xf4]),
    ];
    for (at, code) in handlers {
        cpu.vv_ram_write(at, code);
    }
    for vector in 0..32u64 {
        let handler = match vector {
            14 => HANDLERS,
            6 => HANDLERS + 0x10,
            13 => HANDLERS + 0x20,
            _ => HANDLERS + 0x30,
        };
        put64(&mut cpu, IDT + vector * 16, (handler & 0xffff) | 0x08 << 16 | 0x8e << 40 | (handler >> 16) << 48);
        put64(&mut cpu, IDT + vector * 16 + 8, handler >> 32);
    }
    let mut descriptors = Vec::new();
    descriptors.extend_from_slice(&(7u16 * 8 - 1).to_le_bytes());
    descriptors.extend_from_slice(&GDT.to_le_bytes());
    descriptors.extend_from_slice(&[0; 6]);
    descriptors.extend_from_slice(&(32u16 * 16 - 1).to_le_bytes());
    descriptors.extend_from_slice(&IDT.to_le_bytes());
    cpu.vv_ram_write(TABLES, &descriptors);

    cpu.vv_ram_write(TEST, &[0x0f, 0x0b]);
    cpu.vv_ram_write(USER, &access_code(a));

    let cr4 = 1u64 << 5 | (a.smep as u64) << 20 | (a.smap as u64) << 21;
    let efer = 1u32 << 8 | (a.nxe as u32) << 11;
    let cr0 = 1u64 | 1 << 31 | (a.wp as u64) << 16;
    let flags = 2u32 | (a.ac as u32) << 18;

    let mut k = vec![0xbc];
    k.extend_from_slice(&(KERNEL_STACK_TOP as u32).to_le_bytes());
    k.extend_from_slice(&[0x0f, 0x01, 0x14, 0x25]);
    k.extend_from_slice(&(TABLES as u32).to_le_bytes());
    k.extend_from_slice(&[0x0f, 0x01, 0x1c, 0x25]);
    k.extend_from_slice(&(TABLES as u32 + 16).to_le_bytes());
    k.extend_from_slice(&[0x66, 0xb8, 0x28, 0x00, 0x0f, 0x00, 0xd8]);
    k.extend_from_slice(&[0x48, 0xb8]);
    k.extend_from_slice(&cr4.to_le_bytes());
    k.extend_from_slice(&[0x0f, 0x22, 0xe0]);
    k.extend_from_slice(&[0xb9, 0x80, 0x00, 0x00, 0xc0, 0xb8]);
    k.extend_from_slice(&efer.to_le_bytes());
    k.extend_from_slice(&[0x31, 0xd2, 0x0f, 0x30]);
    k.push(0xb8);
    k.extend_from_slice(&(PML4 as u32).to_le_bytes());
    k.extend_from_slice(&[0x0f, 0x22, 0xd8]);
    k.extend_from_slice(&[0x48, 0xb8]);
    k.extend_from_slice(&cr0.to_le_bytes());
    k.extend_from_slice(&[0x0f, 0x22, 0xc0]);
    if a.user_mode {
        k.extend_from_slice(&[0x6a, 0x1b, 0x68]);
        k.extend_from_slice(&(USER_STACK_TOP as u32).to_le_bytes());
        k.push(0x68);
        k.extend_from_slice(&flags.to_le_bytes());
        k.extend_from_slice(&[0x6a, 0x23, 0x68]);
        k.extend_from_slice(&(USER as u32).to_le_bytes());
        k.extend_from_slice(&[0x48, 0xcf]);
    } else {
        k.push(0x68);
        k.extend_from_slice(&flags.to_le_bytes());
        k.push(0x9d);
        k.extend_from_slice(&access_code(a));
    }
    let kernel_end = KERNEL + k.len() as u64;
    cpu.load_at(KERNEL, &k);

    let through = |rip: u64| {
        // Stopped on the UD2 the access leads to: at the test page for a
        // fetch, else right after the access.
        let after = if a.user_mode { USER + access_code(a).len() as u64 } else { kernel_end };
        rip == TEST || rip == after - 2
    };
    match cpu.run(100_000) {
        Halt::Halted => match cpu.reg(1) {
            FAULTED => format!("fault {}", cpu.reg(0)),
            WENT_THROUGH => "allowed".into(),
            0xb0d => format!("general protection {:#x} instead", cpu.reg(0)),
            other => format!("guest stopped with {other:#x}"),
        },
        Halt::Undefined(rip) if through(rip) => "allowed".into(),
        other => format!("{other:x?}"),
    }
}

#[derive(Default)]
struct Group {
    count: usize,
    always: u32,
    ever: u32,
}

const NAMES: [&str; 12] = ["present", "writable", "user", "nx", "write", "fetch", "ring3", "WP", "NXE", "SMEP", "SMAP", "AC"];

fn main() {
    let mut asked = 0;
    let mut agreed = 0;
    let mut groups = BTreeMap::<String, Group>::new();
    for bits in 0..1u32 << 12 {
        let a = Access::from_bits(bits);
        if (a.write && a.fetch) || (a.nx && !a.nxe) {
            continue;
        }
        asked += 1;
        let expected = if a.allowed() { "allowed".to_string() } else { format!("fault {}", a.error_code()) };
        let got = ask_core(&a);
        if got == expected {
            agreed += 1;
            continue;
        }
        let g = groups.entry(format!("kernel {expected}, core {got}")).or_insert(Group { count: 0, always: u32::MAX, ever: 0 });
        g.count += 1;
        g.always &= bits;
        g.ever |= bits;
    }
    let names = |bits: u32| NAMES.iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, n)| *n).collect::<Vec<_>>().join(" ");
    println!("| Difference | Questions | Set in every one | Never set |");
    println!("| --- | --- | --- | --- |");
    for (what, g) in &groups {
        println!("| {what} | {} | {} | {} |", g.count, names(g.always), names(!g.ever & 0xfff));
    }
    println!();
    println!("{asked} questions: {agreed} agreed, {} differed.", asked - agreed);
    if agreed != asked {
        std::process::exit(1);
    }
}
