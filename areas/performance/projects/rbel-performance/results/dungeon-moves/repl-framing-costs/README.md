# Checked REPL component screen

Archive source: 0f24e231047cb908f18ca2f96b40b34f1b79955a. Binary reused without rebuild: /tmp/e9-error-regions/rbel-final (parent identified 0f24-compatible REPL runtime). Checkout advanced to 9cc3884 while preparing; REPL sources were unchanged. No repository sources were edited. Measurements ran serially after keep_admission released the slot, and the slot was explicitly released after sample 5.

Authoritative fixture: components.rbel.md. This uses the existing benchmark timing=closure implementation unchanged. Its first timing=repl-submit case loads the standard REPL runtime into the shared evaluator before component closures resolve. Baseline input exactly matches areas/rbel/benchmark.rbel.md: "'ready => ready"; batch has 256 lines, single has one. Source/entry component shape follows bel-reader-checked-example's asserted reader result. Full expected structures are written in the fixture, not reduced to success flags; the standard harness checks them before the measured calls. Every case passed in all five processes. Component batches use 100 calls; submission controls use 10 calls. No component exceeds 1ms, so no new suite benchmark is warranted from this screen.

## Results

Milliseconds per operation, median of five processes (range):

|Case|Median ms|Range ms|
|---|---:|---:|
|256-example checked submission|27.129046|26.672667–27.613950|
|Single checked submission|0.570200|0.557688–0.610958|
|Quoted evaluation/check|0.000428|0.000420–0.000600|
|Quoted constant-result helper|0.000426|0.000417–0.000431|
|Silent output begin/end|0.023083|0.022469–0.023318|
|Finish checked example|0.036708|0.036569–0.037742|
|Run checked example|0.103085|0.100886–0.105598|
|Rejoin empty|0.001218|0.001189–0.001255|
|Rejoin single example|0.011924|0.011448–0.012346|
|Rejoin one stdout interruption|0.082879|0.079340–0.086305|

All isolated components are below 1ms. No new benchmark tiers were added.

The 1ms target applies to the existing whole 256-example submission workload. Its 27.129ms aggregate misses that target; the independently timed per-example operation is 0.103085ms. Scaling that independent operation by 256 gives 26.389760ms, consistent with most batch time residing in example orchestration. This is an indicative comparison, not an additive phase attribution: independent calls include their own entry overhead and phases can interact.

An earlier read-only source hypothesis emphasized the old run-example compiler shortcut becoming unreachable under a new wrapper. The actual screen corrects that interpretation: quoted evaluation/check is already ~0.4us and matches the constant helper; the existing native constant guard already handles the quote. Restoring that compiler call-site shortcut alone does not address this 27ms workload. Silent framing, finish and surrounding fallback orchestration are the useful next subjects, particularly general VM macro expansion/caching rather than a quote-only special case.

## Checked returned structures

- evaluate/check and constant helper: (checked ready)
- silent normal output-begin followed by normal output-end: nil
- finish and full run-example: (("'ready => ready") (("✓")) t)
- empty rejoin: nil
- one example rejoin preserves its complete six-field section
- stdout interruption rejoins the two example source fragments with a newline, preserving fence, binding, and literal fields
- complete submissions use the standard harness validation: accepted=t and exactly 1/256 display lines, each the checkmark ✓

The isolated lifecycle invokes original begin/end functions; the full run-example invokes the original runner, evaluation, lifecycle, and finish path. No lifecycle implementation was copied. The interruption control uses ordinary rbel/repl-rejoin-output and retains its full expected return value in the fixture.

## Reproduction

Run only when the shared timing slot is available:

```sh
# From the repository root, with the serial measurement slot available:
sh projects/rbel-performance/results/dungeon-moves/repl-framing-costs/run.sh /absolute/path/to/rbel /tmp/repl-framing-rerun
# Summarize the committed five raw observations without running a benchmark:
python3 projects/rbel-performance/results/dungeon-moves/repl-framing-costs/summarize.py
```

The original measurement command used /tmp/e9-error-regions/rbel-final with
--benchmark /tmp/repl-components-0f24e23/existing-binary-components.rbel.md.
The committed components.rbel.md preserves those executable cases; only its
introductory explanation was updated to describe the actual loading control.
The binary is not packaged. To rebuild an equivalent baseline, extract git
archive 0f24e231047cb908f18ca2f96b40b34f1b79955a into a disposable directory,
and invoke its coworkers/rbel-bootstrap/build.sh under the trusted repository's
direnv development shell. This packaging step performed no builds or timings.

sample-1.txt through sample-5.txt preserve complete raw output. summary.tsv is
produced by summarize.py. run.sh takes an explicit binary and a separate output
directory so reproduction need not overwrite the saved evidence. No outputs
from real programs were suppressed or discarded by a replacement implementation.

## Source anchors

- areas/rbel/benchmark.rbel.md:198,206,213: reader shape, batch, single controls.
- coworkers/rbel-bootstrap/benchmark.rs:35–76: submission load/check/batch; :134–147: prepared closure/check/batch.
- areas/rbel/repl.rbel.md:197,260: normal output begin/end.
- areas/rbel/repl.rbel.md:664: finish with output; :723: original run-example lifecycle.
- areas/rbel/repl.rbel.md:475: output section rejoin.
- coworkers/rbel-bootstrap/compile_bel.py:96–99: output-related fallback boundaries.

Protected bel.rbel.md and rbel.rbel.md were untouched.
