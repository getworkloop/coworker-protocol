# Proposed evaluator and execution-order checks

These two sections came from a local draft of the [runner guide](README.md) based on #220. They describe proposed behavior. The commands require separate, unmerged tooling. This reference contains the notes only.

## Check evaluator behavior across calls

Use the test-only probes (`coworkers/rbel-bootstrap/differential.rs`)
before timing a change to closure capture, shared syntax or ordered writes.
The quick run builds a test executable once. A replay can use that executable
again while the source is unchanged.

```sh
direnv exec . python3 -B "$runner" differential --out "$runs/quick-1"
direnv exec . python3 -B "$runner" differential --out "$runs/replay-1" \
  --tests "$runs/quick-1/tests" --full --case writes-two-2
```

Each history starts a fresh process for each requested engine. The probe
checks compiler attachment with and without `RBEL_AOT_DISABLE=1`. Both
engines must match the expected observations in `differential.py`, even if
they agree with each other.

| History | What it checks |
| --- | --- |
| `capture-*` | Replacing a captured pair with an equal pair changes its identity on the next call. |
| `literal-*` | After a body or operand edit, direct calls and the evaluator both see the change. |
| `writes-*` | Check the result, expansion revision and next primitive call after a loop or a caught error. The final number is the peer's starting cache revision. |

The first two groups cover local and peer edits, before and after warming
the closure. Quick mode pairs all 12 of those cases and checks the five
slower public Bel expressions against fixed expectations on the compiled
side. Add `--full` to run the interpreter on those five as well. Allow
several minutes. Repeat `--case` to select individual histories. The
default timeout is 180 seconds per engine per case, adjustable with
`--timeout`.

Look in `differential/summary.json` under the run directory for the test
binary hash, expected behavior, actual observations and failed cases.
Each case also has a JSON file and each engine has a log and error file.
Exit 0 means every selected check passed, 1 means a mismatch, and 2
means the run was incomplete or invalid.

On #220 the quick run flags four `literal-peer-*` edits and both
`writes-two-*` cases. For example, replaying `writes-two-2` gives
`(b a)` on both sides. The compiled side advances the revision twice
and the next call returns `nil`. The interpreter advances it four times
and the next call returns `(t)`. Keep these cases visible when reviewing
a change that affects either behavior.

For acceptance, add `--differential quick` or `--differential full` to
`verify`. This opt-in check always runs the entire selected mode with
the candidate's fresh test build, after any `--rust-filter` checks and
before native and Wasm builds. Certification checks the observations
and binary hash again. Standalone results are for discovery only.

## Check for execution-order effects

After collecting pairs, `probe` and `verify` write `order/order.md` and
`order/order.json` in the run directory. For an existing run, supply a
fresh directory outside it. This reads saved observations without running
the binaries or acquiring the measurement lock.

```sh
python3 -B projects/rbel-performance/experiment.py order \
  --source tmp/experiments/trial-1 --out tmp/experiments/order-1
```

A is the baseline. B is the candidate, or a second baseline copy for A/A.
AB runs B second. BA runs B first. Confirmation swaps the executable paths
and keeps these labels. Each order column reports the median of individual
paired gains, calculated as `100 × (1 − B/A)`. Positive values mean a faster
B. The overall result retains the original grouping and weights.

Read the initial sample beside the repeat with matching binary and document
hashes. Five pairs give just three AB and two BA readings. Ten fresh pairs
give five of each. With fewer than two in either order the report marks
the sample insufficient. Otherwise it flags which orders exceed 10% slowdown,
or a gap of at least 10 percentage points if neither exceeds that slowdown.
These are diagnostic thresholds. Small samples, drift and alternating
conditions can produce the same pattern as an execution-order effect.

The report checks the raw logs against the saved summaries and keeps
current and frozen references separate. Use the existing verification
decision for acceptance. An order flag cannot waive a repeat, approve a
slowdown or block a gain.
