# Direct fresh private rest lists

The ordinary private constructor's source is `(append args nil)`. The existing binder allocates a fresh proper rest spine, then the canonical compiled append traverses that input and allocates the output again. The compiler accepts this body and emits the fresh result directly when the startup-image seal and existing compiler epochs are current and the live append would take its verified compiled entry. The private VM retains its ordinary path for other sources, bindings, plans, argument counts, and depths.

The new tests check fresh output spines, exact element identities and order, direct calls and apply, source edits, and changed append bindings and captures. They also check a restored image whose append has the same parameter shape and different behavior.

## Measurements on `bdd13943`

Five alternating prepared runs reduced two-argument construction from 480 to 131 ns and three arguments from 581 to 165 ns. Resolve the callable and operands before timing with `rbel --benchmark prepared-list.rbel.md`. [Prepared observations](prepared.json)

The excluded prime and five original warm Dungeon pairs matched every archived submission and rendered result, with zero providers. [Runtime inputs and executable hashes](builds.json) · [Raw exact replays](replays.json)

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 153 ms | 149 ms | 4 ms |
| Leave crypt | 169 ms | 161 ms | 6 ms |
| Initial prompt | 19 ms | 18 ms | 0 ms |
| Prepared adventure load | 13.466 s | 12.920 s | 0.593 s |

The exact separate observer counted 103,656 fewer allocated pairs and 37,644 fewer VM transitions on bell. Exit removed 109,205 pairs and 39,694 transitions. The observed constructor accounts for all of the pair savings. All observed compiler entries allocated just the returned fresh spine. [Allocation and dispatch counts](counts.json)

The replays were timed on exact clean runtime builds. Their record fields `head` and `dirty` describe the fixture checkout, while [builds.json](builds.json) identifies the executables.

All 238 native tests and four focused Wasm tests passed. The Wasm checks also passed with AOT disabled. The five paired workload sweeps passed 830 expectations and added no target miss. Three timing flags cleared on a paired repeat of the same document with 20,000 calls for each flagged case. [Correctness summary](correctness.txt) · [Workload results](workloads.json) · [Matched recheck](workload-recheck.json)
