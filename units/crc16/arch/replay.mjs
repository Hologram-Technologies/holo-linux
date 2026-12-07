// Replays the crc16 unit's vectors through the model LexLean projected,
// compiled to a WebAssembly module (wasm32-unknown-unknown, from bare.rs), and
// writes every answer of the model's step, exactly as replay.rs does natively,
// so that the three processors' answers can be compared byte for byte. The
// module is the projected text compiled; nothing here computes a crc.
//
//   node replay.mjs MODULE VECTORS ANSWERS
import fs from "node:fs";

const [modulePath, vectorsPath, answersPath] = process.argv.slice(2);
if (!answersPath) throw new Error("usage: node replay.mjs MODULE VECTORS ANSWERS");

const module = new WebAssembly.Module(fs.readFileSync(modulePath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) throw new Error("the module asks for something: " + JSON.stringify(imports));
const step = new WebAssembly.Instance(module, {}).exports.crc16_model_step;

const crc16 = (start, bytes) => bytes.reduce((value, byte) => step(value, byte), start);

// A vector is a line: the starting value, the bytes (`-` for none), the answer.
let replayed = 0;
for (const line of fs.readFileSync(vectorsPath, "utf8").split("\n")) {
  if (line === "") continue;
  const fields = line.split(" ");
  if (fields.length !== 3) throw new Error("not a vector: " + line);
  const start = parseInt(fields[0], 16);
  const bytes = fields[1] === "-" ? [] : [...Buffer.from(fields[1], "hex")];
  const expected = Number(fields[2]);
  const got = crc16(start, bytes);
  console.log(`vector ${fields[0]} ${fields[1]} expects ${expected} answers ${got}`);
  if (got !== expected) {
    console.error(`the unit answers ${got}, the vector states ${expected}`);
    process.exit(1);
  }
  replayed += 1;
}
if (replayed === 0) throw new Error("no vector was replayed");
console.log(`vectors replayed: ${replayed}`);

// Every answer of the step: 65,536 values by 256 bytes, two bytes each, low byte first.
const table = Buffer.alloc(2 * 65536 * 256);
let at = 0;
for (let value = 0; value <= 0xffff; value++) {
  for (let byte = 0; byte <= 255; byte++) {
    table.writeUInt16LE(step(value, byte), at);
    at += 2;
  }
}
fs.writeFileSync(answersPath, table);
console.log(`step answers written: ${table.length / 2}`);
