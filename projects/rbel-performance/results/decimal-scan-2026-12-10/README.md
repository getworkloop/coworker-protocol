# Decimal comparison scan experiment

Baseline: merged main `fd471457de22b5b610c910fe9d735dd41643cc77`. On this machine, five unprofiled samples had medians of 2.761 ms for public `<`, 2.415 ms for `bin<`, 8.18 µs for `real`, 15.20 µs for the native compare call, and 3.096 ms for the registered decimal-comparison benchmark. The diagnostic stages overlap and include their own evaluator overhead.

Hypothesis: compact-candidate scans frequently allocate and populate a hash set for small graphs. Keeping a short list of visited pair identities before spilling to the existing hash set may reduce dispatch cost without changing which values are scanned. Cycles, sharing, and the existing scan budgets must remain unchanged.

Primary benchmark: `exact-decimal-compare`. Screen in five alternating pairs against the same optimized baseline after estimating baseline/baseline drift. Require at least four improving pairs and a median improvement exceeding both 2% and the measured median absolute drift; if promising, confirm in ten new pairs, requiring eight improvements. Check ordinary arithmetic, formatting, reader, and bootstrap closure guardrails, and validate mutations and cyclic values on native and Wasm.

The short-list candidate did not pass screening: baseline A/A median absolute drift was 15.77%, and decimal comparison changed +0.02% with only two of five pairs improving. It was discarded. A second candidate tests pointer-key hashing for the scanner's visited set; it keeps the same set membership and traversal behavior. The same noise-adjusted screening rules apply.

The address-hash candidate also failed screening. Its first screen had 45.30% A/A median absolute drift and a -3.18% median paired change with three of five wins. One retry had 2.16% A/A drift and a -3.74% median change, again with three of five wins. Both candidates were discarded; no runtime change is proposed.

The unprofiled baseline and paired measurements are in [baseline.json](baseline.json), [screen.json](screen.json), [screen2.json](screen2.json), and [screen2-retry.json](screen2-retry.json). A 7-second macOS sample of prepared public comparison is in [baseline-profile.sample.txt.gz](baseline-profile.sample.txt.gz). Of 5,284 observed samples under benchmark evaluation, 580 appeared under the compact-candidate scan reached from the library bridge; stacks can overlap and these counts are not an additive latency breakdown. The rest includes evaluator dispatch and other work. The existing `real` optimization is working: that diagnostic stage measured 8.18 µs. The next useful investigation is the public `bin<` registry and evaluator path, which measured 2.415 ms on this run; any acceleration must preserve mutable comparison handlers and other live Bel semantics.

The retry was made under shared machine load; these samples do not rule out smaller improvements. The public comparison still exceeds its current 1 ms threshold.
