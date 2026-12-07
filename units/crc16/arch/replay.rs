//! Replays the crc16 unit's vectors through the model LexLean projected, on
//! the processor this file was compiled for, and writes every answer of the
//! model's step so that two processors' answers can be compared byte for byte.
//! `model` is the projected file; nothing in it is written by hand. The vectors
//! are read from the file named first: they come from the app's model
//! (`app/src/Contract.lex.tex`), not from here.
use std::io::Write;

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

impl<E: std::fmt::Debug> Answer for Result<u16, E> {
    fn answer(self) -> u16 {
        self.expect("the model's step declares no way to fail")
    }
}

fn crc16(start: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(start, |value, &byte| model::run(value, u16::from(byte)).answer())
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

    // A vector is a line: the starting value, the bytes (`-` for none), the answer.
    let text = std::fs::read_to_string(&vectors).expect("the vectors");
    let mut replayed = 0;
    for line in text.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        assert!(fields.len() == 3, "not a vector: {line}");
        let start = u16::from_str_radix(fields[0], 16).expect("start");
        let bytes = if fields[1] == "-" { Vec::new() } else { unhex(fields[1]) };
        let expected: u16 = fields[2].parse().expect("answer");
        let got = crc16(start, &bytes);
        println!("vector {} {} expects {expected} answers {got}", fields[0], fields[1]);
        assert!(got == expected, "the unit answers {got}, the vector states {expected}");
        replayed += 1;
    }
    assert!(replayed > 0, "no vector was replayed");
    println!("vectors replayed: {replayed}");

    // Every answer of the step: 65,536 values by 256 bytes, two bytes each, low byte first.
    let mut table = Vec::with_capacity(2 * 65_536 * 256);
    for value in 0..=u16::MAX {
        for byte in 0..=255u16 {
            table.extend_from_slice(&model::run(value, byte).answer().to_le_bytes());
        }
    }
    std::fs::File::create(&answers).expect("the answers' file").write_all(&table).expect("written");
    println!("step answers written: {}", table.len() / 2);
}
