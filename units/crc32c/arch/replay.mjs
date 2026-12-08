// Replays the crc32c unit's vectors through the model LexLean projected,
// compiled to a WebAssembly module (wasm32-unknown-unknown, from bare.rs), and
// writes the same stated set of the model's answers as replay.rs does
// natively, so that the three processors' answers can be compared byte for
// byte. The module is the projected text compiled; nothing here computes a crc.
//
//   node replay.mjs MODULE VECTORS ANSWERS
import fs from "node:fs";

const [modulePath, vectorsPath, answersPath] = process.argv.slice(2);
if (!answersPath) throw new Error("usage: node replay.mjs MODULE VECTORS ANSWERS");

const module = new WebAssembly.Module(fs.readFileSync(modulePath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) throw new Error("the module asks for something: " + JSON.stringify(imports));
const step = new WebAssembly.Instance(module, {}).exports.crc32c_model_step;

// The module answers a 32-bit value as a signed number; `>>> 0` reads it unsigned.
const word = (kind, value, byte) => step(kind, value, byte) >>> 0;
const digest = (bytes) => word(1, bytes.reduce((value, byte) => word(0, value, byte), word(2, 0, 0)), 0);
const hex = (value) => value.toString(16).padStart(8, "0");

// A vector is a line: the bytes (`-` for none) and the digest, in hexadecimal.
let replayed = 0;
for (const line of fs.readFileSync(vectorsPath, "utf8").split("\n")) {
  if (line === "") continue;
  const fields = line.split(" ");
  if (fields.length !== 2) throw new Error("not a vector: " + line);
  const bytes = fields[0] === "-" ? [] : [...Buffer.from(fields[0], "hex")];
  const expected = parseInt(fields[1], 16);
  const got = digest(bytes);
  console.log(`vector ${fields[0]} expects ${hex(expected)} answers ${hex(got)}`);
  if (got !== expected) {
    console.error(`the unit answers ${hex(got)}, the vector states ${hex(expected)}`);
    process.exit(1);
  }
  replayed += 1;
}
if (replayed === 0) throw new Error("no vector was replayed");
console.log(`vectors replayed: ${replayed}`);

// 65,536 values, the multiples of 0x9E3779B9 in 32 bits, each with all 256
// bytes; four bytes an answer, low byte first.
const table = Buffer.alloc(4 * 65536 * 256);
let at = 0;
for (let index = 0; index < 65536; index++) {
  const value = Math.imul(index, 0x9e3779b9) >>> 0;
  for (let byte = 0; byte <= 255; byte++) {
    table.writeUInt32LE(word(0, value, byte), at);
    at += 4;
  }
}
fs.writeFileSync(answersPath, table);
console.log(`step answers written: ${table.length / 4}`);
