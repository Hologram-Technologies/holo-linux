# Ten kernel functions, modelled by hand

Ten small functions of the Linux kernel, each written by hand as a LexLean model from a
description of its behaviour. This is a trial of the modelled route; it is not part of the
application model in `app/`.

What these are, and are not:

- Hand-written from described behaviour. No kernel source was copied; the kernel facts in the
  models are numbers (field offsets, constants, one table of 64 timing values, one record size).
- Modelled, agrees with the kernel's compiled function on generated inputs. The comparison
  runs in hologram-compute's `kernel-lift` workflow: each function's own compiled code is called
  on the host on generated inputs and the model must give the same answer and the same memory.
- Not projected: no code is produced from these models and nothing here runs in a kernel.
- Not verified: agreement is by test, not proof. `lexlean check` types the one theorem
  (`select_example_small`); `verify` has not been run.

| Function | Model |
| --- | --- |
| `ext4_getfsmap_dev_compare` | `devCompare` |
| `chksum_final` | `checksumFinal` |
| `HUF_selectDecoder` | `selectDecoder` |
| `dim_turn` | `dimTurn` |
| `hex2bin` | `hexToBytes` |
| `fscache_hash` | `fscacheHash` |
| `siphash_2u64` | `siphashTwoWords` |
| `zstd_is_error` | `zstdIsError` |
| `kobj_attr_show` | `attributeShow` |
| `zlib_deflate_workspacesize` | `zlibDeflateWorkspaceSize` |

Files:

- `src/Trial.lex.tex`: the ten models and their shared helpers.
- `defects/Trial.lex.tex`: the same models with one planted defect each. The comparison must
  catch every one; a defect that passes means the test is too weak for that function.
- `lexlean.toml`, `lexlean.lock`, `glossary/`: the LexLean project (language 1.2, Lean 4.32.2).

Limits. Memory is one map from address to byte, and a read the recorded memory does not hold
makes a model answer nothing; such calls are counted as outside the model's claim, not as
agreement. `kobj_attr_show` calls through a pointer: the model takes the callee as a given
function, so only the null path and the passing-on of arguments and result are tested.
`zlib_deflate_workspacesize` has a branch that stops the kernel; the model gives it as an
outcome of its own.
