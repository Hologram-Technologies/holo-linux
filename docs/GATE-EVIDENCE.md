# Gate evidence

A gate is evidence only after a planted defect shows it can fail. Each row is a
defect planted in the model, the command run, what it answered, and the result
once the model was restored. Run 2026-11-24 with prism-code 0.11.1.

| Defect planted | Command | Diagnostic | Restored |
| --- | --- | --- | --- |
| `Kernel.Paging.userAllowed` accepts a page whose user bit is 0 (`user <=? 1` for `user =? 1`) | `prism-code check --json` | exit 1; `user_isolated: not proved`; `contract.theorem-unproved` on KP-02 | 16 of 16 proved |
| `Kernel.Ram.region` tests the start of an access, not its end (`address <=? low`) | `prism-code check --json` | exit 1; `host_within`, `regions_disjoint` and `hole_refused` not proved; KR-01, KR-02, KR-03 refused | 16 of 16 proved |
| `module_prefix` changed in `app/lexlean.toml` without a relock | `prism-code check --json` | `LLC0102`: `lexlean.lock` is stale | config restored |
| `Kernel.Machine.accepts` takes any request of at most 17 bytes (`length <=? 17` for `length =? 17`) | `prism-code check --json` | exit 1; `accepts_exactly: not proved`; `contract.theorem-unproved` on KM-01 and KW-01 | 17 of 17 proved |
| `Kernel.Profile.ramUnits` loses its 3072 MiB cap (`(prim quotient memory 512 0 : Nat)` without the `6144 <=? memory` branch); run 2026-12-03 with prism-code 0.11.14 | `prism-code check --json` | exit 1; `ram_capped`, `map_valid` and `refusal_exactly` not proved; `contract.theorem-unproved` on KF-01, KF-02 and KF-04 | 44 of 44 proved |
| The machine's name in `Kernel.Machine.answer` changed by one character (`9734cabf` for `9734cabe`) | `prism-code build --json` | exit 1; `build.vectors`: 1 of 40 acceptance vectors are not what the model's rules answer; no holo written | 40 of 40 replayed; the holo is `blake3:d80767fb…fa0b` again |
| `Kernel.Crc16.polynomial` changed from 0x8005 to 0x8003 (`32771` for `32773`); this and the five rows below run 2026-12-07 with prism-code 0.11.14 | `prism-code check --json` | exit 1; `polynomial_reflected: not proved`; `contract.theorem-unproved` on KX-01 | 451 of 451 proved |
| One entry of `Kernel.Crc16.table` changed by one bit (`49344` for `49345`, entry 1) | `prism-code check --json` | exit 1; `table_is_bitwise: not proved`; `contract.theorem-unproved` on KX-02 | 451 of 451 proved |
| `Kernel.Config.valueAt` states the `crc16` unit built in (`2` for `1` at index 1) | `prism-code check --json` | exit 1; `every_unit_is_a_module: not proved`; `contract.theorem-unproved` on KG-01 | 451 of 451 proved |
| `Kernel.Lockstep.verdictOf` no longer looks at the disk (the `disk =? 0` branch removed) | `prism-code check --json` | exit 1; `equal_means_all_four: not proved`; `contract.theorem-unproved` on KL-01 | 451 of 451 proved |
| `Kernel.Swap.moves` accepts a move to a lower level (`0 <=? after` for `before <=? after`) | `prism-code check --json` | exit 1; `register_only_moves_forward: not proved`; `contract.theorem-unproved` on KS-03 | 451 of 451 proved |
| The check value in the first crc16 acceptance vector changed by one (`crc16 47934` for `crc16 47933`) | `prism-code build --json` | exit 1; `build.vectors`: 1 of 98 acceptance vectors are not what the model's rules answer; no holo written | 98 of 98 replayed; the holo is `blake3:bc524a91…5577` |
| `Kernel.Config.valueAt` states cpusets off (`0` for `2` at index 70, `CONFIG_CPUSETS`); run 2026-12-07 with prism-code 0.11.14 | `prism-code check --json` | exit 1; `a_node_has_what_it_checks: not proved`; `contract.theorem-unproved` on KG-05 | 452 of 452 proved |
| On arm64, `Kernel.Config.valueAt` states the PL011 console a module (`1` for `2` at arm64 index 27); run 2026-12-07 with prism-code 0.11.14 | `prism-code check` | exit 1; `arm64_machine_is_built_in: not proved` (Lean's kernel: declaration type mismatch); `contract.theorem-unproved` on KG-07 | 459 of 459 proved; `prism-code build`: 111 of 111 acceptance vectors pass |
