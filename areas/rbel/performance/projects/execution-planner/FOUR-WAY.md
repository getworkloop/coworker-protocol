# Does the native planner help?

Compare `combined` with `pgo` for the effect of planning in the default
build. Compare `planner` with `baseline` for the same decision without LLVM
PGO. Each pair shares one executable. Comparing across pairs also changes
the compiler profile.

From the repository root with the PGO development tools available, run

```sh
python3 areas/rbel/performance/projects/execution-planner/four_way.py \
  --rounds 4 --output /tmp/rbel-four-way.json
```

The runner warms both builds, checks each workload with diagnostics, then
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
  projects/rbel-performance/benchmarks/echo-probe/benchmark-echo-conjunction.rbel.md
```

One stderr line covers the whole process, including setup and checks.
Counters start at the guarded symbol conjunction entry point. Earlier
interpreter paths are invisible here. Zero attempts say nothing about
how many other lookups a program performs.

- `attempts` counts entries. `candidates` counts traversals with a captured
  membership operand after validation. `no_capture` counts those without one.
- `disabled` records candidates in modes with planning off. `short` counts
  successful enabled traversals that finished before another probe triggered
  a build. `fallback` counts rejected guards or unsupported data, including
  failures after a candidate was found. These counters can overlap.
- `builds` counts completed indexes. `indexed_probes` counts uses.
  `skipped_cells` replays each indexed probe against the validated list
  to count gross scan visits. It excludes construction costs and any
  subsequent fallback work. This extra traversal only runs in diagnostics.
- `selection_ns` times candidate selection in enabled modes. `build_ns`
  times index construction attempts. Both include clock overhead. They
  exclude shared guard checks and per-probe bookkeeping. Use paired
  timings with diagnostics off to judge the net effect.
