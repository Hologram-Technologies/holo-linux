# Gate evidence

A gate is evidence only after a planted defect shows it can fail. Each row is a
defect planted in the model, the command run, what it answered, and the result
once the model was restored. Run 2026-11-24 with prism-code 0.11.1.

| Defect planted | Command | Diagnostic | Restored |
| --- | --- | --- | --- |
| `Kernel.Paging.userAllowed` accepts a page whose user bit is 0 (`user <=? 1` for `user =? 1`) | `prism-code check --json` | exit 1; `user_isolated: not proved`; `contract.theorem-unproved` on KP-02 | 16 of 16 proved |
| `Kernel.Ram.region` tests the start of an access, not its end (`address <=? low`) | `prism-code check --json` | exit 1; `host_within`, `regions_disjoint` and `hole_refused` not proved; KR-01, KR-02, KR-03 refused | 16 of 16 proved |
| `module_prefix` changed in `app/lexlean.toml` without a relock | `prism-code check --json` | `LLC0102`: `lexlean.lock` is stale | config restored |

## Engine tests

Run 2026-11-24 on one Windows x86-64 desktop.

| Defect planted | Command | Diagnostic | Restored |
| --- | --- | --- | --- |
| Interpreter: ADC ignores the carry in | `npm run test:native` | `register 3 differs`, case 245, `11 c3` | both tests pass |
| Interpreter: SAR takes its carry one bit high | `npm run test:native` | flags differ, case 1285, `48 d3 7b 5d` | both tests pass |
| Engine: low RAM ends one byte early (`end < low`) | `npm run test:kernel` | `ram 0 1 1 1: kernel "ram 0", engine "not ram"` | agrees |
| Engine: SMAP ignores implicit supervisor access | `npm run test:kernel` | `page 1110000001111: kernel "fault 1", engine "allowed"` | agrees |

The native test also found a defect that was not planted: a failed CMPXCHG
zero-extended a 32-bit register destination, which the processor leaves alone.

## Engine tests

Run 2026-11-24 on one Windows x86-64 desktop.

| Defect planted | Command | Diagnostic | Restored |
| --- | --- | --- | --- |
| Interpreter: ADC ignores the carry in | `npm run test:native` | `register 3 differs`, case 245, `11 c3` | both tests pass |
| Interpreter: SAR takes its carry one bit high | `npm run test:native` | flags differ, case 1285, `48 d3 7b 5d` | both tests pass |
| Engine: low RAM ends one byte early (`end < low`) | `npm run test:kernel` | `ram 0 1 1 1: kernel "ram 0", engine "not ram"` | agrees |
| Engine: SMAP ignores implicit supervisor access | `npm run test:kernel` | `page 1110000001111: kernel "fault 1", engine "allowed"` | agrees |

The native test also found a defect that was not planted: a failed CMPXCHG
zero-extended a 32-bit register destination, which the processor leaves alone.
