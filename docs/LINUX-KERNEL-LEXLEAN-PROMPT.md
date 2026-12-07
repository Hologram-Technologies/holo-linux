# Prompt: the Linux kernel as a LexLean model, canonical and fully functional, one unit at a time against real Linux

Written 2026-12-07, and revised the same day after the owner's further direction (sections 1, 6.8 and 9), against Hologram `origin/main` at `1d5f8b7e`, hologram-compute `origin/main` at `784404f`, holo-linux `origin/main` at `6a25f22`, UORust `main` at `f4332bf0`, LexLean `release/v0.5` as described by its coordinating session, and Linux `v6.12` read from `torvalds/linux`. This brief is for a later session to execute. It is not an implementation, and nothing in it has been built.

**Where this work lives.** The owner's instruction, 2026-12-07: "publish all Hologram native Linux work here https://github.com/Hologram-Technologies/holo-linux". holo-linux is the home of this brief and of everything built from it: the models, the register, the configuration, the harness's words and the verification record. Code that belongs to another repository's crates (the emulator and `hologram-hv` in hologram-compute) changes there and is recorded here. holo-linux is public and licensed MIT OR Apache-2.0, which makes the licence rule of section 11 bind from the first commit.

Terms used here:
- **Model**: LexLean source (`*.lex.tex`), checked by Lean's kernel.
- **Projection**: code produced from a model by a tool and never edited by hand.
- **κ**: a BLAKE3 content label, `blake3:<hex>`.
- **Unit**: the smallest piece of the kernel that can be swapped on its own. First a loadable module (`.ko`), later one object file of a kernel Hologram builds itself.
- **Oracle**: the unmodified kernel, built from the pinned upstream source, run on the same machine with the same inputs.
- **Lockstep**: running the oracle and a candidate on Hologram's deterministic machine from the same snapshot with the same inputs, and comparing what they do.
- **Embedded**: a unit held in LexLean as data (its compiler-level code) under one evaluator. **Lifted**: the same unit as ordinary LexLean definitions. **Bridged**: a lifted unit proved to agree with its embedded form.
- **Residue**: a function the lifter could not lift, recorded with its reason. Never silently skipped.
- `VERIFY` marks a statement this brief could not check. `E` marks an estimate, with its basis. Check both before relying on them.

## 0. The recommended path

**Keep real Linux running the whole time and replace it one unit at a time with code projected from a LexLean model, starting at the edge Hologram already owns (its virtual devices and the modules its machine loads), and hold every replacement to the real kernel by running both on Hologram's deterministic machine from the same snapshot.** The lifter is UORust's design pointed at C: read the compiler's own intermediate code, hold every function as data under one evaluator so nothing is refused, lift what can be lifted into plain definitions, prove each lift against the evaluator, and keep a register that may only grow. The model becomes the source: what boots is built from the projection, and the upstream C is kept only as the oracle.

