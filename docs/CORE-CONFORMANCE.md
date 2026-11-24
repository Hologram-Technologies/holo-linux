# Core conformance

holo-linux runs on Hologram's x86-64 core,
`hologram-emulator` at commit `b3f70f8b4914eb39e318322e24c111835c7ac52c`.
This page is what two comparisons measured of that core on 2026-11-24, on one
Windows x86-64 desktop. They are measurements, not proofs, and they are of the
core as it was at that commit. Both drive the core only through its public
interface.

Nothing here says the core cannot boot Linux: Hologram's own CC-44 records that
it does. These are the places where it differs from a processor in cases a
boot does not happen to exercise.

## Page access, against the kernel

`cargo run --release --example core_paging`, in `engine/`.

For each question the kernel's page rule answers that a guest can pose, a small
guest builds page tables with one test page, sets the control bits, and reads,
writes or fetches the page from ring 0 or ring 3. 2304 questions: 1734 agreed,
570 differed. Every question about present, user, writable and write-protect
agreed. The differences are three:

| Finding | Questions | What the core does |
| --- | --- | --- |
| No-execute is advertised in CPUID and not enforced | 32 in ring 3, and those of the 96 below with NXE | A fetch from a no-execute page runs |
| The instruction-fetch bit of the page-fault error code is never set | 400 | A fault on a fetch reports code 0, 4 or 5 where a processor reports 16, 20 or 21 |
| SMEP and SMAP are not enforced | 96 fetches, 42 reads and writes | The access goes through. The core does not advertise either in CPUID, so a guest that asks first never turns them on |

The first two matter to a guest that relies on W^X: Linux marks data pages
no-execute and expects the fault. The third is consistent with what the core
tells the guest, and is recorded so that no one assumes otherwise.

Not asked: implicit supervisor accesses, and a no-execute bit set while
no-execute is disabled, which the kernel does not model.

| Difference | Questions | Set in every one | Never set |
| --- | --- | --- | --- |
| kernel fault 1, core allowed | 24 | present user SMAP | write fetch ring3 AC |
| kernel fault 16, core fault 0 | 160 | fetch | present write ring3 |
| kernel fault 17, core allowed | 96 | present fetch | write ring3 |
| kernel fault 20, core fault 4 | 160 | fetch ring3 | present write |
| kernel fault 21, core allowed | 32 | present user nx fetch ring3 NXE | write |
| kernel fault 21, core fault 5 | 80 | present fetch ring3 | user write |
| kernel fault 3, core allowed | 18 | present user write SMAP | fetch ring3 AC |

## Single instructions, against the host processor

`cargo run --release --example core_native`, in `engine/`.

One generated instruction at a time runs on the host processor and in the core
from the same registers, flags and memory. 200000 instructions in 243 forms:
189541 agreed, about 9600 differed, 741 were refused. 178 forms agreed in every
case. A flag the manuals leave undefined is not compared.

The same generator first ran against an interpreter written in this repository
(removed in the commit that added this page) and agreed with the host on
400000 of 400000, so the differences below are the core's and not the rig's.
The oracle is one processor model.

| Finding | Forms | What the core does |
| --- | --- | --- |
| A 32-bit conditional move whose condition is false | `0f 40` to `0f 4f` | Leaves the upper half of the destination; a processor clears it |
| A 32-bit shift or double shift by a count that masks to zero | `c1`, `d3`, `0f a4`, `0f a5`, `0f ac`, `0f ad` | Leaves the upper half of the destination; a processor clears it |
| Auxiliary carry after add or subtract with carry | `10` to `1d`, `80`, `81`, `83` with /2 and /3 | AF does not account for the carry in |
| Auxiliary carry after POPCNT | `f3 0f b8` | AF is left; a processor clears it |
| 8-bit and 16-bit rotates by the operand width or more | `c0`, `c1`, `d2`, `d3` with /0 and /1 | Wrong result and carry |
| Bit test with an immediate on a 16-bit operand | `0f ba` /4 to /7 | The bit offset is not reduced to the operand width |
| 8-bit exchange-and-add and compare-exchange | `0f c0`, `0f b0` | Wrong result with some register pairs |
| LAHF and SAHF | `9e`, `9f` | Refused as undefined |

