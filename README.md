# holo-linux

A 64-bit x86 Linux machine for Holospace, built as a Prism app: it is meant to
boot and run an unmodified Linux distribution in a browser tab with no server.

Status: Phase 2 of six, begun. The proved kernel exists, and the start of the
engine: an interpreter for user-mode integer code. **Nothing here boots Linux
yet.**

## Three planes, three kinds of trust

| Plane | What it is | How it is trusted | State |
| --- | --- | --- | --- |
| Kernel | A Prism holo: the machine's decisions, written in LexLean under `app/src/`. | Proved by Lean's kernel. Examples replayed in the built guest. | Built, two decisions |
| Engine | The CPU, memory, devices and x86-64 to WebAssembly compiler. | Tested against the kernel and against outside oracles. Not proved. | Begun |
| Page | Terminal, display, input, workers, as a holospace. | Tested by browser journeys. Not proved. | Not started |

The engine and the page never decide policy. They ask the kernel, or implement
a kernel rule on the hot path and are tested against it.

## What is proved today

`npx prism-code check` has Lean's kernel prove 16 theorems; `build` replays 37
acceptance vectors. [CONFORMANCE.md](CONFORMANCE.md) is generated from
[model/ids.toml](model/ids.toml).

Guest memory (`Kernel.Ram`, proofs in `Proofs.Ram`). Guest RAM is a low region
from 0, at most 3 GiB, and a high region from 4 GiB, at most 60 GiB.

- An access the kernel calls RAM has a positive length, and its host offset
  plus its length never exceeds the guest RAM.
- Low RAM keeps its address; no low access overlaps a high access in host memory.
- Nothing from the end of low RAM up to 4 GiB is ever RAM, so device addresses
  there never reach the fast path.
- A memory map outside those bounds is refused.

Page access (`Kernel.Paging`, proofs in `Proofs.Paging`). Given a page's
combined permissions and the access being made, the kernel answers allowed, or
the page-fault error code.

- A page that is not present is never accessed.
- User mode never reaches a supervisor page and never writes a read-only page.
- With write protection on, nothing writes a read-only page.
- With no-execute enabled, nothing is fetched from a no-execute page.
- SMEP and SMAP hold for the supervisor.
- The error code is at most 23, and at least 4 for a user-mode access.

## What the engine does today

`engine/` is Rust with no dependencies, built for the host and for WebAssembly.

- `ram` and `paging` restate the two kernel rules for the hot path.
  `npm run test:kernel` asks the built kernel holo and the built engine the
  same questions: all 6144 well-formed page questions and 26480 RAM questions
  agree.
- `cpu` is a reference interpreter for 64-bit integer code: arithmetic and
  logic, moves, shifts and rotates, multiply and divide, bit tests and scans,
  conditional moves and sets, exchange and compare-exchange, string
  instructions, stack, calls and jumps, and the SSE register moves compiled
  code uses. `npm run test:native` runs 400000 generated instructions on the
  host processor and in the interpreter and compares registers, defined flags
  and memory, then interprets functions the Rust compiler built and compares
  their results.

Not there yet, and needed to boot: interrupts and exceptions delivered to the
guest, privilege levels, control registers and the page walk, system calls,
CPUID and model-specific registers, floating point and SSE arithmetic, the
interrupt controllers, timer, serial port and virtio devices, and the Linux
boot protocol. An instruction that is missing stops the machine with its
opcode; none is guessed.

The oracle is one processor model. Stack instructions, calls and jumps are
checked only through the compiled functions, and the SSE moves likewise.

## What is not proved, and not modelled

- The proofs are about these rules. That any engine obeys them will be tested,
  not proved.
- Combining permissions across the four page-table levels, reserved-bit
  faults, protection keys and shadow stacks are not modelled.
- The rules follow the Intel SDM as read here; the SDM is cited, not proved,
  and no test against real hardware or QEMU exists yet.
- The byte decoding of requests is tested by the acceptance vectors, not proved.
- The holo rates P0: it carries its sources, proof and vectors, and no signed
  statement.
- The Lean module prefix is still the template's (`PrismTemplateContract`);
  changing it needs a relock that `prism-code` does not expose.

## The limits of the goal

- A browser gives no hardware virtualization. This will translate x86-64 to
  WebAssembly; it will not run at native speed. Every speed figure will be a
  measurement on a named machine.
- A page cannot open raw sockets. Network access will be what `fetch` and peer
  connections allow, unless a relay is added, and this page will say which.
- Running guest cores on separate threads needs a cross-origin isolated page.

## Phases

1. Kernel: memory and paging decisions proved. **Done.**
2. Interpreter boots Alpine x86_64 to a login prompt on serial. **Begun: user-mode integer code runs.**
3. Compiler from x86-64 to WebAssembly; the same tests pass compiled and interpreted.
4. Durable disk, suspend, resume, offline.
5. Runs under holospace-shell through its lifecycle kernel, sharing `/workspace`.
6. More than one core, network, graphical desktop.

## Working here

```sh
npm install           # prism-code, pinned
npm run check         # the model checks and every theorem is proved
npm run build         # writes the holo and CONFORMANCE.md, replays the vectors
npm run verify        # judges what was built
npm run test:kernel   # the engine against the kernel holo (needs Rust with wasm32-unknown-unknown)
npm run test:native   # the interpreter against the host processor (x86-64 hosts)
```

A request is one tag byte and fixed-width big-endian fields. Tag 1 asks about
RAM: address, length, low size, high size, 8 bytes each. Tag 2 asks about a
page access: thirteen one-byte flags, in the order present, writable, user,
no-execute, write, fetch, user mode, WP, NXE, SMEP, SMAP, AC, implicit
supervisor.

## Provenance

The reference for features and design is
[v64](https://github.com/speedyHKjournalist/v64), a fork of
[v86](https://github.com/copy/v86), both under the BSD 2-Clause licence. They
were studied. No code from either is in this repository.

Licensed under MIT or Apache-2.0, at your option.
