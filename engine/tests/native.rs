//! The interpreter against the processor this test runs on.
//!
//! `single_instructions` generates one instruction at a time, runs it on the
//! host processor and in the interpreter from the same registers, flags and
//! memory, and compares everything the instruction defines. `compiled_code`
//! runs functions the Rust compiler built into this test binary, once
//! natively and once interpreted, and compares their results.
//!
//! The oracle is one processor model, the one this ran on. A flag the
//! manuals leave undefined is not compared.
#![cfg(target_arch = "x86_64")]

use holo_linux_engine::cpu::{Bus, Cpu, Kind, Trap, AF, CF, DF, OF, PF, SF, STATUS, ZF};
use std::arch::global_asm;

#[repr(C)]
struct Native {
    r: [u64; 16],
    flags: u64,
}

// rdi = *mut Native, rsi = code. Loads every register but rsp, calls the
// code, stores them back. Nothing between the call and pushfq changes flags.
global_asm!(
    ".globl hl_run_native",
    "hl_run_native:",
    "push rbx",
    "push rbp",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "push rdi",
    "push rsi",
    "mov rax, rdi",
    "push qword ptr [rax + 128]",
    "popfq",
    "mov rcx, [rax + 8]",
    "mov rdx, [rax + 16]",
    "mov rbx, [rax + 24]",
    "mov rbp, [rax + 40]",
    "mov rsi, [rax + 48]",
    "mov rdi, [rax + 56]",
    "mov r8, [rax + 64]",
    "mov r9, [rax + 72]",
    "mov r10, [rax + 80]",
    "mov r11, [rax + 88]",
    "mov r12, [rax + 96]",
    "mov r13, [rax + 104]",
    "mov r14, [rax + 112]",
    "mov r15, [rax + 120]",
    "mov rax, [rax]",
    "call qword ptr [rsp]",
    "xchg rax, [rsp + 8]",
    "mov [rax + 8], rcx",
    "mov [rax + 16], rdx",
    "mov [rax + 24], rbx",
    "mov [rax + 40], rbp",
    "mov [rax + 48], rsi",
    "mov [rax + 56], rdi",
    "mov [rax + 64], r8",
    "mov [rax + 72], r9",
    "mov [rax + 80], r10",
    "mov [rax + 88], r11",
    "mov [rax + 96], r12",
    "mov [rax + 104], r13",
    "mov [rax + 112], r14",
    "mov [rax + 120], r15",
    "pushfq",
    "pop qword ptr [rax + 128]",
    "mov rcx, [rsp + 8]",
    "mov [rax], rcx",
    "add rsp, 16",
    "cld",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbp",
    "pop rbx",
    "ret",
);

extern "sysv64" {
    fn hl_run_native(state: *mut Native, code: *const u8);
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(address: *mut u8, size: usize, kind: u32, protect: u32) -> *mut u8;
}

#[cfg(unix)]
extern "C" {
    fn mmap(address: *mut u8, size: usize, protect: i32, flags: i32, fd: i32, offset: i64) -> *mut u8;
}

fn executable_page() -> *mut u8 {
    #[cfg(windows)]
    let p = unsafe { VirtualAlloc(std::ptr::null_mut(), 4096, 0x3000, 0x40) };
    #[cfg(unix)]
    let p = unsafe { mmap(std::ptr::null_mut(), 4096, 7, 0x22, -1, 0) };
    assert!(!p.is_null() && p as isize != -1, "no executable page");
    p
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }
    /// Values that sit on the edges arithmetic breaks at, as often as not.
    fn value(&mut self) -> u64 {
        const EDGES: [u64; 12] = [
            0,
            1,
            2,
            0x7f,
            0x80,
            0xff,
            0x7fff,
            0x8000,
            0x7fff_ffff,
            0x8000_0000,
            0x7fff_ffff_ffff_ffff,
            0x8000_0000_0000_0000,
        ];
        match self.below(4) {
            0 => self.pick(&EDGES),
            1 => self.pick(&EDGES).wrapping_neg(),
            2 => self.next() & 0xff,
            _ => self.next(),
        }
    }
}

struct Scratch {
    code_at: u64,
    code: Vec<u8>,
    data_at: u64,
    data: [u8; 256],
}

