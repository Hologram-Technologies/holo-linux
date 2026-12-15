# The kernel, natively, beside its LexLean models

`.github/workflows/kernel-native.yml` holds the Linux kernel's C units to LexLean models that a
lifter writes; no model is written by hand, and no emulator is used.

The kernel is torvalds/linux at c03c1a14507dfaf8b856c2608f9ac216021fc222, in configuration B:
the kernel's `tinyconfig` with `hologram-smallest.config` laid on it (1,219 C units).

For each unit the run:

1. lifts the unit with UORC (UOR-Foundation/UORC, pinned by commit) to LexLean models;
2. compiles the original into a native program under the unit's own flags and records its calls;
3. checks the models with LexLean (a release pinned by sha256);
4. builds them with Lean and the driver of `modelled-lift/`;
5. judges every recorded call by `modelled-lift/judge.lex`: agree, differ or no claim.

One defect is planted per unit: the model with bit 0 of its return flipped must be judged
differ. A run with a miss fails.

## What a result means

Agreement is on the calls the run sampled. It is a test, not a proof. A call where the original
stopped at a callee that cannot be stood in for, died with imports, or stopped before the globals its model
names were shown, is no claim. A function is called certified
only when all three hold: LexLean checked its model, every recorded call agrees, and a planted
defect in it was caught.

A callee in another file has no body in the run. A stand-in answers for it with a chosen value, and the
model is told the same answer, so such a call tests the caller given that answer and not the callee.
That is weaker evidence than a call whose callees ran. So the run counts three kinds of function
apart: compared on a call where every callee ran, compared only where a stand-in answered (the
manifest names these), and not compared at all, which has not been tested.

## What is here, and what is trusted

- `hologram-smallest.config`: Hologram's own text, the options laid on `tinyconfig`.
- `tree.sh`: keeps what the kernel's build made without the kernel's source, and joins the
  source again by commit.

Hand-written and trusted, not generated and not proved: the workflow, `tree.sh`, and
`modelled-lift/Driver.lean` with the Python around it. Each is debt under the generated-only rule.

## Licence of what the run publishes

Nothing of the kernel is committed to this repository. The run's artifacts,
`kernel-native-models-0` to `-11` (the units are dealt into twelve parts), hold models, recorded calls and verdicts derived from the kernel's
source. They are licensed as the kernel is, GPL-2.0-only, and the artifact's NOTICE names the
torvalds/linux commit.
