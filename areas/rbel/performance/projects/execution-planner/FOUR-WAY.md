# Does the native planner help?

Compare `combined` with the default `pgo` to isolate planning with LLVM PGO. Compare `planner` with `baseline` for the same decision without LLVM
PGO. Each pair shares one executable. Comparing across pairs also changes
the compiler profile.

From the repository root with the PGO development tools available, run

```sh
rustc --edition 2021 areas/rbel/performance/projects/execution-planner/measure.rs -o /tmp/rbel-measure
/tmp/rbel-measure 4 /tmp/rbel-four-way.json
```

[The RBel experiment](four-way.rbel.md) defines the modes, workloads,
success markers and expected counters. It schedules the [control](control.rbel.md)
alongside the application checks. The [Rust host](measure.rs) runs each
request in a fresh process and checks its output. It clears inherited
`RBEL_PLANNER_STATS` and enables it only for diagnostic requests.
Training and reference benchmarks also clear the variable.

The experiment warms both builds, checks each workload with diagnostics, then
rotates which mode runs first each round with diagnostics off. It reports
medians in milliseconds and saves individual samples in seconds. A rebuild
during measurement, failed expectation, missing report or broken control
fails the run. Use a quiet machine and repeat before drawing conclusions
from small differences.

- Corpus runs the eight checked examples. Assembly runs the Text Adventuring
  pack acceptance file through its final success marker. Both measure wall
  time including launcher, startup and checks.
- Graph, Echo list searches, Echo conjunctions and Echo turn packing use
  the native benchmark driver's checked examples and per-call clock.
  These are local fixtures. The separate Cargo host and live conversations
  are outside this comparison.
- The synthetic control searches 40 nonmatching rows followed by a hit.
  Four 32-cell misses reach the threshold. With planning enabled the
  remaining 37 probes skip 36 × 32 + 1 cells. The expectation check and
  100 timed calls in the diagnostic process should build 101 indexes.
  This control establishes that the native path runs. Keep it separate
  from application results.

## Reading a diagnostic

```sh
RBEL_PLANNER_STATS=1 RBEL_BUILD_MODE=combined coworkers/bin/rbel --benchmark \
  areas/performance/projects/rbel-performance/benchmarks/echo-probe/benchmark-echo-conjunction.rbel.md
```

One stderr line covers the whole process, including setup and checks.
Counters start at the guarded symbol conjunction entry point. Earlier
interpreter paths are invisible here. Zero attempts say nothing about
how many other lookups a program performs.

- `attempts` counts entries. `candidates` counts traversals with a captured
  membership operand after validation. `no_capture` counts those without one.
- `disabled` records candidates in modes with planning off. `short` counts
  successful enabled traversals that finished before another probe triggered
  a build. `declines` counts unsuccessful index builds. Each traversal
  tries at most once and can still finish with a bounded native scan.
  `fallback` counts rejected guards or unsupported data, including
  failures after a candidate was found. These counters can overlap.
- `builds` counts completed indexes. `indexed_probes` counts uses.
  `skipped_cells` replays each indexed probe against the validated list
  to count gross scan visits. It excludes construction costs and any
  subsequent fallback work. This extra traversal only runs in diagnostics.
- `selection_ns` times candidate selection in enabled modes. `build_ns`
  times index construction attempts. Both include clock overhead. They
  exclude shared guard checks and per-probe bookkeeping. Use paired
  timings with diagnostics off to judge the net effect.

## First comparison

[Four rounds on macOS arm64](four-way-samples.json) at `d88be0e0` with
Rust 1.100.0 yielded these medians. The last column counts candidates
and completed builds in one separate combined diagnostic run per workload.

| Workload | Baseline | PGO | Planner | Combined | Candidates / builds |
|---|---:|---:|---:|---:|---:|
| Control per call (µs) | 52.27 | 38.02 | 41.09 | 31.58 | 101 / 101 |
| Corpus wall (ms) | 643 | 511 | 675 | 516 | 0 / 0 |
| Assembly wall (s) | 8.55 | 6.48 | 9.29 | 6.61 | 12 / 0 |
| Graph record lookup (µs) | 172 | 124 | 171 | 118 | 0 / 0 |
| Echo last lookup, 32 rows (µs) | 141 | 109 | 138 | 106 | 0 / 0 |
| Echo conjunction hit and miss (µs) | 42 / 32 | 31 / 24 | 42 / 33 | 32 / 24 | 42 / 0 |
| Echo turn 20 packing (ms) | 2.87 | 2.39 | 2.77 | 2.32 | 0 / 0 |

The control saved 116,453 scan visits across 3,737 indexed probes.
Combined spent 5.6 µs selecting candidates and 36.5 µs building indexes
in that diagnostic process. Median time per call fell 17% relative to PGO.

Only the control built an index. Every captured search in assembly and
the Echo conjunction checks finished before promotion. Assembly samples
overlap across PGO and combined. These measurements establish no application
speedup from indexing.

Next, count repeated scans and cells visited before the symbol conjunction
guard, starting with assembly and record searches. Rank them by total work
and check which share stable inputs before adding a rule or tuning the
threshold. The existing counters cannot see that work.
