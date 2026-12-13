# Reduce repeated application, stack and expression work in the RBel VM

[PR #218](https://github.com/getworkloop/coworker-protocol/pull/218) compares `d04264b5` and `6dfd2e5b` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

## Paired comparisons

Use 1 alternating pair per group for `codex-thread-start-decode`. The [A/A samples](noise.jsonl) set a 3.96% threshold. The [screen](screen.jsonl) gained 29.02% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 29.75% with 10/10 wins and a median saving of 72.9629 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](benchmark-json-decode-micro.jsonl) | 0.316 | 0.287 | 8.43% | 5/5 |
| [json-decode-empty-object-schema](benchmark-json-decode-micro.jsonl) | 0.876 | 0.797 | 13.54% | 5/5 |
| [json-decode-one-field](benchmark-json-decode-micro.jsonl) | 3.381 | 3.079 | 10.40% | 5/5 |
| [json-decode-one-field-object-schema](benchmark-json-decode-micro.jsonl) | 3.762 | 3.373 | 10.47% | 5/5 |
| [json-decode-one-field-property-schema](benchmark-json-decode-micro.jsonl) | 4.488 | 4.013 | 10.02% | 5/5 |
| [json-decode-string-1](benchmark-json-decode-micro.jsonl) | 0.898 | 0.845 | 7.46% | 5/5 |
| [json-decode-string-8](benchmark-json-decode-micro.jsonl) | 0.918 | 0.857 | 7.97% | 5/5 |
| [json-decode-true](benchmark-json-decode-micro.jsonl) | 0.808 | 0.671 | 16.96% | 5/5 |
| [json-decode-true-boolean-schema](benchmark-json-decode-micro.jsonl) | 1.129 | 0.947 | 16.51% | 5/5 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 8.185 | 7.719 | 7.45% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 5.855 | 5.216 | 13.76% | 5/5 |
| [control-check](string-costs.jsonl) | 0.008 | 0.007 | 17.70% | 4/5 |
| [control-prefix](string-costs.jsonl) | 0.087 | 0.088 | 0.81% | 3/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 242.032 | 174.119 | 28.96% | 5/5 |
| [codex-thread-start-decode](confirm.jsonl) | 244.315 | 171.258 | 29.75% | 10/10 |

## Verification

The candidate passed 87 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 88.92 s (-0.20%).
Initial slowdowns above 10% were bel-catch-throw (14.04%).
Ten fresh pairs per affected document covered 22 cases. All timing signals cleared the applicable material regression checks.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49045902483) passed on the same commit.

Verified Git tree `6917c9682923abd9f8bfa95670a0040c0290a5d4`. Full suite SHA-256 `214ce5a7a19d4176491e08ed7f53a4505ab6ae72ef7675cc78284176b605dddc`.

The reader paste took 0.4532 ms vs 0.4298 ms, and bootstrap closure calls took 153.0 ns vs 154.0 ns.

Paired time changes for the original suite flags were bel-catch-throw (-0.17%). Negative means faster.

The suite and at least eight of ten new pairs showed smaller slowdowns on vm-captured-fixed-one (+9.72%), vm-captured-rest-three (+2.33%), vm-uncaptured-fixed-two (+7.64%), vm-uncaptured-rest-two (+3.67%).

## Drift since #213

Frozen main `31fdaf439` used the same toolchain. Its original 130 comparisons and focused inputs remain in scope. No previously attained target was lost.

Against current main, 22 cases from one affected document received ten fresh pairs each.
No repeated slowdown exceeded 10%.

Against frozen #213, 22 cases from one affected document received ten fresh pairs each.
No repeated slowdown exceeded 10%.

## Additional checks

These additional examples agreed across the baseline, the candidate and Wasm.

| Expression | Result |
| --- | --- |
| `(list ((compose car cdr) '(a b c)) ((compose) 'keep) (onerr 'caught ((compose car cdr) 'broken)))` | `(b keep caught)` |
| `(let cell (list 'old) (let result ((compose idfn car) (do (xar cell 'new) cell)) (list result (id (car cell) result))))` | `(new t)` |
| `(let a 'outer (let b (list 'item) (list (dyn idfn (fn args a) ((compose idfn car) b)) (car b))))` | `(outer item)` |

The first dynamic example rebound `car` inside the scope of `compose`, which uses `reduce` and its own calls to `car`. The expected success was incorrect. All three executables returned the same `malformed` error. A direct call to the rebound function returned `outer`. Rebinding the outer identity function or using a separate callback produced `(outer item)` in all three builds.

The frozen repeat gave −12.44% for catch/throw, −0.30% for dynamic abort and +8.89% (+6.5 ns) for one fixed captured argument. That last case also cost 7 ns more (+9.72%) against current main. Keep watching it.

## Merged main

Rebuilt `ca404a11` and checked 305 [fresh samples](main/baseline.json) across 61 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.312 | 0.281 | 0.277–0.286 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 0.844 | 0.755 | 0.715–0.781 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 3.410 | 3.058 | 3.017–3.076 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 3.764 | 3.296 | 3.288–3.357 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 4.574 | 3.938 | 3.852–4.085 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 0.885 | 0.810 | 0.799–0.850 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 0.912 | 0.827 | 0.817–0.872 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 0.768 | 0.677 | 0.633–0.689 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 1.097 | 0.948 | 0.918–1.011 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 8.435 | 7.377 | 7.084–7.638 |
| [control-check](main/string-costs.txt) | 0.007 | 0.007 | 0.007–0.007 |
| [control-prefix](main/string-costs.txt) | 0.086 | 0.081 | 0.080–0.090 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 244.192 | 169.697 | 167.298–177.638 |
| [codex-thread-start-decode](main/thread-start.txt) | 242.042 | 170.744 | 170.582–171.305 |

[Three further comparisons](supplemental-parity.jsonl) used
the baseline native, candidate native and Wasm executables.
All three returned the same expected result for each expression.

The initial median of decode-empty-array shifted +10.41%
from the verified build. In [ten fresh pairs](main/recheck-scaling.jsonl)
of the same code rebuilt on main, the change in time was +0.95%,
with 6 slower pairs. The largest paired slowdown among
44 cases in this document was 7.66%. The initial shift did
not repeat.

One early supplemental check rebound `car` dynamically inside
`compose`. I expected `(outer item)`. The body of `reduce` also
uses `car` to inspect the list of functions. Both native
executables and Wasm returned the same malformed expression
error. Directly calling the rebound operator returned `outer`.
Rebinding only the identity function or a separate callback
gave the expected list on all three builds. The
[additional inputs and outcomes](dynamic-calls.jsonl)
include each exit status, output and error.

The initial readings of false, true, true with a schema
and Unicode with a schema also moved by more than 10% in
the faster direction. All 44 cases in the repeated scaling
comparison were within 7.67%.