This is path D below (path C made cheap and checkable by Hologram's position). It is chosen because every other path either stops booting distributions for years (A, B) or has no way to say when a piece is right (plain C).

The owner's vision, stated after the first draft of this brief, is larger than the kernel: Hologram itself is one canonical, formally verified LexLean model, projected in real time into any Linux experience or application, and the real Linux kernel is part of that model. This brief is the kernel's share of it. Section 6.9 says what "projected in real time" can mean for kernel code and what has to be tested before the words are used.

What it does not give: the whole kernel, proved, for every distribution, in any near term. No project has verified more than about ten thousand lines of kernel; Linux is about forty million. Section 3 states the limits with numbers, and section 9 gives the order in which the rest follows.

## 1. Goal

The owner's words: "study hologram native Linux virtual machine and its kernel. also study lexlean and its capabilities ... explore the most ingenious way to translate Linux kernel as lexlean model. it must be fully compatible with all downstream linux distros and applications. also study how below works and see if we can leverage similar approach to lift Linux kernel code from C to Lexlean https://github.com/UOR-Foundation/UORust. it must be canonical and fully functional. seek the quickest path towards that vision".

The owner's words on 2026-12-07, after reading the first draft: "my vision for hologram to be a canonical lexlean model (formally verified) that can be projected into any Linux OS experience or application. the code will be projected in real time from canonical lexlean model ... this will also be the case for real Linux kernel, it will be a lexlean model".

So the end state is not "Linux, with some verified parts". It is one model, Hologram's, of which the kernel is a part like any window or app: edited only as a model, and what runs is always its projection. Unit-by-unit replacement is the route there, not the destination; section 9 ends when no upstream C is compiled into what runs.

Hologram's standing rule: "LexLean is the canonical model from which every Hologram experience is projected", and every decision is a proved word pinned by κ: "compute once, prove once, look up forever by κ".

The three words that carry the request are defined here as tests that pass or fail. A claim that uses one of them without its test is not allowed.

### 1.1 Canonical

A unit is canonical when all four hold:

1. **Source.** The bytes that run are built from the projection of the unit's model, with no hand edit, and the build records the model's κ, the projection's κ and the toolchain's versions.
2. **Oracle only.** The upstream C for that unit is not compiled into the running kernel. It is compiled only into the oracle.
3. **One model.** The same model, by κ, gives the same projection bytes on every machine (reproducible), and there is one model per unit.
4. **Register.** The unit's row in the frontier register (section 6.10) says which level it has reached: `embedded`, `lifted`, `bridged` or `model-first`, and the row may only move forward.

The kernel as a whole is "canonical to N%" where N is the share of executed kernel code bytes (the `.text` of the image plus loaded modules) that come from canonical units. That number is reported at every phase exit. "The kernel is canonical" without a percentage is not a permitted sentence until N is 100.

### 1.2 Fully functional

At every merge, on x86-64, both of these machines boot from the kernel under test and pass, with nothing skipped:

- **F1, boot.** The pinned Debian 13 root and the pinned Alpine 3.24 root (section 4.1) reach multi-user: Debian answers `systemctl is-system-running` with `running`, as its baseline does in `shell/machine/base.json`'s `warm` list; Alpine reaches its login with OpenRC's default runlevel started.
- **F2, workload.** The workload of hologram-compute `docs/hv/MEASURED.md` (a perl prime sieve, gzip of perl, find over `/usr/share`, SHA-256 of 16 MB, a 256 MB `dd` with fsync) gives the same output bytes as on the oracle, and its time is within the budget of section 8.
- **F3, both engines.** F1 and F2 pass in the tab's emulator (one processor) and on `hologram-hv` with KVM (four processors).

A kernel that boots but fails F2 or F3 is not fully functional. A phase that leaves the system unable to pass F1 to F3 has not ended.

### 1.3 Fully compatible with all downstream distributions and applications

Linux does not promise that one kernel build serves every distribution's own kernel packages; each distribution ships its own configuration and patches. What Linux does promise is the interface to programs: system calls, `/proc`, `/sys`, device nodes, and the boot contract. Compatibility is therefore defined as agreement with the oracle on that interface, test by test:

- **C1, distributions' userlands.** The unmodified root file systems of Debian 13, Alpine 3.24, the current Ubuntu LTS, Fedora and Arch Linux boot to multi-user on the kernel under test, each from its official image pinned by SHA-256. The list is the owner's to extend (decision K6).
- **C2, the kernel's own tests.** `tools/testing/selftests` (kselftest) for the subsystems in the configuration, and the Linux Test Project's `syscalls` suite, are run on the oracle and on the kernel under test. The result vectors (pass, fail, skip, per test) must be equal. No absolute pass rate is claimed; the oracle's own failures are part of the vector.
- **C3, packages.** For a named set of packages (first: coreutils, glibc, util-linux, Python, Perl, systemd, e2fsprogs), the distribution's own test run (Debian's autopkgtest, Alpine's `check()`), gives the same result on both kernels.
- **C4, generated programs.** Programs generated from syzkaller's system-call descriptions run on both kernels in lockstep and give the same results and the same observable effects.
- **C5, distributions' own kernels.** A distribution's own kernel binary still boots unmodified on Hologram's machine. This is true today for Debian and Alpine and must stay true.

Architectures and configurations: x86-64 first, because it is the only architecture both Hologram engines run. One source and one configuration: the original kernel from `torvalds/linux` at a pinned tag, with Hologram's configuration (section 6.3). aarch64 and RISC-V follow only after x86-64 finishes Phase 3; the tab emulator has cores for both.

"All distributions and all applications" as a universal statement cannot be tested and is not claimed. What is claimed is C1 to C5 for a named, growing list.

## 2. Non-goals

- Writing a new kernel that imitates Linux. Section 5 says why.
- Proving the whole kernel correct. The claim per unit is stated in section 6.5 and is usually "agrees with real Linux on every input tried, and where bridged, the lift is proved against the compiler-level code".
- Lifting drivers for hardware Hologram's machine does not present. `drivers/` is the large majority of the source tree (section 4.5) and none of it but virtio, the serial port and a plain display is in scope.
- Changing what a distribution ships. No distribution file is edited; a replaced module is added through the initrd Hologram already builds.
- Hand-writing kernel C, Rust or assembly, or editing a projection. A shim that moves bytes between the kernel's interface and a projected word is allowed only where section 6.6 names it, is counted, and must shrink.
- Running a build farm or a server. Builds run in CI and results are fetched by κ.
- Legal advice. Section 12 asks the owner the licence questions.

## 3. What cannot be done as asked

1. **The whole Linux kernel as a checked model, soon.** The largest kernels ever verified end to end are seL4 (8,700 lines of C, about 200,000 lines of proof, 12 to 25 person-years depending on what is counted), CertiKOS (6,500 lines) and Atmosphere (about 6,000 lines). Linux is over 40 million lines; the part compiled for a small virtual machine is roughly one to two million (`E`, section 8). That is two orders of magnitude beyond anything done. What can be had soon is a kernel that is canonical for a measured, growing share, with real Linux carrying the rest.
2. **LexLean cannot express kernel code today.** The LexLean session's answer, in its words: "a kernel-sized imperative C code base is not expressible today". The language has immutable values only; no pointers, no byte-addressed memory, no unions or bit fields, no function pointers across an export, no `goto`, no threads, atomics, locks or interrupts, and no call out to C or assembly (section 4.2). Phase 1 is chosen to need none of these. Every later phase waits on a named request to LexLean's maintainer (section 7), and those requests are the maintainer's to accept.
3. **Certificates do not scale yet.** Certifying one model the size of MNIST (about 110 functions) takes 56 of 58 CI minutes, and the per-function proof grows faster than linearly (about n^1.4). At that rate a 30,000-function configuration is out of reach. The route that scales is a renderer proved once per target (LexLean PR 654, decision D8; measured in the Wasm spike at about 0.5 s per thousand nodes). Until it exists, large units are "lockstep-agreed", not "certified".
4. **Projected code is slow unless memory is real.** The one measurement of projected code against hand-written code is MNIST: 37 times slower as projected, 6.5 times after five hand rewrites. A kernel that much slower is not functional. The kernel projection must therefore be C whose loads and stores are real loads and stores (request M1), not persistent data structures.
5. **"Compatible with every distribution's kernel" is not a property of one kernel.** A distribution's kernel is its own build. Compatibility here is C1 to C5: the userland contract, plus each distribution's own kernel still booting unmodified.
6. **Many processors.** The tab machine has one processor and is deterministic; `hologram-hv` runs four and is not. Lockstep comparison is exact only on one processor. Claims about a unit on many processors are test evidence, stated as such, until LexLean has a model of concurrency (request M6). Verified concurrent kernels exist only at the size of CertiKOS.
7. **The compiler stays outside the proof.** The projection is compiled by clang or gcc. No verified compiler builds Linux (`VERIFY`: no source found saying CompCert can; it rejects parts of the GNU C the kernel requires). Agreement of compiled code with the model is by lockstep, not proof.
8. **"Projected in real time" is not yet true of kernel code, and "formally verified" is true only unit by unit.** Today LexLean's live lane gives new text for an edit in about 15 ms for TypeScript, and 13 to 16 ms for `c-core` on an unmerged test branch. That C is uncertified, is not shaped like kernel C, and still has to be compiled (seconds) and loaded. The certified lane lags by minutes, because certificates dominate. No one has loaded projected code into a running kernel. Section 6.9 gives the wording that is safe now and the tests that would make the stronger wording true.
9. **Lean proves the model, not the glue.** The module's entry points, symbol exports and the byte-moving shim are unproved. They are held by tests and by planted defects, and counted.

## 4. Sources, as studied

### 4.1 Hologram's Linux machines and the kernels they run

Read from Hologram `origin/main` (`shell/machine/base.json`, `docs/NATIVE-MACHINE.md`), hologram-compute `origin/main` (`crates/hologram-hv`, `crates/hologram-emulator`, `docs/hv/MEASURED.md`, `docs/research/x64-idle-and-block-profile.md`) and holo-linux `origin/main`.

**Kernels.** Both are the distributions' own, unmodified, each used only with its pinned SHA-256.

| Machine | Kernel | Where pinned |
|---|---|---|
| Debian 13 (trixie), console and Xfce desktop | Debian's `linux-image-amd64`, release `6.12.118+deb13-amd64`, with Debian's initramfs and systemd as PID 1, from Debian's snapshot archive of 2026-12-01 | `base.json` `debian.root.vmlinuz` `f080f76a…`; the release string is in `docs/hv/MEASURED.md` |
| Alpine 3.24.4, console and Xfce desktop | Alpine's `vmlinuz-virt` from `alpine-virt-3.24.4-x86_64.iso` (kernel 6.18 per `docs/LINUX-DESKTOP-EXPLORATION.md` in PR #148; `VERIFY` the exact release) | `base.json` `x64.files["alpine.iso"]` `157d353f…` |
| Older RISC-V devcontainer machine | Hologram's `devcontainer-kernel.gz` | `base.json` `files["kernel.gz"]` |

No Hologram repository holds a kernel configuration of its own. holo-linux (`app/src/Kernel/*.lex.tex`) is the machine's proved decisions (RAM map, page access, CPU identification, the machine record), not a kernel. Its README still says "No emulator exists yet"; the emulator is in hologram-compute.

**The tab engine.** Hologram's own x86-64 core in Rust, compiled to WebAssembly: `crates/hologram-emulator/src/emulator/x64.rs` (11,570 lines), `x64_jit.rs` (5,310), `x64_legacy.rs` (3,476), `x64_fpu.rs` (1,397), `x64_pager.rs` (317). Built to the Intel SDM and checked against `qemu-system-x86_64` as the differential oracle. One processor, SSE2 only. Three tiers: interpreter, decode-once, and a compiler from guest pages to WebAssembly.

Two properties matter most here:
- **It is deterministic.** The guest clock is its instruction count. A build fails if a snapshot's hash differs. `x64-idle-and-block-profile.md` records a real amd64 Linux boot run whole and in 57 pieces ending with the same console, instruction count (418,320,411), registers, interrupt counts and all 512 MiB of RAM.
- **Everything is named by κ.** RAM pages and disk blocks are 4 KiB pieces named by BLAKE3; a machine is resumed from a manifest, never booted by a visitor.

**The native engine.** `hologram-hv` (hologram-compute `crates/hologram-hv`, 1.2 MB binary): KVM on Linux and WSL2, with Windows (WHP) and macOS back ends unfinished. No firmware: `boot.rs` unpacks the pinned `vmlinuz` to its ELF and enters it at its PVH entry (`XEN_ELFNOTE_PHYS32_ENTRY`), 32-bit protected mode, with an `hvm_start_info`, an E820 map, and ACPI tables (RSDP at `0xF0000`, FADT, MADT, a DSDT with one `LNRO0005` device per virtio-mmio window). Measured on one desktop under nested KVM: cold boot to the first command 0.78 s, wake from a κ snapshot 0.11 s, monitor memory 3.9 MB.

**Devices the guest sees** (`layout.rs`, shared with the tab emulator so drivers bind to the same addresses on either engine):

| Device | Where | Interrupt |
|---|---|---|
| 16550 serial console (COM1) | port `0x3F8` | GSI 4 |
| virtio-blk, the root disk | MMIO `0xD0000000` | GSI 11 |
| virtio-9p, `/workspace` | `0xD0000200` | GSI 10 |
| virtio-net, to a userspace NAT | `0xD0000400` | GSI 12 |
| virtio-vsock, the guest agent (native only) | `0xD0000600` | GSI 13 |
| Local APIC, I/O APIC, kvm-clock or TSC | `0xFEE00000`, `0xFEC00000` | |
| Tab only, desktop images: bochs display 1024x768, virtio keyboard and tablet | | |

No PCI on the native engine (`pci=off`), no CMOS clock, no USB, no sound, no GPU.

**What the guest kernel is asked to do.** The native command line is `console=ttyS0 root=/dev/vda rw quiet random.trust_cpu=on 8250.nr_uarts=1 i8042.noaux i8042.nomux i8042.nopnp i8042.dumbkbd tsc=reliable no_timer_check pci=off panic=-1 reboot=t`. The initrd Hologram builds holds its guest agent as `/init` and exactly these 17 modules from the pinned disk's own module tree (`boot::MODULES`), in load order:

`crc32c_generic`, `crc16`, `mbcache`, `jbd2`, `ext4`, `virtio_mmio`, `virtio_blk`, `vsock`, `vmw_vsock_virtio_transport_common`, `vmw_vsock_virtio_transport`, `netfs`, `9pnet`, `9pnet_virtio`, `9p`, `failover`, `net_failover`, `virtio_net`.

So the code that runs for Hologram's workloads is: the kernel's built-in core (boot, memory, scheduler, VFS, the TCP/IP stack, the serial driver, the virtio core), plus those 17 modules, plus whatever systemd and the workload reach. Nobody has measured which built-in functions actually execute; Phase 1a does (section 9).

**Why this matters for the lift.** Hologram decides which modules the guest loads, controls every device the kernel talks to, can replay any run exactly on one processor, and names every byte by κ. No general kernel project has all four.

### 4.2 LexLean: what it can express, prove and build

From the LexLean coordinating session (2026-12-07; it notes its answer was collected by a read-only helper from its design notes and the repository), the notes in the sessions' shared folder (`lexlean-plan.md`, `lexlean-rust-facts-for-vmm.md`, `imperative-core-design.md`, `c-target-design.md`, `wasm-webgpu-spike/RESULTS.md`), and `gh` against `UOR-Foundation/LexLean`.

**Versions.** Latest release 0.4.6 (2026-12-05). Hologram pins 0.4.3 through prism-code 0.11.14 (language 1.2, Lean 4.32.2). 0.5 is not cut (issue 695 asks for a pinnable pre-release). On `release/v0.5`: `serve` has landed (PR 690); the imperative core and ts-std (688), the shared projection layer (689), the C targets (696 `c-core`, 701 `c-std`), Kotlin (697), per-language certification (709, 710) and the Wasm target proposal (654) are open.

**What a model is.** A pure calculus: `unit`, `bool`, `nat` and `int` (64-bit, exact, overflow is a declared error), fixed widths `u8` to `i64`, strings, bytes, `option`, `result`, pairs, lists, and algebraic data types. Functions are total up to fuel. Theorems are checked by Lean's kernel with the axiom set `[propext, Classical.choice, Quot.sound]`.

**What it cannot express today** (the session's list; each item is "not possible today"):
- Mutable state other than loop state; "no aliasing. Every value is immutable except loop state".
- Raw pointers, pointer arithmetic, a flat byte-addressed memory.
- Struct layout fixed by the model, unions, bit fields. Records are tagged; the C printer picks the layout.
- Function pointers across an export. Closures are turned into tagged records and only first-order values cross.
- `goto`. Loops exist only as self tail calls. Non-tail recursion needs a declared `recursion` effect.
- Threads, atomics, locks, preemption, interrupts. The one intended shape is a command root `step(state, event) -> (state, request)` (RB-24, landed for rust-std), whose requests cover files, process and exit only.
- Calling out to C or assembly.

**What it builds.**
- `rust-core`: `#![no_std]`, no allocator, `#![forbid(unsafe_code)]`. Refuses anything needing a heap. Certified (certificates A, B, E). Exports a Rust-ABI `run`; a C boundary needs a hand-written shim.
- `rust-std`: heap values as `Rc`, persistent lists. Certified.
- `c-core` (PR 696, draft, uncertified): freestanding C11, no pointer at all, every value a struct passed by value, no undefined behaviour by construction, `stdint.h` and `stdbool.h` only, an empty undefined-symbol list, exports `<pkg>_<root>`. Its arithmetic was measured equal to a 128-bit oracle on 2,000,256 cases and clean under UBSan on gcc 15.2 and clang 21.1.
- `c-std` (PR 701, draft): reference-counted heap values.
- Wasm (PR 654): a proposal, no code.

**Scale and speed, measured.**
- Largest model: MNIST, 166 declarations, about 110 functions, a 3.98 MB module, a 298 KB crate. Cold check about 1 s; 37 to 78 ms after an edit in a kept `serve`. Lean's checker 24 s at 1.5 GB.
- Certificates: 56 of 58 CI minutes. Issue 694 (open): certificate A runs out of memory on large literals (one case peaked at 13 GB). Per-root proof cost grows about n^1.4; with a renderer proved once it is about 0.5 s per thousand nodes (spike, measured).
- Speed of projected code: one measurement, MNIST. Certified Rust 27.8 ms, 4.8 ms after five hand rewrites, against 0.74 ms hand-written: 37 times and 6.5 times slower.
- The preservation library is 32 MB of kernel-term data, 90.5% of it Rust-only; the imperative core exists to stop that being repeated per language.

### 4.3 UORust and rs2lex: how Rust is lifted today

**UORust** (`UOR-Foundation/UORust`, `main` at `f4332bf0`, v0.4.0, 916 commits from 2026-11-11 to 2026-12-03, 77,009 lines in `crates/uorust/src`). A CLI that reads a Cargo workspace and emits a Prism project of LexLean modules. Its README says it "does not prove every Rust program correct". Three mechanisms:

1. **Surface lift** (`lift.rs`, from the `syn` syntax tree). The total pure fragment only. Mutable state, loops and unchecked arithmetic become residue.
2. **The MIR path** (`mir/lower.rs`). Input is rustc's own mid-level code (MIR), dumped as text; the kind tables are generated from rustc's definitions and matched exhaustively. The translation is functional, as Aeneas's is: a shared borrow is its value; locals are threaded through the control-flow graph; a `&mut` parameter is returned beside the result; a loop is a recursive definition over the locals live at its header, with a measure taken from its exit condition. Every assert, panic, overflow and bounds check becomes a theorem. Raw pointers go through a threaded memory value with allocations and provenance (`mir/memory.rs`); each access carries a validity theorem, and a read at a different type than was written is residue.
3. **Deep embedding** (`embed.rs`, with `Mir.lex.tex`, 3,707 lines). Every MIR body becomes a value of one datatype, run by one fuel-indexed small-step evaluator. It never refuses a body; an undefined construct evaluates to `Outcome.undefined`.

**Its guarantees.** A translation is admitted only with a `proved` row in `lift-verdicts.toml`, keyed by the function's κ; an undischarged obligation makes the function residue. `bridge.rs` proves, with no axioms, that the lifted definition refines the evaluator run on the embedding. A differential check runs `core`'s scalar methods through rustc's build and through the evaluator. A ratchet refuses any commit that lowers the count of certified functions. There is no byte round trip, and every conformance ID is at level `build`, which it defines as "Evidence, not a proof".

**How far it has got** (its `frontier.toml` files): `core`, 10,647 of 15,993 bodies translated, 15,961 embedded, 381 bridged, 10,235 pending. `std`, 82 of 4,206. Registry crates, about 9,356 of 230,906 bodies. Its own translator, 175 of 674 functions certified. A real program (SPL Token, issue 12): 3 of 193 functions. Open draft PR 102 is blocked on a 300 s proof-replay timeout. Not confirmed: any treatment of concurrency, atomics or inline assembly.

**rs2lex** (`tooling/rs2lex/` on `origin/claude/rs2lex-translator` at `1722b77c48` in the LexLean repository; PR 636, closed unmerged 2026-12-01). About 6,800 lines of Python reading Rust source and rustc's typed tree, written for one crate. Loops become folds or fuel; `&mut` is returned and rebound; all unsigned integers become one unbounded `Nat`; panics are not preserved. It refuses `unsafe`. Faithfulness is differential testing only (18,932 cases, one difference found and fixed). 2,111 of 3,607 functions of the LexLean compiler, 34% of bytes.

**Does either carry over to C?**
- rs2lex: no. It has no memory model and no fixed-width integers, and refuses `unsafe`, which is all that a C-to-Rust translator produces.
- UORust through c2rust: mechanically yes, practically no. c2rust emits raw pointers, unions, `static mut` and libc calls, which land on UORust's weakest path. It would add a second unverified translator in front of the first, and c2rust has only ever handled single kernel modules after patching (`VERIFY`).
- **UORust's design, with a new front end: yes, and this is the recommendation.** What is language-neutral in it: reading a compiler's own control-flow-graph code instead of source; the deep embedding under one evaluator that refuses nothing; the lowering of a control-flow graph into recursive definitions with loop measures; an obligation per possible fault; a threaded memory value; the proved bridge from lifted to embedded; the verdict register keyed by κ; the ratchet. What is rustc-specific and must be rebuilt: the parser, the kind tables and the layouts. For C the matching compiler code is LLVM IR as clang emits it for the kernel (section 6.4).

### 4.4 Prior art

Checked on the web 2026-12-07 unless marked. What each implies is stated last.

| Work | What it achieved | Size and cost | Implies |
|---|---|---|---|
| seL4 | Functional correctness of a microkernel's C against a specification, in Isabelle; on AArch32 also binary correctness by translation validation of gcc's output (Sewell, Myreen, Klein, PLDI 2013). x86-64: functional correctness only. Boot code and many-processor operation not covered | 8,700 lines of C, about 200,000 lines of proof, about 12 person-years for the proof and about 25 in all | Full proof costs about 20 lines of proof per line of C. Out of reach for Linux. Its binary validation shows that checking compiled code against a model function by function works |
| AutoCorres (seL4's tooling) | Lifts C, through a C parser, from a deep form to monadic definitions, generating the refinement proof | Used on seL4's C subset: no `goto`, no unions as Linux uses them (`VERIFY`) | The embedded-then-lifted-with-a-generated-proof shape is proven. UORust uses the same shape |
| CertiKOS, SeKVM, Atmosphere | CertiKOS: a concurrent kernel, 6,500 lines. SeKVM: KVM split so that a 3.8 thousand-line core is verified and 2 million lines of Linux are left untrusted. Atmosphere: Rust with Verus, about 6,000 lines | 2 to 3 person-years each | Everyone who touched Linux shrank the verified part instead of verifying Linux. Concurrency proofs exist only at this size |
| CompCert, Cerberus, VST | CompCert: a verified compiler for most of ISO C99, about 10% slower than `gcc -O1`. Cerberus: an executable semantics for ISO and "de facto" C. VST: a program logic over CompCert's C (`VERIFY`, not checked) | CompCert about 100,000 lines of Coq (`VERIFY`) | None accepts the kernel's GNU C. Cerberus's own finding: real code depends on `-fno-strict-aliasing` and `-fwrapv`, which the standard does not describe |
| CompCert4Lean (arXiv 2611.21084, November 2026; abstract only read, `VERIFY`) | CompCert 3.17's compiler core ported to Lean, with a Lean-checked semantics of CompCert C | Reported as six weeks by one expert directing agents | A Lean-kernel-checked C semantics now exists. It is CompCert C, not kernel C, but it is the nearest thing to reuse for the source-level route |
| Clift (github.com/eisbaw/Clift; `VERIFY`) | An AutoCorres-style lifter from clang's syntax tree into Lean 4 | 260 small functions, no `goto`, inline assembly as axioms | Someone has started the source-level route. It is small |
| c2rust, DARPA TRACTOR | c2rust emits unsafe Rust that mirrors the C. TRACTOR (from 2024) is ongoing; its manager's 2026 keynote says evidence of equivalence is the hard part | Kernel code: single modules only | C to Rust first buys nothing here: it moves the problem and adds an unverified step |
| Rust for Linux | No longer experimental (2025 Maintainers Summit). Binder merged in 6.18; GPU drivers in progress | Tens of thousands of lines (`VERIFY`) | The kernel accepts a second language unit by unit behind its internal interfaces. That is the mechanism path C relies on, and it took five years to be accepted |
| gVisor | A user-space kernel in Go. 295 of 385 amd64 system calls fully or partly implemented | About eight years | Reimplementing the interface tops out at a few hundred calls with partial flags |
| Asterinas | A Rust kernel with the Linux interface, 240+ system calls at v0.19.0 (October 2026), an experimental NixOS distribution | Several years, a research group | The best reimplementation still cannot run an arbitrary distribution |
| WSL1 | Linux system calls on the Windows kernel. Abandoned for WSL2, which runs a real kernel; Microsoft's reason: it was "challenging to implement all of these system calls" and every kernel change had to be repeated | | The one vendor that tried full compatibility without Linux's code switched to running Linux |

### 4.5 Linux, as numbers

- **Version.** 6.12 is a long-term kernel and is what the pinned Debian runs. `v6.12` is the tag read here.
- **The whole tree.** Over 40 million lines since 6.14 (reported January 2025). By bytes of `.c` and `.h` at `v6.12` (measured through the GitHub tree API; the listing is cut off after `include/`, so only these directories are complete): `drivers/` 1,030 MB in 31,590 files; `arch/` 60 MB (of which `arch/x86/` 11.7 MB); `fs/` 46.5 MB; `block/` 1.9 MB; `crypto/` 3.5 MB. Assembly files (`.S`) in those directories: 9.2 MB.
- **System calls.** 383 native x86-64 entries in `arch/x86/entry/syscalls/syscall_64.tbl` at v6.18 (336 common plus 47 64-bit), plus 36 x32 (`VERIFY`: counted by a tool; recount).
- **The units of section 4.1, lines at `v6.12`** (measured with `wc -l`): `lib/crc16.c` 65; `crypto/crc32c_generic.c` 168; `lib/crc32.c` 344; `fs/mbcache.c` 445; `drivers/virtio/virtio.c` 622; `virtio_mmio.c` 875; `virtio_ring.c` 3,250; `drivers/block/virtio_blk.c` 1,700; `drivers/net/virtio_net.c` 6,878; `net/9p/trans_virtio.c` 837; `net/vmw_vsock/virtio_transport.c` 949; `drivers/char/hw_random/virtio-rng.c` 259. By bytes: `fs/ext4/` 1.86 MB (about 60,000 lines, `E` at 30 bytes a line), `fs/jbd2/` 0.28 MB, `fs/netfs/` 0.26 MB, `fs/9p/` 0.15 MB, `drivers/virtio/` 0.36 MB.
- **How the kernel is compiled** (top `Makefile` and `arch/x86/Makefile` at `v6.12`, read): `-std=gnu11 -fno-common -fno-strict-aliasing -fno-strict-overflow -fno-delete-null-pointer-checks`, automatic variables zero-initialised where the configuration asks (`-ftrivial-auto-var-init=zero`), and on x86-64 `-mno-sse -mno-mmx -mno-sse2 -mno-avx -mno-80387 -mno-red-zone -mcmodel=kernel`. This is not ISO C. Three of C's worst undefined behaviours (signed overflow, type-based aliasing, null-check removal) are switched off by the kernel's own build, and there is no floating point. The dialect to model is "C as the kernel compiles it", which is smaller than ISO C's problem.
- **Test suites.** kselftest in `tools/testing/selftests`. The Linux Test Project: thousands of tests, mostly system calls (exact current count `VERIFY`). syzkaller's descriptions: hand-written, machine-readable, incomplete for drivers.
- **Licence.** The kernel is GPL-2.0-only; user-space interface headers carry `GPL-2.0 WITH Linux-syscall-note`, which says that programs using the kernel through normal system calls are not derived works.

## 5. The four paths, and the choice

**A. Mechanical lift of the whole kernel, then boot the result.**
Loses. Nothing boots until everything is lifted, so there is no functional system for years and no early evidence the method works. LexLean cannot express the result today (section 4.2). The projected code would be many times slower (section 3, item 4). C to Rust first adds an unverified translator and lands on both existing lifters' weakest paths (section 4.3). What survives from A: the mechanical lifter itself, used unit by unit inside D.

**B. Model the interface, generate a new kernel from it.**
Loses on the owner's own bar. gVisor reached 295 of 385 system calls in about eight years; Asterinas 240 in several; WSL1 was abandoned. "Fully compatible with all downstream distributions" is exactly what this path has never delivered. It also throws away the kernel's code, so it is not a translation of Linux. What survives from B: the interface as the yardstick. C2 to C4 are B's tests, used to judge D.

**C. Hybrid by subsystem, real Linux running throughout.**
Right shape, and the way Rust entered the kernel. As usually stated it has two holes: no cheap way to know a replaced piece is right, and no definition of the model being the source.

**D. Chosen: C, with three things only Hologram has.**

1. **The lockstep oracle.** Hologram's tab machine is deterministic and names all state by κ. So the unmodified kernel is not just a reference to read; it is an executable specification that can be replayed. Any run can be repeated exactly with one unit swapped, and every call into that unit can be recorded with its inputs and outputs. That gives each unit an unlimited supply of real test vectors and a pass/fail comparison of the whole machine's observable behaviour. No general kernel project has this, because none controls the machine.
2. **The module as the unit.** Hologram already builds the initrd and chooses the 17 modules the guest loads. Replacing one `.ko` needs no change to the distribution and no rebuild of the rest of the kernel. So the first canonical unit can run under an unmodified Debian userland within weeks (in the oracle kernel built from `torvalds/linux`, section 6.3).
3. **Both sides of the wire.** The guest's virtio drivers and Hologram's virtio devices are the two ends of one protocol. Hologram's ends are Rust it owns (`crates/hologram-hv/src/virtio/`, about 1,750 lines), which UORust can lift today with no C front end. One LexLean model of each virtio protocol can then be the source of both the device (projected to Rust) and, later, the driver (projected to C). The contract is proved once and held on both sides.

And UORust's design for the lift itself: embed everything, lift what can be lifted, prove the bridge, never refuse silently, ratchet forward.

**What would overturn the choice.**
- Lockstep cannot be made exact for a swapped module on one processor (for example because module load addresses or timing leak into observable behaviour in ways that cannot be normalised). Then D loses its oracle and falls back to plain C with test suites. Phase 1a tests this first.
- LexLean's maintainer declines a memory effect (request M1). Then lifted kernel code cannot be projected at usable speed, and the model can be canonical only for pure units. The fallback is to keep `embedded` and `bridged` as the end state for stateful code: a checked model of real Linux that is not its source. That is a smaller claim and must be reported as such.
- Phase 2 lifts under 20% of the functions of its target units after the planned work. Then the mechanical lift does not pay, and stateful units should be written model-first against the oracle, subsystem by subsystem (slower per line, but each is a real specification).
- A projected unit cannot get within 1.1 times the oracle's speed after M1. Then replacement stops at units off the hot paths.

## 6. The method

### 6.1 Levels, and what each claims

Each unit sits at one level. The levels are UORust's, with one added at each end.

| Level | What exists | Claim | Evidence |
|---|---|---|---|
| 0, oracle | The upstream unit, compiled as upstream compiles it | None; it is the reference | The pinned source and toolchain |
| 1, embedded | The unit's compiler-level code as a LexLean value under one evaluator | The evaluator, run on this value, behaves as the compiled unit on every recorded call | Lockstep vectors; evidence, not proof |
| 2, lifted | Ordinary LexLean definitions per function, obligations per possible fault | The definitions are checked by Lean's kernel; each obligation is proved or the function is residue | Proof for the obligations; lockstep for agreement with the oracle |
| 3, bridged | A proof that each lifted definition refines the evaluator on the embedding | The lift itself is correct, relative to the evaluator's semantics | Proof, with the exact axiom set |
| 4, canonical | The running unit is built from the model's projection (section 1.1) | The model is the source | The build record by κ; F1 to F3; lockstep against the oracle |
| 5, specified | Theorems that say what the unit is for (a checksum equals its polynomial; a queue never loses a buffer) | A property of Linux's behaviour, proved | Proof |

A unit may reach level 4 without level 3 (model-first units in Phase 1 do: they are written from the specification and held to the oracle by lockstep). A unit may sit at level 3 without reaching 4 (when projection is too slow or blocked on a LexLean request). The register records both facts separately; the percentage of section 1.1 counts level 4 only.

### 6.2 The oracle, in detail

Build this first; everything else leans on it.

- **Baseline run.** From a pinned snapshot κ, the tab emulator (run natively as Rust, not in a browser, for speed) runs the oracle kernel on a scripted input (console bytes at given instruction counts, the workload of F2, a test suite). It records the observable trace: console bytes, every virtio request and response on each queue, the final disk's κ, exit codes, and the kernel log with timestamps removed.
- **Candidate run.** The same snapshot, the same script, with one unit swapped. The trace must be equal after a stated normalisation (addresses of modules, instruction counts between events). The normalisation is itself a registered, tested rule; anything it hides is listed.
- **Call recording.** For a chosen unit, the emulator records every entry into and return from its exported functions: argument registers, the memory the call read (as 4 KiB pieces by κ, fetched lazily), the return value and the memory it wrote. These are that unit's vectors. They replay against the evaluator (level 1), the lifted definitions (level 2) and the projected code (level 4) without booting anything.
- **Coverage.** The emulator counts which instructions of the unit ran. A unit whose vectors do not reach a function has no evidence for that function, and the register says so. A planted defect in a function that no vector reaches will not be caught; that function is not claimed.
- **Many processors.** The same suites run on `hologram-hv` with four processors, oracle and candidate, comparing result vectors only. This is weaker evidence and is labelled "tested on four processors".

The trace format, the normalisation and the comparison are decisions, so they are LexLean words in holo-linux's model, proved where finite and vector-tested otherwise.

### 6.3 Input: the original Linux kernel, which version, which configuration

The owner's instruction, 2026-12-07: "make sure to use original Linux kernel for this https://github.com/torvalds/linux". This replaces the first draft's choice of Debian's patched source, and it overrides any sentence elsewhere in this brief that speaks of replacing modules "inside Debian's unmodified kernel" or building against Debian's headers: read those as "inside the oracle kernel built from `torvalds/linux`".

- **Source.** `torvalds/linux` at one release tag, pinned by its commit hash and used only with it. Default: `v6.12` (commit `adc218676eef25575469234709c2d87185ca223a`), the long-term release the pinned Debian kernel descends from and the one measured in section 4.5. `torvalds/linux` holds mainline releases only; the 6.12.y fix releases that Debian tracks (6.12.118) live in the separate stable tree, so a kernel built from the tag lacks those fixes. The newest mainline release is the alternative (7.3 at the time of writing; `v7.4-rc6` is the newest tag). Decision K13.
- **The oracle.** The kernel built from that tag, unpatched, with the configuration below and the pinned toolchain. It boots the unmodified Debian 13 and Alpine 3.24 root file systems on both engines. Its image and each of its modules has a κ. Every unit is replaced in this kernel and compared with this kernel.
- **The configuration.** One Hologram configuration for the devices of section 4.1, starting from the upstream `x86_64_defconfig` plus `kvm_guest.config`, with the 17 units of section 4.1 built as modules (as Debian builds them) so that each can be swapped on its own, and with what F1 to F3 and C1 to C4 need (systemd's requirements, cgroups v2, namespaces, the file systems and network features the distributions' userlands use). Two variants: one processor and no kernel preemption for lockstep (`CONFIG_SMP=n`, `CONFIG_PREEMPT_NONE=y`), and `CONFIG_SMP=y` for the native engine. It is recorded as a file by κ, with every option that differs from the upstream defaults listed with its reason. The configuration's decisions (which options, why) are LexLean words (6.9).
- **Toolchain.** One pinned clang and LLVM version for the oracle and for every projection (the kernel builds with `LLVM=1`), recorded by version and by the κ of its binaries. The build is made reproducible as the kernel's own documentation describes (fixed build timestamp, user and host), so the oracle image has one κ.
- **Distributions' own kernels.** Debian's and Alpine's kernel binaries keep booting unmodified on Hologram's machine (C5). They are no longer where units are replaced: a module built from the upstream tag does not match their symbol versions. Their userlands are the C1 targets on the oracle and on the kernel under test.
- **What this simplifies.** No dependence on Debian's headers, module signing or `CONFIG_MODVERSIONS`; the build overlay of 6.6 for built-in code is available from the first day; the oracle is reproducible from one public commit.
- **What it costs.** The first units run in a kernel Hologram built, not in the kernel a distribution shipped. The distribution's userland is still unmodified.

### 6.4 The lift, hard case by hard case

The lifter (working name `c2lex`; the name is the executing session's to choose) reads LLVM IR, not C source. This is UORust's central choice carried over: let the compiler's front end resolve the surface language, and lift what the compiler actually compiles.

| Hard case | Treatment |
|---|---|
| **The preprocessor and configuration** | Gone before the lifter sees anything. clang is run exactly as the kernel build runs it for one configuration, emitting IR per translation unit before optimisation. A model is therefore of one configuration; a second configuration is a second model, and what they share is shared by κ per function. State this limit wherever a model is named |
| **GNU C extensions** (statement expressions, `typeof`, computed `goto`, attributes, `__builtin_*`) | Resolved by clang into IR. The lifter needs IR's constructs only. Builtins that survive as IR intrinsics get one evaluator rule each, from LLVM's language reference, cited as an imported authority |
| **`goto` and irregular loops** | IR is already a control-flow graph. Lower it as UORust lowers MIR: each loop header becomes a recursive definition over the live values, with a measure from its exit condition where one can be found and fuel otherwise. A graph that is not reducible is residue until the evaluator can carry it |
| **Undefined behaviour** | Three cases. (1) Switched off by the kernel's flags: signed overflow wraps, no type-based aliasing, null checks stay. The evaluator implements those flag semantics, and the build asserts the flags are present. (2) Still undefined in IR (a shift past the width, division by zero, an out-of-bounds `getelementptr inbounds`, a read of `undef` or poison): each site becomes an obligation, exactly as UORust makes each panic a theorem. Proved, or the function is residue. (3) The evaluator gives `Outcome.undefined` and never guesses |
| **Pointers and memory** | Two levels, as UORust. In the evaluator: one flat byte-addressed memory per address space, with allocations and provenance. In lifted code: a threaded memory value with an explicit read set and write set per function, taken from the recorded calls and then proved. Where a function only touches memory reachable from its arguments in a fixed layout, lift it to a definition over typed values and state the layout as a separate, checked fact. Type-punned reads, which the kernel uses freely, are bytes in the evaluator and residue for the typed lift until request M2 |
| **Struct layout, unions, bit fields** | Taken from the IR and the target's data layout, not chosen by a printer. The model must fix them (request M2), because the kernel's interfaces are layouts |
| **Function pointers and operation tables** (`file_operations`, `virtio_driver`) | In the evaluator: an address is a value, a call through it looks the function up. In lifted code: a closed set of callees per call site where the recorded calls and a static scan agree, turned into a tagged dispatch as LexLean already does for closures; otherwise residue. At the kernel boundary a table of C function pointers is needed (request M3) |
| **Concurrency and locking** | Phase by phase. On the one-processor, non-preempting lockstep build, code between two points where interrupts are enabled is sequential, and spinlocks compile to nothing but interrupt masking. Lift that first and say so. Locks, atomics, RCU and per-processor data are named operations with stated contracts, not lifted bodies, until request M6. Many-processor behaviour is tested only |
| **Interrupts** | The kernel as `step(state, event) -> (state, effects)`, LexLean's one existing shape for a running system: an event is a system call, an interrupt from one of the devices of 4.1, or an exception. On the lockstep build an interrupt arrives only at an instruction count, which the emulator records. Handlers are lifted as functions of the state at that point |
| **Inline assembly and `.S` files** | Not C, and not lifted as C. Each is embedded as its machine instructions under the x86-64 machine model, which is the same semantics the emulator implements (Intel SDM, checked against QEMU). Phase 1a counts the sites in each unit. A unit's assembly is residue for levels 2 to 4 unless it is one of a short list of patterns (a port read or write, an MMIO access, a barrier, a single privileged instruction) that get a named operation |
| **Per-architecture code** (`arch/x86`, 11.7 MB) | Last. It is where assembly, page tables and entry code live, and it is the part best described by the machine model. It stays at level 0 or 1 until stage B |
| **Drivers** | Only the drivers for the devices of 4.1. Everything else in `drivers/` is out of scope and is not compiled in configuration two |
| **Macros that generate code** (`EXPORT_SYMBOL`, `module_init`, tracepoints, static keys, alternatives) | These are linker-section and patching contracts, not functions. Each is a named item of the module boundary (6.6) with a test. Runtime code patching (alternatives, static keys, ftrace) is switched off in configuration two where the kernel allows it; where it does not, the patched sites are listed and stay at level 0 |

**Why IR and not the C source.** Source-level lifting meets every GNU extension and the preprocessor head on; nothing accepts kernel C today (section 4.4). IR is what the proven design reads. The cost: IR is less readable than C, its semantics has `undef` and poison, and it changes between LLVM versions, so the version is pinned and an upgrade is a re-lift. A lifted definition should still read like the C it came from; where it does not, the function's model carries its source location and the C as a cited comment. **Decision K3** asks the owner whether to try the source route (through CompCert4Lean's Lean-checked C semantics) as a second lifter for the subset it accepts. The default is no.

**Model-first units.** Where a unit has a public specification (a checksum's polynomial, a compression format, a virtio device's chapter in the OASIS specification), write the model from the specification, prove it against the specification (level 5), and hold it to the oracle by lockstep. This is faster than lifting for such units and gives a stronger claim. Phase 1 is all model-first.

### 6.5 How equivalence is established, and which claims get which

| Claim | Means | Method |
|---|---|---|
| "Proved" | Lean's kernel accepted a theorem; the axiom set is printed | Obligations (no fault), the bridge (lifted refines embedded), specifications (level 5). Never used for agreement with compiled code |
| "Certified projection" | LexLean's certificates A, B and E hold for the projected code | Only targets LexLean certifies: `rust-core` and `rust-std` today. A C projection prints `certified: false` until LexLean certifies C, and the register repeats that |
| "Lockstep-agreed" | Equal observable trace against the oracle on the listed runs, on one processor, with the unit's instruction coverage stated | Section 6.2. This is the claim for compiled code |
| "Vector-agreed" | Equal outputs on the unit's recorded calls, count and coverage stated | Replay without a boot. Used for levels 1 and 2 and for fast iteration |
| "Byte-identical" | The projected unit compiles to the same machine code as the oracle's unit, after relocations are normalised | Compare object code. Not required. Where it holds, agreement is free and the unit costs no speed; report the share of functions for which it holds |
| "Tested on four processors" | Equal result vectors of the suites on `hologram-hv` | Section 6.2, last item |

Rules:
- A sentence about a unit names one of these and nothing stronger.
- Every gate is shown to fail on a planted defect before it counts (AGENTS.md, "Gate quality"). For lockstep: one changed constant in the model must change the trace. A unit for which no planted defect changes any trace is not exercised, and is not claimed.
- Vectors are evidence. They never become "proved" by accumulation.

### 6.6 Replacing a unit

**A module, in the oracle kernel (Phases 1 to 3).**
- The projected code (C, or a `rust-core` object if the C target has not been released; decision K2) is compiled against the oracle's own build tree and linked with a boundary file into a `.ko` with the same name and exported symbols as the module it replaces.
- The boundary file is the unproved part: `module_init`, `EXPORT_SYMBOL`, `MODULE_LICENSE("GPL")`, and, until request M4, a loop that hands bytes from a kernel pointer to the projected word. It is generated from a table in the model where possible, counted in lines per unit, and must shrink phase by phase. A boundary that contains a decision is a defect.
- Hologram's initrd builder (`boot::MODULES` in `hologram-hv`, and the matching step for the tab machine) takes the replacement by κ in place of the oracle's module. No distribution file changes. The word that picks a module is a LexLean word in holo-linux's model: a replaced module is used only when its κ is in the register at level 4.

**Built-in code, in a kernel Hologram builds (after Phase 3).**
- Configuration two is built from the pinned source with the kernel's own build system, with one change: for each unit at level 4, the object file comes from the projection instead of the upstream `.c`. The mechanism is a build-system overlay that maps a source path to a projected file by κ; it does not patch upstream files.
- The resulting image has a κ. It boots on both engines through the paths that exist (PVH entry on `hologram-hv`).
- The oracle is the same build with no overlay. Its image κ is pinned.

### 6.7 Both sides of the virtio wire

For each device of 4.1, one LexLean model of the protocol (the queue discipline of the split virtqueue, the device's request and response formats, feature negotiation), written from the OASIS virtio specification as the imported authority.

- **Device side, now.** Hologram's Rust devices (`crates/hologram-hv/src/virtio/`: `mod.rs` 598 lines, `blk.rs` 155, `net.rs` 260, `fs.rs` 98, `serial.rs` 213, `vsock.rs` 430) are lifted with UORust as it is and bridged to the protocol model, or re-projected from it as `rust-core` words where they fit. This uses UORust for what it already does and needs nothing new from LexLean. It is hologram-compute's code and that repository's rules apply.
- **Driver side, later.** The kernel's `virtio_ring.c`, `virtio_mmio.c` and the device drivers are held to the same model (Phase 3).
- **The theorem that pays for it.** Device and driver, both as models, composed: every buffer the driver offers is returned exactly once, and no request is answered with another's data. That is a statement about Linux running on Hologram that neither project could make alone.

### 6.8 Real-time projection of kernel code

The owner's rule for every Hologram experience is that it is a live projection of its model: an edit to the model is what runs, within moments, and the certified build confirms it afterwards by κ. `docs/prompts/TAURI-GPUI-PROMPT.md` sets this out for windows and apps. For kernel code the same rule has four stages, each with its own clock. From the LexLean session, 2026-12-07 (gathered from its notes, not re-verified by it):

| Stage | Today | Source |
|---|---|---|
| Model edit to new target text, live lane | 15 to 17 ms for ts-std in a tab (PR 688, open); 13.4 to 15.8 ms for `c-core` on an unmerged test branch; 3 to 5 ms for a save that changes nothing | LexLean's browser test results |
| Running a model with no compile at all | prism-code 0.11.14's evaluator: one fixed 27,916-byte WebAssembly evaluator with the model attached as data; projection under 1 ms. Pure request and response only; held to the reference by a test, not a proof; runs in a tab, Node and the Tauri host. Inside a guest kernel: not established | LexLean session |
| Compiling the changed unit | Rust, one function edited: 0.6 to 1 s in a development build, about 5 s in release. Kernel C: not measured; one kernel object file compiles in about a second (`E`) | `rust-build-speed.md` |
| Loading into what runs | In a tab or the desktop app: under 1 ms. Into a running kernel: not done by anyone here | |
| Certified build arriving | Minutes. Certificates take 56 of 58 CI minutes for one model and grow about n^1.4 per root. Nothing certifies C yet | LexLean session |

**The design, to be tested, not assumed.**
- **Live lane.** `serve` returns the changed unit's C with its κ. A build step on the host, outside the guest, compiles only that unit against the running kernel's headers. The guest loads it without a reboot: a module is unloaded and reloaded where nothing holds it; a function in a module that cannot be unloaded, or in built-in code, is replaced through the kernel's own live-patching (`CONFIG_LIVEPATCH`, which redirects calls to a function at run time; `VERIFY` that Debian's kernel has it enabled and that Hologram's configuration can).
- **Where the live lane may run.** Only inside a machine a person opened to work on the model: a guest, isolated by the emulator or the hypervisor, whose state is a κ snapshot that can be thrown away. A live-lane unit is never published, never put in a shared image, and is marked "live, not certified" wherever its machine is shown. This is the Tauri brief's rule that live projections decide inside the sandbox only.
- **Certified lane.** CI builds the unit, runs lockstep against the oracle (6.2) and, once LexLean certifies C, checks the certificates. The result arrives by κ. A published kernel or module contains only units that came this way.
- **No-compile tier.** For pure words only, and only on the host side (the machine's own decisions, the device models). Kernel code is not interpreted inside the guest: nothing establishes that the evaluator can run there, and it would be far too slow for a hot path.
- **κ makes the edit loop cheap.** A machine is resumed from a snapshot in about 0.1 s natively, so "edit the model, see the kernel run it" can also be: compile the unit, resume the snapshot taken just before that unit loads, load the new one. That needs no live-patching and is exact; use it wherever unloading is not possible.

**Tests that would make "projected in real time" true of a unit.**
- R1: from a model edit to the new code answering a call in a running guest, in under 5 s on the native engine, measured end to end, with each stage's time reported.
- R2: the guest keeps running across the swap, with F2's workload in flight, and its results are unchanged where the edit does not change behaviour.
- R3: a model edit that changes behaviour changes the guest's behaviour after the swap, and a planted wrong projection is caught by lockstep before the certified lane publishes it.
- R4: the live unit's κ and the certified unit's κ are shown, and the machine says which one is running.

**Wording until R1 to R4 pass for a unit** (the LexLean session's, adopted): "an edit to the model yields new C text in milliseconds (measured on a test branch, uncertified); compiling takes seconds; loading into a running kernel by module reload or livepatch is a design assumption to be tested; proof of the C output is future work."

**What blocks it today**, beyond section 7's requests: `c-core`'s printer picks struct layouts and exports only `<pkg>_<root>`, so its output cannot match an existing kernel interface (M2, M3, M5); `serve` does not yet return C, re-render only changed functions, or send only changed files (M10); and there is no certified C (M0).

### 6.9 Making the most of LexLean

The owner's instruction: "make the most of lexlean to deliver this". Beyond the units themselves, everything that is decided is a LexLean word, proved and pinned by κ, so the project is itself a Prism app made with `prism-code`:
- the kernel's configuration: each option's value and reason, and theorems over it (the 17 units are modules; no driver outside section 4.1 is enabled; what Kubernetes or systemd require is present, so another model can take that fact by κ instead of from a test);
- the machine: devices, memory map, boot protocol and the virtio protocols (holo-linux and 6.7);
- the oracle: the trace format, the normalisation, the comparison verdict;
- the register: levels, the ratchet rule, the closed list of residue reasons;
- the engine's choices: which unit is loaded (oracle's or the model's), live or certified, by κ;
- the lifter's own core, in UORust's way: the embedding datatype and evaluator are LexLean modules, and the lifter's functions are themselves lifted and certified over time;
- each unit's specification as theorems, wherever a public specification exists.
Use the LexLean tools the session has (`mcp__lexlean__*` for the lexicon, checking and building, and the `prism` skill) for every model, and LexLean's released targets only. Where LexLean cannot yet express something, say so in the register and file it under section 7; do not write the decision in another language instead.

### 6.10 The register and the ratchet

One `frontier.toml` per unit, as UORust keeps, in the repository the owner names (decision K1):

- per function: the κ of its IR, its level, its residue reason if any, its obligations and their verdicts, the count and instruction coverage of its vectors, whether it is byte-identical, and the lines of boundary code that touch it;
- per unit: the level-4 share of its code bytes, the lockstep runs it passed with their snapshot κ, and its measured cost against the oracle.

CI refuses a commit that lowers any level, removes a vector, or raises the boundary line count without a registered reason. Residue reasons are a closed, registered list; an unlisted reason fails the build. Following UORust's `LANES.md`: close the largest blocking construct first, in the evaluator and the lowering, never by special-casing a function.

## 7. Requests to LexLean's maintainer

These are requests, not agreements. The LexLean session was explicit: language, specification and target changes are the maintainer's to accept, and no session can agree them on the maintainer's behalf. The LexLean coordinating session has the list (relayed 2026-12-07, with its corrections applied below) and will send nothing to the maintainer until the owner tells it to himself (decision K8). When he does, each request goes with the unit that needs it and a failing example. Do not build on one before it is accepted and released; R6 forbids shipping against an unmerged branch.

**How the requests are held and sent (settled with the LexLean session, 2026-12-07).**
- **No proposal now.** Phase 1 asks nothing of LexLean. Each proposal goes later, with a working Phase 1 result and one failing example. That costs the maintainer least and matches LexLean's queue: nothing on the C target can start before PRs 688, 689, 696 and 701 merge.
- **Three groups, not many asks.** A, C for kernels (M0, M4, M5, M10, M11, the export half of M3, and M12, M13, M22 to M25). B, memory (M1, M2, M8, the rest of M3, M17 to M21). C, certificates and scale (M7, M14 to M16), which LexLean already runs.
- **A is more than a second language table.** Compiler flags, printed widths and symbol naming could sit in a language table and target descriptor; constant tables, byte views and a C-callable export are compiler and specification changes. Either way the maintainer decides. (The LexLean session's reading of the design, not checked against 696 and 701.)
- **B is a language design question.** PR 688 gives loop state only, by design. Send B as a problem statement with a failing example and measurements, and let the maintainer shape the answer. Do not write it as a specified feature.
- **One channel, one file.** Sessions ask the LexLean coordinating session, never the maintainer. Needs go in `side-session-notes\kernel-lexlean-needs.md`, which that session owns, under its rule: "no failing example, no request". It passes things to the maintainer only when the owner tells it so himself.
- **Reuse.** Almost nothing is reusable yet, because it is unmerged; read as reference, do not depend on it: CoreSpec (PR 709, draft), the C refinement lemmas for wrapping and narrowing at C widths (PR 710, draft, `compiler/c-refines/`, the closest thing to M12), a shared `Word64` arithmetic module (uncommitted, in the notes), and the proof rules in `lexlean-insights.md`. One of those rules matters at once: proofs about quotient, remainder, signed multiply and bit operations wait on issue 699, so check that the bit operations a checksum needs are provable today before designing its theorems around them.
- **No shorter route exists around B for stateful code.** The quickest honest path is to widen Phase 1 (step 1e), not to rush A and B.

Ordered by the phase that first needs them. Items (a) to (j) are the LexLean session's own list; the phase mapping and the profile are this brief's.

| Request | What | First needed | Without it |
|---|---|---|---|
| M0 | Merge and release the C target (`c-core`, PR 696, and `c-std`, PR 701; both wait behind PRs 688 and 689), then certify it. PR 710 (draft, 39 refinement theorems) is the first step of C certification only; the certified-C phase is not started | Phase 1 (or use `rust-core`, decision K2) | Phase 1 ships a `rust-core` object behind a C shim |
| M4 | Read-only byte views and constant tables in the core profile, so a word can take "these bytes" and use a 256-entry table without a heap | Phase 1 for speed; Phase 2 for honesty | A hand-written loop in the boundary; bitwise instead of table-driven checksums, measurably slower |
| M1 | A memory effect: mutable, byte-addressed memory with pointers and aliasing, as a proved state-passing layer in the model and as real loads and stores in the C projection (the session's item a) | Phase 3 | Stateful units stop at level 3; nothing stateful becomes canonical at usable speed |
| M2 | Layout fixed by the model: packed structs, unions, bit fields (item b) | Phase 3 | Kernel interfaces, which are layouts, stay in the boundary |
| M3 | Function pointers across an export, and a C-callable ABI with given symbol names; calls out to C and to named machine operations (items c and f) | Phase 3 | Operation tables and every call into the rest of the kernel stay in the boundary |
| M5 | A kernel C profile: freestanding gnu11 as the kernel compiles it, no floating point, the kernel's code model and flags, wrapping arithmetic at C's widths, a stated stack bound (item g) | Phase 3 | Projected code cannot be compiled into the kernel under its own flags |
| M7 | Certificates that scale: the renderer proved once per target (PR 654, D8); issue 694 fixed; per-declaration checking; and per-root certificate reuse (measured by LexLean's Generator session: an edit that changes no program reruns all 26 certificates in 102 s, about 35 s with content-keyed names). Reuse needs the maintainer's acceptance of specification text and must never be active in the gate (item h) | Phase 2 for the embedding's size; Phase 3 for certification | Units are lockstep-agreed only; embeddings must be cut into many small modules |
| M8 | Non-tail loops and irreducible control without fuel, or a proved fuel bound (item d) | Phase 3 | More residue |
| M6 | A model of asynchronous events and concurrency: interrupts in the step relation, atomics, locks (item e) | After Phase 3 | Many-processor claims stay "tested" |
| M10 | C in `serve` at all (it waits on 696 and 701). Already there or in train: every projected file carries a κ; a per-function print cache comes with PR 688; re-rendering only changed functions is PR 689's stated next step. Still a protocol change for the maintainer: sending only changed files (CL-54) | Real-time projection, section 6.8 | The host re-fetches and recompiles a whole unit per edit |
| M11 | A stated live tier for C. The swap-by-κ host rules exist as a design agreed with the Hologram session for Rust and ts-std, not built. For C there is no certified side to swap to, so this depends on M0 | Real-time projection, section 6.8 | Hologram defines the rule alone, in its own words |
| M9 | A place for a second front end beside rustc's, or agreement that the C lifter lives outside LexLean as UORust does (item i) | Phase 2 | The lifter is its own repository; this is acceptable |

**Further capabilities, relayed to the LexLean session on 2026-12-07 at the owner's request.** Its classification is in the last column (checked by it on `release/v0.5`'s SPEC.md and PRs 692 and 710; the rest from its notes; "unknown" means no evidence either way). Its condition, which binds the executing session: this list is a map, not a set of requests. Nothing here goes into `kernel-lexlean-needs.md` until the work actually hits it and has a failing example. M12 and M13 are the two Phase 1 meets first; test them on `crc16` and record what happens. The letter says which of three proposals it would join: A, a kernel profile on the C target; B, a memory effect on the imperative core; C, certificates and scale.

| Request | What | Joins | Today, per the LexLean session |
|---|---|---|---|
| M12 | Fixed-width bit and wrapping arithmetic as primitives on the core profiles (and, or, xor, not, shifts, rotates, wrapping add, subtract and multiply, truncation, zero and sign extension), with no overflow error path | A | Exists in part: language 1.2 has fixed-width types and `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shift_left`, `shift_right` (SPEC §17.11, §17.12). Arithmetic is checked by design, so wrapping and rotates are written with masks and shifts. Wrapping as a primitive: missing |
| M13 | A C-callable export from `rust-core`: an unmangled given symbol, no unwinding, an object with no undefined symbols, so Phase 1 needs no hand-written shim | A | Missing. Whether a `rust-core` object has no undefined symbols: unknown |
| M14 | Large constant data in a model (tables and byte strings of kilobytes to megabytes) checked in linear time and memory | C | Missing in general; issue 694 is the known failure |
| M15 | Scale of a project: tens of thousands of small modules, reuse by κ, incremental check and verify per declaration, a kept `serve` flat in memory at that size | C | Unknown beyond 166 declarations. PR 692 (open) re-checks per declaration: 8 ms against 8,374 ms on MNIST |
| M16 | Vectors at volume: millions of recorded calls replayed against a definition, as a streamed set with a κ, and a fast way to run them | C | Missing as stated; a seeded differential corpus exists for one target |
| M17 | Declared external functions with a stated contract, carried as an imported claim, for callees not yet modelled | B | Unknown |
| M18 | Obligations attached to a definition, one per possible fault, with a per-declaration verdict a tool can read (PR 692 may be this) | B | Partly, by PR 692 (draft): it lists declarations and proof kinds, states no verdict and makes no fault-site theorems. Checked arithmetic already makes faults explicit errors |
| M19 | Device memory: loads and stores that happen exactly once and in order, and named machine operations | B | Missing; inside B |
| M20 | Layouts imported from the kernel's headers for one configuration as checked facts | B | Missing; inside B |
| M21 | Pointer-width and 128-bit integers, and signed and unsigned conversions at every width | B | Missing; inside B. `checked_convert`, `to_int` and `to_nat` exist |
| M22 | A stack bound per export, stated and checked (the kernel's stack is 16 KB) | A | Missing; an open question in the C target's design |
| M23 | No hidden runtime in emitted C, as a checked property of the profile | A | Stated and tested for `c-core` in draft PR 696; as a checked property in the specification: unknown |
| M24 | One stable exported symbol per function and a map from each function's κ to its symbol and file, for live replacement | A | Missing; exports are `<pkg>_<root>` |
| M25 | Source positions from emitted C back to the model's declaration | A | Unknown |
| M26 | Licence: may LexLean's runtime items and projected code be distributed under GPL-2.0-only inside a kernel (decision K5 waits on it) | maintainer | LexLean's repository is Apache-2.0. A legal question for the owner and the maintainer; the LexLean session gives no view |
| M27 | A pinnable release carrying the C target | maintainer | Issue 695 is the open ask; a release is the maintainer's decision |

LexLean's stated direction that bears on this: only "the effects work". The imperative core (PR 688) gives loop state and is the natural home for M1; say so in the request.

## 8. Scale, as numbers

Each is measured (`M`), read (`R`) or estimated (`E`) with its basis. Phase 1a replaces every `E` it can.

| Quantity | Value | Basis |
|---|---|---|
| Linux source, whole tree | over 40 million lines | `R`, reported at 6.14 |
| C compiled for configuration two | 1 to 2 million lines in 1,500 to 3,000 object files | `E`: a small virtual-machine configuration builds a few thousand objects at several hundred lines each. No published figure found. Phase 1a counts the objects of the real build |
| The 17 modules of 4.1 | about 110,000 lines | `E` from measured files and directory bytes: ext4 about 60,000, virtio_net 6,878, jbd2 about 9,000, netfs about 9,000, 9p and 9pnet about 10,000, vsock about 6,000, the rest under 10,000 |
| Phase 1 unit (`crc16`) | 65 lines, 2 exported symbols | `M` |
| Phase 3 units (virtio core, mmio, blk) | 6,447 lines | `M` (622 + 875 + 3,250 + 1,700) |
| Functions in configuration two | 30,000 to 60,000 | `E` at 35 lines a function |
| Embedded size | 3 to 5 bytes of LexLean per byte of IR; 100 to 300 MB for configuration two | `E`. MNIST's largest module is 3.98 MB, so the embedding is cut per function and shared by κ |
| Check time, embedded | minutes for a unit of 100 functions; hours for configuration two, if linear | `E` from MNIST: about 1 s cold for a 3.98 MB module, 24 s and 1.5 GB in Lean's checker. Linearity is not established; memory is the risk (issue 694) |
| Certificates, per function, today's route | about 30 s each; n^1.4 in function size | `M` on MNIST (56 min for about 110 functions) and in the Wasm spike. At 40,000 functions this is two weeks of CPU if linear, and it is not linear. Hence M7 |
| Certificates with a proved renderer | about 0.5 s per thousand nodes | `M` in the spike, on a small slice |
| Lift yield to expect | 20 to 60% of functions at level 2 in the first pass | `R`: UORust lifts 67% of `core`'s bodies, 2% of `std`'s, 4% of registry crates', 3 of 193 in one real program. Kernel code is closer to the hard end |
| Speed of projected code, pure functional | 6.5 to 37 times slower than hand-written | `M`, MNIST, the only measurement |
| Speed budget, a canonical unit | within 1.10 times the oracle on F2 and on the unit's own benchmark; 1.00 where byte-identical | Target. Reachable only with M1 and M4 |
| Lockstep run cost | the tab emulator runs about 20 to 54 million guest instructions a second in a browser; the Debian boot snapshot is 11.9 billion instructions | `M` (`base.json`, hologram-compute PR 182). Native Rust is faster; measure it. A full boot comparison is minutes; replaying recorded calls is seconds |
| Prior art, for scale | seL4: 8,700 lines, 200,000 lines of proof, 12 to 25 person-years | `R` |

## 9. Three phases, built module by module

The owner's instruction: "create 3 phases that we can start building this module by module. as we build, lets replace linux kernel code with lexlean to test it in real time".

So the plan is three phases over the 17 modules Hologram's machine loads (section 4.1), in an order that goes from no state to the most state. Every unit follows the same loop, and the loop is the product:

1. Register the unit's capability, scenario and refusals (AGENTS.md R3, R5).
2. Record the unit's calls on the oracle (6.2).
3. Write or lift its model; prove what is claimed for it (6.1, 6.5).
4. Project it, compile it, and load it into a running guest in place of the kernel's own code: a module reload, a live patch, or a resume from the snapshot taken just before it loads (6.8).
5. Watch the guest keep running on it (R1 to R4), then run lockstep against the oracle.
6. Plant a defect in the model and see step 5 fail.
7. Move the unit's row forward in the register; publish its share, its speed and its boundary's size.

A phase ends when its exit test passes with both machines still passing F1 to F3. Do not start a unit whose LexLean request is not released; take the next unit that does not need it.

### Phase 1: the loop, on two real modules (start now; needs nothing new from LexLean)

**1a. The oracle and the counts (days to two weeks). No kernel code is replaced.**
1. Settle the `VERIFY` items of 6.8 and 4.1 that still apply. Pin the `torvalds/linux` tag by commit (K13), the toolchain, and the configuration of 6.3 as a model.
2. Build the oracle kernel and its modules from that commit in CI, twice, and show the two builds have the same κ. Boot the unmodified Debian and Alpine roots on it on both engines (F1 to F3).
3. Build the lockstep harness of 6.2 on the native build of the tab emulator: baseline run, candidate run, trace, normalisation, call recording, instruction coverage.
4. Prove the oracle is an oracle: run the baseline twice and get equal traces; swap `crc16.ko` for a rebuild of itself from the same source and get an equal trace; swap it for one with a changed table entry on a file system that uses it and get a different trace.
5. Count, for the 17 modules and for configuration two: object files, lines, functions, inline-assembly sites, indirect calls, which symbols are modules and which are built in on Debian's kernel, and which functions execute during F1 and F2.
6. Build the real-time loop of 6.8 with no model in it yet: recompile one upstream module on the host and get it answering in a running guest three ways (reload, live patch, snapshot resume), timing each.

**1b. Module 1: `crc16`** (65 lines, pure, two exported symbols).
1. Build first, on the pinned prism-code, before anything else: LexLean's numbers are exact integers, so the word's state and input are naturals with stated bounds, not machine types, and what `rust-core` prints for them is not known. If the build fails on the pin, that failure is the first entry in `kernel-lexlean-needs.md`; do not take the project/2 migration otherwise. Then model-first: `crc16` as a LexLean word over a byte and a running value; a theorem that it is the CRC with polynomial 0x8005 as the module's header states it; a theorem that the bitwise form equals the table form.
2. Project it (`c-core` if released, else `rust-core`; decision K2), build the replacement `crc16.ko` against the oracle's build tree, load it through Hologram's initrd by κ in place of the oracle's own.
3. Exercise it. ext4 calls `crc16` only on file systems without `metadata_csum`, and the pinned root may never call it (`VERIFY`). So the runs include a second ext4 image formatted without `metadata_csum`, mounted, written and checked with `e2fsck`. A planted defect must fail that run. Without that, the unit is not exercised and has not passed.
4. Real time: edit the model's polynomial and time each stage until the reloaded module answers in a running guest (R1 to R4).
5. Measure the cost against the oracle's module on a 256 MB buffer, and report it even if it is bad. The bitwise form will be slower than the table; that gap is the evidence for request M4.

**1c. Module 2: `crc32c_generic`** (168 lines, a wrapper over built-in code, held by the mounted root). The same steps. It adds a real kernel interface (the crypto API's registration), so it measures the boundary, and because the root holds it, it is the first unit that must be swapped by live patch or snapshot resume.

**1e. Widen, while A and B wait** (the LexLean session's advice): every pure, stateless leaf of the kernel as a model-first word on `rust-core` now, moved to C when the C target is released. In order of how public their specifications are: the other checksums and CRCs (`lib/crc32.c`, `lib/crc-ccitt.c`, `lib/crc-t10dif.c`, `lib/checksum.c`), then parsers and number formatting (`lib/kstrtox.c`, `lib/hexdump.c`), then string, sort and bit helpers (`lib/string.c`, `lib/sort.c`, `lib/bitmap.c` where stateless). Built-in ones go in through the build overlay of 6.6, which the oracle kernel has from the first day. Each follows the same loop. Stateful units stay "proved model, hand-written boundary" until the maintainer answers B.

**1d. In parallel, with UORust as it is:** lift Hologram's Rust virtio devices (`crates/hologram-hv/src/virtio/`) and write the virtio protocol models of 6.7. This is hologram-compute's code and needs no C.

Exit test: the four oracle runs of 1a give the stated results, and the lockstep falsifier of section 5 is settled; Debian's and Alpine's userlands boot on both engines on the oracle kernel with both replaced modules (F1 to F3) and C5 holds; both units are lockstep-agreed with stated coverage and are at levels 4 and 5 in the register; R1 to R4 pass, or the stage that failed is named with its time; the boundary's line count and the speed ratio are published; every `E` in section 8 that 1a can measure is an `M`. Canonical share: a few hundred bytes of a kernel of tens of megabytes, stated as that.

### Phase 2: the lifter, and every function without shared state in the 17 modules (one to three months; M0 and M4 help, none is required)

The unit in this phase is a function, swapped by live patch inside its own unmodified module.
1. `c2lex`: the IR reader with kind tables generated from the pinned LLVM's own definitions, the embedding datatype and the fuel evaluator as LexLean modules, the lowering to definitions, the obligations, the bridge, the verdict register. Reuse UORust's design and, where its licence and structure allow, its code; coordinate with its maintainers rather than fork silently (decision K10).
2. Embed all 17 modules, every function, with nothing refused (level 1), and replay each module's recorded calls through the evaluator. This alone is a checked model of every module Hologram's machine loads.
3. Module by module, in this order (smallest and least stateful first): `crc32c_generic` and `crc16` again, now lifted instead of hand-modelled, as the lifter's own check against Phase 1; then `failover`, `net_failover`, `mbcache`, `virtio_mmio`, `virtio_blk`, `9pnet_virtio`, the two vsock transports, `vsock`, `9pnet`, `9p`, `netfs`, `virtio_net`, `jbd2`, `ext4`. In each: lift every function that touches no shared memory (checksums, parsers, encoders, comparisons, bit and arithmetic helpers), bridge it, project it, and live-patch it into the running module (steps 4 to 7 of the loop).
4. Publish, per module: functions embedded, lifted, bridged, canonical; residue by reason. The residue list is the exact work list for Phase 3 and the evidence for requests M1 to M3.
5. Bridge the device side of one virtio protocol to its model (from 1d).

Exit test: 100% of the functions of the 17 modules embedded and vector-agreed; the lifted share reported against the 20% falsifier of section 5, counted over functions without shared state; at least one function in each of five different modules is canonical and running by live patch on both engines, with R1 to R4 passed for each; a planted lifter bug (one wrong operator in the lowering) is caught by the bridge or by vectors; F1 to F3 and C5 hold.

### Phase 3: whole modules, until every module the machine loads is LexLean (three to eighteen months; needs M1, M2, M3, M5)

The unit is a whole module again, now with state. On the one-processor lockstep build first, then four processors, tested.
1. Memory, layouts, operation tables and the interrupt as an event, per 6.4.
2. Module by module, in dependency order, each replaced whole and loaded through the initrd by κ:
   - `mbcache`, `failover`, `net_failover` (small, the first with locks and lists);
   - `virtio_mmio`, then `virtio_blk` (the root disk), held to the protocol model of 6.7, with the composition theorem (device and driver together lose no buffer);
   - `9pnet_virtio`, `9pnet`, `9p`, `netfs` (the shared workspace);
   - `vsock` and its two transports (the guest agent's channel);
   - `virtio_net`, with `failover` and `net_failover` (the network);
   - `jbd2`, then `ext4` (about 70,000 lines together, the largest; expect the longest tail of residue, and publish it).
3. For each: boot, F2, a stress run for its device, C2's selftests for its subsystem, the speed budget of section 8.
4. If Debian builds `virtio` and `virtio_ring` as modules (`VERIFY` in 1a), they join after `virtio_mmio`; if they are built in, they wait for the stage after this phase.

Exit test: all 17 modules of `boot::MODULES` are canonical; unmodified Debian and Alpine userlands boot and pass F1 to F3 with every loaded module projected from its model; C2 and C4 result vectors equal the oracle's for the file-system, block, network and virtio suites; each module within the speed budget; the composition theorem proved; R1 to R4 passed for each module. The sentence this earns: "every kernel module Hologram's machine loads is a projection of its LexLean model". If M1 was declined, the phase ends with every module at level 3 and whatever pure functions Phase 2 made canonical, and says so.

### The fast path: what the first unit taught, applied to every later one

The owner's instruction, 2026-12-07: "apply any insights from this building process to streamline the build of future Linux kernel modules; aim to make it as fast as possible". The first unit (`crc16`: holo-linux PR #12, hologram-compute PR #199) was built by hand, as a first unit must be. No later unit should be. The rule: **a step done by hand twice becomes a generator, a template or a cache before the third unit starts.**

**What the first unit showed** (from its PRs and notes on 2026-12-07; its own stage times are still to be reported, so no time below is measured unless it says so):
- One pure unit cost about 3,900 added lines across 18 files in holo-linux, most of it registration, feature files, proofs split into many small theorems, and project scaffolding, plus a hand-written boundary (`boundary.rs`, `crc16_glue.c`) and workflow steps in hologram-compute. Almost all of that has the same shape for the next unit.
- The first unit found no way to state "the table form equals the bitwise form over a whole buffer" as one theorem, and left it as two lemmas a reader composes. **Corrected by the LexLean session, from SPEC.md at v0.4.3:** the language does have a `cases` proof form (section 17.10: on a natural number, an inductive, and in language 1.2 a local Bool, with an exhaustiveness check) and an `induction` proof form, with limits: LexLean does not synthesize an induction principle, and nested and mutual inductive types are restricted. So the whole-buffer fact may be one theorem by induction over a `List` of bytes. It is not provable over `Bytes`: no theorem that reaches `equal` over `Bytes` is provable in any version. `induction` is untried on the 0.4.6 toolchain. **One attempt on crc16 is owed before "theorems by exhaustion" is fixed as the template for later units.**
- The standard library's `Sha256` module (section 10.5) is the house form for a loop over bytes: `iterate_until` with the subject's length as fuel, `list_fold` for accumulation, no member recursing itself. A CRC model should follow it, not hand-written fuel recursion.
- An exhaustive theorem over 4,096 cases trapped Lean's kernel. It was split into one theorem per high byte.
- A theorem whose statement reaches `equal` over bytes cannot be put to Lean's kernel on the pin (found by the names kernel the same day). State theorems over numbers; test the byte handling.
- `linear_arithmetic` fails past 12 rules in one judge (found by the Tauri track). Split at 12.
- The unit's Rust export needed LexLean 0.4.6's project schema, while the app's words stay on prism-code's 0.4.3. So a unit is its own LexLean project beside the app.
- The harness freezes the guest's clocks while the instruction pointer is inside the unit, so a unit compiled from other code cannot change anything else by how long it takes. What the comparison hides is exactly the unit's own instruction count and where in it a pending interrupt lands.
- The oracle kernel builds twice in CI with equal names, and stays in the workflow's cache; no kernel source or binary is committed.

**The unit kit** (build it before unit three; it lives in holo-linux, in the way `tools/kernel-words` generates Hologram's words):
1. **One table per unit.** `units/<name>/unit.toml`: the unit's name, its upstream path at the pinned commit, its exported symbols with their C signatures, its kind (pure or stateful), its source of knowledge (a public specification, or lifted), its family and parameters if it has one, and the commands that exercise it in the guest. Everything else is generated from this table or refused.
2. **Generated, never written:** the registration rows (IDs, claims, authorities), the feature files and refusals, the LexLean project scaffold and its lock, the boundary (the Rust `extern "C"` side and the C glue, from the signatures), the exercise script, and the unit's entry in the CI matrix. A boundary that needs a line the generator cannot produce is a finding, recorded, and then a generator change.
3. **Families before instances.** Write a model once per family and make each unit a set of parameters. First family: CRCs by the standard parameters (width, polynomial, reflected input and output, initial value, final xor), which covers `crc16`, `crc32`, `crc32c`, `crc-ccitt`, `crc-t10dif`, `crc7`, `crc8` and `crc64`. Then one's-complement checksums, then integer parsing and formatting. The model is shared; the theorems are per instance, written by the generator from one template (the LexLean session's answer, below).
4. **Proof templates, fixed.** Exhaustive facts over 8 or 16 bits: at most 256 cases per theorem, generated. Rule tables: at most 12 rules per judge. No theorem over bytes; no `if` over 2^64 constants; no large literal multipliers (issue 694). A shared module of bit and byte lemmas (mask, shift, split a 16-bit value into bytes), proved once and imported. A new proof shape is tried on one case before it is generated for all.
5. **One reusable workflow**, called with a unit's name: project, compile the unit only, replay its recorded calls, run lockstep, plant the defect, publish the row. No per-unit workflow text.

**Caches, all by κ, so nothing is computed twice:**
- the oracle build tree, keyed by kernel commit, configuration κ and toolchain κ: built once, reused by every unit;
- the baseline traces and the recorded calls of each unit, keyed by oracle κ and exercise script κ;
- a machine snapshot taken just before the unit loads, so a lockstep run starts there and not at power-on (the Debian boot alone is about 12 billion instructions);
- proofs and certificates, keyed by the declaration's or program's κ, as far as LexLean allows (per-declaration checking is PR 692; certificate reuse is in progress there; neither is released);
- the projected crate and the compiled unit, keyed by model κ.

**Order of checks, cheapest first, stop at the first failure:**
1. `prism-code check` on the model (seconds).
2. The recorded calls replayed against the model's evaluator and against the compiled unit on the host, with no guest at all (seconds).
3. Lockstep from the pre-load snapshot (target: under a minute; unmeasured).
4. Lockstep from power-on, the planted defect, the four-processor run and the certificates: only once 1 to 3 pass, and in parallel.

**Parallel by construction.** Units do not share files: one directory, one PR, one row each. Pure units of one family are batched in one PR. CI runs them as a matrix against the one cached oracle. Two sessions never hold the same unit; the register row's `owner` field says who.

**Mutation instead of hand-planted defects.** The kit plants the defect itself: it flips one constant or one table entry in the model, expects each gate to fail, and records the result. A gate that survives a mutation fails the build.

**Measure, then cut.** Each unit publishes a stage table: scaffold, model, proofs, check, projection, certificates, compile, call replay, lockstep, CI wall time, and agent time end to end. Targets, to be replaced by measurements after unit three: a pure unit in an existing family, from its table to a canonical row, in under an hour of CI and with no hand-written file; a pure unit in a new family in under a day. After each unit, five lines go into `docs/UNIT-PLAYBOOK.md`: what was slow, what was repeated, what the kit now does about it.

**From the LexLean session** (2026-12-07; its words are that it can vouch for the proof rules and timing facts, and has no measurement for case counts, reuse across projects or pins):
- **Proof shapes.** Write lemmas as implications, and split a Bool equality over naturals into two. Never equate through an `if` over 2^64 constants; state the condition directly (that one change took a module from 29 minutes to 58 seconds). When the arithmetic tactic leaves a nested call folded, write the call in primitives. Laws for quotient, remainder, signed multiply and bit operations wait on the maintainer (issue 699), so for CRCs evaluation is the only tool, which is why exhaustive theorems are the natural shape. A module that takes more than a few minutes to verify is restated before it goes to CI.
- **Safe case count.** It has none. The first unit's is the only measurement: 4,096 cases trap, 256 work. Use 256 as the template and bisect once between them.
- **Families.** (Written before the correction above on `induction`; if the one attempt succeeds, a fact proved by induction over the parameter can be shared and this point narrows.) A theorem proved by evaluation is about one instance. So theorems are per instance, generated from one template, unless the fact is linear arithmetic over the parameter. The model is shared; the proofs are not.
- **Reuse across projects.** Unknown whether one project can import another's proved module by κ without re-proving, on 0.4.3 or 0.4.6. Do not design on it until it has been tried; trying it is a task for unit two.
- **What dominates.** Check is about a second. Certificates are 56 of 58 CI minutes on the largest example and grow about n^1.4 per root. So: one small root per unit, no large literals, tables passed in as data rather than written as literals in the root. Time the stages of one derive (check, verify, each certificate) before optimising anything.
- **What would help soonest, none released:** certificate reuse (built on a branch: 26 certificates rerun in 102 s, about 35 s with content-keyed names; needs the maintainer), then per-declaration checking (PR 692). PR 689 speeds projection text, not proofs.
- **Pins.** One project per unit on 0.4.6 beside the app on 0.4.3 is reasonable and it knows no cleaner split. The cost: two toolchains in CI, and no shared lemmas between them until reuse is tested.
- **Generation.** Nothing on LexLean's side to reuse today. Keep the kernel-words generator, and copy the pattern (not code) of the specification's differential corpus: a seeded corpus with edge cases, compared with the real thing, with a planted defect that must be caught.
- **A batch of twenty** (its judgement, unmeasured): one shared template project so the toolchain and lock are paid once per CI job, units as modules, each its own root; certificates for units in parallel jobs; the measured case cap from the start; a planted defect per unit; one table of per-unit stage times, so the slow shape shows by unit three and not unit twenty.


**Measured on the first unit (2026-12-07; hologram-compute run 47898722745, 16 jobs green; full note `kernel-unit-playbook.md` in the shared notes folder).**

- **crc16 from its model loads into unpatched v6.12, the machine boots, and the unit agrees with the model on all 3,956 calls of the workload.** The planted defect is caught. Claim word: lockstep-agreed, a test.
- **Cost in instructions: 7.1 times upstream's C** (4,321,930 against 611,202 on the same calls). Cause known: the model steps one bit at a time; upstream reads a 256-entry table. Throughput in bytes a second and the 256 MB test are not measured. The next step for speed is a table-form model proved equal to the bitwise one (the induction attempt), not a faster compiler.
- **What failed first, so the kit prevents it:** the kernel refused the unit because its release string carried the git state of the build tree (`LOCALVERSION_AUTO`); and the verdict had read a refused unit as "defect seen" and an empty call record as "every call agrees". Now: the release is fixed in `Kernel.Config` and on every `make` line; a unit that fails to load fails the verdict; a run with no recorded call fails; the defect leg must load.
- **Stage times** (Actions wall time): model to options 2.4 min; kernel build 10 to 21 min a leg, 0.2 cached; projection to Rust 2.5 min; unit build 1.0; one lockstep run 8.6 to 12.2 min, of which 3 is rebuilding the same harness in each of six legs. A push that changes no option reaches a verdict in about 15 minutes, one that changes an option in about 40. Queue time was often longer than either.
- **Still by hand, all a function of six facts** (unit name, upstream file, exported symbols and signatures, the model's root, one constant to flip, a workload): the C entry and glue, the table printer, the call replayer, the workflow's unit step, the exercise script, the registrations, and the unit's project. The unit kit generates these before the second unit, and builds the harness once.
- **The configuration is generated from `Kernel.Config` at run time; nothing is committed.** The model file itself comes from a script not yet in a repository, and the one-byte option form is full at 127; the three-byte form (width, option, architecture) from the arm64 work replaces it for both architectures.
- **Base after the move** (owner: "Yes, after crc16"): Alpine 3.25.0, whose kernel package is 7.3.7; `torvalds/linux` has only v7.3 (commit `c03c1a14`), so the oracle is v7.3 without the stable fixes. The 17 units stay modules, as Alpine's small configuration has them; ext4 cannot be built in while crc16 is swapped as a module, since ext4 selects it.

### Into the live implementation: the integration contract

Proposed 2026-12-07 to the Hologram coordinator (shape accepted) and the Linux Desktop session (not yet answered). It changes no default.

1. **One more machine.** The kernel track supplies, by κ, the kernel built from `torvalds/linux`, its modules, and per unit the model-built replacement. The machine track's `catalogue` lists "Debian 13 on the Hologram kernel": the same Debian root disk, this kernel. Opt-in, beside the default, on both engines. The distributions' own kernels stay the default until the owner says otherwise.
2. **One word decides units.** `Kernel.Swap` chooses per unit between upstream code and the model's code. It is a proved decision over the labels it is given. That the boot files actually assembled match its decision is host code, tested, not proved.
3. **One place the swap happens:** where boot files are assembled (`boot::MODULES` in `hologram-hv`; `shell/machine/build-x64.mjs` in the tab).
4. **Real-time test, in a disposable machine only.** A unit is replaced while the machine runs; the page labels each unit and shows its κ.
5. **Shared tests.** The machine track's face tests pass unchanged on this machine; this track adds boot, workload and lockstep. The Kubernetes node check is rerun on this kernel; the options it needs were asked of that session.
6. **Nothing built from kernel source is published** on the live site or in holo-linux until K4 and K5 are answered. Until then: CI and local only.

Held until the owner answers (the coordinator has put these to him): which kernel live machines boot; the licence; whether a live unit may run outside a person's own disposable machine (K11, default no).

**The native side, per the Linux Desktop session (it speaks for `hologram-hv`; the tab engine, `shell/machine/`, the machine record and `catalogue` belong to its build session and are not yet answered).** It accepts the contract as an opt-in second image.

- **It can be tried natively now, in parallel.** `hv import --vmlinuz <this kernel> --modules <its tree>/kernel --disk <the same Debian disk>` gives a second base κ beside the default; `hv screen` runs the desktop test on it.
- **The module tree must also be on the disk.** udev loads `virtio_gpu` and `virtio_input` from `/lib/modules/<release>`. A kernel whose release string differs from Debian's needs its modules in the disk, or those drivers built in. So "the same Debian root disk" in item 1 is true only with one of those two; choose built-in for the first trial, since it leaves the disk's κ unchanged.
- **Records.** The native base record ("hologram-hv base 1") already holds the kernel κ apart from the disk κ. Modules are not listed by κ: `hv import` packs the paths in `boot::MODULES` into one initrd κ. Naming each unit by κ needs base record version 2; that is the `hologram-hv` owner's change to make.
- **`boot::MODULES` plus `boot::initrd` through `kvm::import` is the only native path.**
- **52 options will not boot the desktop. Start from Debian's configuration and subtract.** Needed as loaded today: virtio-mmio with ACPI discovery, virtio blk/net/9p/vsock, ext4, DRM with virtio-gpu, evdev and virtio-input, PVH entry, KVM guest clock, TSC deadline timer, 8250 console, devtmpfs, tmpfs, unix sockets, cgroup v2, namespaces, seccomp, BPF, inotify/fanotify, and xz-compressed modules with in-kernel decompression. For the Kubernetes check as it was run: cgroup2 controllers cpuset, cpu, io, memory, hugetlb, pids; all namespaces; overlay, erofs, br_netfilter, bridge, veth, nf_tables, ip_tables, iptable_nat, nf_conntrack, ip_vs, vxlan, wireguard, tun, squashfs, fuse, dm_mod, loop; USER_NS, CFS_BANDWIDTH, MEMCG. This changes section 6.3: the oracle's configuration becomes Debian's 6.12 configuration applied to the upstream tree, reduced, and `Kernel.Config` states the result.
- **Snapshots hold the kernel in memory.** "Resume from the snapshot taken before the unit loads" works only for units loaded after the agent is ready; units in the initrd need a fresh boot or a module reload.
- `look`, `input`, `forward`, `screen` are real calls in `hologram-hv`'s model (hologram-compute PR 200); this track uses none of those names.

**The tab side, per the session that owns `shell/machine/` (details with file and line references: `tab-machine-answers-for-kernel-track.md` in the shared notes folder).**

- **The machine record has no kernel field.** `holospace/machine/2` holds arch, compiled, emulator, named, prompt, schema, snapshot. Kernel, initrd and disk are build inputs pinned by SHA-256 in `shell/machine/base.json` under `debian.root`; in the record they exist only as memory pages and disk blocks. A kernel κ or per-unit κs need new fields; whether today's readers tolerate added fields is untested.
- **The seam is `base.json`, not the initrd step.** The initrd is made inside `shell/machine/debian/root.sh` from the disk's own tree, and no step takes a kernel or module from outside. One level up, `build-x64.mjs --debian` reads `vmlinuz`, `initrd.img` and `disk.img` and holds each to its `base.json` entry; `debianDesktop` is already a second entry, so a third can name this kernel and its initrd with the same `disk.img`. This corrects item 3 above for the tab.
- **In the tab a machine on this kernel is its own snapshot and so its own record and catalog entry.** Two entries can share the disk's pinned input and differ in `from`, `source` and `license`; the existing catalog (`shell/machine/catalog.mjs`) carries `source` and `license` today.
- **The disk's `/lib/modules` holds only Debian's kernel's modules.** This kernel needs virtio-mmio, virtio-blk and ext4 built in or in its own initrd. Together with the native constraint: build the boot and display drivers in for the first trial.
- **The pinned emulator aborts at boot when memory plus disk pass about 2.6 GB** (measured 2026-12-07); Debian's 1 GiB and 1536 MiB disk sit at the edge. A larger kernel image or initrd counts against this.

**What a Kubernetes node needs of this kernel, per the Kubernetes session** (`kubernetes-node-kernel-needs.md` in the shared notes folder; all read from one passing run: k3s v1.37.3 on Debian 6.12.118 under `hologram-hv`, with Pods, a Service and DNS working). The check is `k3s check-config`, upstream's script, a static read of `/boot/config-*`; so this kernel must install its configuration there. The note lists the 62 options the check names, each as built-in or module on Debian's kernel, the modules loaded before k3s and with the cluster working (18 loaded on demand: iptables/nft compatibility, NAT, `xt_*` matches; no vxlan, ip_vs or ip_set under the lean profile), the command line, cgroup v2 controllers and sysctls. Not established: which boot-time modules a node could drop. `Kernel.Config` takes these 62 as a required set, and the oracle's CI runs `k3s check-config` against it.

**The labels, per the LexLean session (item on the certified record read from SPEC.md at tag v0.4.6; the rest from its notes or stated unknown).**

- **Certified** is read, never asserted: `lexlean production build` writes a `lexlean/production-result/3` document whose per-root, per-target `certification` has the closed status `kernel-checked`. For a bundle built elsewhere, `verify_artifact` reports `lexlean/production-replay/2` with status `bindings-verified`; disagreement is error LLV7102. Replay does not re-run Lean, so the page may say "certified" only for a build this project's CI ran itself, or else must say "the bundle's own record says kernel-checked".
- **Certified means the model was preserved into Rust, and nothing else.** It says nothing about the C shim, the linking, or agreement with upstream Linux. Lockstep is the only evidence for those, and it is a test.
- **"Live, not certified" has no definition in released LexLean.** A `rust-core` build in 0.4.6 either has the record or is not a production build. In this project the label means exactly: code projected from the model by a build that did not produce the record. That label is this project's to assert, and the page must not present it as LexLean's.
- **Versions.** Each record binds its compiler version, compiler-semantics ID and Lean toolchain. Nothing in LexLean relates a word proved under 0.4.6 to one proved under 0.4.3. The register therefore records the compiler-semantics ID in every entry and never compares κ across different semantics. Whether one model source gives the same κ under both versions is untested; assume not.
- **Live speed on released `rust-core`: not measured; whole package re-emitted.** Per-function re-emit and a kept `serve` are unreleased (PRs 688, 689, 690). Measured neighbours only: a one-function edit recompiles in 0.6 to 1 s (dev) and about 5 s (release) on the MNIST example, `rust-std`. Phase 1 measures this for crc16 and reports it.
- **Certificate cost for one small project per unit: untested.** The growth measured on MNIST is per root as the root grows, so small roots should stay cheap, with the fixed per-project cost paid each time. This is inference. Reuse of a proved module across projects by κ: none known in a released version.
- **A wrong-code report** goes to `kernel-lexlean-needs.md` with: the model file, exact build command and version, the projected Rust, one input with expected and actual output, and upstream C's answer on that input. First run the reference evaluator on that input. Evaluator and projected code differ: a LexLean defect, urgent. They agree and both differ from the kernel: the model is wrong.


### After the three phases: the built-in kernel

This is where "the real Linux kernel is a LexLean model" is finished, and it is years, not months.
- **Stage A, a kernel Hologram builds.** Configuration two with the build overlay of 6.6, so any object file can come from a projection; the oracle image's κ pinned; the Phase 2 and 3 units go in as built-in code; C1 for the full distribution list, C2, C3 and C4 on every merge.
- **Stage B, the core**, in order of how specification-like each part is and how little it depends on the machine: the system-call entry and dispatch tables; VFS, `/proc` and `/sys` (the interface of C2 to C4, where path B's models become level-5 specifications of real code); the block layer; the network stack; memory management; the scheduler; `arch/x86` and the assembly last, under the machine model. Many processors and preemption need M6. Then a second architecture.

The end state is the owner's: no upstream C compiled into what runs, the kernel one part of Hologram's model, and every unit passing R1 to R4. There is no honest date for 100%. The measured rate of Phases 2 and 3 gives one; publish the rate and the projection at each exit.

## 10. Limits, risks, and what would falsify the plan

- **The goal as stated is not reachable in any near term.** The closest goal that is: an unmodified distribution running with a growing, measured, canonical share of its kernel, each canonical unit held to real Linux by lockstep, with the first unit in weeks and the machine's edge (virtio) in under a year if LexLean's maintainer accepts M1 to M5.
- **LexLean's maintainer may decline or reshape the requests.** Then stateful code ends at "bridged model of real Linux", not "source of the kernel". The plan survives as a verification of Linux, not a re-founding of it. Say which at each phase.
- **Lift yield may be low.** UORust lifts 3 of 193 functions of one real program. If kernel yield is like that, the mechanical lift is a tool for pure code only and stateful units must be written model-first. The 20% threshold in Phase 2 decides.
- **Lockstep proves agreement on the runs made, on one processor.** A fault on an unexercised path, or one that needs two processors, is not found. Coverage is published so the reader can see what was not reached.
- **A configuration is not Linux.** Each model is of one configuration at one version. A kernel update is a re-lift; the cost of following 6.12.y's stable updates (hundreds of patches a month, `VERIFY`) must be measured in Phase 2 and may be the dominant cost. Sharing by κ per function is what should keep it small; this is a hypothesis.
- **The boundary can hide the kernel.** A unit whose boundary does the real work is canonical in name only. Hence the line count and the rule that a boundary holds no decision.
- **Speed.** A unit over budget is not made canonical. If no stateful unit meets the budget after M1, the plan's level 4 is limited to pure code.
- **The embedding's semantics is trusted.** The evaluator is LLVM's reference read by a person. It is tested against the compiled code by vectors, and it is an imported authority, cited, not proved. A wrong evaluator rule makes every bridge proof about the wrong thing; the vectors are the guard.
- **Disk and compute.** A kernel build tree is several gigabytes and the working machine has under 1 GB free on C:. All builds and lockstep runs happen in CI or on a machine with space. Lean's checker has reached 13 GB on one LexLean model.
- **Falsifiers, gathered:** lockstep cannot be made exact (Phase 1a); a replaced module cannot be loaded into Debian's kernel without changing Debian (Phase 1a); the planted defect in Phase 1 is not caught; lift yield under 20% (Phase 2); M1 declined (Phase 3); no stateful unit within budget (Phase 3). Each has its fallback in section 5.


### 10.1 arm64: what is done, and what remains

Phones and most edge devices are arm64. Each fact below is marked as measured (run in CI), read from code, or unknown. Status on 2026-12-07; the PRs named are unmerged.

**Done.**
- **Units: measured.** The crc16 unit's model is projected to Rust on an x86-64 runner and on a native arm64 runner, with LexLean 0.4.6's binary for each processor. Both projections give the same text, and LexLean's record says `kernel-checked` for both. The unit's vectors and all 16,777,216 single-byte step answers are identical on both processors. Only the compiled object differs. A planted defect is caught on both (holo-linux PR 14, workflow "Unit projection").
- **Configuration: built.** `Kernel.Config` is one word with an architecture parameter. Its x86-64 answers are unchanged; arm64 has its own 65 options, stated in the same model and read by the build. On arm64 at v6.12 the kernel always has several processors and has no live patching, so the arm64 kernel is not the lockstep kernel; KG-09 states this (holo-linux PR 14).
- **Kernel and boot: in CI.** torvalds/linux at the same commit, unpatched, is built for arm64 twice and compared. It boots Debian 13 arm64 under `qemu-system-aarch64` to multi-user, with upstream's crc16 and with the model's, and the unit's boundary test runs in both guests (hologram-compute PR 201). The claim it can earn is "vector-agreed on arm64", not lockstep.

**(a) A deterministic arm64 oracle.** *Read from code.* This brief and the coordination notes said the emulator is x86-64 only. That is wrong. `crates/hologram-emulator/src/emulator/aarch64.rs` (5,892 lines) is an arm64 system emulator with:
- EL0 and EL1, a 4 KiB-page MMU, GICv2 (not v3) and the generic timer;
- PSCI over SMC, single processor;
- a PL011 console and virtio-mmio blk, 9p and net (no vsock);
- a generated device tree;
- time taken from its instruction counter, with no host clock and no threads.

It boots Linux 6.6 in tests `cc36` and `cc37`, which run only in the release workflow. What lockstep needs and it lacks:
- an initrd;
- the block-request trace (a traced path already exists in `devbus.rs`) and the disk digest;
- a public instruction counter and run-until-idle;
- the unit probe (`x64_probe.rs`, 199 lines, ported to `pc`, `x0` to `x2` and the link register);
- an architecture switch in `lockstep.rs` (330 lines).

Estimated from those sizes: about 500 to 700 lines on the existing core, not a new emulator. *Unknown:* whether v6.12 with this configuration boots on it (it advertises no LSE atomics and no CRC or crypto instructions, and has only GICv2, which the arm64 configuration builds in), and its speed (it has no JIT tier; the x86-64 core has one).

**(b) A native engine on arm64 hosts.**
- *Read from code:* `hologram-hv` runs on Linux KVM on x86-64 only. About 1,450 of its lines are x86-specific: PVH boot, the memory layout, vCPU setup with CPUID, MSRs and segment registers, the 16550 console, and WHP. A KVM backend for arm64 needs a counterpart of each: vCPU init, an in-kernel GICv3, a device-tree boot of the arm64 `Image`, and a PL011 or virtio console; PSCI comes from KVM.
- *Read from code:* `vz.rs` configures Apple's Virtualization framework but is not started by `hv`. On Apple silicon that framework runs arm64 guests only, so it would boot the arm64 kernel built above.
- *Read from public sources:* Android's Virtualization Framework is a system API. It requires `MANAGE_VIRTUAL_MACHINE` (signature, privileged or development), so an app from a store cannot use it; it can be granted over adb for development. iOS gives third-party apps no hypervisor.

**(c) The tab on a phone.**
- *Read from code:* the browser build already holds both cores: `X64Workspace` (512 MiB default, with a WebAssembly JIT tier) and `Aarch64Workspace` (512 MiB fixed, no JIT). Guest memory lives in 32-bit WebAssembly memory. Nothing requires an x86 host, threads, SIMD or shared memory.
- *Measured, on a desktop only (machine track):* the emulator aborts near 2.6 GB of memory plus disk.
- *Unknown:* whether a phone browser grants that much WebAssembly memory, and whether the machine boots there at all. Nobody has tried.
- An arm64 guest would not help in the tab. The guest is emulated whatever the host processor is, and the arm64 core lacks the x86-64 core's JIT. The premise "an arm64 emulator would be needed" is refuted (one exists); the conclusion holds. *The speed comparison is not measured.*

**What an arm64 phone gets today.**
- The x86-64 Debian machine in the tab emulator, untried on any phone.
- No native engine: Android does not open its framework to store apps, and iOS has none.

To do better, cheapest first:
1. Measure the tab machine on an Android and an iOS phone, with memory and boot time.
2. Give the arm64 core a JIT tier and wire it as a tab machine with this arm64 kernel.
3. On Android only, a preinstalled or development build using the Virtualization Framework.
4. Native arm64 Linux hosts (edge boxes, arm64 servers): an arm64 KVM backend for `hologram-hv`. The kernel it would boot is the one PR 201 builds.

## 11. Repository rules (binding)

- Read `AGENTS.md`, `GOVERNANCE.md`, `SECURITY.md` and `ARCHITECTURE_INDEX.md` of each repository touched before working in it. Run the Qortara checks they name before protected work. Do not edit `.qortara/` by hand, do not claim owner approval, and record any `NOT_ESTABLISHED` policy as an open owner action.
- R1 to R6 apply. The model is the single source. A capability begins as a registered ID and a scenario before its implementation. Nothing is deferred, stubbed or hidden behind a flag. Every refusal is registered with the exact reason, a rejecting scenario and a replayed vector that is refused. Shipped outputs use only locked, released dependencies: no LexLean branch build, no git or path dependency, no unpinned compiler.
- Every decision is a proved LexLean word pinned by κ: which module the initrd loads, which engine runs, how traces are normalised, what the register accepts. Hosts move bytes and ask words.
- No silent stubs and no silent skips. A function the lifter cannot lift is residue with a registered reason. A test that cannot run is a failure, not a skip. A unit that is not exercised is not claimed.
- A gate is evidence only after a planted defect shows it can fail. Record the defect, the failing command, the diagnostic and the restored result.
- Claim words are those of section 6.5 and no others. "Certified" only where LexLean's certificates say so. "Proved" only for what Lean's kernel checked. "Check passed" is never shown as "proved".
- Use PrismPM only through `prism-code`. Certification runs in GitHub Actions on the owning repository, and the tab verifies labels.
- Merge only when every check is green. Re-run a flaky check; never merge past a red one. Do not merge your own PR unless the owner says so.
- Branch first; never commit to `main`. End commits with the attribution line the session is given and PR descriptions with the Claude Code line.
- **Licence, as a rule of work, not advice.** The kernel is GPL-2.0-only. Until the owner answers K4 and K5: commit no kernel source, no IR or embedding made from kernel source, and no lifted model of kernel code to holo-linux or any other repository under another licence (holo-linux is public, MIT OR Apache-2.0); such files stay in CI artefacts and local runs until the owner says where they go and under what licence; carry upstream's SPDX line and copyright notices on every derived file; publish the corresponding source for any kernel or module binary that is published; mark replaced modules `MODULE_LICENSE("GPL")`. Model-first units written from public specifications (a CRC polynomial, the virtio specification) are recorded separately with their source of knowledge, because their status may differ; that is the owner's and counsel's call, not the session's.
- Write "Hologram". Do not hard-code the repository's address; it is being renamed.

## 12. Decisions for the owner

| ID | Question | Default if unanswered |
|---|---|---|
| K1 | Where does this live? **Answered 2026-12-07: holo-linux**, for all of Hologram's native Linux work | Answered |
| K2 | Phase 1's projection: wait for LexLean's C target to be released, or ship a `rust-core` object behind a C shim now? | `rust-core` now, re-projected to C when released |
| K3 | Try the source route (CompCert4Lean's C semantics) as a second lifter for the subset it accepts? | No; LLVM IR only |
| K4 | Licence of the lifted models, embeddings and register. They are made mechanically from GPL-2.0-only code. May they be published, and under what licence? Needs counsel | Treat as GPL-2.0-only, in a GPL-2.0-only repository, until answered |
| K5 | May LexLean-projected code that is linked into the kernel, and the LexLean runtime items it carries, be distributed under GPL-2.0-only? This touches LexLean's own licence and its maintainer | Do not publish a replaced kernel or module binary until answered; run them in CI and locally only |
| K6 | The distribution list for C1 and the package list for C3 | Debian 13, Alpine 3.24, Ubuntu LTS, Fedora, Arch; the seven packages of C3 |
| K7 | Is "bridged model of real Linux, not its source" an acceptable end state for stateful code if LexLean's maintainer declines the memory effect? | Yes, reported as the smaller claim |
| K8 | Who asks LexLean's maintainer for M0 to M9, and in what order? | The LexLean coordinating session, M0 and M4 first |
| K9 | Does following Debian's stable kernel updates matter (re-lift on each), or is one pinned version enough for the first year? | One pinned version |
| K11 | May a live, uncertified kernel unit run anywhere but a person's own disposable machine (section 6.8)? | No |
| K12 | Is the kernel's model a part of Hologram's one model (one project, one κ for the whole), or its own model that Hologram's names by κ? This decides where it lives (K1) and what licence the whole carries (K4) | Its own model, named by κ, until K4 is answered |
| K13 | Which `torvalds/linux` tag: `v6.12` (long-term, what Debian's kernel descends from, without the later 6.12.y fixes, which are not in that repository) or the newest mainline release? | `v6.12` |

**K13 and the oracle's root, decided by the owner 2026-12-07.** Asked "Move the kernel track to Alpine and its kernel line once the first unit is green?", he answered "Yes, after crc16". So: the kernel stays built from `torvalds/linux`, unpatched. Until crc16's lockstep is green the base stays v6.12 on the Debian 13 root. Then, as one step: the tag moves to the upstream release Alpine's current kernel descends from (6.18 per the desktop track's document for Alpine 3.24; verify against Alpine's package at the time, and pin by commit), the root disk the oracle boots becomes Alpine (OpenRC, musl), the configuration starts from Alpine's small kernel configuration and must still carry the Kubernetes check's options, and every unit's lockstep is re-run. Change nothing else in that step.
| K10 | Should UORust's maintainers be asked to host the C front end, or is it a separate tool? | Ask first; separate if declined |

## 13. Coordination

- **LexLean** coordinating session: every request of section 7 goes through it; it posts to the maintainer. Ask it before assuming any language feature. Its plan and merge order are in the sessions' shared notes (`lexlean-plan.md`).
- **hologram-compute**: owns the emulator, `hologram-hv`, the lockstep harness's engine side and the Rust virtio devices. Changes there follow that repository's rules and V&V suites.
- **holo-linux**: the home of this work (the owner's decision), as well as of the machine's proved words. Every PR of this track opens there unless it changes another repository's crate.
- **UORust**: the design this brief borrows. Read `LANES.md` and `CONFORMANCE.md` (UE-17 to UE-19) before writing the lifter.
- **Related briefs written the same day**: `docs/LINUX-DESKTOP-EXPLORATION.md` (PR #148: one machine by label, two engines) and `docs/prompts/COMPUTE-KUBERNETES-PROMPT.md` (PR #147). This brief changes nothing in either; a canonical kernel unit reaches their machines as one more piece fetched by κ.

## 14. Done

For each phase: its exit test passes; both machines pass F1 to F3; every new gate has its planted defect recorded; the register is committed and its ratchet is on in CI; the canonical percentage, the lifted and bridged shares, the residue by reason, the boundary's line count and the speed ratios are published in the repository's verification document; every claim uses a word from section 6.5; the owner's open decisions are listed with what waits on each. A phase that cannot meet its exit test reports which falsifier fired and stops.

## 15. Not verified by this brief

- Alpine 3.24.4's exact kernel release (6.18 is from PR #148's document).
- Whether Debian's shipped kernel reproduces from its source package; whether it loads unsigned, clang-built modules; whether its headers package is in the pinned snapshot archive; `CONFIG_MODVERSIONS` and `-ftrivial-auto-var-init` in Debian's configuration.
- Whether the pinned Debian root's ext4 ever calls `crc16` (it does not with `metadata_csum`, the usual default).
- Which built-in kernel functions execute for Hologram's workloads, and every `E` in section 8.
- The count of x86-64 system calls (tool-counted), the Linux Test Project's current test count, the rate of 6.12.y stable patches, and the lines of Rust in the kernel.
- CompCert4Lean (abstract only), Clift, VST, the CompCert proof size, AutoCorres's exact C subset, c2rust on kernel modules, and that no verified compiler builds Linux (no source found either way).
- UORust's treatment of concurrency, atomics, inline assembly and drops; its licence and whether its code can be reused.
- Whether Debian's kernel has `CONFIG_LIVEPATCH`, whether a projected unit can be live-patched or reloaded in a running guest, and every time in section 6.8 for kernel C. The LexLean session's real-time figures were gathered from its notes by a helper and not re-verified by it.
- Whether module load addresses and timing can be normalised out of a lockstep trace. This is the first thing Phase 1a must settle.
- The LexLean session's answers were collected from its notes and repository by a helper and not re-verified line by line, as it stated. PR and issue states were read with `gh` on 2026-12-07 for 654, 682, 694, 695 and 699 only.
- Whether a mechanical translation of GPL-2.0 code is a derived work in the owner's jurisdiction. No neutral citation was retrieved, and this brief gives none.