The full table, with the first differing case of each form:

| Instruction | Agreed | Registers | Flags | Memory | Refused | First case |
| --- | --- | --- | --- | --- | --- | --- |
| `0f 40` | 249 | 31 | 0 | 0 | 0 | `45 0f 40 4b 16: register 9: host a3fedc44, core befa68b9a3fedc44; in [ffffffffffffff80, 8000000000000000, ffffffffffff8000, 24, f5, 7fff, c98f91f6354bf4dd, 7fffffff, fffffffffffffffe, befa68b9a3fedc44, 1, 1000080, ffffffffffffff80, ffffffffffffff80, ffffffffffffff01, 9044154d76fc02b7] flags c4` |
| `0f 41` | 247 | 24 | 0 | 0 | 0 | `0f 41 73 33: register 6: host ffff8001, core ffffffffffff8001; in [70, 80, 35a9e495eb399c3f, 1000080, 7fffffffffffffff, 6f, ffffffffffff8001, ba35ad85eeabfd8c, 41dfa4d86f655825, fffffffffffffffe, 7757df11f5e34a4c, 8000000000000000, 10, d6, b7c0e549ef6cd6ee, 15d544d17249cea] flags 8d0` |
| `0f 42` | 255 | 24 | 0 | 0 | 0 | `44 0f 42 d8: register 11: host 63bdc9ed, core 771712a863bdc9ed; in [46486e06663b7943, ffffffffffff8000, 0, 8000, ffffffffffffff01, ffffffff80000001, ec, b70534f810d6fcd5, 7fffffff, ffffffffffffff81, cecf63989c351eae, 771712a863bdc9ed, 6c, 7f, ffffffffffffff81, 8000000000000001] flags 54` |
| `0f 43` | 223 | 19 | 0 | 0 | 0 | `44 0f 43 7b 35: register 15: host f35feee8, core b0f3f6d4f35feee8; in [8000000000000000, 5f20e68b4fef259c, 3d89e6daef9a812e, 1000080, b7, 80, 2, 63, 31dcc64d9eb15ad7, f9, 2e, 7f, 25, ffffffffffffff01, 5, b0f3f6d4f35feee8] flags 851` |
| `0f 44` | 246 | 23 | 0 | 0 | 0 | `0f 44 7b ab: register 7: host df1849fd, core 17166d10df1849fd; in [ffffffffffffffff, da, ffffffff80000000, 1000080, fffffffffffffffe, 42, 7b, 17166d10df1849fd, e2, 9033e42847b24942, 2, 8000, 8000000000000000, c2, ffffffffffffffff, 9f] flags 84` |
| `0f 45` | 249 | 27 | 0 | 0 | 0 | `41 0f 45 d8: register 3: host ffff8000, core ffffffffffff8000; in [64, 8000000000000000, 55e653ada469adee, ffffffffffff8000, 0, 7fff, 14, 8000, 0, 15, 351766b0a536ecdb, ed, 80, ae, ffffffff80000001, 7fffffff] flags 854` |
| `0f 46` | 274 | 13 | 0 | 0 | 0 | `0f 46 cb: register 1: host ffff8000, core ffffffffffff8000; in [7fffffff, ffffffffffff8000, 6099f2de28951d4a, 7f, ff, ed, 2c, 1, ffffffffffff8000, c3, cf, 1, 8000, 80, ffffffffffffff01, 8000000000000001] flags 804` |
| `0f 47` | 263 | 28 | 0 | 0 | 0 | `0f 47 ca: register 1: host 26470421, core 2af8a43926470421; in [7bb6b82883169f2d, 2af8a43926470421, ffffffffffffff01, d087293e94977d9b, 8000, 8000000000000001, 7fffffffffffffff, 2, ffffffffffff8001, fffffffffffffffe, 8000000000000000, ffffffffffffff80, 7fffffffffffffff, ffffffffffffffff, ffffffffffff8000, 2bb04d66f33b37eb] flags 8c5` |
| `0f 48` | 242 | 25 | 0 | 0 | 0 | `0f 48 4b 08: register 1: host d5de57c0, core f32a5eefd5de57c0; in [92, f32a5eefd5de57c0, ca705423331cac99, 1000080, 13, 124726e0d4306dc8, 45e71fbcf16fe32d, 1f938fab9dae51c4, 6aa628076e1dea5f, ec5954c934a499c7, 7fff, 51ada788a4d4d35e, 7fff, ffffffffffff8001, 1a, 7fffffff] flags 4` |
| `0f 49` | 282 | 16 | 0 | 0 | 0 | `44 0f 49 da: register 11: host 2809611c, core 399613532809611c; in [ff, e3c67520f238deeb, fd, 80, fffffffffffffffe, c4ec0c271435a89d, 80000000, 2444b87b6580ac7, 44, 80000000, 8000, 399613532809611c, 37, 5fb5c974bf3e2b9, 2, 1] flags 80` |
| `0f 4a` | 237 | 15 | 0 | 0 | 0 | `44 0f 4a 53 33: register 10: host ffff8001, core ffffffffffff8001; in [fffffffffffffffe, bad68ff34316d680, ffffffffffffff81, 1000080, 8e, 8000000000000000, b60dfe1409f8b0db, d4, 10761cf3ef8b0a6d, ffffffffffff8000, ffffffffffff8001, 8000000000000000, 80000000, ffffffffffff8001, 8e, ffffffffffffff80] flags 11` |
| `0f 4b` | 248 | 25 | 0 | 0 | 0 | `0f 4b d0: register 2: host 0, core 8000000000000000; in [12e3c7eca4d605c5, ff, 8000000000000000, 53, fffffffffffffffe, c9888011657b9bb0, 88cf571224851e46, f1, 29, 8ba57b977278ef3e, 2, 2, 8002f246df6c0107, ffffffffffffff80, d6, ffffffffffff8001] flags 885` |
| `0f 4c` | 273 | 26 | 0 | 0 | 0 | `0f 4c d7: register 2: host 153f1951, core 6369e7f1153f1951; in [2, e37b96d08fb85c5f, 6369e7f1153f1951, 734ea075276ec5c5, 1c, 8a, ffffffffffff8000, fffffffffffffffe, 6f, ffffffffffff8000, f, 28f2701567d0c484, ffffffffffffffff, 8000, a7, 6e] flags 11` |
| `0f 4d` | 250 | 20 | 0 | 0 | 0 | `0f 4d 7b 2a: register 7: host ffff8000, core ffffffffffff8000; in [7fffffffffffffff, 97, 80, 1000080, 88, a2010cfbe784d90, 1cbbe37a619f9c79, ffffffffffff8000, 20f9c68bb4f1b440, 2, 8000000000000001, ce, ffffffffffff8001, bc5699ba24ce64c7, 1d, ffffffff80000000] flags 80` |
| `0f 4e` | 299 | 11 | 0 | 0 | 0 | `0f 4e fe: register 7: host cc78cab7, core 6310f88cc78cab7; in [98, 3c85bd8705a77062, 4e, 1c, 53, 86baafeab5440db6, ffffffff80000000, 6310f88cc78cab7, 8f, 8c, ffffffffffffff81, a66cb076721149e7, 1, ffffffff80000000, b0d0623a7a228a22, 39] flags 880` |
| `0f 4f` | 260 | 33 | 0 | 0 | 0 | `40 0f 4f 6b 53: register 5: host 8ec8fb6b, core eba9819f8ec8fb6b; in [9ca1d914fd3e628e, 1d83ca081f4459f0, d272cff2aafa34d9, 1000080, b4ee3d59722ebc0, eba9819f8ec8fb6b, ffffffffffffffff, 7f, 7f, ffffffffffffff80, 7fff, 0, ffffffffffffff80, 8000000000000001, 80, ff] flags 50` |
| `0f a4` | 2314 | 10 | 0 | 0 | 0 | `41 0f a4 e9 20: register 9: host f1df966f, core 10cd8342f1df966f; in [ddafbf97e52e00c1, ff, ffffffffffffff81, 7fffffffffffffff, a5, 8000000000000000, 3b, 90e9d95a62d00249, ffffffffffffff01, 10cd8342f1df966f, 27907aa8a1b2b6e6, 268d8255a07e659f, ff, 38, 0, 7fffffffffffffff] flags 4` |
| `0f a5` | 2273 | 100 | 0 | 0 | 0 | `45 0f a5 c1: register 9: host 1, core 8000000000000001; in [80, ffffffffffffff80, 55f4f1dba1efa87b, 1e8da65428072d38, 38, 32, 2, 5f, f287fdf06a20ea51, 8000000000000001, 5adb44f21a557d32, 7fff, 2b682a674712827d, ffffffff80000000, 2259d8c5bf96518f, 1] flags 84` |
| `0f ac` | 2334 | 19 | 0 | 0 | 0 | `0f ac f3 20: register 3: host 1, core 8000000000000001; in [989eaa354a6ecf93, 1, 2, 8000000000000001, f7a206994282068, 7fffffff, ffffffffffffff81, 80000000, 80, a34ec46367b18002, 45, ffffffffffffff81, 0, 1, 2, 2] flags 44` |
| `0f ad` | 2201 | 90 | 0 | 0 | 0 | `41 0f ad d3: register 11: host 5e11ffe3, core dd27da495e11ffe3; in [937e9f666f7b0b1, 8000000000000000, ffffffffffffffff, ffffffffffff8000, b2, 1fc48718f0356373, ffffffffffffff81, ffffffffffffffff, 506c08ae75c7f180, b69c2bfb3067aa9f, ce, dd27da495e11ffe3, 1, 68771fe5f3472510, 4, 7fffffff] flags 8c4` |
| `0f b0` | 1126 | 27 | 0 | 0 | 0 | `0f b0 ed: register 1: host 1, core ff01; in [8000, 1, f3, 39, ffffffffffffff81, ffffffffffffffff, 9, 4d03def63ba65ac2, 8fc903c395d358fa, 50e8cf31f539d0a, 80000000, 7f, ff, b7bae4460b39cb69, cc510ada5a9791fa, ffffffffffffffff] flags 14` |
| `0f ba /4` | 1130 | 0 | 65 (CF) | 0 | 0 | `66 0f ba 63 e6 24: flags: host 895, core 894; in [75, ffffffffffffffff, 83b2820b2279bde8, 1000080, 88, 8000000000000001, ffffffffffff8000, 8000000000000000, 34, 80000000, 8000000000000000, ee3cc678c1427842, ea, ffffffff80000000, 31, 974acd5abba71869] flags 895` |
| `0f ba /5` | 982 | 0 | 67 (CF) | 105 | 0 | `66 0f ba 6b ed 2d: flags: host 11, core 10; in [8000, ffffffff80000000, 38, 1000080, ff, e3, 7fffffff, 57, 1d001d18cdc8f0ca, 81fb133646a7d94c, f5, 7fffffff, 8000000000000000, 7fffffff, aa57558a69442608, 80] flags 10` |
| `0f ba /6` | 979 | 0 | 87 (CF) | 119 | 0 | `66 40 0f ba 73 ce 1d: flags: host 91, core 90; in [1682bc79d15f73b3, 8000, 682b5a5371f14dd1, 1000080, 80, ffffffffffffffff, 95, ff, 1, 8000000000000000, d1, 11, ffffffffffffff80, 33, 7bbb5059b8ef8955, adf0251b6d1c3381] flags 90` |
| `0f ba /7` | 1010 | 0 | 93 (CF) | 155 | 0 | `0f ba 7b ec 26: flags: host c1, core c0; in [7f, 7fff, f5, 1000080, 1fab30c2962be25c, ff, a3, 0, ff, 8000, 5c, 8000, fffffffffffffffe, 80, ffffffffffffff81, 4b9dfdf31a3fd3f5] flags c0` |
| `0f c0` | 936 | 155 | 216 (CF PF AF ZF SF OF) | 79 | 0 | `0f c0 ea: register 2: host 80, core d2; in [934d2cba15c2b6bd, 1, 80, 37137d3560b03be1, 51, a940f49b9a246e52, 6a, 63, 721df489ffe7dc00, 7f, 8000000000000000, ab72c3a062047c82, da4d29f2fb4c3812, ab, 8000, ffffffffffffff80] flags c5` |
| `10` | 124 | 0 | 169 (AF) | 0 | 0 | `40 10 43 5d: flags: host 1, core 11; in [b91a9fd6bdb84277, 9f8894db02c5156d, f6f71abc8cffc90f, 1000080, ffffffffffffff01, 7f, 2, 7fffffff, 1e, d5, 31, ffffffffffffff01, 7f, 11, 51d30d44cf8674b5, 2] flags 95` |
| `11` | 130 | 0 | 154 (AF) | 0 | 0 | `11 c3: flags: host 55, core 45; in [8000000000000000, aa, 0, 7fffffffffffffff, 7, ffffffff80000001, ffffffffffffff80, 7fff, fffffffffffffffe, 7fffffffffffffff, 0, db, 74, 0, a8, ffffffff80000001] flags 8c5` |
| `12` | 142 | 0 | 138 (AF) | 0 | 0 | `12 c6: flags: host 0, core 10; in [ffffffff80000001, b7443c48cb9fda0e, f6, 8000000000000001, 2d, c93397c7f4e1d90c, 8d, 73, ffffffff80000001, e9, 7f, f5, ee, 1c1af3cb833f31b8, 1f0c0a37870bdf58, 5b] flags 51` |
| `13` | 158 | 0 | 138 (AF) | 0 | 0 | `49 13 5b ba: flags: host 80, core 90; in [301629637ea154aa, 36ea496b7e6608ba, b1f0c3fb8b40f3bf, 8000, ffffffffffffff81, 80, ffffffffffff8000, 0, 0, a3e5299bd522fb53, ffffffff80000000, 1000080, 0, 8000000000000000, fc, ba9f28fea803efd] flags 854` |
| `14` | 155 | 0 | 127 (AF) | 0 | 0 | `14 00: flags: host 80, core 90; in [80, ff, 80d4f433f4df3ff, 8000, 8000000000000001, ff, ab668ccd63c818de, d456564fd171dc51, fffffffffffffffe, ffffffffffffff01, ffffffffffffffff, d1, 80, 1f, 8909b96ca26f7d, 2f245ec180b19e8a] flags 8d0` |
| `15` | 413 | 0 | 410 (AF) | 0 | 0 | `66 15 89 9b: flags: host 801, core 811; in [ffffffffffff8000, 3c4568683626e546, 7fff, 88, 8000000000000001, ffffffffffff8001, 5f, fffffffffffffffe, 80, 8000000000000001, ff, 9a, 8000000000000000, ffffffffffffff81, 8000000000000001, 80] flags 95` |
| `18` | 149 | 0 | 140 (AF) | 0 | 0 | `45 18 dd: flags: host 11, core 1; in [88f09e43264c4adc, 8000000000000000, 92, ffffffffffffffff, 80, 7f, ff, 8000000000000000, 1, ffffffffffff8001, 7f, d7, 29, ffffffffffffff01, 0, 1b] flags 805` |
| `19` | 127 | 0 | 137 (AF) | 0 | 0 | `44 19 5b 45: flags: host 1, core 11; in [ffffffff80000000, ffffffffffffffff, d4, 1000080, 8000, 8000000000000000, 8000000000000000, d3, 99, 60, ac, ffffffffffffff81, 80000000, 840f6c92d6154da3, 7f, 8000000000000000] flags 94` |
| `1a` | 151 | 0 | 172 (AF) | 0 | 0 | `40 1a 73 4d: flags: host 814, core 804; in [ffffffffffffff81, ffffffffffffff80, ffffffffffffff01, 1000080, 9c, 948915de8fdf8c4c, 80, 7fffffffffffffff, c2c6467a215ac4d8, ffffffffffffff81, 7fff, fffffffffffffffe, ffffffffffffff80, 10, 46, 7fff] flags 805` |
| `1b` | 152 | 0 | 140 (AF) | 0 | 0 | `4c 1b 7b ae: flags: host 94, core 84; in [fffffffffffffffe, 2f, d47d3016cafbc166, 1000080, 8000, 8000000000000000, 7fffffff, 7e1d0809ad93a39b, 0, 27, ffffffff80000000, 7f, 0, b5bb50bb4469aa1a, 31, d33c08e25b8dc5f9] flags 4` |
| `1c` | 151 | 0 | 139 (AF) | 0 | 0 | `1c 00: flags: host 80, core 90; in [7fff, a21648b55d4946d2, f26ad595bf07b5e, 0, a9, be, 77295113e536dbe4, 3b2530bcc4c65a0d, ffffffffffff8001, aa, cc56c620eda86f81, 60, 1e, 7f, fffffffffffffffe, ffffffffffffff80] flags d1` |
| `1d` | 411 | 0 | 458 (AF) | 0 | 0 | `1d 81 ff ff ff: flags: host 1, core 11; in [16, 2, ffffffffffffff81, aa, ffffffffffffff01, fafe910c4098b274, 0, 0, 7f, ffffffffffffff80, 8000, ffffffff80000001, bc03b10b5a4868a0, ffffffffffffff01, 62, 49] flags 891` |
| `80 /2` | 199 | 0 | 208 (AF) | 0 | 0 | `80 d1 00: flags: host 84, core 94; in [ffffffffffffff81, 9a, a4d5aad183d4f2f2, 42ea761117bd9d18, e2, ffffffff80000001, 86e3da7c702a61f2, 8000000000000001, fffffffffffffffe, 70, ff, ae, ffffffffffffff01, 0, 80000000, 690855a9fb3a0ff8] flags 810` |
| `80 /3` | 189 | 0 | 164 (AF) | 0 | 0 | `40 80 5b a3 04: flags: host 10, core 0; in [ffffffffffff8001, 53, 80fd3d6c813369b5, 1000080, d9, 2, a4198f560fa652, c5, 1, 8000, 32280a15b0664195, 46, 8000000000000000, c5f286c4e72808a3, d2, edc2419ac6a8beba] flags 884` |
| `81 /2` | 195 | 0 | 210 (AF) | 0 | 0 | `49 81 d0 7f 00 00 00: flags: host 90, core 80; in [ffffffff80000001, 80, 23f5a672107ddfa4, b914a2d91c4fbb41, 51bdc1ddd09e161f, a41dacd8d2896fa8, 9fd62a5fef117399, 90, b570685246a8fcc6, 6ae36513882d6bc6, 0, ffffffffffffff01, 39, d5206c7b442caf1a, 80000000, 572ab99b21eb50b3] flags 41` |
| `81 /3` | 202 | 0 | 201 (AF) | 0 | 0 | `49 81 db 00 00 00 80: flags: host 4, core 14; in [ffffffffffff8000, 748f7fb7e5525163, 8000000000000000, 59, ffffffffffff8000, ffffffffffff8000, 96, eb419e7251cde781, f6, c5670416224860bf, 41, ffffffffffff8001, 88, ffffffffffffff01, 81, f4] flags 851` |
| `83 /2` | 205 | 0 | 188 (AF) | 0 | 0 | `49 83 d5 ac: flags: host 84, core 94; in [772f661abe7f65b6, ffffffff80000001, 2bac6f02644fcc4, ffffffffffffffff, 80, 8000000000000000, 8000000000000001, ffffffffffff8001, 7f, 90, ffffffff80000000, 7fff, a7999b3b073d2f47, 0, 0, ffffffff80000000] flags 890` |
| `83 /3` | 214 | 0 | 219 (AF) | 0 | 0 | `66 40 83 5b 07 00: flags: host 84, core 94; in [ffffffffffff8000, 8000000000000000, 2b37036eb70e5c8b, 1000080, 4c3072892964167b, db3834dff6274116, 7fffffff, 2, 7fffffff, f0, 8000000000000000, bc800f4440d904d7, 58, 80, 0, 65] flags 15` |
| `9e` | 0 | 0 | 0 | 0 | 365 | `9e: Undefined(109c)` |
| `9f` | 0 | 0 | 0 | 0 | 376 | `9f: Undefined(109c)` |
| `c0 /0` | 68 | 22 | 15 (CF) | 11 | 0 | `40 c0 43 4a 3f: flags: host 8d5, core 8d4; in [3d, 1ee313dac5aed454, ff, 1000080, a28ea1e212e1676e, 80, f, 72b807f2354ad3c6, 8000000000000001, 7fffffffffffffff, 9a, 7a914107d9b2b6c4, ffffffffffffff80, 3e, 2, 0] flags 8d5` |
| `c0 /1` | 79 | 34 | 23 (CF) | 14 | 0 | `c0 c8 09: register 0: host ffffffffffffffff, core ffffffffffffff00; in [ffffffffffffffff, 43ceeae8f1731e, 0, d5, 91, b, 0, ffffffffffffff80, 38930bf48779dd31, 3b9a3481a979f08e, 1865fc07a4760aee, 2a1dbdfb54c78c81, 8000, 7fffffffffffffff, ffffffff80000000, 0] flags 8c4` |
| `c1 /0` | 288 | 30 | 9 (CF) | 2 | 0 | `66 41 c1 c1 1f: register 9: host 40, core 0; in [91, 80, 6b, 1e528969cc81bcb7, 6a, 80, 8000, f1af3327d9dfdd63, ffffffffffffff01, 80, 7e28ec29183cf07e, 32, 7f, 8000, 7fffffffffffffff, 3fedefe440c9a361] flags 805` |
| `c1 /1` | 292 | 28 | 11 (CF) | 10 | 0 | `66 c1 c9 3f: register 1: host 100, core 0; in [8000000000000001, 80, ffffffffffffff81, 80000000, 456e032287423482, b9f41213f881a50b, ffffffffffffff80, 91195854767cf597, 7f, 2, 8000000000000000, ffffffff80000001, ffffffffffffff81, 57, 81a3fe9b3699d495, 80] flags 0` |
| `c1 /2` | 328 | 9 | 0 | 0 | 0 | `40 c1 d5 20: register 5: host ffffff81, core ffffffffffffff81; in [7fffffffffffffff, 7fff, c36f8dd26fb228b2, e47985baaa7136e3, d6, ffffffffffffff81, 7fff, ffffffffffffffff, 23a657b4cc042d1c, 2, 9c, ffffffffffffff80, 8000, ffffffffffffff80, dda6f470be1fe17d, c3e1af7c9dcb2a7c] flags 851` |
| `c1 /3` | 341 | 8 | 0 | 0 | 0 | `c1 d8 40: register 0: host a8269da4, core 75e749ffa8269da4; in [75e749ffa8269da4, 21202e268e02082c, 7fff, 8000000000000000, 7fffffff, 56, 3c, ff, 2, a9, 80, ffffffffffffffff, 1789e35ca88e2e76, f5, e2, d0b8bf739eabf7b7] flags 95` |
| `c1 /4` | 324 | 7 | 0 | 0 | 0 | `40 c1 e7 40: register 7: host 5f4e2062, core 558e55715f4e2062; in [ae, 461552410f6e1c6c, 7fff, ef36f585796590e5, ff, ffffffffffffffff, e8, 558e55715f4e2062, eb, 80000000, 82a710f38f29c330, 8f, 80, 64, ff, 667ad9517bb4e06f] flags 51` |
| `c1 /5` | 345 | 3 | 0 | 0 | 0 | `41 c1 ed 00: register 13: host 80000000, core ffffffff80000000; in [7fff, dd, 8000, 7d, c3038d7f39a0ee6, 5ec5fbe2f02a553d, 3c132d89f6f316ca, e9f9707e61b9e3a3, 80000000, 34, 1d, 6e85b1f557dfcf02, 0, ffffffff80000000, 8000000000000001, 786276e96496f5de] flags c4` |
| `c1 /7` | 312 | 7 | 0 | 0 | 0 | `40 c1 ff 20: register 7: host b30b9810, core d558b4dbb30b9810; in [ffffffffffffff81, 7f, c6, c695b2174e57a06b, 81f64d26080d9fc0, e58a35b1d6853d6, 0, d558b4dbb30b9810, 7fff, 3e, 37, ffffffff80000001, 7f, ff, 8000, 736a4f134ed37feb] flags 845` |
| `d2 /0` | 56 | 29 | 29 (CF) | 18 | 0 | `d2 c1: register 1: host 87, core 0; in [8000000000000001, f, 47f65f06a6d092d7, 7e, 5f, 6fb4c0f9d1b1a133, ffffffffffffff80, 2e, 7f, 4836de742fd646bf, 39, 8000000000000001, ffffffffffffff81, 89, 77, 549f09e01642b558] flags 884` |
| `d2 /1` | 68 | 30 | 26 (CF) | 15 | 0 | `d2 ce: register 2: host 342baef1b5ea1421, core 342baef1b5ea0021; in [0, 9e64a0ff379818fe, 342baef1b5ea0521, 41fce672727f66d9, 80, 5, fffffffffffffffe, ffffffffffffff80, 64, d5, 80000000, ffffffff80000001, 8000000000000000, 43bb3fa7618c7892, 8a791e1a0899562a, da] flags 81` |
| `d3 /0` | 305 | 26 | 16 (CF) | 16 | 0 | `66 d3 43 0e: flags: host 841, core 40; in [ffffffffffffff01, 7fffffff, ba50901d63605f3c, 1000080, 7fff, 57c86830827d9737, fffffffffffffffe, ff, 2, 87, 8000, 8000000000000000, 934fe3affc0854e4, 8000000000000000, 7f, 0] flags 41` |
| `d3 /1` | 258 | 31 | 17 (CF) | 18 | 0 | `66 d3 4b c4: memory differs` |
| `d3 /2` | 319 | 7 | 0 | 0 | 0 | `41 d3 d7: register 15: host ffff8001, core ffffffffffff8001; in [b74ad2df8c940786, ffffffff80000000, ffffffffffff8001, 8000000000000000, 80, 1, 2, 8000000000000001, 306a0be2bd67513d, 1bec9322ebff07fe, ffffffff80000000, c9, 8000, 5c844a9648fe88b1, 7f, ffffffffffff8001] flags 881` |
| `d3 /3` | 340 | 4 | 0 | 0 | 0 | `40 d3 d9: register 1: host 0, core 8000000000000000; in [7fffffffffffffff, 8000000000000000, b9, 45, 8ee0da26f582ee93, 51, ffffffff80000000, 6e, 7f, 2, ffffffffffffff80, f3, 42, 1, 80, a1] flags 8d1` |
| `d3 /4` | 302 | 7 | 0 | 0 | 0 | `d3 e7: register 7: host ffffffff, core ffffffffffffffff; in [ea, 2e60f5d9e5ad1be0, 644933fddb75c964, 81, 95, 2d, a246a8798641534f, ffffffffffffffff, b7, b8, a9df4b14b7bd5ca9, 7fffffff, 80000000, 1, 72f6bb26d3f339d1, 75] flags 8c5` |
| `d3 /5` | 289 | 9 | 0 | 0 | 0 | `40 d3 e9: register 1: host ffffff80, core ffffffffffffff80; in [7fff, ffffffffffffff80, ac, 144f36816b36af, d4, ffffffffffffffff, 0, 7f, ffffffffffffff01, bc8a070a7c2253a2, 8000000000000001, ffffffff80000000, d7, 48, 80000000, 8000000000000000] flags c4` |
| `d3 /7` | 354 | 10 | 0 | 0 | 0 | `41 d3 fa: register 10: host fb637b44, core d8a52e5dfb637b44; in [1, 80000000, 2012b5c76cd40a23, 215b15e3cf6a5da2, fffffffffffffffe, 3cf3fa0c626a72eb, b7, 1, 52, ae, d8a52e5dfb637b44, eb, 7fffffffffffffff, ffffffffffffff81, 47, 1adc21ccff70fe9f] flags 810` |
| `f3 0f b8` | 4488 | 0 | 4517 (AF) | 0 | 0 | `f3 0f b8 6b 3e: flags: host 0, core 10; in [8000, 0, 81, 1000080, 24, de, ffffffffffffff01, ffffffffffffff80, bccf0bc93417595f, ffffffffffffffff, 7fffffff, 66, ff, c3bf97324485b591, cf, 80000000] flags 55` |
