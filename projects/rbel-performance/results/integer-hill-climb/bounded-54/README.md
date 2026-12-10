# Bounded unary validation

`rbel/whole-count` formerly traversed the unary numerator separately to detect cycles, check proper-list shape and check that every cell contains `t`. Reuse the existing compiled `rbel/printable-count` for bounded short values. A private captured 1,024-cell budget avoids rebuilding it per call; the original checks remain as fallback for larger and noncanonical values. Mutating the private validator or captured fuel invalidates the trusted fast-library route.

Comparison uses clean merged main `b7825d6`, macOS arm64, optimized Nix builds, unchanged `benchmark-0-micro.rbel.md` expectations, and alternating fresh processes. Five groups of three A/A pairs had maximum absolute group median variation 10.35%, so the candidate's predeclared screen threshold was 10.5% with four of five groups improving. All five groups improved; median group improvement was 47.52%. All ten fresh confirmation pairs improved, with a 48.32% median paired gain.

| Workload | Baseline median | Candidate median |
| --- | ---: | ---: |
| Integer round trip 999 | 3.638 ms | 1.881 ms |
| Integer round trip 1000 | 0.569 ms | 0.572 ms |
| Integer round trip, large negative | 0.780 ms | 0.788 ms |
| Checkpoint version comparison | 0.161 ms | 0.138 ms |
| Checkpoint range | 0.211 ms | 0.174 ms |

The 999 case remains above 1 ms. In the separate ten-pair 1,025-cell validation control, `int` moved from 1.037 to 1.114 ms and reference `number` from 1.033 to 1.109 ms: both had 7.75–7.76% median paired slowdowns, with at most one pair over 10%. The original unbounded fallback is retained. The preceding design that immediately fell back to public evaluation took 16–18 ms on the same control and was rejected.

The native suite passed 374 tests; the two focused tests passed on Wasm. The bounded-shape test also passed with native optimization disabled. A trusted baseline audit compared the existing bounded helper with the previous whole-count check on empty, proper, dotted, non-`t`, cyclic and 1,024/1,025-cell shapes. The candidate tests check 31/32/33 and 1,024/1,025 boundaries, invalid shapes, cycles, captured-fuel integrity, and invalidation when the helper or fuel is mutated.

Ten paired 0-micro checks and five paired nano, REPL, graph, text, source-matching and 616-byte/2 KiB file-read checks found no repeatable regression above 10%. Reader-only paste moved from 0.737 to 0.779 ms (6.9% median paired). Several broader workloads already missed their targets on the baseline. The full five-sample benchmark suite and full disabled-optimization parity remain unverified. Raw paired measurements and the long-number fixture are adjacent.
