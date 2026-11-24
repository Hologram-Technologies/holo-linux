//! The reference interpreter for x86-64 long mode: one instruction per
//! `step`, flags computed eagerly, nothing cached. It exists to be right;
//! the compiler that comes later is held to it.
//!
//! An instruction either completes or leaves the registers as they were, so
//! a fault can be delivered and the instruction run again. A repeated string
//! instruction runs one element per `step`.
//!
//! What is not here is refused with `Trap::Unimplemented`, never guessed.

pub const CF: u64 = 1;
pub const PF: u64 = 1 << 2;
pub const AF: u64 = 1 << 4;
pub const ZF: u64 = 1 << 6;
pub const SF: u64 = 1 << 7;
pub const TF: u64 = 1 << 8;
pub const IF: u64 = 1 << 9;
pub const DF: u64 = 1 << 10;
pub const OF: u64 = 1 << 11;
pub const STATUS: u64 = CF | PF | AF | ZF | SF | OF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Read,
    Write,
    Fetch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    PageFault { address: u64, code: u32 },
    General,
    DivideError,
    InvalidOpcode,
    Breakpoint,
    Halt,
    /// A gap in this interpreter, not a fault of the guest.
    Unimplemented { rip: u64, opcode: u32 },
}

/// Linear memory as the processor sees it. Paging and devices are behind it.
pub trait Bus {
    fn read(&mut self, address: u64, size: u8, kind: Kind) -> Result<u64, Trap>;
    fn write(&mut self, address: u64, size: u8, value: u64) -> Result<(), Trap>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cpu {
    pub r: [u64; 16],
    pub rip: u64,
    pub rflags: u64,
    pub fs_base: u64,
    pub gs_base: u64,
    pub xmm: [u128; 16],
}

impl Default for Cpu {
    fn default() -> Self {
        Cpu { r: [0; 16], rip: 0, rflags: 2, fs_base: 0, gs_base: 0, xmm: [0; 16] }
    }
}

struct D {
    ip: u64,
    rex: u8,
    has_rex: bool,
    osz: u8,
    p66: bool,
    a32: bool,
    seg: u8,
    rep: u8,
    modrm: u8,
    mem: bool,
    ea: u64,
    riprel: bool,
}

type R<T> = Result<T, Trap>;

#[inline]
fn mask(sz: u8) -> u64 {
    if sz == 8 {
        u64::MAX
    } else {
        (1u64 << (sz * 8)) - 1
    }
}

#[inline]
fn sext(v: u64, sz: u8) -> u64 {
    let sh = 64 - (sz as u32) * 8;
    (((v << sh) as i64) >> sh) as u64
}

#[inline]
fn msb(v: u64, sz: u8) -> u64 {
    (v >> (sz * 8 - 1)) & 1
}

fn szp(r: u64, sz: u8) -> u64 {
    let r = r & mask(sz);
    let mut f = 0;
    if r == 0 {
        f |= ZF;
    }
    if msb(r, sz) == 1 {
        f |= SF;
    }
    if (r as u8).count_ones() % 2 == 0 {
        f |= PF;
    }
    f
}

/// ADD OR ADC SBB AND SUB XOR CMP, as the opcode numbers them.
fn alu(op: u8, a: u64, b: u64, sz: u8, fl: u64) -> (u64, u64) {
    let m = mask(sz);
    let (a, b) = (a & m, b & m);
    let cin = fl & CF;
    let mut f = fl & !STATUS;
    let r = match op {
        0 | 2 => {
            let c = if op == 2 { cin } else { 0 };
            let wide = a as u128 + b as u128 + c as u128;
            let r = wide as u64 & m;
            if wide > m as u128 {
                f |= CF;
            }
            if msb((a ^ r) & (b ^ r), sz) == 1 {
                f |= OF;
            }
            f |= (a ^ b ^ r) & AF;
            r
        }
        3 | 5 | 7 => {
            let c = if op == 3 { cin } else { 0 };
            let r = a.wrapping_sub(b).wrapping_sub(c) & m;
            if (a as u128) < b as u128 + c as u128 {
                f |= CF;
            }
            if msb((a ^ b) & (a ^ r), sz) == 1 {
                f |= OF;
            }
            f |= (a ^ b ^ r) & AF;
            r
        }
        1 => a | b,
        4 => a & b,
        _ => a ^ b,
    };
    (r, f | szp(r, sz))
}

fn incdec(a: u64, dec: bool, sz: u8, fl: u64) -> (u64, u64) {
    let (r, f) = alu(if dec { 5 } else { 0 }, a, 1, sz, fl);
    (r, (f & !CF) | (fl & CF))
}

/// ROL ROR RCL RCR SHL SHR SAL SAR, as the opcode numbers them.
fn shift(kind: u8, a: u64, count: u64, sz: u8, fl: u64) -> (u64, u64) {
    let bits = sz as u32 * 8;
    let m = mask(sz);
    let a = a & m;
    let c = (count & if sz == 8 { 63 } else { 31 }) as u32;
    if c == 0 {
        return (a, fl);
    }
    let top = |v: u64| (v >> (bits - 1)) & 1;
    let mut cf = fl & CF;
    let of;
    let r;
    let rotate = kind < 4;
    match kind {
        0 => {
            let n = c % bits;
            r = if n == 0 { a } else { ((a << n) | (a >> (bits - n))) & m };
            cf = r & 1;
            of = top(r) ^ cf;
        }
        1 => {
            let n = c % bits;
            r = if n == 0 { a } else { ((a >> n) | (a << (bits - n))) & m };
            cf = top(r);
            of = top(r) ^ ((r >> (bits - 2)) & 1);
        }
        2 => {
            let mut v = a;
            for _ in 0..c % (bits + 1) {
                let out = top(v);
                v = ((v << 1) | cf) & m;
                cf = out;
            }
            r = v;
            of = top(r) ^ cf;
        }
        3 => {
            let mut v = a;
            for _ in 0..c % (bits + 1) {
                let out = v & 1;
                v = (v >> 1) | (cf << (bits - 1));
                cf = out;
            }
            r = v;
            of = top(r) ^ ((r >> (bits - 2)) & 1);
        }
        5 => {
            if c > bits {
                r = 0;
                cf = 0;
            } else {
                cf = (a >> (c - 1)) & 1;
                r = if c == bits { 0 } else { a >> c };
            }
            of = top(a);
        }
        7 => {
            let s = sext(a, sz) as i64;
            r = (s >> c.min(63)) as u64 & m;
            cf = if c >= bits { top(a) } else { (a >> (c - 1)) & 1 };
            of = 0;
        }
        _ => {
            if c > bits {
                r = 0;
                cf = 0;
            } else {
                cf = (a >> (bits - c)) & 1;
                r = if c == bits { 0 } else { (a << c) & m };
            }
            of = top(r) ^ cf;
        }
    }
    let mut f = fl & !(CF | OF);
    f |= cf | (of << 11);
    if !rotate {
        f = (f & !(ZF | SF | PF)) | szp(r, sz);
    }
    (r, f)
}

/// SHLD when `left`, else SHRD. A count of the operand's width or more is
/// left as the processor leaves it undefined: nothing changes.
fn shift_double(left: bool, a: u64, b: u64, count: u64, sz: u8, fl: u64) -> (u64, u64) {
    let bits = sz as u32 * 8;
    let m = mask(sz);
    let (a, b) = (a & m, b & m);
    let c = (count & if sz == 8 { 63 } else { 31 }) as u32;
    if c == 0 || c >= bits {
        return (a, fl);
    }
    let (r, cf) = if left {
        (((a << c) | (b >> (bits - c))) & m, (a >> (bits - c)) & 1)
    } else {
        (((a >> c) | (b << (bits - c))) & m, (a >> (c - 1)) & 1)
    };
    let of = msb(r, sz) ^ msb(a, sz);
    let f = (fl & !(STATUS & !AF)) | cf | (of << 11) | szp(r, sz);
    (r, f)
}

fn imul(a: u64, b: u64, sz: u8, fl: u64) -> (u64, u64) {
    let full = (sext(a, sz) as i64 as i128) * (sext(b, sz) as i64 as i128);
    let r = full as u64 & mask(sz);
    let mut f = fl & !(CF | OF);
    if sext(r, sz) as i64 as i128 != full {
        f |= CF | OF;
    }
    (r, f)
}

impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }

    fn cond(&self, c: u8) -> bool {
        let f = self.rflags;
        let on = |b: u64| f & b != 0;
        let v = match c >> 1 {
            0 => on(OF),
            1 => on(CF),
            2 => on(ZF),
            3 => on(CF) || on(ZF),
            4 => on(SF),
            5 => on(PF),
            6 => on(SF) != on(OF),
            _ => on(ZF) || on(SF) != on(OF),
        };
        v != (c & 1 == 1)
    }

    fn f8<B: Bus>(&mut self, bus: &mut B, d: &mut D) -> R<u8> {
        let v = bus.read(d.ip, 1, Kind::Fetch)?;
        d.ip = d.ip.wrapping_add(1);
        Ok(v as u8)
    }

    /// An immediate of `n` bytes, sign-extended.
    fn imm<B: Bus>(&mut self, bus: &mut B, d: &mut D, n: u8) -> R<u64> {
        let v = bus.read(d.ip, n, Kind::Fetch)?;
        d.ip = d.ip.wrapping_add(n as u64);
        Ok(sext(v, n))
    }

    fn modrm<B: Bus>(&mut self, bus: &mut B, d: &mut D) -> R<()> {
        let m = self.f8(bus, d)?;
        d.modrm = m;
        let md = m >> 6;
        let rm = m & 7;
        if md == 3 {
            d.mem = false;
            return Ok(());
        }
        d.mem = true;
        let mut ea;
        if rm == 4 {
            let sib = self.f8(bus, d)?;
            let index = ((sib >> 3) & 7) | ((d.rex & 2) << 2);
            let base = (sib & 7) | ((d.rex & 1) << 3);
            ea = if index != 4 { self.r[index as usize] << (sib >> 6) } else { 0 };
            if sib & 7 == 5 && md == 0 {
                ea = ea.wrapping_add(self.imm(bus, d, 4)?);
            } else {
                ea = ea.wrapping_add(self.r[base as usize]);
            }
        } else if rm == 5 && md == 0 {
            ea = self.imm(bus, d, 4)?;
            d.riprel = true;
        } else {
            ea = self.r[(rm | ((d.rex & 1) << 3)) as usize];
        }
        if md == 1 {
            ea = ea.wrapping_add(self.imm(bus, d, 1)?);
        } else if md == 2 {
            ea = ea.wrapping_add(self.imm(bus, d, 4)?);
        }
        d.ea = ea;
        Ok(())
    }

    /// The offset an operand names, before its segment. An address relative
    /// to RIP is relative to the end of the instruction, so every immediate
    /// is fetched before this is asked.
    fn offset(&self, d: &D) -> u64 {
        let mut a = d.ea;
        if d.riprel {
            a = a.wrapping_add(d.ip);
        }
        if d.a32 {
            a &= 0xffff_ffff;
        }
        a
    }

    fn seg_base(&self, d: &D) -> u64 {
        match d.seg {
            1 => self.fs_base,
            2 => self.gs_base,
            _ => 0,
        }
    }

    fn ea(&self, d: &D) -> u64 {
        self.offset(d).wrapping_add(self.seg_base(d))
    }

    fn reg(d: &D) -> u8 {
        ((d.modrm >> 3) & 7) | ((d.rex & 4) << 1)
    }

    fn rm(d: &D) -> u8 {
        (d.modrm & 7) | ((d.rex & 1) << 3)
    }

    fn gr(&self, d: &D, n: u8, sz: u8) -> u64 {
        if sz == 1 && !d.has_rex && (4..8).contains(&n) {
            (self.r[n as usize - 4] >> 8) & 0xff
        } else {
            self.r[n as usize] & mask(sz)
        }
    }

    fn sr(&mut self, d: &D, n: u8, sz: u8, v: u64) {
        if sz == 1 && !d.has_rex && (4..8).contains(&n) {
            let r = &mut self.r[n as usize - 4];
            *r = (*r & !0xff00) | ((v & 0xff) << 8);
            return;
        }
        let r = &mut self.r[n as usize];
        match sz {
            1 => *r = (*r & !0xff) | (v & 0xff),
            2 => *r = (*r & !0xffff) | (v & 0xffff),
            4 => *r = v & 0xffff_ffff,
            _ => *r = v,
        }
    }

    fn rrm<B: Bus>(&mut self, bus: &mut B, d: &D, sz: u8) -> R<u64> {
        if d.mem {
            bus.read(self.ea(d), sz, Kind::Read)
        } else {
            Ok(self.gr(d, Self::rm(d), sz))
        }
    }

    fn wrm<B: Bus>(&mut self, bus: &mut B, d: &D, sz: u8, v: u64) -> R<()> {
        if d.mem {
            bus.write(self.ea(d), sz, v & mask(sz))
        } else {
            self.sr(d, Self::rm(d), sz, v);
            Ok(())
        }
    }

    /// The 128-bit operand ModRM names.
    fn rx<B: Bus>(&mut self, bus: &mut B, d: &D) -> R<u128> {
        if d.mem {
            let at = self.ea(d);
            let low = bus.read(at, 8, Kind::Read)? as u128;
            let high = bus.read(at.wrapping_add(8), 8, Kind::Read)? as u128;
            Ok(low | high << 64)
        } else {
            Ok(self.xmm[Self::rm(d) as usize])
        }
    }

    fn wx<B: Bus>(&mut self, bus: &mut B, d: &D, v: u128) -> R<()> {
        if d.mem {
            let at = self.ea(d);
            bus.write(at, 8, v as u64)?;
            bus.write(at.wrapping_add(8), 8, (v >> 64) as u64)
        } else {
            self.xmm[Self::rm(d) as usize] = v;
            Ok(())
        }
    }

    fn push<B: Bus>(&mut self, bus: &mut B, v: u64) -> R<()> {
        let sp = self.r[4].wrapping_sub(8);
        bus.write(sp, 8, v)?;
        self.r[4] = sp;
        Ok(())
    }

    fn pop<B: Bus>(&mut self, bus: &mut B) -> R<u64> {
        let v = bus.read(self.r[4], 8, Kind::Read)?;
        self.r[4] = self.r[4].wrapping_add(8);
        Ok(v)
    }

    /// Run one instruction, or one element of a repeated string instruction.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> R<()> {
        let saved = (self.r, self.rflags);
        let mut d = D {
            ip: self.rip,
            rex: 0,
            has_rex: false,
            osz: 4,
            p66: false,
            a32: false,
            seg: 0,
            rep: 0,
            modrm: 0,
            mem: false,
            ea: 0,
            riprel: false,
        };
        match self.exec(bus, &mut d) {
            Ok(next) => {
                self.rip = next;
                Ok(())
            }
            Err(t) => {
                self.r = saved.0;
                self.rflags = saved.1;
                if t == Trap::Halt {
                    self.rip = d.ip;
                }
                Err(t)
            }
        }
    }

    /// The address of the next instruction.
    fn exec<B: Bus>(&mut self, bus: &mut B, d: &mut D) -> R<u64> {
        let op;
        loop {
            let b = self.f8(bus, d)?;
            match b {
                0x66 => {
                    d.osz = 2;
                    d.p66 = true;
                }
                0x67 => d.a32 = true,
                0x64 => d.seg = 1,
                0x65 => d.seg = 2,
                0x26 | 0x2e | 0x36 | 0x3e | 0xf0 => {}
                0xf2 => d.rep = 2,
                0xf3 => d.rep = 3,
                0x40..=0x4f => {
                    d.rex = b;
                    d.has_rex = true;
                    op = self.f8(bus, d)?;
                    break;
                }
                _ => {
                    op = b;
                    break;
                }
            }
        }
        if d.rex & 8 != 0 {
            d.osz = 8;
        }
        let sz = d.osz;
        let bsz = if op & 1 == 0 { 1 } else { sz };
        let iz = sz.min(4);
        let fl = self.rflags;
        let gone = Trap::Unimplemented { rip: self.rip, opcode: op as u32 };

        match op {
            0x00..=0x3f if op & 7 < 6 => {
                let aop = op >> 3;
                let form = op & 7;
                if form < 4 {
                    self.modrm(bus, d)?;
                    let reg = Self::reg(d);
                    if form < 2 {
                        let a = self.rrm(bus, d, bsz)?;
                        let (r, f) = alu(aop, a, self.gr(d, reg, bsz), bsz, fl);
                        if aop != 7 {
                            self.wrm(bus, d, bsz, r)?;
                        }
                        self.rflags = f;
                    } else {
                        let b = self.rrm(bus, d, bsz)?;
                        let (r, f) = alu(aop, self.gr(d, reg, bsz), b, bsz, fl);
                        if aop != 7 {
                            self.sr(d, reg, bsz, r);
                        }
                        self.rflags = f;
                    }
                } else {
                    let b = self.imm(bus, d, if bsz == 1 { 1 } else { iz })?;
                    let (r, f) = alu(aop, self.gr(d, 0, bsz), b, bsz, fl);
                    if aop != 7 {
                        self.sr(d, 0, bsz, r);
                    }
                    self.rflags = f;
                }
            }
            0x50..=0x57 => {
                let v = self.r[((op & 7) | ((d.rex & 1) << 3)) as usize];
                self.push(bus, v)?;
            }
            0x58..=0x5f => {
                let v = self.pop(bus)?;
                self.r[((op & 7) | ((d.rex & 1) << 3)) as usize] = v;
            }
            0x63 => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, 4)?;
                self.sr(d, Self::reg(d), sz, if sz == 8 { sext(v, 4) } else { v });
            }
            0x68 => {
                let v = self.imm(bus, d, 4)?;
                self.push(bus, v)?;
            }
            0x6a => {
                let v = self.imm(bus, d, 1)?;
                self.push(bus, v)?;
            }
            0x69 | 0x6b => {
                self.modrm(bus, d)?;
                let b = self.imm(bus, d, if op == 0x6b { 1 } else { iz })?;
                let a = self.rrm(bus, d, sz)?;
                let (r, f) = imul(a, b, sz, fl);
                self.sr(d, Self::reg(d), sz, r);
                self.rflags = f;
            }
            0x70..=0x7f => {
                let rel = self.imm(bus, d, 1)?;
                if self.cond(op & 15) {
                    return Ok(d.ip.wrapping_add(rel));
                }
            }
            0x80 | 0x81 | 0x83 => {
                self.modrm(bus, d)?;
                let b = self.imm(bus, d, if op == 0x81 { iz } else { 1 })?;
                let aop = (d.modrm >> 3) & 7;
                let a = self.rrm(bus, d, bsz)?;
                let (r, f) = alu(aop, a, b, bsz, fl);
                if aop != 7 {
                    self.wrm(bus, d, bsz, r)?;
                }
                self.rflags = f;
            }
            0x84 | 0x85 => {
                self.modrm(bus, d)?;
                let a = self.rrm(bus, d, bsz)?;
                self.rflags = alu(4, a, self.gr(d, Self::reg(d), bsz), bsz, fl).1;
            }
            0x86 | 0x87 => {
                self.modrm(bus, d)?;
                let a = self.rrm(bus, d, bsz)?;
                let b = self.gr(d, Self::reg(d), bsz);
                self.wrm(bus, d, bsz, b)?;
                self.sr(d, Self::reg(d), bsz, a);
            }
            0x88 | 0x89 => {
                self.modrm(bus, d)?;
                let v = self.gr(d, Self::reg(d), bsz);
                self.wrm(bus, d, bsz, v)?;
            }
            0x8a | 0x8b => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, bsz)?;
                self.sr(d, Self::reg(d), bsz, v);
            }
            0x8d => {
                self.modrm(bus, d)?;
                if !d.mem {
                    return Err(Trap::InvalidOpcode);
                }
                let v = self.offset(d);
                self.sr(d, Self::reg(d), sz, v);
            }
            0x8f => {
                self.modrm(bus, d)?;
                if (d.modrm >> 3) & 7 != 0 {
                    return Err(Trap::InvalidOpcode);
                }
                let v = self.pop(bus)?;
                self.wrm(bus, d, 8, v)?;
            }
            0x90..=0x97 => {
                let n = (op & 7) | ((d.rex & 1) << 3);
                if n != 0 {
                    let a = self.gr(d, 0, sz);
                    let b = self.gr(d, n, sz);
                    self.sr(d, 0, sz, b);
                    self.sr(d, n, sz, a);
                }
            }
            0x98 => {
                let v = sext(self.r[0], sz / 2);
                self.sr(d, 0, sz, v);
            }
            0x99 => {
                let v = if msb(self.r[0], sz) == 1 { u64::MAX } else { 0 };
                self.sr(d, 2, sz, v);
            }
            0x9c => self.push(bus, fl & 0x00fc_ffff)?,
            0x9d => {
                let v = self.pop(bus)?;
                let keep = STATUS | TF | IF | DF | 1 << 18 | 1 << 21;
                self.rflags = (fl & !keep) | (v & keep) | 2;
            }
            0x9e => {
                let low = SF | ZF | AF | PF | CF;
                self.rflags = (fl & !low) | ((self.r[0] >> 8) & low);
            }
            0x9f => {
                self.r[0] = (self.r[0] & !0xff00) | (((fl & (SF | ZF | AF | PF | CF)) | 2) << 8);
            }
            0xa8 | 0xa9 => {
                let b = self.imm(bus, d, if bsz == 1 { 1 } else { iz })?;
                self.rflags = alu(4, self.gr(d, 0, bsz), b, bsz, fl).1;
            }
            0xa4..=0xa7 | 0xaa..=0xaf => {
                if d.rep != 0 && self.count(d) == 0 {
                    return Ok(d.ip);
                }
                let step = if fl & DF != 0 { (bsz as u64).wrapping_neg() } else { bsz as u64 };
                let am = if d.a32 { 0xffff_ffff } else { u64::MAX };
                let src = (self.r[6] & am).wrapping_add(self.seg_base(d));
                let dst = self.r[7] & am;
                let mut compared = false;
                match op & 0xfe {
                    0xa4 => {
                        let v = bus.read(src, bsz, Kind::Read)?;
                        bus.write(dst, bsz, v)?;
                        self.advance(d, 6, step);
                        self.advance(d, 7, step);
                    }
                    0xa6 => {
                        let a = bus.read(src, bsz, Kind::Read)?;
                        let b = bus.read(dst, bsz, Kind::Read)?;
                        self.rflags = alu(7, a, b, bsz, fl).1;
                        self.advance(d, 6, step);
                        self.advance(d, 7, step);
                        compared = true;
                    }
                    0xaa => {
                        bus.write(dst, bsz, self.gr(d, 0, bsz))?;
                        self.advance(d, 7, step);
                    }
                    0xac => {
                        let v = bus.read(src, bsz, Kind::Read)?;
                        self.sr(d, 0, bsz, v);
                        self.advance(d, 6, step);
                    }
                    _ => {
                        let b = bus.read(dst, bsz, Kind::Read)?;
                        self.rflags = alu(7, self.gr(d, 0, bsz), b, bsz, fl).1;
                        self.advance(d, 7, step);
                        compared = true;
                    }
                }
                if d.rep != 0 {
                    let left = self.count(d).wrapping_sub(1);
                    self.set_count(d, left);
                    let zero = self.rflags & ZF != 0;
                    let stop = compared && (zero != (d.rep == 3));
                    if left != 0 && !stop {
                        return Ok(self.rip);
                    }
                }
            }
            0xb0..=0xb7 => {
                let v = self.imm(bus, d, 1)?;
                self.sr(d, (op & 7) | ((d.rex & 1) << 3), 1, v);
            }
            0xb8..=0xbf => {
                let v = self.imm(bus, d, sz)?;
                self.sr(d, (op & 7) | ((d.rex & 1) << 3), sz, v);
            }
            0xc0 | 0xc1 | 0xd0..=0xd3 => {
                self.modrm(bus, d)?;
                let count = match op {
                    0xc0 | 0xc1 => self.imm(bus, d, 1)?,
                    0xd0 | 0xd1 => 1,
                    _ => self.r[1],
                };
                let a = self.rrm(bus, d, bsz)?;
                let (r, f) = shift((d.modrm >> 3) & 7, a, count, bsz, fl);
                self.wrm(bus, d, bsz, r)?;
                self.rflags = f;
            }
            0xc2 => {
                let n = self.imm(bus, d, 2)? & 0xffff;
                let target = self.pop(bus)?;
                self.r[4] = self.r[4].wrapping_add(n);
                return Ok(target);
            }
            0xc3 => return self.pop(bus),
            0xc6 | 0xc7 => {
                self.modrm(bus, d)?;
                if (d.modrm >> 3) & 7 != 0 {
                    return Err(Trap::InvalidOpcode);
                }
                let v = self.imm(bus, d, if bsz == 1 { 1 } else { iz })?;
                self.wrm(bus, d, bsz, v)?;
            }
            0xc9 => {
                self.r[4] = self.r[5];
                self.r[5] = self.pop(bus)?;
            }
            0xcc => return Err(Trap::Breakpoint),
            0xe3 => {
                let rel = self.imm(bus, d, 1)?;
                if self.count(d) == 0 {
                    return Ok(d.ip.wrapping_add(rel));
                }
            }
            0xe8 => {
                let rel = self.imm(bus, d, 4)?;
                self.push(bus, d.ip)?;
                return Ok(d.ip.wrapping_add(rel));
            }
            0xe9 | 0xeb => {
                let rel = self.imm(bus, d, if op == 0xeb { 1 } else { 4 })?;
                return Ok(d.ip.wrapping_add(rel));
            }
            0xf4 => return Err(Trap::Halt),
            0xf5 => self.rflags ^= CF,
            0xf8 => self.rflags &= !CF,
            0xf9 => self.rflags |= CF,
            0xfa => self.rflags &= !IF,
            0xfb => self.rflags |= IF,
            0xfc => self.rflags &= !DF,
            0xfd => self.rflags |= DF,
            0xf6 | 0xf7 => {
                self.modrm(bus, d)?;
                let g = (d.modrm >> 3) & 7;
                let imm = if g < 2 { self.imm(bus, d, if bsz == 1 { 1 } else { iz })? } else { 0 };
                let a = self.rrm(bus, d, bsz)?;
                match g {
                    0 | 1 => self.rflags = alu(4, a, imm, bsz, fl).1,
                    2 => self.wrm(bus, d, bsz, !a)?,
                    3 => {
                        let (r, f) = alu(5, 0, a, bsz, fl);
                        self.wrm(bus, d, bsz, r)?;
                        self.rflags = f;
                    }
                    _ => self.muldiv(d, g, a, bsz)?,
                }
            }
            0xfe | 0xff => {
                self.modrm(bus, d)?;
                let g = (d.modrm >> 3) & 7;
                match g {
                    0 | 1 => {
                        let a = self.rrm(bus, d, bsz)?;
                        let (r, f) = incdec(a, g == 1, bsz, fl);
                        self.wrm(bus, d, bsz, r)?;
                        self.rflags = f;
                    }
                    2 if op == 0xff => {
                        let target = self.rrm(bus, d, 8)?;
                        self.push(bus, d.ip)?;
                        return Ok(target);
                    }
                    4 if op == 0xff => return self.rrm(bus, d, 8),
                    6 if op == 0xff => {
                        let v = self.rrm(bus, d, 8)?;
                        self.push(bus, v)?;
                    }
                    _ => return Err(gone),
                }
            }
            0x0f => return self.exec_0f(bus, d),
            _ => return Err(gone),
        }
        Ok(d.ip)
    }

    fn count(&self, d: &D) -> u64 {
        if d.a32 {
            self.r[1] & 0xffff_ffff
        } else {
            self.r[1]
        }
    }

    fn set_count(&mut self, d: &D, v: u64) {
        self.r[1] = if d.a32 { v & 0xffff_ffff } else { v };
    }

    fn advance(&mut self, d: &D, n: usize, step: u64) {
        let v = self.r[n].wrapping_add(step);
        self.r[n] = if d.a32 { v & 0xffff_ffff } else { v };
    }

    /// MUL IMUL DIV IDIV of the accumulator, groups 4 to 7.
    fn muldiv(&mut self, d: &D, g: u8, v: u64, sz: u8) -> R<()> {
        let m = mask(sz);
        let bits = sz as u32 * 8;
        let acc = self.gr(d, 0, sz);
        let high = if sz == 1 { (self.r[0] >> 8) & 0xff } else { self.gr(d, 2, sz) };
        let store = |cpu: &mut Cpu, lo: u64, hi: u64| {
            if sz == 1 {
                cpu.r[0] = (cpu.r[0] & !0xffff) | (lo & 0xff) | ((hi & 0xff) << 8);
            } else {
                cpu.sr(d, 0, sz, lo);
                cpu.sr(d, 2, sz, hi);
            }
        };
        match g {
            4 => {
                let p = acc as u128 * v as u128;
                let hi = (p >> bits) as u64 & m;
                store(self, p as u64 & m, hi);
                self.rflags = (self.rflags & !(CF | OF)) | if hi != 0 { CF | OF } else { 0 };
            }
            5 => {
                let p = (sext(acc, sz) as i64 as i128) * (sext(v, sz) as i64 as i128);
                let lo = p as u64 & m;
                store(self, lo, (p >> bits) as u64 & m);
                let fits = sext(lo, sz) as i64 as i128 == p;
                self.rflags = (self.rflags & !(CF | OF)) | if fits { 0 } else { CF | OF };
            }
            6 => {
                if v == 0 {
                    return Err(Trap::DivideError);
                }
                let n = ((high as u128) << bits) | acc as u128;
                let q = n / v as u128;
                if q > m as u128 {
                    return Err(Trap::DivideError);
                }
                store(self, q as u64, (n % v as u128) as u64);
            }
            _ => {
                if v == 0 {
                    return Err(Trap::DivideError);
                }
                let n = (((high as u128) << bits) | acc as u128) as i128;
                let n = (n << (128 - 2 * bits)) >> (128 - 2 * bits);
                let dv = sext(v, sz) as i64 as i128;
                let q = n / dv;
                let half = 1i128 << (bits - 1);
                if q >= half || q < -half {
                    return Err(Trap::DivideError);
                }
                store(self, q as u64 & m, (n % dv) as u64 & m);
            }
        }
        Ok(())
    }

    fn exec_0f<B: Bus>(&mut self, bus: &mut B, d: &mut D) -> R<u64> {
        let op = self.f8(bus, d)?;
        let sz = d.osz;
        let bsz = if op & 1 == 0 { 1 } else { sz };
        let fl = self.rflags;
        let bits = sz as u64 * 8;
        match op {
            0x0b => return Err(Trap::InvalidOpcode),
            0x18..=0x1f => self.modrm(bus, d)?,
            0x40..=0x4f => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, sz)?;
                let reg = Self::reg(d);
                let v = if self.cond(op & 15) { v } else { self.gr(d, reg, sz) };
                self.sr(d, reg, sz, v);
            }
            0x80..=0x8f => {
                let rel = self.imm(bus, d, 4)?;
                if self.cond(op & 15) {
                    return Ok(d.ip.wrapping_add(rel));
                }
            }
            0x90..=0x9f => {
                self.modrm(bus, d)?;
                let v = self.cond(op & 15) as u64;
                self.wrm(bus, d, 1, v)?;
            }
            0xa3 | 0xab | 0xb3 | 0xbb | 0xba => {
                self.modrm(bus, d)?;
                let (action, offset) = if op == 0xba {
                    let g = (d.modrm >> 3) & 7;
                    if g < 4 {
                        return Err(Trap::InvalidOpcode);
                    }
                    (g - 4, self.imm(bus, d, 1)? & (bits - 1))
                } else {
                    ((op >> 3) & 3, self.gr(d, Self::reg(d), sz))
                };
                let bit = offset & (bits - 1);
                // A register offset reaches past the operand: it selects
                // which word of memory holds the bit.
                let address = if d.mem {
                    let words = (sext(offset, sz) as i64) >> (bits.trailing_zeros());
                    Some(self.ea(d).wrapping_add((words * sz as i64) as u64))
                } else {
                    None
                };
                let a = match address {
                    Some(at) => bus.read(at, sz, Kind::Read)?,
                    None => self.gr(d, Self::rm(d), sz),
                };
                let r = match action {
                    0 => a,
                    1 => a | (1 << bit),
                    2 => a & !(1 << bit),
                    _ => a ^ (1 << bit),
                };
                if action != 0 {
                    match address {
                        Some(at) => bus.write(at, sz, r & mask(sz))?,
                        None => self.sr(d, Self::rm(d), sz, r),
                    }
                }
                self.rflags = (fl & !CF) | ((a >> bit) & 1);
            }
            0xa4 | 0xa5 | 0xac | 0xad => {
                self.modrm(bus, d)?;
                let count = if op & 1 == 0 { self.imm(bus, d, 1)? } else { self.r[1] };
                let a = self.rrm(bus, d, sz)?;
                let b = self.gr(d, Self::reg(d), sz);
                let (r, f) = shift_double(op < 0xa8, a, b, count, sz, fl);
                self.wrm(bus, d, sz, r)?;
                self.rflags = f;
            }
            0xaf => {
                self.modrm(bus, d)?;
                let b = self.rrm(bus, d, sz)?;
                let reg = Self::reg(d);
                let (r, f) = imul(self.gr(d, reg, sz), b, sz, fl);
                self.sr(d, reg, sz, r);
                self.rflags = f;
            }
            0xb0 | 0xb1 => {
                self.modrm(bus, d)?;
                let a = self.rrm(bus, d, bsz)?;
                let acc = self.gr(d, 0, bsz);
                let f = alu(7, acc, a, bsz, fl).1;
                if f & ZF != 0 {
                    let v = self.gr(d, Self::reg(d), bsz);
                    self.wrm(bus, d, bsz, v)?;
                } else {
                    // A failed compare writes memory back as it was, and
                    // leaves a register destination alone: the host
                    // processor does not zero-extend it.
                    if d.mem {
                        self.wrm(bus, d, bsz, a)?;
                    }
                    self.sr(d, 0, bsz, a);
                }
                self.rflags = f;
            }
            0xb6 | 0xb7 | 0xbe | 0xbf => {
                self.modrm(bus, d)?;
                let from = if op & 1 == 0 { 1 } else { 2 };
                let v = self.rrm(bus, d, from)?;
                let v = if op >= 0xbe { sext(v, from) } else { v };
                self.sr(d, Self::reg(d), sz, v);
            }
            0xb8 if d.rep == 3 => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, sz)?;
                self.sr(d, Self::reg(d), sz, v.count_ones() as u64);
                self.rflags = (fl & !STATUS) | if v == 0 { ZF } else { 0 };
            }
            0xbc | 0xbd => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, sz)?;
                let reg = Self::reg(d);
                let forward = op == 0xbc;
                if d.rep == 3 {
                    let n = if v == 0 {
                        bits
                    } else if forward {
                        v.trailing_zeros() as u64
                    } else {
                        v.leading_zeros() as u64 - (64 - bits)
                    };
                    self.sr(d, reg, sz, n);
                    let mut f = fl & !(CF | ZF);
                    if v == 0 {
                        f |= CF;
                    }
                    if n == 0 {
                        f |= ZF;
                    }
                    self.rflags = f;
                } else if v == 0 {
                    self.rflags = fl | ZF;
                } else {
                    let n = if forward { v.trailing_zeros() } else { 63 - v.leading_zeros() };
                    self.sr(d, reg, sz, n as u64);
                    self.rflags = fl & !ZF;
                }
            }
            0xc0 | 0xc1 => {
                self.modrm(bus, d)?;
                let a = self.rrm(bus, d, bsz)?;
                let reg = Self::reg(d);
                let b = self.gr(d, reg, bsz);
                let (r, f) = alu(0, a, b, bsz, fl);
                self.wrm(bus, d, bsz, r)?;
                self.sr(d, reg, bsz, a);
                if !d.mem && Self::rm(d) == reg {
                    self.sr(d, reg, bsz, r);
                }
                self.rflags = f;
            }
            // SSE: the register moves and the few bitwise forms compiled
            // code leans on. No arithmetic yet.
            0x10 | 0x11 | 0x28 | 0x29 | 0x6f | 0x7f => {
                let scalar = if op < 0x20 { [0, 0, 8, 4][d.rep as usize] } else { 0 };
                if op >= 0x6f && !d.p66 && d.rep != 3 {
                    return Err(Trap::Unimplemented { rip: self.rip, opcode: 0x0f00 | op as u32 });
                }
                self.modrm(bus, d)?;
                let reg = Self::reg(d) as usize;
                let store = matches!(op, 0x11 | 0x29 | 0x7f);
                if scalar == 0 {
                    if store {
                        let v = self.xmm[reg];
                        self.wx(bus, d, v)?;
                    } else {
                        self.xmm[reg] = self.rx(bus, d)?;
                    }
                } else {
                    let low = mask(scalar) as u128;
                    if d.mem {
                        if store {
                            bus.write(self.ea(d), scalar, (self.xmm[reg] & low) as u64)?;
                        } else {
                            self.xmm[reg] = bus.read(self.ea(d), scalar, Kind::Read)? as u128;
                        }
                    } else {
                        let rm = Self::rm(d) as usize;
                        let (to, from) = if store { (rm, reg) } else { (reg, rm) };
                        self.xmm[to] = (self.xmm[to] & !low) | (self.xmm[from] & low);
                    }
                }
            }
            0x6e if d.p66 => {
                self.modrm(bus, d)?;
                let v = self.rrm(bus, d, if d.rex & 8 != 0 { 8 } else { 4 })?;
                self.xmm[Self::reg(d) as usize] = v as u128;
            }
            0x7e if d.p66 => {
                self.modrm(bus, d)?;
                let v = self.xmm[Self::reg(d) as usize] as u64;
                self.wrm(bus, d, if d.rex & 8 != 0 { 8 } else { 4 }, v)?;
            }
            0x7e if d.rep == 3 => {
                self.modrm(bus, d)?;
                let v = if d.mem { bus.read(self.ea(d), 8, Kind::Read)? } else { self.xmm[Self::rm(d) as usize] as u64 };
                self.xmm[Self::reg(d) as usize] = v as u128;
            }
            0xd6 if d.p66 => {
                self.modrm(bus, d)?;
                let v = self.xmm[Self::reg(d) as usize] as u64;
                if d.mem {
                    bus.write(self.ea(d), 8, v)?;
                } else {
                    self.xmm[Self::rm(d) as usize] = v as u128;
                }
            }
            0x70 if d.p66 => {
                self.modrm(bus, d)?;
                let order = self.imm(bus, d, 1)?;
                let v = self.rx(bus, d)?;
                let mut out = 0u128;
                for i in 0..4 {
                    let from = (order >> (2 * i)) & 3;
                    out |= ((v >> (32 * from)) & 0xffff_ffff) << (32 * i);
                }
                self.xmm[Self::reg(d) as usize] = out;
            }
            0x6c | 0x6d if d.p66 => {
                self.modrm(bus, d)?;
                let b = self.rx(bus, d)?;
                let reg = Self::reg(d) as usize;
                let a = self.xmm[reg];
                let half = u64::MAX as u128;
                self.xmm[reg] = if op == 0x6c { (a & half) | (b << 64) } else { (a >> 64) | (b & !half) };
            }
            0x54 | 0x56 | 0x57 | 0xdb | 0xeb | 0xef if op < 0x60 || d.p66 => {
                self.modrm(bus, d)?;
                let b = self.rx(bus, d)?;
                let reg = Self::reg(d) as usize;
                self.xmm[reg] = match op {
                    0x54 | 0xdb => self.xmm[reg] & b,
                    0x56 | 0xeb => self.xmm[reg] | b,
                    _ => self.xmm[reg] ^ b,
                };
            }
            0xc8..=0xcf => {
                let n = (op & 7) | ((d.rex & 1) << 3);
                let v = self.r[n as usize];
                let r = if sz == 8 { v.swap_bytes() } else { (v as u32).swap_bytes() as u64 };
                self.sr(d, n, if sz == 8 { 8 } else { 4 }, r);
            }
            _ => return Err(Trap::Unimplemented { rip: self.rip, opcode: 0x0f00 | op as u32 }),
        }
        Ok(d.ip)
    }
}
