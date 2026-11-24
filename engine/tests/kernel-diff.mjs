// The engine against the kernel.
//
// The engine restates two kernel rules on its hot path: which accesses are
// RAM, and whether a page access is allowed. This asks the built kernel holo
// and the built engine (its WebAssembly, as shipped) the same questions and
// refuses any difference. The page question is asked for every well-formed
// request there is; the RAM question for edges and random addresses.
//
// It is a test, not a proof: the kernel's theorems are about the kernel.

import { readFile } from 'node:fs/promises';
import { load } from 'prism-code';

const holoPath = 'app/.prism/build/holo-linux-kernel.holo';
const wasmPath = `${process.env.CARGO_TARGET_DIR ?? 'engine/target'}/wasm32-unknown-unknown/release/holo_linux_engine.wasm`;

const app = await load(holoPath);
if (!app.identities.verified) throw new Error('the kernel holo did not verify');
const { instance } = await WebAssembly.instantiate(await readFile(wasmPath));
const { hl_ram, hl_page } = instance.exports;

const text = new TextDecoder();
const ask = async bytes => text.decode(await app.dispatch(bytes));
const U64 = (1n << 64n) - 1n;

function ramRequest(address, length, low, high) {
  const b = new Uint8Array(33);
  b[0] = 1;
  const view = new DataView(b.buffer);
  [address, length, low, high].forEach((v, i) => view.setBigUint64(1 + 8 * i, v));
  return b;
}

function engineRam(address, length, low, high) {
  const v = BigInt.asUintN(64, hl_ram(address, length, low, high));
  if (v === U64) return 'invalid memory map';
  if (v === U64 - 1n) return 'not ram';
  return `ram ${v}`;
}

let state = 0x9e3779b97f4a7c15n;
function random() {
  state ^= (state << 13n) & U64;
  state ^= state >> 7n;
  state ^= (state << 17n) & U64;
  return state;
}

const G = 1n << 30n;
const lows = [0n, 1n, 4096n, G, 2n * G, 3n * G - 1n, 3n * G, 3n * G + 1n, 4n * G];
const highs = [0n, 1n, 4096n, 2n * G, 60n * G, 60n * G + 1n];
let ram = 0;
const failures = [];

async function compareRam(address, length, low, high) {
  const kernel = await ask(ramRequest(address, length, low, high));
  const engine = engineRam(address, length, low, high);
  ram += 1;
  if (kernel !== engine && failures.length < 5) {
    failures.push(`ram ${address} ${length} ${low} ${high}: kernel "${kernel}", engine "${engine}"`);
  }
}

// Every edge of every region of every map, one byte either side.
for (const low of lows) {
  for (const high of highs) {
    const edges = [0n, low, 4n * G, 4n * G + high, U64];
    for (const edge of edges) {
      for (const shift of [-2n, -1n, 0n, 1n]) {
        for (const length of [0n, 1n, 2n, 8n, 4096n, U64]) {
          const address = BigInt.asUintN(64, edge + shift);
          await compareRam(address, length, low, high);
        }
      }
    }
  }
}
for (let i = 0; i < 20000; i++) {
  const low = i % 3 === 0 ? random() % (3n * G + 2n) : 2n * G;
  const high = i % 5 === 0 ? random() % (60n * G + 2n) : 6n * G;
  const address = [random(), random() % (12n * G), low - (random() % 64n), 4n * G + high - (random() % 64n)][i % 4];
  const length = [random() % 128n, random() % (1n << 40n), random(), 1n][i % 4];
  await compareRam(BigInt.asUintN(64, address), length, low, high);
}

// Every well-formed page request: thirteen flags, write and fetch never both.
let page = 0;
for (let bits = 0; bits < 1 << 13; bits++) {
  if ((bits >> 4) & 1 && (bits >> 5) & 1) continue;
  const b = new Uint8Array(14);
  b[0] = 2;
  for (let i = 0; i < 13; i++) b[1 + i] = (bits >> i) & 1;
  const kernel = await ask(b);
  const code = hl_page(bits);
  const engine = code === 256 ? 'allowed' : `fault ${code}`;
  page += 1;
  if (kernel !== engine && failures.length < 5) {
    failures.push(`page ${bits.toString(2).padStart(13, '0')}: kernel "${kernel}", engine "${engine}"`);
  }
}

if (failures.length) {
  console.error(failures.join('\n'));
  console.error('the engine differs from the kernel');
  process.exit(1);
}
console.log(`engine agrees with the kernel: ${ram} RAM questions, ${page} of ${page} well-formed page questions`);