impl Scratch {
    fn slot(&mut self, address: u64, size: u8) -> Result<&mut [u8], Trap> {
        let fault = Trap::PageFault { address, code: 0 };
        let off = address.wrapping_sub(self.data_at);
        if off.checked_add(size as u64).is_some_and(|end| end <= 256) {
            return Ok(&mut self.data[off as usize..off as usize + size as usize]);
        }
        let off = address.wrapping_sub(self.code_at);
        if off.checked_add(size as u64).is_some_and(|end| end <= self.code.len() as u64) {
            return Ok(&mut self.code[off as usize..off as usize + size as usize]);
        }
        Err(fault)
    }
}

impl Bus for Scratch {
    fn read(&mut self, address: u64, size: u8, _: Kind) -> Result<u64, Trap> {
        let mut b = [0u8; 8];
        b[..size as usize].copy_from_slice(self.slot(address, size)?);
        Ok(u64::from_le_bytes(b))
    }
    fn write(&mut self, address: u64, size: u8, value: u64) -> Result<(), Trap> {
        self.slot(address, size)?.copy_from_slice(&value.to_le_bytes()[..size as usize]);
        Ok(())
    }
}

/// One generated instruction.
struct Case {
    bytes: Vec<u8>,
    /// The flags the instruction defines, to compare.
    flags: u64,
}

struct Gen<'a> {
    rng: &'a mut Rng,
    r: &'a mut [u64; 16],
    data_at: u64,
}

const ALL: u64 = STATUS;
const NO_AF: u64 = STATUS & !AF;

