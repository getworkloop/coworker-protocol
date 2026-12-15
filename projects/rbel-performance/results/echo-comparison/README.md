# Echo lookup with compiled comparisons

Each time is a median in milliseconds per operation. The interval shows the full candidate range. A win means the candidate took less time in that pair. The final column gives the median paired percentage change in time.

| Machine | Workload | Baseline | Candidate | Candidate range | Wins | Change |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [M4 Max MacBook](macbook.csv) | echo-find-last-256 | 277.694 | 0.250 | 0.246–0.260 | 5/5 | -99.91% |
| [M4 Max MacBook](macbook.csv) | echo-find-missing-256 | 266.342 | 0.067 | 0.066–0.069 | 5/5 | -99.98% |
| [M4 Max MacBook](macbook.csv) | echo-pack-turn-1 | 118.676 | 118.987 | 116.666–124.210 | 1/5 | +0.31% |
| [M4 Max MacBook](macbook.csv) | echo-pack-turn-20 | 189.053 | 189.281 | 184.827–203.122 | 1/5 | +0.73% |
| [M2 Max Studio R](randalls.csv) | echo-find-last-256 | 325.287 | 0.290 | 0.281–0.300 | 10/10 | -99.91% |
| [M2 Max Studio R](randalls.csv) | echo-find-missing-256 | 321.357 | 0.067 | 0.065–0.072 | 10/10 | -99.98% |
| [M2 Max Studio R](randalls.csv) | echo-pack-turn-1 | 134.962 | 136.202 | 135.123–137.480 | 1/10 | +1.17% |
| [M2 Max Studio R](randalls.csv) | echo-pack-turn-20 | 210.846 | 212.218 | 211.155–216.963 | 0/10 | +1.49% |
| [M2 Max Studio B](bolty.csv) | echo-find-last-256 | 337.536 | 0.305 | 0.301–0.308 | 5/5 | -99.91% |
| [M2 Max Studio B](bolty.csv) | echo-find-missing-256 | 334.083 | 0.073 | 0.068–0.074 | 5/5 | -99.98% |
| [M2 Max Studio B](bolty.csv) | echo-pack-turn-1 | 139.165 | 142.284 | 141.634–144.885 | 0/5 | +2.24% |
| [M2 Max Studio B](bolty.csv) | echo-pack-turn-20 | 218.672 | 221.736 | 219.731–224.929 | 0/5 | +2.12% |

## Reproduction

Use the [checked Echo documents](../../benchmarks/echo-probe/README.md)
at ea9395fa. Build both revisions on the M4 Max with Rust 1.100.0 in the
repository shell using coworkers/rbel-bootstrap/build.sh with --pgo.
Use the same two binaries and fixtures on each Mac. Verify their hashes
before timing. Keep one timing process on each machine. Alternate AB and
BA, starting with AB. For each arm run --benchmark on the search document
and then the complete turn packing document, each in a fresh process.
A is the frozen baseline and B is the candidate. The documents check
expected values before timing. Each search sample averages three calls
with inputs prepared outside the timer. Timings exclude process startup.

The earlier [root capture experiment](../echo-ea9395fa/README.md) is
absent here. The compiler passes a captured comparison to the existing
private list traversal. The VM compares ordinary data directly and
reuses the lengths of unary lists until a watched cell changes.
The character guard declines speculative compilation on large unary
graphs, leaving evaluation to public code. That keeps the ordinary
guard for text and avoids dropping unreferenced captures.

The 1 ms goal covers warmed last-row hits and misses in the standard
256-row search. It does not cover the first cold comparison, packing,
or an entire conversation. The separate 512-row scaling probe exceeds
the current cache's 480-cell bound and can fall back to slower comparison.

## Verification

- 800 Rust tests passed, including shared unary edits, closure rebinding,
  duplicate identity, fallback behavior, and observer checks.
- The development Wasm build ran both standard search examples through
  Wasmtime. A single sample took 0.483 ms for the last row and 0.101 ms
  for a miss. This is a portability check only.
- The optimized arm64 executables were verified by SHA-256 on both Studios.
    eec35cb8cf5e84191a2060f5595cb163794023bfe84b5aae841ce363f4df70a0  A/rbel
    5e3b5f15a1e4ac9abb1b79de1804c0e2b76c8b0d053854bfa8e042c310dd1586  B/rbel
- All 46 standalone language examples passed on the release build.
  Thirty CLI cases matched the frozen executable, including dynamic
  bindings, pair mutation, errors, early exits and continuations.
- [Studio B's separate five-run sweep](bolty-all.csv) completed all 60
  checked workloads. The scaling document measured 0.116 ms at 256 rows
  and 10.288 ms at 512. The 480-cell bound needs investigation before
  claiming linear scaling.

## Decision

Keep for review. The candidate won every paired search. Packing turn 20
slowed in 19 of 20 pairs. Its median paired increase ranged from 0.73%
to 2.12%. Investigate that cost and complete broader regression and
application checks before merging.
