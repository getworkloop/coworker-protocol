# Integer performance experiments: third batch

Baseline: `2a5354f`, which carries the first checkpoint's retained change
and the second checkpoint's findings. No performance change from the second
batch survived its guardrails.

## Experiment 11: try the narrow numeric budget before the wide one

Hypothesis: the unconditional 1,024-cell numeric printer allocation in
experiment 9 caused its small-number regressions. For a top-level numeric
literal, try the original 128-cell budget first, then the wider existing
budget only if that declines. Preserve the original fallback for all other
forms. Compare with the second checkpoint baseline: require at least 3%
improvement for 999, at least four improving pairs, and no repeatable >10%
regression on the direct small, negative, and fractional `prs` cases or the
0-micro tier. Validate printer behavior before updating the source digest.

The second checkpoint's independent review recommends a more conservative
alternative if the narrow-first path still hurts small numbers: leave the
legacy success path untouched and change only its wide-budget fallback.
It also recommends matched recursive and nonrecursive controls before
changing the public-region planner's `let` handling.

After eight printer tests passed on the untrusted build, the source digest was
updated. Five paired direct printer samples improved 42 by 13.3%, negative 7
by 19.5%, 3/2 by 18.6%, and 999 from 8.67 ms to 0.146 ms. The registered
999 round trip improved 33.7% (27.52 ms to 18.30 ms), all five pairs; no
0-micro guardrail repeated a >10% regression. Raw data:
`printer-screen-11.json`, `screen-11.json`. Run ten fresh confirmation pairs
and trusted correctness and Wasm checks before retaining.

Confirmation: 999 improved in all ten pairs, median 26.94 ms to 18.68 ms
(30.5% median paired gain). No 0-micro case repeated a >10% regression in
eight pairs. Direct small, negative and fraction printing improved in median;
large unary printing fell from 8.53 ms to 0.141 ms (`confirm-11.json`,
`printer-confirm-11.json`). Added checks for fresh output and compact-number
fallback, and a 1/200 fraction; both base and candidate produced the expected
results. All 365 trusted native tests passed (`tests-11-trusted.log`). Five
paired nano and REPL reader checks showed no repeatable >10% regression;
bootstrap closure calls were 188 ns versus 190 ns, and reader-only paste
medians were 0.495 ms versus 0.488 ms (`nano-11.json`, `reader-11.json`).
All 15 focused integer tests and the formatter-boundary test also passed on
Wasm (`wasm-tests-11.log`). Retain this candidate for the next checkpoint;
the full bucket sweep remains limited by the text-read case noted above.

## Experiment 12: isolate recursion under `let`

The independent review hypothesized that `let` loses the outer owner while
compiling a recursive public region. Measure matched public entry points in
`cycle-controls.rbel.md`: direct tail recursion, the same step under `let`,
a nonrecursive `let` control, and the production cycle check. Then inspect
which cases the region compiler admits. This diagnostic makes no semantic
change and must not be treated as proof from timing alone.

Ten same-build control samples measured direct recursion at 13.46 µs median,
the simple `let` version at 22.12 µs, the nonrecursive `let` control at
4.06 µs, and the production cycle check at 2.12 ms. All used the same
public benchmark entry and prepared input (`cycle-aa-12.json`). A direct
region-admission probe is running to distinguish the planner paths.

The direct admission probe confirmed the distinction: direct recursion and
nonrecursive `let` were admitted, but recursive `let` and the production
cycle check were declined (`build-test-12.log`). This supports, but does not
by itself prove, the owner/tail hypothesis.

## Experiment 13: preserve the recursive owner through simple `let`

Hypothesis: the general public-region planner can reuse the existing guarded
simple-`let` lowering, which retains the enclosing owner and tail position,
before falling back to its current nested-function lowering. This should admit
the production cycle check without a function-specific host shortcut. Compare
against the retained experiment 11 build. Require an improvement of at least
3% for the large negative round trip and no repeatable >10% guardrail
regressions. Verify initializer evaluation, nested/shadowed bindings, global
rebinding, syntax mutation, cycles and dotted lists; review printer semantics
before updating the audited source digest.