impl Gen<'_> {
    /// An operand size: 1 only where the opcode has a byte form.
    fn size(&mut self, byte: bool) -> u8 {
        if byte {
            self.rng.pick(&[1, 2, 4, 8])
        } else {
            self.rng.pick(&[2, 4, 8])
        }
    }

    /// Prefixes, opcode and ModRM for `opcode` at size `sz`, with the reg
    /// field `group` when given. Never names rsp, and a memory operand is
    /// the scratch buffer.
    fn encode(&mut self, lead: &[u8], opcode: &[u8], sz: u8, group: Option<u8>, memory: bool) -> Vec<u8> {
        let rex_wanted = sz == 8 || self.rng.below(2) == 1;
        let high = |g: &mut Self| if rex_wanted { g.rng.below(2) as u8 } else { 0 };
        let low = |g: &mut Self| loop {
            let n = g.rng.below(8) as u8;
            if n != 4 || (sz == 1 && !rex_wanted) {
                return n;
            }
        };
        let (reg_hi, reg_lo) = match group {
            Some(n) => (0, n),
            None => (high(self), low(self)),
        };
        let mut tail = Vec::new();
        let (rm_hi, modrm) = if memory {
            let hi = high(self);
            self.r[3 + 8 * hi as usize] = self.data_at + 128;
            tail.push((self.rng.below(200) as i64 - 100) as u8);
            (hi, 0x40 | (reg_lo << 3) | 3)
        } else {
            let hi = high(self);
            (hi, 0xc0 | (reg_lo << 3) | low(self))
        };
        let mut out = Vec::new();
        if sz == 2 {
            out.push(0x66);
        }
        out.extend_from_slice(lead);
        if rex_wanted {
            out.push(0x40 | ((sz == 8) as u8) << 3 | reg_hi << 2 | rm_hi);
        }
        out.extend_from_slice(opcode);
        out.push(modrm);
        out.extend(tail);
        out
    }

    fn immediate(&mut self, out: &mut Vec<u8>, n: u8) {
        let v = self.rng.value().to_le_bytes();
        out.extend_from_slice(&v[..n as usize]);
    }

    fn maybe_memory(&mut self) -> bool {
        self.rng.below(3) == 0
    }

    fn case(&mut self) -> Case {
        let mem = self.maybe_memory();
        match self.rng.below(22) {
            0 => {
                let aop = self.rng.below(8) as u8;
                let form = self.rng.below(4) as u8;
                let sz = if form & 1 == 0 { 1 } else { self.size(false) };
                let bytes = self.encode(&[], &[aop << 3 | form], sz, None, mem);
                Case { bytes, flags: logic_mask(aop) }
            }
            1 => {
                let aop = self.rng.below(8) as u8;
                let sz = self.size(true);
                let mut bytes = Vec::new();
                if sz == 2 {
                    bytes.push(0x66);
                }
                if sz == 8 {
                    bytes.push(0x48);
                }
                bytes.push(aop << 3 | if sz == 1 { 4 } else { 5 });
                self.immediate(&mut bytes, sz.min(4));
                Case { bytes, flags: logic_mask(aop) }
            }
            2 => {
                let aop = self.rng.below(8) as u8;
                let op = self.rng.pick(&[0x80u8, 0x81, 0x83]);
                let sz = if op == 0x80 { 1 } else { self.size(false) };
                let mut bytes = self.encode(&[], &[op], sz, Some(aop), mem);
                self.immediate(&mut bytes, if op == 0x81 { sz.min(4) } else { 1 });
                Case { bytes, flags: logic_mask(aop) }
            }
            3 => {
                let sz = self.size(true);
                let bytes = self.encode(&[], &[if sz == 1 { 0x84 } else { 0x85 }], sz, None, mem);
                Case { bytes, flags: NO_AF }
            }
            4 => {
                let sz = self.size(true);
                let mut bytes = self.encode(&[], &[if sz == 1 { 0xf6 } else { 0xf7 }], sz, Some(0), mem);
                self.immediate(&mut bytes, sz.min(4));
                Case { bytes, flags: NO_AF }
            }
            5 => {
                let op = self.rng.pick(&[0x88u8, 0x89, 0x8a, 0x8b, 0x86, 0x87]);
                let sz = if op & 1 == 0 { 1 } else { self.size(false) };
                Case { bytes: self.encode(&[], &[op], sz, None, mem), flags: ALL }
            }
            6 => {
                let sz = self.size(true);
                let mut bytes = self.encode(&[], &[if sz == 1 { 0xc6 } else { 0xc7 }], sz, Some(0), mem);
                self.immediate(&mut bytes, sz.min(4));
                Case { bytes, flags: ALL }
            }
            7 => {
                let op = self.rng.pick(&[0xb6u8, 0xb7, 0xbe, 0xbf]);
                let sz = self.size(false);
                Case { bytes: self.encode(&[], &[0x0f, op], sz, None, mem), flags: ALL }
            }
            8 => {
                let sz = self.rng.pick(&[4, 8]);
                Case { bytes: self.encode(&[], &[0x63], sz, None, mem), flags: ALL }
            }
            9 => {
                let sz = self.size(true);
                let g = self.rng.below(4) as u8;
                let op = if g < 2 { 0xfe } else { 0xf6 } | (sz != 1) as u8;
                let bytes = self.encode(&[], &[op], sz, Some(g), mem);
                Case { bytes, flags: ALL }
            }
            10 => {
                let sz = self.size(true);
                let g = self.rng.pick(&[4u8, 5]);
                let bytes = self.encode(&[], &[if sz == 1 { 0xf6 } else { 0xf7 }], sz, Some(g), mem);
                Case { bytes, flags: CF | OF }
            }
            11 => {
                let sz = self.size(false);
                let op = self.rng.pick(&[0xafu8, 0x69, 0x6b]);
                let mut bytes = match op {
                    0xaf => self.encode(&[], &[0x0f, 0xaf], sz, None, mem),
                    _ => self.encode(&[], &[op], sz, None, mem),
                };
                match op {
                    0x69 => self.immediate(&mut bytes, sz.min(4)),
                    0x6b => self.immediate(&mut bytes, 1),
                    _ => {}
                }
                Case { bytes, flags: CF | OF }
            }
            12 => {
                // DIV and IDIV by rcx, set up so the quotient fits.
                let sz = self.size(true);
                let signed = self.rng.below(2) == 1;
                let m = if sz == 8 { u64::MAX } else { (1u64 << (sz * 8)) - 1 };
                if self.r[1] & m == 0 || self.r[1] & m == m {
                    self.r[1] = 3;
                }
                let negative = signed && (self.r[0] >> (sz * 8 - 1)) & 1 == 1;
                let fill = if negative { u64::MAX } else { 0 };
                if sz == 1 {
                    self.r[0] = (self.r[0] & !0xff00) | (fill & 0xff00);
                } else {
                    self.r[2] = fill;
                }
                let mut bytes = Vec::new();
                if sz == 2 {
                    bytes.push(0x66);
                }
                if sz == 8 {
                    bytes.push(0x48);
                }
                bytes.push(if sz == 1 { 0xf6 } else { 0xf7 });
                bytes.push(0xc1 | if signed { 7 << 3 } else { 6 << 3 });
                Case { bytes, flags: 0 }
            }
            13 => {
                let sz = self.size(true);
                let kind = self.rng.pick(&[0u8, 1, 2, 3, 4, 5, 7]);
                let by = self.rng.below(3);
                let op = [0xc0u8, 0xd0, 0xd2][by as usize] | (sz != 1) as u8;
                let mut bytes = self.encode(&[], &[op], sz, Some(kind), mem);
                let raw = match by {
                    0 => {
                        let c = self.rng.pick(&[0u8, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64]);
                        bytes.push(c);
                        c as u64
                    }
                    1 => 1,
                    _ => self.r[1],
                };
                let bits = sz as u64 * 8;
                let c = raw & if sz == 8 { 63 } else { 31 };
                let mut flags = if c == 0 {
                    ALL
                } else if kind < 4 {
                    CF | SF | ZF | PF | AF
                } else {
                    CF | SF | ZF | PF
                };
                if c == 1 {
                    flags |= OF;
                }
                if c > bits && kind >= 4 {
                    flags &= !CF;
                }
                Case { bytes, flags }
            }
            14 => {
                let cc = self.rng.below(16) as u8;
                if self.rng.below(2) == 0 {
                    Case { bytes: self.encode(&[], &[0x0f, 0x90 | cc], 1, Some(0), mem), flags: ALL }
                } else {
                    let sz = self.size(false);
                    Case { bytes: self.encode(&[], &[0x0f, 0x40 | cc], sz, None, mem), flags: ALL }
                }
            }
            15 => {
                let sz = self.size(false);
                if self.rng.below(2) == 0 {
                    let op = self.rng.pick(&[0xa3u8, 0xab, 0xb3, 0xbb]);
                    Case { bytes: self.encode(&[], &[0x0f, op], sz, None, false), flags: CF }
                } else {
                    let g = 4 + self.rng.below(4) as u8;
                    let mut bytes = self.encode(&[], &[0x0f, 0xba], sz, Some(g), mem);
                    bytes.push(self.rng.below(64) as u8);
                    Case { bytes, flags: CF }
                }
            }
            16 => {
                let sz = self.size(false);
                let op = self.rng.pick(&[0xbcu8, 0xbd]);
                if self.rng.below(2) == 0 {
                    Case { bytes: self.encode(&[], &[0x0f, op], sz, None, mem), flags: ZF }
                } else {
                    Case { bytes: self.encode(&[0xf3], &[0x0f, op], sz, None, mem), flags: CF | ZF }
                }
            }
            17 => {
                let sz = self.size(false);
                Case { bytes: self.encode(&[0xf3], &[0x0f, 0xb8], sz, None, mem), flags: ALL }
            }
            18 => {
                let sz = self.size(true);
                let op = self.rng.pick(&[0xc0u8, 0xb0]) | (sz != 1) as u8;
                Case { bytes: self.encode(&[], &[0x0f, op], sz, None, mem), flags: ALL }
            }
            19 => {
                let sz = self.rng.pick(&[4u8, 8]);
                let left = self.rng.below(2) == 0;
                let by_cl = self.rng.below(2) == 0;
                let op = if left { 0xa4 } else { 0xac } | by_cl as u8;
                let mut bytes = self.encode(&[], &[0x0f, op], sz, None, mem);
                let raw = if by_cl {
                    self.r[1]
                } else {
                    let c = self.rng.below(64) as u8;
                    bytes.push(c);
                    c as u64
                };
                let c = raw & if sz == 8 { 63 } else { 31 };
                let mut flags = if c == 0 { ALL } else { CF | SF | ZF | PF };
                if c == 1 {
                    flags |= OF;
                }
                Case { bytes, flags }
            }
            20 => {
                // Instructions with no operand to choose, or one register.
                let sz = self.size(false);
                let extended = self.rng.below(2) as u8;
                let mut bytes = Vec::new();
                match self.rng.below(4) {
                    0 => {
                        // CBW and CWD at each size.
                        if sz == 2 {
                            bytes.push(0x66);
                        }
                        if sz == 8 {
                            bytes.push(0x48);
                        }
                        bytes.push(self.rng.pick(&[0x98u8, 0x99]));
                    }
                    1 => bytes.push(self.rng.pick(&[0x9eu8, 0x9f, 0xf5, 0xf8, 0xf9, 0x90])),
                    2 => {
                        // XCHG with the accumulator; never rsp.
                        if sz == 2 {
                            bytes.push(0x66);
                        }
                        if sz == 8 || extended == 1 {
                            bytes.push(0x40 | ((sz == 8) as u8) << 3 | extended);
                        }
                        bytes.push(self.rng.pick(&[0x91u8, 0x92, 0x93, 0x95, 0x96, 0x97]));
                    }
                    _ => {
                        // BSWAP, 32 and 64 bits.
                        let wide = self.rng.below(2) as u8;
                        if wide == 1 || extended == 1 {
                            bytes.push(0x40 | wide << 3 | extended);
                        }
                        bytes.push(0x0f);
                        bytes.push(self.rng.pick(&[0xc8u8, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf]));
                    }
                }
                Case { bytes, flags: ALL }
            }
            _ => {
                // String instructions over the scratch buffer.
                let sz = self.size(true);
                let op = self.rng.pick(&[0xa4u8, 0xaa, 0xac, 0xa6, 0xae]) | (sz != 1) as u8;
                self.r[6] = self.data_at + 16;
                self.r[7] = self.data_at + 128;
                self.r[1] = self.rng.below(6);
                let mut bytes = Vec::new();
                if sz == 2 {
                    bytes.push(0x66);
                }
                let compares = op & 0xfe == 0xa6 || op & 0xfe == 0xae;
                match self.rng.below(3) {
                    0 => bytes.push(0xf3),
                    1 if compares => bytes.push(0xf2),
                    _ => {}
                }
                if sz == 8 {
                    bytes.push(0x48);
                }
                bytes.push(op);
                Case { bytes, flags: ALL }
            }
        }
    }
}

