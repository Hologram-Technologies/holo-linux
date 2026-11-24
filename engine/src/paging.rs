//! Whether a page access is allowed, and the error code of the fault when
//! it is not. The rule is the kernel's `Kernel.Paging`.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Access {
    pub present: bool,
    pub writable: bool,
    pub user: bool,
    pub nx: bool,
    pub write: bool,
    pub fetch: bool,
    pub user_mode: bool,
    pub wp: bool,
    pub nxe: bool,
    pub smep: bool,
    pub smap: bool,
    pub ac: bool,
    pub implicit: bool,
}

impl Access {
    /// Bit `i` is flag `i`, in the order of the kernel's request.
    pub fn from_bits(bits: u32) -> Access {
        let b = |i: u32| bits >> i & 1 == 1;
        Access {
            present: b(0),
            writable: b(1),
            user: b(2),
            nx: b(3),
            write: b(4),
            fetch: b(5),
            user_mode: b(6),
            wp: b(7),
            nxe: b(8),
            smep: b(9),
            smap: b(10),
            ac: b(11),
            implicit: b(12),
        }
    }

    fn smap_applies(&self) -> bool {
        self.smap && (!self.ac || self.implicit)
    }

    fn user_allowed(&self) -> bool {
        self.user && (!self.write || self.writable) && (!self.fetch || !(self.nxe && self.nx))
    }

    fn supervisor_allowed(&self) -> bool {
        (!self.write || self.writable || !self.wp)
            && if self.fetch {
                !(self.user && self.smep) && !(self.nxe && self.nx)
            } else {
                !(self.user && self.smap_applies())
            }
    }

    pub fn allowed(&self) -> bool {
        self.present
            && if self.user_mode {
                self.user_allowed()
            } else {
                self.supervisor_allowed()
            }
    }

    pub fn error_code(&self) -> u32 {
        (self.present as u32)
            | (self.write as u32) << 1
            | (self.user_mode as u32) << 2
            | ((self.fetch && (self.nxe || self.smep)) as u32) << 4
    }
}
