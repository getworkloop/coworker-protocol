# Compile private calls through Bel

[PR #209](https://github.com/getworkloop/coworker-protocol/pull/209)
compiles the existing [private dispatcher](../../../../areas/rbel/bootstrap-library.bel)
with the general compiler. Its final two-argument `apply` can call
an ordinary primitive or closure with the original argument values.
The interpreter handles macro targets so an expansion can see the
local row. The shortcut requires the embedded image and unchanged
compiler dependencies. Public JSON code and inputs did not change.

The [counter](../json-pipeline/dynamic/counts.json) found 32 calls per
ordinary character in the earlier evaluator and 43,773 per complete
response. All measured builds excluded instrumentation. The [log](../../experiment-log.md#december-12-verify-compiled-dynamic-calls-on-the-reference-machine)
records the trial design after discovery and before acceptance.

## Reference comparison

Use af8afc13 and 0cc0fd05 on one M4 Max on AC with the pinned default
profile-guided build. The [record](verification-summary.json) identifies
the exact revisions, compiler, binaries and suite. Measure each arm in
a fresh process in equal-length sibling paths and alternate order.
Keep the original input preparation, call count and checks in each
document. Each pair records seconds per operation.

On the [113-character input](../json-parallel/strings.rbel.md), the
median absolute difference across [five baseline pairs](noise.jsonl)
was 0.95%. Use the 2% minimum. The [screen](screen.jsonl) gained
16.69% in five wins. Swap the two locations for [ten fresh pairs](confirm.jsonl).
All ten improved. Median paired saving was 20.455 ms. Each row below
shows the two arm medians and the median of the within-pair gains.

| Input | Baseline ms | Candidate ms | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [113 ordinary characters](confirm.jsonl) | 120.734 | 99.854 | 16.85% | 10/10 |
| [One character](benchmark-json-decode-micro.jsonl) | 7.682 | 7.485 | 1.15% | 4/5 |
| [Empty object with schema](benchmark-json-decode-micro.jsonl) | 1.304 | 1.290 | 0.29% | 4/5 |
| [Control-character check](string-costs.jsonl) | 0.460 | 0.272 | 39.89% | 5/5 |
| [Notification](benchmark-json-decode.jsonl) | 91.160 | 82.140 | 11.17% | 5/5 |
| [Response with schema](thread-start.jsonl) | 2,697.223 | 2,442.748 | 9.32% | 5/5 |
| [Response without schema](thread-start-plain.jsonl) | 2,694.103 | 2,444.130 | 9.46% | 5/5 |

Across all 61 secondary workloads the largest median increase was
4.99% on an [empty string with schema](decode-scaling.jsonl).
Preparing the control prefix took 4.538 ms compared to 4.499 ms
before the change. The empty string still needs this work.

## Guardrails

The candidate passed 66 focused Rust checks, four with compilation
disabled, 29 checked examples, 35 native CLI comparisons, 11 terminal
submissions and 65 three-way comparisons including Wasm. The [three
GitHub jobs](https://github.com/getworkloop/coworker-protocol/actions/runs/49004864265)
passed on the same commit.

All five [correctness runs](suite.txt) passed. Their median rose 6.78%
from [88.65 s](../json-parallel/parameters/suite.txt) to 94.66 s
(89.36–99.79 s). No workload lost its target. Of the original 130,
107 met target, three used a buffer and 20 exceeded their limits.
Bootstrap closure calls took 148 ns and the reader-only paste took
0.427 ms. The largest increases below 10% were 9.37% on the integer
round trip and 8.33% on integer comparison.

The four larger increases each triggered ten fresh paired measurements
of their entire document. None of the 87 repeated cases slowed by over
10%. Positive values in the last column indicate faster execution.

| Workload | Initial slowdown | Paired gain on repeat |
| --- | ---: | ---: |
| [Sort by length](repeat-benchmark-0-micro.jsonl) | 11.09% | 8.29% |
| [Two-parameter call](repeat-benchmark-0-nano.jsonl) | 22.46% | 1.73% |
| [First identity lookup](repeat-benchmark-0-nano.jsonl) | 33.33% | 15.15% |
| [Last identity lookup](repeat-benchmark-0-micro.jsonl) | 10.08% | 0.00% |

## Merged main

The [verified candidate](verification-summary.json) at `0cc0fd05` and
[merged main](main/baseline.json) at `4d8f1f38` share Git tree
`6e5453b827759b04e875d82a76bd16f18174ce05`. The refresh reused the
candidate's full-suite report after checking its digest, rebuilt the
profile-guided executable from clean main and collected five new checked
samples for each of 69 cases. Raw timings below are in seconds per call.

| Document | Cases | Selected median on main |
| --- | ---: | --- |
| [Micro](main/benchmark-json-decode-micro.txt) | 9 | One character 7.275 ms |
| [Notification](main/benchmark-json-decode.txt) | 1 | 79.536 ms |
| [Response with schema](main/thread-start.txt) | 1 | 2,445.001 ms |
| [Response without schema](main/thread-start-plain.txt) | 1 | 2,444.969 ms |
| [Scaling](main/decode-scaling.txt) | 44 | False with schema 2.595 ms |
| [String costs](main/string-costs.txt) | 5 | Control prefix 4.486 ms |
| [String lengths](main/primary.txt) | 8 | 113 characters 99.647 ms |

The independent five-merge review flagged `decode-false-schema`. Its
median rose 13.74% between the [candidate](decode-scaling.jsonl) and
fresh main samples, from 2.282 to 2.595 ms. We repeated all 44 cases
with the verified candidate as A and merged main as B. We alternated
order for [five pairs](main/recheck-1.jsonl), swapped the equal-length
executable paths and ran [five more](main/recheck-2.jsonl). Each build
won five pairs on the flagged case. Main took 0.85% longer by median
paired change. No case differed by more than 10% across the ten pairs.

## Supplemental test

The native suite passed `literal_parameters_and_apply_rest_identity_stay_public`.
An extra run of that test on an M2 Max with compilation disabled was
**inconclusive**. The [last output](supplemental-test.txt) reported a
running test. The [observation record](supplemental-observation.txt)
documents the 25-minute limit and missing exit status. This extra test
was separate from the four required checks with compilation disabled.
