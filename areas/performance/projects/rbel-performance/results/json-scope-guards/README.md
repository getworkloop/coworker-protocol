# Compile scope handoffs and reuse guarded loop predicates

[PR #214](https://github.com/getworkloop/coworker-protocol/pull/214) compares `31fdaf43` and `6680cb8d` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

## Paired comparisons

Use 1 alternating pair per group for `json-decode-one-field`. The [A/A samples](noise.jsonl) set a 5.08% threshold. The [screen](screen.jsonl) gained 33.67% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 34.42% with 10/10 wins and a median saving of 1.8777 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](confirm.jsonl) | 0.441 | 0.314 | 29.05% | 10/10 |
| [json-decode-empty-object-schema](confirm.jsonl) | 1.276 | 0.891 | 30.70% | 10/10 |
| [json-decode-one-field](confirm.jsonl) | 5.449 | 3.576 | 34.42% | 10/10 |
| [json-decode-one-field-object-schema](confirm.jsonl) | 5.918 | 3.921 | 34.20% | 10/10 |
| [json-decode-one-field-property-schema](confirm.jsonl) | 6.874 | 4.723 | 31.47% | 10/10 |
| [json-decode-string-1](confirm.jsonl) | 1.486 | 0.984 | 33.56% | 10/10 |
| [json-decode-string-8](confirm.jsonl) | 1.826 | 1.321 | 27.81% | 10/10 |
| [json-decode-true](confirm.jsonl) | 1.130 | 0.777 | 29.86% | 10/10 |
| [json-decode-true-boolean-schema](confirm.jsonl) | 1.504 | 1.121 | 25.82% | 10/10 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 15.854 | 10.505 | 32.89% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 7.432 | 6.517 | 10.50% | 5/5 |
| [control-check](string-costs.jsonl) | 0.074 | 0.079 | -6.45% | 1/5 |
| [control-prefix](string-costs.jsonl) | 0.085 | 0.086 | -2.13% | 2/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 622.942 | 372.941 | 40.82% | 5/5 |
| [codex-thread-start-decode](thread-start.jsonl) | 622.296 | 373.365 | 39.86% | 5/5 |

## Verification

The candidate passed 82 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 91.02 s (-5.76%).
Initial slowdowns above 10% were bel-append-eight (11.13%), public-get-first-id (21.24%).
Ten fresh pairs per affected document covered 87 cases. All timing signals cleared the applicable material regression checks.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49034277745) passed on the same commit.

Verified Git tree `78b1b7171e4d1176ecc634ee41260815a729f338`. Full suite SHA-256 `61f12adc71d86bfd68c9405198196ad4b30e33a358ad8de132910e47e6575d0d`.

The reader paste took 0.4276 ms vs 0.4264 ms, and bootstrap closure calls took 155.0 ns vs 144.0 ns.

Paired time changes for the original suite flags were bel-append-eight (-8.62%), public-get-first-id (+13.36%). Negative means faster.

The suite and at least eight of ten new pairs showed smaller slowdowns on bel-list-traversal-32 (+4.12%), bel-list-traversal-8 (+4.98%), bel-read-bracket-shorthand (+6.53%), bel-reader-checked-example (+3.88%), bel-string-concatenation-5 (+4.88%), bootstrap-map-car-two (+5.96%), dungeon-prs-roller-request-id (+5.23%), private-and-transformer-two (+3.50%), bootstrap-closure-calls (+6.25%), exact-compact-decimal-predicate (+4.67%), exact-compact-integer-predicate (+4.29%), private-branch-operands-true (+3.55%), vm-captured-fixed-two (+5.53%), vm-captured-rest-three (+4.02%), vm-uncaptured-fixed-two (+5.36%), vm-uncaptured-rest-two (+5.29%).

JSON inputs with slower times in at least four fifths of pairs include control-check (6.45% across 4/5 slower pairs).

## Additional checks

A separate test reads the visible continuation of a suspended initializer. The result still identifies the original future.

These additional examples agreed across the baseline, the candidate and Wasm.

| Expression | Result |
| --- | --- |
| `(let k (ccc (fn (k) k)) (cadr (car (car (caddr k)))))` | `fut` |
| `(let (x y) '(1 2) (withs (z x x y) (list x y z)))` | `(2 2 1)` |
| `(let a 'first (do (set a 'later) a))` | `later` |

## Earlier regression signals

The first candidate cce17368 stayed in draft after the runner flagged three cases. When measured in 20 groups of three pairs each, the prepared global lookup slowed from 42 to 47 ns, losing every group. The other two effects were smaller in the grouped comparison. I changed the overflow filter from 64 to 32 bits so the new private flag fits in the previous scope size. Full names still determine the binding. A new test checks the layout, cloned scope and names with colliding lengths. The 496ed88d revision still slowed the prepared read by 11.90% in automatic rechecks and 12.05% in 20 grouped comparisons. The new general call path eliminates the temporary caller scope for atomic bodies of plain parameterless closures. It keeps the captured scope and live global reads.

