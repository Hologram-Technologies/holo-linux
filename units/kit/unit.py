#!/usr/bin/env python3
"""The unit kit, the model's side: a kernel unit's LexLean project and the test of its step.

A unit is one folder, `units/<name>/`, holding `unit.toml`, a LexLean project and one model file.

    unit.py list UNITS_DIR                       the units, one name a line
    unit.py show UNITS_DIR NAME                  NAME's values as KEY=VALUE lines
    unit.py new UNITS_DIR NAME MODULE            write the project files a new unit starts from
    unit.py reference UNITS_DIR NAME OUT [flip]  write OUT, a Rust program that holds the
                                                 projected step to the algorithm's definition

`new` writes everything but the model and `unit.toml`: the project's manifest, Lean's pins and
the glossary that gives the model its title. The lock is written by `lexlean lock`.

`reference` is the test of a model written from an algorithm's public definition: the
definition's own numbers (width, polynomial, bit order, check value) are stated in `unit.toml`,
and the program computes every answer of the step one bit at a time from them and compares it
with the projected model's, for every value and every byte. `flip` changes the polynomial by one
bit: that program must fail, or the test decides nothing.
"""
import os
import re
import sys
import tomllib

TYPES = {"u8": 8, "u16": 16, "u32": 32, "u64": 64}


def fail(message):
    sys.exit("unit.py: " + message)


def load(units, name):
    path = os.path.join(units, name, "unit.toml")
    if not os.path.isfile(path):
        fail(f"no description at {path}")
    with open(path, "rb") as handle:
        unit = tomllib.load(handle)
    if unit.get("name") != name:
        fail(f"{path}: name is {unit.get('name')!r}, the folder is {name!r}")
    for key in ("module", "root", "value", "byte", "algorithm"):
        if key not in unit:
            fail(f"{path}: `{key}` is not stated")
    algorithm = unit["algorithm"]
    if algorithm.get("kind") != "crc":
        fail(f"{path}: the only definition tested today is `crc`")
    for key in ("width", "polynomial", "reflected", "check"):
        if key not in algorithm:
            fail(f"{path}: the algorithm's `{key}` is not stated")
    if unit["value"] not in TYPES or TYPES[unit["value"]] != algorithm["width"]:
        fail(f"{path}: the step's value is not the algorithm's width")
    if algorithm["width"] > 16:
        fail(f"{path}: every value by every byte is compared, which is done up to 16 bits today")
    return unit


def values(unit):
    ident = unit["name"].replace("-", "_")
    return {
        "UNIT": unit["name"],
        "UNIT_IDENT": ident,
        "UNIT_MODULE": unit["module"],
        "UNIT_ROOT": unit["root"],
        "UNIT_PACKAGE": ident + "_model",
        "UNIT_SOURCE": f"src/{unit['module']}.lex.tex",
    }


MANIFEST = """spec = "lexlean/project/2"
name = "@NAME@-unit"
language = "1.2"
module_prefix = "KernelUnit"
source_roots = ["src"]
entrypoints = ["src/@MODULE@.lex.tex"]
build_root = ".lexlean"
lockfile = "lexlean.lock"
lean_workspace = "."
lean_toolchain = "leanprover/lean4:v4.32.2"

[[lexicon_source]]
package = "lexlean.std.nat"
kind = "builtin"

[[lexicon_source]]
package = "unit.titles"
kind = "path"
path = "glossary/unit.titles"

[limits]
max_file_bytes = 4194304
max_total_source_bytes = 67108864
max_primitive_atoms = 2000000
max_token_lattice_edges = 4000000
max_parse_states = 4000000
max_ir_nodes = 2000000
max_scope_depth = 1024
max_import_depth = 128
max_diagnostics = 256
max_child_output_bytes = 16777216
child_timeout_ms = 300000
"""

LAKEFILE = """name = "@IDENT@_unit_host"
version = "0.1.0"
"""

LAKE_MANIFEST = """{"version": "1.2.0",
 "packagesDir": ".lake/packages",
 "packages": [],
 "name": "@IDENT@_unit_host",
 "lakeDir": ".lake",
 "fixedToolchain": false}
"""

LEXICON = """spec = "lexlean/lexicon/1"
package = "unit.titles"
version = "1.0.0"
language = "1.2"
imports = ["lexlean.core@1.2.0", "lexlean.std.nat@1.2.0"]
"""

# The title every unit of this family carries. A model's \\title must be a phrase a lexicon
# defines; this is that phrase.
ENTRY = """spec = "lexlean/entry/1"
id = "crc16"
category = "label-word"
surface_arity = 0
frame = "atom"

[denotation]
kind = "defined"
value = "(const lexlean.std.nat::nat)"

[[form]]
id = "crc16"
channel = "text"
surface = "Cyclic redundancy check"
canonical_source = true
features = ["sentence-case", "singular"]
"""

