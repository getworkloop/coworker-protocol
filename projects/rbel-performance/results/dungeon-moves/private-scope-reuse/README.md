# Reuse unshared private scope storage

The bootstrap VM can put new bindings in its current scope allocation
when that allocation is uniquely owned. Saved scopes and captures keep
their existing bindings. The prepared captured one-argument benchmark
measured 120 → 103 ns (14.2%) on the first paired stack,
115 → 99 ns (13.9%) on merged #81, and
121 → 106 ns (12.4%) on merged #82.
[Prepared samples after #82](direct-let-main-prepared.json)

## Exact move timings

Each comparison used an excluded prime and five warm alternating pairs.
The real PTY submission and next prompt bracket the measurement. The
driver checked every submitted form and rendered output against the
archive. There were zero provider calls. Values are in milliseconds.

| Runtime | Move | Baseline median and range | Candidate median and range | Median paired saving |
| --- | --- | ---: | ---: | ---: |
| Retained stack with isolated timer | Bell | 181 (167–243) | 171 (168–185) | 5 |
| Retained stack with isolated timer | Exit | 197 (184–200) | 184 (181–194) | 5 |
| Merged #81 | Bell | 165 (162–168) | 166 (165–170) | -2 |
| Merged #81 | Exit | 181 (179–186) | 181 (179–188) | -1 |
| Merged #82 | Bell | 149 (148–152) | 150 (150–151) | -1 |
| Merged #82 | Exit | 164 (163–172) | 164 (162–165) | 1 |

The #82 comparison did not demonstrate an incremental move speedup. The
raw paired savings were `0, −2, −3, −1, +2 ms` for bell and
`+1, +8, −1, −2, +5 ms` for exit.

[Initial pairs](paired-stack-replays.json),
[isolated #81 pairs](isolated-main-replays.json),
[composition #82 pairs](direct-let-main-replays.json),
[isolated build input hashes](isolated-main-builds.json),
[composed build input hashes](direct-let-main-builds.json)

## Allocation and behavior checks

The separate replay on #82 measured 40,944
reused generic-call scopes during bell and
44,712 during exit. The diagnostic
compared allocation counts, generic admissions, and VM transitions at
the same exact input and output boundary.
[Counts on #82](direct-let-main-allocation-counts.json),
[prior counts](paired-stack-allocation-counts.json)

The composition passed the full optimized native tests and the focused
Wasm tests for both the direct-let and scope paths.
[Native tests](direct-let-main-native.txt),
[Wasm checks](direct-let-main-wasm.txt),
[workload sweep](direct-let-main-workloads.json).
The isolated #81 workload comparison and the rechecks are also archived.
[Isolated workloads](isolated-main-workloads.json),
[isolated guardrail rechecks](isolated-main-guard-repeat.json)

## Reproduction

Build optimized host executables at merged `6294e3a` and at this
commit with `direnv exec . ./coworkers/rbel-bootstrap/build.sh OUTPUT`.
Place the executables in the same scratch directory as the replay and
paired benchmark scripts. Run
`python3 SCRATCH/paired-replay-short-shutdown.py RUN CANDIDATE BASELINE`
from the repository root using executable basenames. Run
`python3 SCRATCH/paired-documents-follow-on.py CANDIDATE BASELINE`
for the paired document suite.
