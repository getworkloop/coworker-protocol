# Compile checked traversals and pure local loops

[PR #212](https://github.com/getworkloop/coworker-protocol/pull/212) compares `371ce045` and `3168d1da` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

See the [original regression signals](first-head/README.md) and [shared predicate and restoration cases](shared-edits/README.md) for prior revisions and separate discovery evidence.

Additional raw comparisons cover [micro](additional-micro.jsonl).

## Paired comparisons

Use 1 alternating pair per group for `ordinary-string-1`. The [A/A samples](noise.jsonl) set a 6.72% threshold. The [screen](screen.jsonl) gained 51.89% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 52.78% with 10/10 wins and a median saving of 3.4095 ms.
Use 1 alternating pair per group for `ordinary-string-113`. The [A/A samples](noise.jsonl) set a 2.00% threshold. The [screen](screen.jsonl) gained 91.04% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 91.06% with 10/10 wins and a median saving of 90.6115 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](benchmark-json-decode-micro.jsonl) | 0.451 | 0.450 | -0.01% | 2/5 |
| [json-decode-empty-object-schema](benchmark-json-decode-micro.jsonl) | 1.302 | 1.288 | 1.06% | 3/5 |
| [json-decode-one-field](benchmark-json-decode-micro.jsonl) | 11.275 | 7.194 | 34.44% | 5/5 |
| [json-decode-one-field-object-schema](benchmark-json-decode-micro.jsonl) | 11.838 | 7.679 | 35.48% | 5/5 |
| [json-decode-one-field-property-schema](benchmark-json-decode-micro.jsonl) | 12.954 | 8.561 | 35.23% | 5/5 |
| [json-decode-string-1](benchmark-json-decode-micro.jsonl) | 6.598 | 3.067 | 53.66% | 5/5 |
| [json-decode-string-8](benchmark-json-decode-micro.jsonl) | 12.395 | 3.428 | 72.40% | 5/5 |
| [json-decode-true](benchmark-json-decode-micro.jsonl) | 1.663 | 1.356 | 18.41% | 5/5 |
| [json-decode-true-boolean-schema](benchmark-json-decode-micro.jsonl) | 2.055 | 1.740 | 14.87% | 5/5 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 76.095 | 23.665 | 69.18% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 7.987 | 7.521 | 2.79% | 4/5 |
| [control-check](string-costs.jsonl) | 0.287 | 0.073 | 74.59% | 5/5 |
| [control-prefix](string-costs.jsonl) | 3.605 | 1.510 | 58.15% | 5/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 2,366.227 | 896.598 | 62.09% | 5/5 |
| [codex-thread-start-decode](thread-start.jsonl) | 2,367.049 | 896.881 | 62.09% | 5/5 |
| [ordinary-string-1](confirm.jsonl) | 6.516 | 3.054 | 52.78% | 10/10 |
| [ordinary-string-113](confirm.jsonl) | 99.536 | 8.886 | 91.06% | 10/10 |

## Verification

The candidate passed 82 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 92.37 s (+1.62%).
Initial slowdowns above 10% were bel-continuation-dynamic-abort (28.42%).
Ten fresh pairs per affected document covered 66 cases with no repeated slowdown above 10%.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49023036795) passed on the same commit.

Verified Git tree `f40ef6862c619b3209c7711d89d6bc0f1a8f597c`. Full suite SHA-256 `d9a9c39429806b2819c28f562584376455343d9002e0fc8421c3e145ff2bdd0d`.

The reader paste took 0.4309 ms vs 0.4335 ms, and bootstrap closure calls took 147.0 ns vs 152.0 ns.

Paired time changes for the original suite flags were bel-continuation-dynamic-abort (+0.30%). Negative means faster.

decode-empty-array-schema was 14.09% slower in the initial comparison. The repeat found a +5.49% change in time and 6 slower pairs out of ten.

JSON inputs with slower times in at least four fifths of pairs include decode-empty-array-schema (14.09% across 4/5 slower pairs).

## Earlier timing signals

Each repeat used ten alternating pairs on the original document. A separate supplemental comparison for append disagreed with the suite. A negative time change means faster.

| Workload | Suite time change | Paired time change | Slower pairs | Source |
|---|---:|---:|---:|---|
| bel-append-eight | -5.38% | +12.64% | 8/10 | supplemental |
| bel-catch-throw | +0.34% | 0.00% | 4/10 | automatic |
| public-get-last-default | -4.53% | -1.07% | 5/10 | supplemental |
| public-get-last-id | -4.92% | +4.99% | 5/10 | supplemental |

The supplemental append result prompted a separate check with the same verified executables and original document. Five A/A groups of three pairs each showed 6.23% median absolute variation. Ten fresh groups of three pairs at each path assignment showed 9.58% and 4.63% slower times. Across all 60 pairs, append took 6.43% longer, a paired cost of about 84 ns. It lost 13 of 20 groups, with four wins and three ties. Neither position repeated a slowdown over 10% anywhere on this document. Retain the smaller cost for follow-up.

Separately, the M2 Max discovery code matching ab53d8b3 gained 54.51% on the short string and 90.72% on the long string, both in five wins. The complete schema-checked response gained 63.29% in three wins. Only the M4 Max run counts for acceptance.

## Merged main

Rebuilt `1c0f33b3` and checked 345 [fresh samples](main/baseline.json) across 69 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.453 | 0.441 | 0.439–0.448 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 1.303 | 1.265 | 1.206–1.297 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 11.219 | 7.156 | 7.113–7.235 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 11.754 | 7.788 | 7.547–8.066 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 12.605 | 8.620 | 8.480–9.076 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 6.408 | 3.007 | 2.964–3.282 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 12.537 | 3.370 | 3.300–3.556 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 1.688 | 1.342 | 1.309–1.389 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 2.048 | 1.717 | 1.639–1.726 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 75.497 | 23.561 | 22.026–24.351 |
| [control-check](main/string-costs.txt) | 0.277 | 0.074 | 0.069–0.078 |
| [control-prefix](main/string-costs.txt) | 3.565 | 1.572 | 1.433–1.649 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 2,362.279 | 887.959 | 878.768–891.160 |
| [codex-thread-start-decode](main/thread-start.txt) | 2,372.256 | 892.735 | 886.220–894.152 |
| [ordinary-string-1](main/primary.txt) | — | 3.154 | 2.968–3.304 |
| [ordinary-string-113](main/primary.txt) | — | 8.854 | 8.645–8.892 |

The initial median of decode-empty-array-schema shifted -11.40%
from the verified build. In [ten fresh pairs](main/recheck-scaling.jsonl)
of the same code rebuilt on main, the change in time was +1.64%,
with 5 slower pairs. The largest paired slowdown among
44 cases in this document was 6.88%. The initial shift did
not repeat.
