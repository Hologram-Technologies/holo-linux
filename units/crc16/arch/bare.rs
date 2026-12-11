//! The crc16 unit's model as an object with no operating system under it
//! (`no_std`), for any processor Rust names: what a kernel on that processor
//! would link. `model` is the file LexLean projected; nothing in it is written
//! by hand. This file only gives the step a name a linker can find.
#![no_std]

#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "crc16_model.rs"]
mod model;

/// What the model's step answers: its value, or its value inside a result.
trait Answer {
    fn answer(self) -> u16;
}

impl Answer for u16 {
    fn answer(self) -> u16 {
        self
    }
}

impl<E> Answer for Result<u16, E> {
    fn answer(self) -> u16 {
        match self {
            Ok(value) => value,
            // The model's step declares no way to fail. Were it to fail, the
            // unit stops here: it never answers a value the model did not give.
            Err(_) => loop {},
        }
    }
}

#[no_mangle]
pub extern "C" fn crc16_model_step(crc: u16, byte: u16) -> u16 {
    model::run(crc, byte).answer()
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
