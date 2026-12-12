# Verify the experiment runner

[PR #208](https://github.com/getworkloop/coworker-protocol/pull/208) changed
how the evaluator checks and binds parameters. Use this known result to check
the [new runner](../../pipeline/README.md). These measurements exercise the
tools. Count the optimization only once.

## First refresh with matching trees

Merged main `af8afc13` and the verified candidate `d09532da` both have
tree `834894bfc0f38efcbed385c1fbe093acb71a93f8`. Check the three CI results,
the two Git trees and the [five-run report](../json-parallel/parameters/suite.txt)
from the verified revision. Discard the interrupted attempt to duplicate it.
Use the matching report for all 130 workloads. The
[baseline](main/baseline.json) records its SHA-256 digest, the original
commit, the compiler and the new binary. This first refresh was performed
during runner development. Future refreshes check the completed run's
local and CI records automatically.

The fresh main profile-guided build and 305 checked measurements took 228 s
on an M4 Max on AC. Each row shows five new observations per workload.
The two documents with a case named `decode-one` retain separate results.

| Document | Cases | Selected median |
| --- | ---: | --- |
| [Micro](main/benchmark-json-decode-micro.txt) | 9 | Empty object with schema 1.298 ms |
| [Notification](main/benchmark-json-decode.txt) | 1 | 88.996 ms |
| [Schema response](main/thread-start.txt) | 1 | 2,690.031 ms |
| [Plain response](main/thread-start-plain.txt) | 1 | 2,709.984 ms |
| [Scaling](main/decode-scaling.txt) | 44 | See samples by ID |
| [Strings](main/string-costs.txt) | 5 | See samples by ID |

## Replay a verified optimization

Use the [saved executables](replay/inputs.json) for main `aac8d233`
and the PR #208 VM. The [native checks](replay/native.json) passed 63
focused tests, four with compilation disabled, 29 checked examples,
35 command-line comparisons, 11 terminal submissions and six reference
commands. Both executables printed the same terminal restoration warning
on exit. All [65 three-way comparisons](replay/wasm.json) matched the
recorded outputs on both native builds and the candidate Wasm build.

The quick probe ran [five A/A pairs](replay/probe-noise.jsonl) and
[five A/B pairs](replay/probe-trial.jsonl). One character improved 13.99%
with five wins. The empty object with schema improved 10.60% with four
wins, below its noise-adjusted 13.68% discovery floor. The probe stopped
short of recommending the change.

Separately, replay the original three-pair grouping on both primaries.
Use five [fresh A/A groups](replay/noise.jsonl), write the
[floors](replay/thresholds.json), run [five groups](replay/screen.jsonl)
and swap executable locations for [ten new groups](replay/confirm.jsonl).
Each process checked all nine examples. The table gives median paired
gains and absolute time saved in confirmation.

| Workload | Floor | Screen | Confirmation | Saved |
| --- | ---: | ---: | ---: | ---: |
| One character | 2.10% | 12.44%, 5/5 | 13.00%, 10/10 | 1.156 ms |
| Empty object with schema | 5.64% | 12.36%, 5/5 | 12.33%, 10/10 | 0.184 ms |

The replay agrees with the [original comparison](../json-parallel/README.md#control-executable-location).
The [guard trial](../../experiment-log.md#december-12-check-the-character-guard-before-allocating-a-list)
used a different machine and build mode. Its discovery samples stay separate.
