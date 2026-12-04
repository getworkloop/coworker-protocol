# One-layer canonical withs expansion

Status: native and Wasm correctness checks passed. Paired document confirmation passed. Warm Dungeon confirmation passed. Candidate code and tests at 4e98a672 are byte-identical to the successful scratch sources on merged 2eaf829. This trial is independent of append PR #68 and checkpoint survey PR #69. The source-only design is preserved separately from this result.

Expand one binding using the existing canonical macro gate. Preserve the original remaining-binding object, live future lookup of withs/let/do and fresh generated body spines. The edited runtime is plain bootstrap Bel plus a withs dependency table entry. PG source is unchanged.

Five new focused tests and five existing canonical macro tests passed. Two initial Rust test helpers had module-visibility errors and were replaced with accessible test operations. The first cyclic fixture used public apply, which quotes macro arguments, and timed out on both baseline and candidate. The corrected test constructs the actual raw cyclic binding syntax; both reference and candidate escape in the first initializer. Initial failures are retained.

Five alternating pairs through direnv used the exact official setup and benchmark expressions. All outcomes matched. The predefined primary effectful withs improved 20.091275 → 5.227864 ms (73.98%). Pure withs improved 18.282465 → 3.345958 ms (81.70%). Nested let was +2.55%, writer +1.63%. Both withs cases remain above 1 ms.

One separately matched original Dungeon pair completed without providers and preserved exact source and rendered output. Startup was 18 → 22 ms, load 19.481 → 19.266 s, bell 254 → 246 ms, exit 281 → 272 ms. These are single observations. Retain the startup flag and check all phases in the full cohort.

The frozen candidate passed all 193 native tests in 790.34 seconds. The nine Wasm filters passed for withs (5), canonical macros (5), len (11), regions (29), computed operator (1), static expansion (2), changed-operand startup image (1), language examples (1), and errors (1). The tests and builds finished before paired performance timing.

All 64 official benchmark cases passed on both binaries in five alternating pairs through direnv (640 expectations). The parent verified the pinned case IDs and order in all ten runs. The exact effectful case repeated 20.391933 → 5.308239 ms (-73.97%) and the pure case 18.360673 → 3.315620 ms (-81.94%). No document median slowed by more than 10%. The first-run startup flag was assessed with five measured pairs.


## Five warm real Dungeon pairs

An excluded prime and all five measured pairs matched every phase submission and rendered output exactly. All runs completed and reported zero providers. The original workload and PTY timing boundary were preserved. The parent independently verified parity and recomputed all medians.

| Phase | Baseline median (range) | Candidate median (range) |
|---|---:|---:|
| Startup | 22 ms (22–24) | 22 ms (20–23) |
| Adventure load | 19,223 ms (19,172–19,814) | 19,187 ms (18,803–21,616) |
| Examine bell | 254 ms (253–268) | 241 ms (237–294) |
| Leave crypt | 280 ms (279–299) | 271 ms (265–319) |

The single-run startup increase did not repeat. The move medians are 13 ms and 9 ms lower, with overlapping ranges. All samples, including the slower candidate observation, remain in the results. Both moves still miss 20 ms. Retain the repeatable local withs gains for review.
