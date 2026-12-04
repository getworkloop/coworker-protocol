# Computed macro operator operand-capture revision fix

This validates the standalone correctness fix from frozen archive `18d5eb1`. Its runtime source is the `b6e65aa` fix: relative to merged main `d1b9221`, the only runtime change is `coworkers/rbel-bootstrap/base.rs` (52 insertions, 5 deletions, including the regression). Main `d1b9221` and the baseline executable built from `9cc3884` have identical runtime sources. No normal-macro caching, source-audit certificate, or other rejected optimization is present. This is a correctness change; no performance improvement is claimed.

A computed operator can rewrite its call's argument spine after the evaluator captures operands. The first invocation must use its capture, and later invocations must read the changed source. The fix carries the capture's expansion revision through the operator continuation; if the revision changed, that activation invokes the static macro transformer without cache lookup or storage. The transformer-start revision contract remains unchanged. Original normal AND and static QUOTE fixtures now both report `(old new)`. Their explicit error primitive intentionally exits 1 and prints the result to stderr. The generic regression additionally checks a third quiet invocation and later static cache admission.

## Correctness checks

The clean archive produced native and Wasm runtime/test binaries in one build using the actual checkout's direnv environment. No builds or tests overlapped performance measurements.

- Native full suite: 177 passed, 0 failed, 792.84 seconds.
- Native focused checks: computed operator 1, static filter 2, changed-operand-shape image regression 1.
- Wasm: closure regions 29, computed operator 1, static filter 2, changed-shape image 1, language examples 1, call/syntax errors 1; all passed.

`native-full.txt`, `wasm-*.txt`, `test-stages.json`, and the original fixed fixture stderr preserve the results. Existing transformer-mutation assertions were retained. `validation-metadata.json` records frozen source and executable digests. Binaries and build logs are excluded.

## Document performance guardrails

Five alternating paired sweeps ran the unchanged official documents: 52 root, 3 graph, and 7 slow cases, all 62 checks passing on both executables in every sweep. All original raw outputs and median summary remain in `document-confirmation/`.

Two initial microcase median flags exceeded 10% with overlapping ranges: dynamic abort 0.208→0.250 microseconds (+20.19%, a 41.7-nanosecond clock tick), and integer sort 2.709→3.084 microseconds (+13.84%). These were recorded as inconclusive rather than discarded. The protocol permitted exactly one extra paired diagnostic: the full root document, setup, order, expressions, and expectations were preserved, changing only the scratch directive call counts to 100000 for abort and 10000 for sort. Both executables passed all 52 checks. Longer-batch per-call results were abort 0.092→0.089 microseconds (-3.26%) and sort 1.846→1.835 microseconds (-0.60%). Neither initial flag repeated. No additional pairs were selected and no threshold was relaxed. Official benchmark directives remain unchanged. The exact scratch document, runner, raw outputs, and rows are named `micro-longer-*`.

## Real workflow confirmation

One excluded prime plus five alternating measured pairs ran the unchanged prepared Dungeon workflow. Every pair completed with zero provider calls and byte-identical phase submissions/output. `real-confirmation/` contains every full transcript and JSON; `real-summary.json` contains all measured samples and ranges. The driver's `head` field describes the frozen workload archive, while binary source identities are recorded separately in validation metadata.

| Phase | Baseline median | Fixed median | Change |
|---|---:|---:|---:|
| Startup | 19 ms | 20 ms | +5.26% |
| Load prepared adventure | 26414 ms | 26403 ms | -0.04% |
| Examine bell | 256 ms | 254 ms | -0.78% |
| Leave crypt | 333 ms | 333 ms | 0.00% |

The fix meets the performance regression guardrails and preserves exact real-workflow behavior. The rejected macro-cache trials are preserved separately in `../private-macro-rejected/`. Absolute scratch paths in runners are original provenance and require explicit adaptation before reuse.