Before the digest update, the focused tail-recursion, scope, initializer, and
rebinding test and eight printer tests passed (`build-test-13.log`,
`build-test-13b.log`). After updating the digest, five paired samples reduced
the production public cycle check from 2.23 ms to 0.051 ms (97.8%) and the
large-negative round trip from 2.85 ms to 0.586 ms (79.4%), all five pairs.
`1000` improved from 0.664 ms to 0.422 ms; 999 was effectively unchanged.
No 0-micro workload repeated a >10% regression in the screen
(`cycle-screen-13.json`, `screen-13.json`). Confirm with ten fresh pairs and
run the full correctness and broader guardrails before retention.

Confirmation: the large-negative case improved in all ten pairs, median
3.05 ms to 0.605 ms (80.6% median paired gain); 1000 fell from 0.712 ms to
0.444 ms. The 999 case was unchanged. No 0-micro workload repeated a >10%
regression in at least eight pairs (`confirm-13.json`).
All 367 trusted native tests passed, including the new finite, dotted, and
cyclic spine and recursion/rebinding tests (`tests-13-final.log`). The run
took 70.26 s; the earlier experiment 11 suite took 58.65 s in a separate
single run, so treat suite duration as a guardrail to investigate rather than
a paired comparison.

Five paired nano and reader sweeps showed no repeatable >10% regression:
bootstrap closure medians were 283 ns and 262 ns, and reader-only paste
medians were 0.664 ms and 0.673 ms (`nano-13.json`, `reader-13.json`). The
long-output test separately exceeded 30 seconds on both experiment 11 and
experiment 13, so these cutoffs do not establish a relative result. All 15
focused integer tests and both new recursion/cycle tests passed on Wasm
(`wasm-tests-13.log`). Retain the candidate for the next checkpoint.

## Experiment 14: remeasure 999 construction on the combined build

Measure the prepared parser components and public callback controls on the
experiment 13 build, with five same-build alternating pairs. This diagnostic
will distinguish the remaining `parsenum`, `parseint`, `buildnum`, and unary
multiplication costs before choosing the next general VM change. Do not treat
any private component as a substitute for the registered round trip.

Ten samples on the combined build measured `parsenum` 15.71 ms, `parsesr`
11.49 ms, `parseint` 6.59 ms, and a prepared 10-by-99 unary product 4.27 ms.
The optimized public cycle check fell to 0.044 ms for the large input
(`components-aa-14.json`). Construction remains the dominant 999 cost.

## Experiment 15: separate validation and numeric assembly

Measure `validi`, `validr`, `validd`, and `parsed` alongside the registered
round trip's existing components. Check the same-build variation before
choosing the next general VM change; do not bypass a live public binding or
change unary sharing. This is a diagnostic experiment.

Ten same-build samples measured `validi` at 0.033 ms, `validr` at 0.804 ms,
`validd` at 0.740 ms, `parsed` at 8.632 ms, `parseint` at 6.494 ms, and
`parsesr` at 11.528 ms (`components-aa-15.json`). The larger opportunity is
numeric assembly rather than the initial validation.

## Combined checkpoint and next direction

Ten fresh alternating pairs comparing the original integer PR head with the
combined checkpoint measured 999 at 141.89 ms → 17.64 ms, 1000 at 0.611 ms
→ 0.400 ms, and the large negative case at 2.564 ms → 0.548 ms; all ten
pairs improved for every case (`combined-15.json`).

The independent Astra review identified a general append limit to investigate:
the 10-by-99 unary product builds a mapped list of repeated ten-cell prefixes,
while the existing guarded append plan has bounds of 13 arguments and 512
steps. Measure prepared append and map separately, with controls on both sides
of those limits and evidence of which path ran, before changing the bounds.

The review also found that the new `let` lowering could admit a two-form
mutation body, beyond the intended single-body case. The new branch is now
limited to exactly one body form, with the prior fallback unchanged. A new
test confirms multi-form mutation remains outside the compiled region; the
printer test now compares public `prs` with the ordinary printer at 1,025
cells. Both focused checks and the eight printer tests passed before updating
the audited digest (`tests-review-15.log`). All 368 trusted native tests and
the targeted Wasm checks passed (`review-final.log`, `wasm-review-test.log`).
Ten paired 0-micro samples and five paired printer samples found no repeatable
>10% regression from the narrowed revision (`review-15-pairs.json`,
`review-15-printer.json`); the three integer medians were 17.52 ms, 0.384 ms,
and 0.531 ms respectively. The prior combined comparison remains the direct
baseline-to-candidate measurement, before this small review correction.
