# Decimal comparison scan experiment

Baseline: merged main `fd471457de22b5b610c910fe9d735dd41643cc77`. On this machine, five unprofiled samples had medians of 2.761 ms for public `<`, 2.415 ms for `bin<`, 8.18 µs for `real`, 15.20 µs for the native compare call, and 3.096 ms for the registered decimal-comparison benchmark. The diagnostic stages overlap and include their own evaluator overhead.

Hypothesis: compact-candidate scans frequently allocate and populate a hash set for small graphs. Keeping a short list of visited pair identities before spilling to the existing hash set may reduce dispatch cost without changing which values are scanned. Cycles, sharing, and the existing scan budgets must remain unchanged.

Primary benchmark: `exact-decimal-compare`. Screen in five alternating pairs against the same optimized baseline after estimating baseline/baseline drift. Require at least four improving pairs and a median improvement exceeding both 2% and the measured median absolute drift; if promising, confirm in ten new pairs, requiring eight improvements. Check ordinary arithmetic, formatting, reader, and bootstrap closure guardrails, and validate mutations and cyclic values on native and Wasm.

The short-list candidate did not pass screening: baseline A/A median absolute drift was 15.77%, and decimal comparison changed +0.02% with only two of five pairs improving. It was discarded. A second candidate tests pointer-key hashing for the scanner's visited set; it keeps the same set membership and traversal behavior. The same noise-adjusted screening rules apply.

The address-hash candidate also failed screening. Its first screen had 45.30% A/A median absolute drift and a -3.18% median paired change with three of five wins. One retry had 2.16% A/A drift and a -3.74% median change, again with three of five wins. Both scanner candidates were discarded.

The unprofiled baseline and paired measurements are in [baseline.json](baseline.json), [screen.json](screen.json), [screen2.json](screen2.json), and [screen2-retry.json](screen2-retry.json). A 7-second macOS sample of prepared public comparison is in [baseline-profile.sample.txt.gz](baseline-profile.sample.txt.gz). Of 5,284 observed samples under benchmark evaluation, 580 appeared under the compact-candidate scan reached from the library bridge; stacks can overlap and these counts are not an additive latency breakdown. The rest includes evaluator dispatch and other work. The existing `real` optimization is working: that diagnostic stage measured 8.18 µs. The next useful investigation is the public `bin<` registry and evaluator path, which measured 2.415 ms on this run; any acceleration must preserve mutable comparison handlers and other live Bel semantics.

The retry was made under shared machine load; these samples do not rule out smaller improvements. The public comparison still exceeds its current 1 ms threshold.

## Registry experiment

Hypothesis: the dominant remaining cost is interpreting the default comparison
registry for two compact decimals. Test a guarded bridge that uses the exact
comparator only when the original comparison registry's cells, predicates,
and functions are unchanged, the canonical library dependencies and dynamic
stack match, and both values are valid compact decimals. Any changed table,
malformed value, non-decimal, or error declines to ordinary Bel. Screen the
existing decimal comparison benchmark against `fd471457` in alternating pairs,
using the same noise-adjusted thresholds above. This function-specific bridge
requires a host-boundary review and must preserve rebinding and in-place
registry mutation before it can be kept.

The initial registry candidate screened at -99.2% median comparison time,
then a new test exposed a correctness bug: compiler reattachment could
re-snapshot an in-place-mutated registry as canonical. The corrected candidate
preserves the original registry snapshot across reattachment. The regression
was reproduced before the fix and passed afterward on both native and Wasm.
The earlier performance measurements in `screen3.json` and `confirm3.json`
are retained as prototype data, not measurements of the corrected candidate.

The final candidate also requires the `real` handler to be first in the
registry. On that revision, ten alternating pairs measured a baseline median
of **2.082 ms** and a candidate median of **16.14 µs**. The median paired
change was -99.23%, all ten pairs improved, and five baseline/baseline pairs
had 3.06% median absolute drift. [Raw samples](confirm5.json).

Ten paired [reader, formatter and closure guardrails](guardrails5.json) showed
no repeatable regression above 10%. Five alternating pairs for nano, graph
micro, 1 ms, graph, text and source-matching documents also showed no case
with a median regression above 10% in at least four pairs; those documents did
not have separate A/A cohorts. [Raw samples](buckets5.json). No conclusion
about smaller regressions should be drawn from those samples.

The final revision passed all 413 native tests and 38 Wasm numeric tests,
including in-place registry mutation, compiler reattachment, an earlier
handler, live rebinding, dynamic scope, and resource-limit cases. An earlier
revision, before the extra first-handler guard, passed five full native suite
runs (median 82.44 s) and the complete benchmark runner; its
[report](full-candidate4-report.txt) is retained separately and is not a full
suite timing for the final revision.

Optimized executable SHA-256: baseline
`d1e863e4b4945cb21d7e1f4a7e859912f3c43465c461ea641d3f11f70139fe52`;
final candidate
`23d7144e36ae2dd6238334b623ba295ebafc845b232bcc5f3a617ff2d107034a`.
