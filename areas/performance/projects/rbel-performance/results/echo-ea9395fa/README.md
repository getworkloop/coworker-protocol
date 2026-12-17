# Echo search on three Macs · December 15

The same checked last-row search took **323.46 ms with 28 extra names**
and **12.01 ms with 29** on Studio R. Assigning one name 29 times
took 323.71 ms. The difference follows the distinct names in scope.
Changing the setup would hide the slow case. Keep the standard search
as the primary measurement.

## Baseline

Each cell gives median milliseconds per operation and the five-sample range.
The links include all 60 workloads. Compare revisions on the same machine.

| Workload | [M4 Max MacBook](macbook.csv) | [M2 Max Studio R](studio-r.csv) | [M2 Max Studio B](studio-b.csv) |
| --- | ---: | ---: | ---: |
| Last row of 256 | 288.69 (268.25–296.21) | 322.44 (321.62–324.06) | 337.67 (337.35–338.08) |
| Missing from 256 | 273.01 (264.85–276.47) | 319.28 (318.22–320.57) | 334.02 (333.95–334.55) |
| Last row in scaling fixture | 12.68 (12.61–14.72) | 12.62 (12.02–13.54) | 12.11 (11.70–12.83) |
| Pack turn 1 | 120.39 (115.72–124.35) | 133.63 (132.22–134.94) | 139.99 (139.60–142.11) |
| Pack turn 20 | 183.98 (182.65–201.28) | 208.81 (206.50–211.06) | 221.43 (217.26–223.06) |

All three ran [measure.py](../../benchmarks/echo-probe/measure.py) from
ea9395fa with the same arm64 native executable in place of the launcher.
The MacBook used the default profile-guided build with Rust 1.100.0.
All machines verified SHA-256 for each fixture and the executable
`eec35cb8cf5e84191a2060f5595cb163794023bfe84b5aae841ce363f4df70a0`.
These are isolated operations. Whole conversation latency remains unmeasured.

## Controls

For the [scope experiment](studio-r-globals.csv), insert one set form after
loading the setup in the [search document](../../benchmarks/echo-probe/benchmark-echo-search.rbel.md).
Assign nil to bench/var0 through bench/var27 (full28), through bench/var28
(full29), or to bench/var0 repeatedly (dup29). Both arms use the same
binary. Run each variant ten times in that fixed order. The missing-key
medians were 320.22, 9.81 and 320.07 ms respectively.

For the unchanged search, alternate identical executable copies in A/rbel
and B/rbel for five pairs, starting with A. The median absolute paired
difference in last-row time was 0.032% on [Studio R](studio-r-aa.csv)
and 0.071% on [Studio B](studio-b-aa.csv). These short controls estimate
noise for this workload only.

[Reversing the order](reversed.csv) gave 325.10 ms for 28 distinct names,
11.89 ms for 29 and 325.29 ms for repeated assignment. [Running 29 first](first.csv)
also reproduced the fast case.

## Root capture experiment

The [isolated diagnostic](diagnostic.patch) reads the live root body and
skips checking captures whose names do not occur in simple syntax. It leaves
the actual closure intact. Build on ea9395fa with the same PGO settings.
The trial executable has SHA-256
`d1a891c2bb94ea7ed173dea5afaf6dc08b9a416e7c3507dd427b9c6194bdae4e`.

Alternate AB and BA pairs starting with AB. In the search and packing
comparisons the candidate is B on Studio B and the MacBook, A on Studio R.
The two times below are separate medians. The reduction is the median of
the paired reductions.

| Machine | Search | Baseline ms | Trial ms | Reduction | Wins |
| --- | --- | ---: | ---: | ---: | ---: |
| [Studio B](studio-b-search.csv) | Last | 338.09 | 14.33 | 95.77% | 5/5 |
| Studio B | Missing | 334.58 | 9.62 | 97.13% | 5/5 |
| [Studio R](studio-r-search.csv) | Last | 326.31 | 14.88 | 95.46% | 10/10 |
| Studio R | Missing | 323.29 | 10.09 | 96.87% | 10/10 |

The [MacBook check](mac-check.csv) narrowed the 28/29 gap from 272.31
vs 11.83 ms to 13.66 vs 11.75 ms in one pair. The [full Echo trial](macbook-trial.csv)
completed all 60 checked workloads five times. Studio B passed all 46
standalone language examples, including seven character lookup examples.

**Keep this as a diagnostic.** Packing turn 20 took longer in 14 of 15
pairs. Median paired increases were 1.17% on [Studio B](studio-b-pack.csv),
2.81% on [Studio R](studio-r-pack.csv) and 2.97% on the
[MacBook](macbook-pack.csv). The standard search still exceeds 1 ms.
Before integrating, prove that a root shared with arguments or reached
indirectly cannot hide lookup aliases, test live mutations and cycles,
and avoid paying for a syntax walk when captures are small. Full native,
Wasm and application checks remain open.