Separate checks on the same M4 Max used five groups of three A/A pairs per document, followed by ten groups of three pairs per path assignment. Below, a positive time change means slower. All revisions used the same baseline 31fdaf43.

| Workload | First candidate grouped | Revised grouped | Slower groups on revised | Revised median, ns |
| --- | ---: | ---: | ---: | ---: |
| bel-append-eight | -4.21% | +8.01% | 15/20 | 1,542.0 |
| bel-list-traversal-16 | +2.10% | +5.17% | 20/20 | 6,160.0 |
| public-get-first-id | +6.12% | +11.31% | 16/20 | 958.0 |
| scope-overflow-miss-prepared | +11.90% | -83.33% | 0/20 | 7.0 |

## Material regression review

The percentage-only runner blocked this exact commit on public-get-first-id. Its ten fresh pairs added 103.5 ns per operation (+13.36%). The separate material-v1 assessment checked the original files against their hashes and reviewed every sibling. The slowdown meets the investigation threshold and falls below the 500 ns threshold. The fixed and moving references both point to 31fdaf43. The original decision stands in its own report.

Sixteen additional scope, lookup and continuation tests passed. With grouped samples, lookup slowed 18.04% at the original paths and 7.13% after swapping. Control variation was 31.13%. The longer 8,000-call replay and the loaded caller below check the cost of repeated use.

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -8.73% | -74.5 | -0.5960 | 0/10 |
| bel-list-traversal-16 | 1,000 | +5.53% | +339.5 | +0.3395 | 8/10 |
| bootstrap-reduce-join-two | 8,000 | +0.71% | +1.5 | +0.0120 | 5/10 |
| loaded-sequential-writes | 128 | -14.21% | -27,896.0 | -3.5707 | 0/10 |
| public-get-first-id | 8,000 | -19.79% | -67.0 | -0.5360 | 0/10 |
| runtime-append-eight | 8,000 | +0.88% | +6.0 | +0.0480 | 6/10 |
| scope-overflow-miss-prepared | 8,000 | -83.32% | -35.0 | -0.2800 | 0/10 |

The 128 two-write calls include 256 lookups with reads and mutation. They improved in all ten pairs, as did the repeated first-row lookup. Traversal added 0.34 ms for 1,000 calls. The 5.53% change agrees with the separate grouped check. No measured caller lost a target or met both blocking thresholds. The stress counts cover repeated use. Actual production frequencies are unknown. Retain the traversal signal for cumulative review.

## Merged main

Rebuilt `a3f7b9a9` and checked 305 [fresh samples](main/baseline.json) across 61 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.443 | 0.313 | 0.307–0.344 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 1.267 | 0.877 | 0.856–0.911 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 5.390 | 3.481 | 3.436–3.618 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 5.873 | 3.879 | 3.762–4.029 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 6.729 | 4.729 | 4.624–4.786 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 1.462 | 0.978 | 0.945–1.018 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 1.823 | 1.327 | 1.270–1.346 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 1.133 | 0.802 | 0.776–0.851 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 1.459 | 1.116 | 1.084–1.149 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 15.518 | 10.626 | 10.378–11.948 |
| [control-check](main/string-costs.txt) | 0.070 | 0.072 | 0.070–0.077 |
| [control-prefix](main/string-costs.txt) | 0.086 | 0.092 | 0.087–0.103 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 624.160 | 371.558 | 370.394–380.025 |
| [codex-thread-start-decode](main/thread-start.txt) | 620.194 | 370.399 | 368.315–376.083 |

[Three further comparisons](supplemental-parity.jsonl) used
the baseline native, candidate native and Wasm executables.
All three returned the same expected result for each expression.

[Earlier scope regressions and grouped comparisons](scope-history/README.md)

The initial median of decode-empty-object-schema shifted +13.06%
from the verified build. In [ten fresh pairs](main/recheck-scaling.jsonl)
of the same code rebuilt on main, the change in time was -3.78%,
with 4 slower pairs. The largest paired slowdown among
44 cases in this document was 6.81%. The initial shift did
not repeat.

The [caller review](callers/README.md) includes the original blocked
report, the separate reassessment, exact checks and raw pairs.

## Profile of merged main

The [sample](main/sample.json) covers two seconds of the timed
window in a separate 15-call replay. The fixture, schema and
expectation are unchanged. No profile timings count toward
acceptance. The sample tree accounts for 1,421 observations.
The evaluator loop directly accounted for 316. The stack read
accounted for 94 and the compact scan for 80. Memory management
accounted for 306 by the sampler's heuristic. Inclusive counts
overlap. In particular, do not add the 614 observations in the
library path to the 605 in literal dispatch.
