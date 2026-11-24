# holo-linux

A 64-bit x86 Linux machine for Holospace, built as a Prism app: it is meant to
boot and run an unmodified Linux distribution in a browser tab with no server.

Status: Phase 2 of six. The proved kernel exists, and the processor core it
will run on (Hologram's) has been measured against it. **This repository does
not yet boot Linux itself.**

## Three planes, three kinds of trust

| Plane | What it is | How it is trusted | State |
| --- | --- | --- | --- |
| Kernel | A Prism holo: the machine's decisions, written in LexLean under `app/src/`. | Proved by Lean's kernel. Examples replayed in the built guest. | Built, two decisions |
| Engine | Hologram's x86-64 core, with suspend, resume and a compiler to WebAssembly to come. | Tested against the kernel and against outside oracles. Not proved. | Core measured |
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

## The engine

holo-linux does not write its own processor. It runs on Hologram's x86-64
core, `hologram-emulator`, which already boots an unmodified Linux kernel to
userspace (Hologram's CC-44). `engine/` pins that core to one commit and holds
it to this repository's kernel and to a real processor.

- `ram` and `paging` restate the two kernel rules. `npm run test:kernel` asks
  the built kernel holo and the engine's WebAssembly the same questions: all
  6144 well-formed page questions and 26480 RAM questions agree.
- `npm run report:core-paging` poses the kernel's page questions to the core
  from inside a guest: 1734 of 2304 agree.
- `npm run report:core-native` runs generated instructions on the host
  processor and in the core: 189541 of 200000 agree.

Both reports exit 1 today, because the core differs. What differs, and what it
means, is in [docs/CORE-CONFORMANCE.md](docs/CORE-CONFORMANCE.md). In short:
no-execute is advertised and not enforced, the fetch bit of the page-fault
error code is never set, SMEP and SMAP are absent (and not advertised), and
eight groups of instruction forms differ from the processor in edge cases.
None of this is fixed here: the core lives in Hologram's repository.

An interpreter written here in the first Phase 2 commit was removed once the
core was found: it duplicated work Hologram had done, and its test rig is what
now measures the core.

The core is an interpreter. It has no suspend or resume for x86-64 and no
compiled tier, so it is not yet fast: those are the next steps below.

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
2. Hold Hologram's x86-64 core to the kernel and to a processor. **Done: measured, with findings.**
3. Suspend and resume for that core, with memory named page by page by BLAKE3.
4. One booted snapshot published by name, so time to a shell is fetch plus resume.
5. A compiled tier: each guest code page translated to WebAssembly once and cached by its content name.
6. Runs under holospace-shell through its worker protocol and lifecycle kernel.

Each step is measured against v64 in the same shell (35 to 43 s to a root
prompt in Chromium, 317 s in Firefox, as holospace-shell's own spike
records).

## Working here

```sh
npm install           # prism-code, pinned
npm run check         # the model checks and every theorem is proved
npm run build         # writes the holo and CONFORMANCE.md, replays the vectors
npm run verify        # judges what was built
npm run test:kernel   # the engine against the kernel holo (needs Rust with wasm32-unknown-unknown)
npm run report:core-paging   # Hologram's core against the kernel's page rule
npm run report:core-native   # Hologram's core against the host processor (x86-64 hosts)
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
