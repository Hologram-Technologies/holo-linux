//! Replays the crc32c unit's vectors through the model LexLean projected, on
//! the processor this file was compiled for, and writes a stated set of the
//! model's answers so that two processors' answers can be compared byte for
//! byte. `model` is the projected file; nothing in it is written by hand. The
//! vectors are read from the file named first (`units/crc32c/vectors.txt`).
use std::io::Write;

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

impl<E: std::fmt::Debug> Answer for Result<u32, E> {
    fn answer(self) -> u32 {
        self.expect("the model's word declares no way to fail")
    }
}

fn word(kind: u32, value: u32, byte: u32) -> u32 {
    model::run(kind, value, byte).answer()
}

/// The digest of `bytes`: start, add every byte, finish. All three are the model's.
fn digest(bytes: &[u8]) -> u32 {
    let added = bytes.iter().fold(word(2, 0, 0), |value, &byte| word(0, value, u32::from(byte)));
    word(1, added, 0)
}

fn unhex(text: &str) -> Vec<u8> {
    assert!(text.len() % 2 == 0, "odd hex: {text}");
    (0..text.len() / 2)
        .map(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).expect("hex"))
        .collect()
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let vectors = arguments.next().expect("usage: replay VECTORS ANSWERS");
    let answers = arguments.next().expect("usage: replay VECTORS ANSWERS");

    // A vector is a line: the bytes (`-` for none) and the digest, in hexadecimal.
    let text = std::fs::read_to_string(&vectors).expect("the vectors");
    let mut replayed = 0;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        assert!(fields.len() == 2, "not a vector: {line}");
        let bytes = if fields[0] == "-" { Vec::new() } else { unhex(fields[0]) };
        let expected = u32::from_str_radix(fields[1], 16).expect("digest");
        let got = digest(&bytes);
        println!("vector {} expects {expected:08x} answers {got:08x}", fields[0]);
        assert!(got == expected, "the unit answers {got:08x}, the vector states {expected:08x}");
        replayed += 1;
    }
    assert!(replayed > 0, "no vector was replayed");
    println!("vectors replayed: {replayed}");

    // A stated set of the word's answers, not all of them (there are 2^40 for
    // adding a byte alone): 65,536 values, the multiples of 0x9E3779B9 in 32
    // bits, each with all 256 bytes; four bytes an answer, low byte first.
    let mut table = Vec::with_capacity(4 * 65_536 * 256);
    for index in 0..65_536u32 {
        let value = index.wrapping_mul(0x9E37_79B9);
        for byte in 0..=255u32 {
            table.extend_from_slice(&word(0, value, byte).to_le_bytes());
        }
    }
    std::fs::File::create(&answers).expect("the answers' file").write_all(&table).expect("written");
    println!("step answers written: {}", table.len() / 4);
}
