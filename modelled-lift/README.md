# The modelled lifter and its driver

Tools that turn a C function's compiled behaviour into a LexLean model, and check the model
against the original. Moved here from hologram-compute (`vv/kernel/modelled-lift`, with the driver
of its PR 247). Nothing here is kernel source or derived from it: the test C is the lifter's own
(`selftest.c`) and UORC's (`tests/c`).

- `lift.py`, `prelude.lex`, `imports.lex`, `module.py`: the lift and the LexLean module it fills.
- `Driver.lean`, `workspace.py`: run a model, built by Lean, on calls recorded from the original
  compiled and run natively; no emulator.
- `judge.lex`: the driver's verdict as a LexLean model. `judgeCall` says agree, differ, no claim,
  trapped or harness. Eleven theorems, each decided by Lean's kernel over every value the driver
  passes: a different returned value, written byte or global is always a difference; a model that
  answers nothing never agrees; a crashed original is never a difference; a returned address in the
  model's own data claims nothing. A call of a model that names globals and calls others claims nothing
  unless the recorder watched those globals (`watched` in the line); when it did, any difference is seen.

A callee's recorded answer is given to the model only when its arguments match. Where the only bytes of an
argument that differ are of an address the model made up (a local's), the driver gives no answer, so the
call claims nothing: no new verdict, the existing rule that a model which answers nothing never agrees.
Run 49769763799 judged 369 such calls in 15 kernel functions as differing.

What is trusted, not proved: `Driver.lean` reading lines and laying memory, the Python around it,
and Lean's compiler. Each is debt under the generated-only rule.

`.github/workflows/modelled-acceptance.yml` runs it on UORC's eight test files.
`run.py` and `eight.py` also name hologram-compute's kernel workflows and `census` folder, which
are not here; they are kept for reference and are not run by this repository.
