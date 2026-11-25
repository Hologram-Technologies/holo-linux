# holo-linux

A 64-bit x86 Linux machine for Holospace, built as a Prism app: it is meant to
boot and run an unmodified Linux distribution in a browser tab with no server.

Status: Phase 1 of six. The proved kernel exists. **No emulator exists yet:
nothing here boots Linux today.**

## Three planes, three kinds of trust

| Plane | What it is | How it is trusted | State |
| --- | --- | --- | --- |
| Kernel | A Prism holo: the machine's decisions, written in LexLean under `app/src/`. | Proved by Lean's kernel. Examples replayed in the built guest. | Built, two decisions |
| Engine | The CPU, memory, devices and x86-64 to WebAssembly compiler. | Tested against the kernel and against outside oracles. Not proved. | Not started |
| Page | Terminal, display, input, workers, as a holospace. | Tested by browser journeys. Not proved. | Not started |

The engine and the page never decide policy. They ask the kernel, or implement
a kernel rule on the hot path and are tested against it.

## What is proved today

`npx prism-code check` has Lean's kernel prove 17 theorems; `build` replays 40
acceptance vectors. [CONFORMANCE.md](CONFORMANCE.md) is generated from
[model/ids.toml](model/ids.toml).

The machine it runs (`Kernel.Machine`, proof in `Proofs.Machine`). Asked the
17-byte request `holospace.machine`, the app answers `machine blake3:<label>`:
the BLAKE3 label of a `holospace/machine/1` record that names, each by its own
label, Hologram's x86-64 emulator and a snapshot of real Alpine Linux 3.24.4:
booted from Alpine's official virt ISO with Alpine's own kernel, initramfs and
OpenRC, logged in as root, at its shell prompt. holospace-shell builds that record (`machine/build-x64.mjs`). Its
`space.html` asks every app this question; for this one it fetches each part by
its label, takes it only if its bytes are that label, resumes Alpine, and
answers the app's View from it: a request is a command line, the answer what
Alpine printed. The app's own label therefore pins the whole machine.

- Only a 17-byte request can be answered with the machine's name.
- The name itself is an acceptance vector, replayed by `build`, not a theorem.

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
2. Interpreter boots Alpine x86_64 to a login prompt on serial.
3. Compiler from x86-64 to WebAssembly; the same tests pass compiled and interpreted.
4. Durable disk, suspend, resume, offline.
5. Runs under holospace-shell through its lifecycle kernel, sharing `/workspace`.
   **Started:** the app names its machine and `space.html` runs it; the View is a
   command form, not yet a terminal.
6. More than one core, network, graphical desktop.

## Working here

```sh
npx prism-code@0.11.1 check --json    # the model checks and every theorem is proved
npx prism-code@0.11.1 build --json    # writes the holo and CONFORMANCE.md, replays the vectors
npx prism-code@0.11.1 verify --json   # judges what was built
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
