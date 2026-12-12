# Compile private countdowns and combine pending additions

[PR #213](https://github.com/getworkloop/coworker-protocol/pull/213) compares `1c0f33b3` and `8d4993c5` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

The [individual experiments](discovery/README.md) include the
[prepared numeric suffix](numeric-suffix.rbel.md). See the
[prepared-count check](count-check.md) for the supplemental
interpreter timeouts and the compiled comparison.

## Paired comparisons

Use 1 alternating pair per group for `json-decode-string-1`. The [A/A samples](noise.jsonl) set a 5.44% threshold. The [screen](screen.jsonl) gained 49.91% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 51.71% with 10/10 wins and a median saving of 1.5768 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](confirm.jsonl) | 0.445 | 0.442 | 1.35% | 8/10 |
| [json-decode-empty-object-schema](confirm.jsonl) | 1.290 | 1.264 | 1.13% | 6/10 |
| [json-decode-one-field](confirm.jsonl) | 7.251 | 5.467 | 24.28% | 9/10 |
| [json-decode-one-field-object-schema](confirm.jsonl) | 7.779 | 6.020 | 23.11% | 10/10 |
| [json-decode-one-field-property-schema](confirm.jsonl) | 8.641 | 6.972 | 19.59% | 10/10 |
| [json-decode-string-1](confirm.jsonl) | 3.041 | 1.470 | 51.71% | 10/10 |
| [json-decode-string-8](confirm.jsonl) | 3.380 | 1.814 | 46.15% | 10/10 |
| [json-decode-true](confirm.jsonl) | 1.358 | 1.118 | 18.22% | 10/10 |
| [json-decode-true-boolean-schema](confirm.jsonl) | 1.732 | 1.505 | 13.48% | 10/10 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 23.840 | 15.768 | 35.29% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 7.783 | 7.529 | 1.27% | 4/5 |
| [control-check](string-costs.jsonl) | 0.075 | 0.080 | -9.21% | 1/5 |
| [control-prefix](string-costs.jsonl) | 1.561 | 0.083 | 94.67% | 5/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 888.366 | 622.586 | 29.96% | 5/5 |
| [codex-thread-start-decode](thread-start.jsonl) | 887.636 | 618.098 | 30.44% | 5/5 |

## Verification

The candidate passed 82 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 96.58 s (+4.56%).
Initial slowdowns above 10% were append-prefix-512 (11.62%), bel-compare-integers (22.20%), bel-put-comparator-dynamic (14.63%), bel-string-concatenation-25 (22.87%), format-string-256 (19.85%), launch-destructure (16.67%).
Ten fresh pairs per affected document covered 72 cases with no repeated slowdown above 10%.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49025302603) passed on the same commit.

Verified Git tree `08f9a3fe711b4e0a3a38f6b5e1a5bdb6a878f93a`. Full suite SHA-256 `158acfcf0c7a21dce23487e8fcccc1c0ffba75745f5c0ccbb41db3e0e2015a17`.

The reader paste took 0.4264 ms vs 0.4309 ms, and bootstrap closure calls took 144.0 ns vs 147.0 ns.

Paired time changes for the original suite flags were append-prefix-512 (-0.05%), bel-compare-integers (-5.43%), bel-put-comparator-dynamic (+1.82%), bel-string-concatenation-25 (-0.34%), launch-destructure (+1.52%), format-string-256 (-1.82%). Negative means faster.

The suite and at least eight of ten new pairs showed smaller slowdowns on bootstrap-nested-arguments (+1.30%), exact-complex-multiply (+1.84%), increment-seven-dynamic (+2.12%), launch-cons-list (+2.12%).

JSON inputs with slower times in at least four fifths of pairs include control-check (9.21% across 4/5 slower pairs).

## Additional checks

Separate checks of the public first function with a count of 600 returned the two-element list and the same dotted-input error on both native builds. Direct evaluation with a prepared count also passed on both compiled revisions. With native compilation disabled, the two supplemental CLI checks timed out after 24 and 120 seconds. A reader-free test exceeded 150 seconds on the first prepared input on both the base and candidate. Those extra interpreter runs are inconclusive. The four required disabled-compiler checks passed.

These additional examples agreed across the baseline, the candidate and Wasm.

| Expression | Result |
| --- | --- |
| `(first 600 '(a b))` | `(a b)` |
| `(onerr 'caught (first 600 '(a . b)))` | `caught` |
| `(let tail '(c d) (id (nth 2 (join 'a tail)) (car tail)))` | `t` |
| `(+ 1 (+ 999 500))` | `1500` |

## Merged main

Rebuilt `31fdaf43` and checked 305 [fresh samples](main/baseline.json) across 61 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.441 | 0.443 | 0.431–0.472 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 1.265 | 1.267 | 1.218–1.313 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 7.156 | 5.390 | 5.365–5.481 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 7.788 | 5.873 | 5.772–5.975 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 8.620 | 6.729 | 6.618–6.908 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 3.007 | 1.462 | 1.414–1.563 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 3.370 | 1.823 | 1.763–1.914 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 1.342 | 1.133 | 1.110–1.201 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 1.717 | 1.459 | 1.426–1.532 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 23.561 | 15.518 | 14.813–16.432 |
| [control-check](main/string-costs.txt) | 0.074 | 0.070 | 0.067–0.075 |
| [control-prefix](main/string-costs.txt) | 1.572 | 0.086 | 0.081–0.105 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 887.959 | 624.160 | 622.764–627.294 |
| [codex-thread-start-decode](main/thread-start.txt) | 892.735 | 620.194 | 617.560–632.711 |

The initial median of control-check shifted -13.00%
from the verified build. In [ten fresh pairs](main/recheck-strings.jsonl)
of the same code rebuilt on main, the change in time was -5.68%,
with 1 slower pairs. The largest paired slowdown among
5 cases in this document was 0.28%. The initial shift did
not repeat.