REFERENCE = """//! Holds the @NAME@ unit's projected step to the algorithm's public definition.
//! Written by the unit kit from `units/@NAME@/unit.toml`; nothing here is kernel code.
//!
//! The definition is a cyclic redundancy check of @WIDTH@ bits with the polynomial
//! @POLYNOMIAL@, taken @ORDER@. This program computes the step for
//! one byte from that definition one bit at a time, and compares it with the model LexLean
//! projected, for every value and every byte. It also computes the definition's check value,
//! the nine characters 123456789 from a value of 0, both ways.
//! It writes every answer of the model's step to the file named first, low byte first.
use std::io::Write;

#[allow(dead_code, unused_attributes, unused_imports, clippy::all)]
#[path = "@IDENT@_model.rs"]
mod model;

trait Answer {
    fn answer(self) -> @T@;
}

impl Answer for @T@ {
    fn answer(self) -> @T@ {
        self
    }
}

impl<E: std::fmt::Debug> Answer for Result<@T@, E> {
    fn answer(self) -> @T@ {
        self.expect("the model's step declares no way to fail")
    }
}

const POLYNOMIAL: @T@ = @POLYNOMIAL@;

/// One byte into the value, one bit at a time, as the definition says.
fn defined(value: @T@, byte: u8) -> @T@ {
@BODY@
}

fn main() {
    let answers = std::env::args().nth(1).expect("usage: reference ANSWERS");
    let mut written = Vec::with_capacity(@BYTES@ * 65_536 * 256);
    let (mut compared, mut differ) = (0u64, 0u64);
    for value in 0..=@T@::MAX {
        for byte in 0..=255u8 {
            let got = model::run(value, @B@::from(byte)).answer();
            let want = defined(value, byte);
            if got != want {
                if differ < 5 {
                    println!("differs: step({value:#x}, {byte:#x}) is {got:#x}, the definition gives {want:#x}");
                }
                differ += 1;
            }
            compared += 1;
            written.extend_from_slice(&got.to_le_bytes());
        }
    }
    println!("steps compared with the definition: {compared}; differing: {differ}");
    let by_model = b"123456789".iter().fold(0 as @T@, |value, &byte| model::run(value, @B@::from(byte)).answer());
    let by_definition = b"123456789".iter().fold(0 as @T@, |value, &byte| defined(value, byte));
    println!("check value: the model {by_model:#x}, the definition {by_definition:#x}, stated @CHECK@");
    std::fs::File::create(&answers).expect("the answers' file").write_all(&written).expect("written");
    if differ != 0 || by_model != @CHECK@ || by_definition != @CHECK@ {
        std::process::exit(1);
    }
}
"""

REFLECTED = """    // Lowest bit first: the polynomial is used with its bits in the other order.
    let reversed = POLYNOMIAL.reverse_bits();
    let mut value = value ^ @T@::from(byte);
    for _ in 0..8 {
        value = if value & 1 == 1 { (value >> 1) ^ reversed } else { value >> 1 };
    }
    value"""

FORWARD = """    // Highest bit first.
    let top: @T@ = 1 << (@WIDTH@ - 1);
    let mut value = value ^ (@T@::from(byte) << (@WIDTH@ - 8));
    for _ in 0..8 {
        value = if value & top != 0 { (value << 1) ^ POLYNOMIAL } else { value << 1 };
    }
    value"""


def fill(template, pairs):
    for key, value in pairs.items():
        template = template.replace("@" + key + "@", str(value))
    left = re.search(r"@[A-Z_]+@", template)
    if left:
        fail(f"a template still holds {left.group(0)}")
    return template


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)
    print(path)


def new(units, name, module):
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", name):
        fail("a unit's name is lower-case letters, digits and hyphens")
    if not re.fullmatch(r"[A-Z][A-Za-z0-9]*", module) or module == "Unit":
        fail("a module's name starts with a capital and is not `Unit`")
    root = os.path.join(units, name)
    pairs = {"NAME": name, "IDENT": name.replace("-", "_"), "MODULE": module}
    write(os.path.join(root, "lexlean.toml"), fill(MANIFEST, pairs))
    write(os.path.join(root, "lakefile.toml"), fill(LAKEFILE, pairs))
    write(os.path.join(root, "lake-manifest.json"), fill(LAKE_MANIFEST, pairs))
    write(os.path.join(root, "lean-toolchain"), "leanprover/lean4:v4.32.2\n")
    write(os.path.join(root, "glossary", "unit.titles", "lexicon.toml"), LEXICON)
    write(os.path.join(root, "glossary", "unit.titles", "entries", "crc16.toml"), ENTRY)


def reference(units, name, out, flip):
    unit = load(units, name)
    algorithm = unit["algorithm"]
    width = algorithm["width"]
    polynomial = algorithm["polynomial"] ^ (2 if flip else 0)
    digits = width // 4
    pairs = {
        "NAME": name,
        "IDENT": name.replace("-", "_"),
        "T": unit["value"],
        "B": unit["byte"],
        "WIDTH": width,
        "BYTES": width // 8,
        "POLYNOMIAL": f"0x{polynomial:0{digits}X}",
        "CHECK": f"0x{algorithm['check']:0{digits}X}",
        "ORDER": "lowest bit first" if algorithm["reflected"] else "highest bit first",
    }
    pairs["BODY"] = fill(REFLECTED if algorithm["reflected"] else FORWARD, pairs)
    write(out, fill(REFERENCE, pairs))


def main(argv):
    if len(argv) == 3 and argv[1] == "list":
        for name in sorted(os.listdir(argv[2])):
            if os.path.isfile(os.path.join(argv[2], name, "unit.toml")):
                load(argv[2], name)
                print(name)
    elif len(argv) == 4 and argv[1] == "show":
        for key, value in values(load(argv[2], argv[3])).items():
            print(f"{key}={value}")
    elif len(argv) == 5 and argv[1] == "new":
        new(argv[2], argv[3], argv[4])
    elif len(argv) in (5, 6) and argv[1] == "reference":
        reference(argv[2], argv[3], argv[4], len(argv) == 6 and argv[5] == "flip")
    else:
        fail("usage: unit.py list UNITS | show UNITS NAME | new UNITS NAME MODULE | reference UNITS NAME OUT [flip]")


if __name__ == "__main__":
    main(sys.argv)