fn logic_mask(aop: u8) -> u64 {
    if matches!(aop, 1 | 4 | 6) {
        NO_AF
    } else {
        ALL
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn single_instructions() {
    const CASES: usize = 400_000;
    let page = executable_page();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut data = Box::new([0u8; 256]);
    let data_at = data.as_ptr() as u64;
    let mut seen = std::collections::BTreeMap::<u8, usize>::new();

    for case_number in 0..CASES {
        let mut r = [0u64; 16];
        for v in r.iter_mut() {
            *v = rng.value();
        }
        for b in data.iter_mut() {
            *b = rng.next() as u8;
        }
        let flags_in = (rng.next() & STATUS) | 0x202;
        let case = Gen { rng: &mut rng, r: &mut r, data_at }.case();
        *seen.entry(case.bytes[0]).or_default() += 1;

        let mut bus = Scratch { code_at: page as u64, code: case.bytes.clone(), data_at, data: *data };
        let mut cpu = Cpu::new();
        cpu.r = r;
        cpu.rflags = flags_in;
        cpu.rip = page as u64;
        let end = page as u64 + case.bytes.len() as u64;
        let mut steps = 0;
        while cpu.rip != end {
            if let Err(trap) = cpu.step(&mut bus) {
                panic!("case {case_number}: {} trapped: {trap:?}", hex(&case.bytes));
            }
            steps += 1;
            assert!(steps <= 64, "case {case_number}: {} never ended", hex(&case.bytes));
        }

        let mut native = Native { r, flags: flags_in };
        unsafe {
            std::ptr::copy_nonoverlapping(case.bytes.as_ptr(), page, case.bytes.len());
            *page.add(case.bytes.len()) = 0xc3;
            hl_run_native(&mut native, page);
        }

        let context = || {
            format!(
                "case {case_number}: {}\n  in  r={r:x?} flags={flags_in:x}\n  cpu r={:x?} flags={:x}\n  got r={:x?} flags={:x}",
                hex(&case.bytes),
                native.r,
                native.flags,
                cpu.r,
                cpu.rflags
            )
        };
        for n in 0..16 {
            if n != 4 {
                assert!(cpu.r[n] == native.r[n], "register {n} differs\n{}", context());
            }
        }
        assert!(
            (cpu.rflags ^ native.flags) & case.flags == 0,
            "flags differ in {:x}\n{}",
            (cpu.rflags ^ native.flags) & case.flags,
            context()
        );
        assert!(bus.data == *data, "memory differs\n{}", context());
        assert!(native.flags & DF == 0);
    }
    println!("{CASES} instructions agreed with this processor; {} distinct first bytes", seen.len());
}

/// All of this process's memory, as it is.
struct Process;

impl Bus for Process {
    fn read(&mut self, address: u64, size: u8, _: Kind) -> Result<u64, Trap> {
        let mut b = [0u8; 8];
        unsafe { std::ptr::copy_nonoverlapping(address as *const u8, b.as_mut_ptr(), size as usize) };
        Ok(u64::from_le_bytes(b))
    }
    fn write(&mut self, address: u64, size: u8, value: u64) -> Result<(), Trap> {
        unsafe { std::ptr::copy_nonoverlapping(value.to_le_bytes().as_ptr(), address as *mut u8, size as usize) };
        Ok(())
    }
}

#[inline(never)]
extern "sysv64" fn fnv(data: *const u8, length: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut i = 0;
    while i < length {
        h ^= unsafe { *data.add(i as usize) } as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    h
}

#[inline(never)]
extern "sysv64" fn fib(n: u64, _: u64) -> u64 {
    if n < 2 {
        n
    } else {
        fib(n - 1, 0).wrapping_add(fib(n - 2, 0))
    }
}

#[inline(never)]
extern "sysv64" fn sort(data: *mut u32, length: u64) -> u64 {
    let mut i = 1;
    while i < length {
        let mut j = i;
        unsafe {
            while j > 0 && *data.add(j as usize - 1) > *data.add(j as usize) {
                let t = *data.add(j as usize);
                *data.add(j as usize) = *data.add(j as usize - 1);
                *data.add(j as usize - 1) = t;
                j -= 1;
            }
        }
        i += 1;
    }
    let mut sum = 0u64;
    let mut k = 0;
    while k < length {
        sum = sum.rotate_left(5) ^ unsafe { *data.add(k as usize) } as u64;
        k += 1;
    }
    sum
}

#[inline(never)]
extern "sysv64" fn modpow(base: u64, exponent: u64) -> u64 {
    let modulus = 1_000_000_007u64;
    let mut result = 1u64;
    let mut b = base % modulus;
    let mut e = exponent;
    while e > 0 {
        if e & 1 == 1 {
            result = ((result as u128 * b as u128) % modulus as u128) as u64;
        }
        b = ((b as u128 * b as u128) % modulus as u128) as u64;
        e >>= 1;
    }
    result ^ (base as i64 / 7) as u64 ^ (exponent.leading_zeros() as u64)
}

/// Run a compiled function in the interpreter, on its own stack, and give
/// its result and the number of instructions it took.
fn interpret(function: extern "sysv64" fn(u64, u64) -> u64, a: u64, b: u64) -> (u64, u64) {
    const RETURN: u64 = 0x0dea_d000;
    let mut stack = vec![0u64; 1 << 16];
    let top = unsafe { stack.as_mut_ptr().add(stack.len() - 16) } as u64;
    let mut cpu = Cpu::new();
    cpu.r[7] = a;
    cpu.r[6] = b;
    cpu.r[4] = top;
    unsafe { *(top as *mut u64) = RETURN };
    cpu.rip = function as usize as u64;
    let mut steps = 0u64;
    while cpu.rip != RETURN {
        if let Err(trap) = cpu.step(&mut Process) {
            panic!("trapped after {steps} instructions: {trap:x?}");
        }
        steps += 1;
        assert!(steps < 200_000_000, "did not return");
    }
    (cpu.r[0], steps)
}

#[test]
fn compiled_code() {
    let mut total = 0;
    let text: Vec<u8> = (0..5000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    let run = unsafe { std::mem::transmute::<_, extern "sysv64" fn(u64, u64) -> u64>(fnv as extern "sysv64" fn(*const u8, u64) -> u64) };
    let (got, steps) = interpret(run, text.as_ptr() as u64, text.len() as u64);
    assert_eq!(got, fnv(text.as_ptr(), text.len() as u64), "fnv");
    total += steps;

    let (got, steps) = interpret(fib, 22, 0);
    assert_eq!(got, fib(22, 0), "fib");
    total += steps;

    let seed: Vec<u32> = (0..300u32).map(|i| i.wrapping_mul(0x9e37_79b9) ^ (i << 7)).collect();
    let mut native = seed.clone();
    let mut emulated = seed.clone();
    let run = unsafe { std::mem::transmute::<_, extern "sysv64" fn(u64, u64) -> u64>(sort as extern "sysv64" fn(*mut u32, u64) -> u64) };
    let (got, steps) = interpret(run, emulated.as_mut_ptr() as u64, emulated.len() as u64);
    assert_eq!(got, sort(native.as_mut_ptr(), native.len() as u64), "sort");
    assert_eq!(emulated, native, "sorted memory");
    total += steps;

    for (base, exponent) in [(2u64, 10u64), (0xdead_beef_cafe_f00d, 0xffff_ffff_ffff_fff1), (7, 0)] {
        let (got, steps) = interpret(modpow, base, exponent);
        assert_eq!(got, modpow(base, exponent), "modpow");
        total += steps;
    }
    println!("{total} interpreted instructions of compiled code returned what the processor returned");
}
