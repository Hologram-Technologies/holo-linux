//! The crc32c unit's model as an object with no operating system under it
//! (`no_std`), for any processor Rust names: what a kernel on that processor
//! would link. `model` is the file LexLean projected; nothing in it is written
//! by hand. This file only gives the model's word a name a linker can find.
#![no_std]

#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "crc32c_model.rs"]
mod model;

/// What the model's word answers: its value, or its value inside a result.
trait Answer {
    fn answer(self) -> u32;
}

impl Answer for u32 {
    fn answer(self) -> u32 {
        self
    }
}

impl<E> Answer for Result<u32, E> {
    fn answer(self) -> u32 {
        match self {
            Ok(value) => value,
            // The model's word declares no way to fail. Were it to fail, the
            // unit stops here: it never answers a value the model did not give.
            Err(_) => loop {},
        }
    }
}

/// The model's word: kind 0 adds a byte to a value, kind 1 gives the digest of
/// a value, any other kind gives the value a digest starts from.
#[no_mangle]
pub extern "C" fn crc32c_model_step(kind: u32, value: u32, byte: u32) -> u32 {
    model::run(kind, value, byte).answer()
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
