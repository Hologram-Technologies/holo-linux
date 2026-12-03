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
