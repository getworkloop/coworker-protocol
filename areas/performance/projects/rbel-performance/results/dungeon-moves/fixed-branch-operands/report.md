# Trial V. Decode the fixed branch directly into its existing control form

The release baseline is merged #94 `e263c97c8d7287233554e11ebeb7f940dd0c40bf`. The candidate extracts three original operand values after checking the exact proper spine, then enters the existing branch controller. Malformed lists and different arities take the ordinary evaluator path. Source mutation from the condition can affect a subsequent evaluation while the current branch keeps its original arms. The generic operand vector, argument compiler, and authored language files are unchanged. [Executable hashes](binaries.sha256)

The prepared nested branch exercises ordinary evaluation. A separate control exercises the precompiled branch. Across five pairs it measured 284 → 264 ns with a truthy test and 281 → 254 ns with a nil test. The ordinary caller measured 168 → 165 ns and the compiled branch control 82 → 80 ns. Subtracting the change in the ordinary caller gave median paired savings of 20 ns (17.1%) for the truthy case and 23 ns (20.0%) for the nil case. The initial matched census found 71,393 and 85,890 qualifying branch entries. The projected medians were 2.472 ms and 2.926 ms after accounting for the ordinary caller's measured change. These are component projections. [Prepared fixture](baseline/prepared.rbel.md) · [Prepared samples](paired/summary.json) · [Projection with all five pairs](projection.json)

The four native verification tests passed with AOT enabled and four passed with it disabled. The tests cover the branch test rewriting its own operand spine, returning the original selected arm by identity and seeing the new source on a second call. They also cover malformed-spine errors, the ordinary lexical path for shorter and longer proper arities, and adjacent evaluator behavior. [Branch behavior tests](../../../../../../../coworkers/rbel-bootstrap/base.rs) · [AOT on](focused-enabled.log) · [AOT off](focused-disabled.log)

## Original moves

An excluded prime per executable preceded each set of five alternating warm pairs. Both cohorts matched all four original fixture phases, including identical submitted source and rendering. The second cohort reversed which executable ran first. Across ten pairs bell was faster nine times and tied once. Exit was faster eight times. Adventure load was faster in all ten pairs, with a 486 ms median paired saving. Both latest move medians remain above 20 ms.

| Phase | First cohort | Opposite-order cohort | Median saving across ten pairs |
| --- | ---: | ---: | ---: |
| Adventure load | 10.011 → 9.608 s | 9.952 → 9.436 s | 486 ms |
| Examine bell | 112 → 110 ms | 112 → 103 ms | 6.5 ms |
| Leave crypt | 125 → 121 ms | 128 → 116 ms | 7 ms |

The latency number for each move runs from real terminal submission through the next prompt. [First cohort](moves/paired-savings.json) · [Opposite order](moves-repeat/paired-savings.json) · [All ten pairs](combined-paired-savings.json) · [Pinned runtime and test commits](refs.txt)

## Branch admissions

A separate count-only replay matched all four reference phases. The branch path bypassed 71,393 generic operand-vector decodes on bell, 85,890 on exit and 7,399,709 during adventure load. Counts by fresh and restored origin matched the corresponding exact baseline shape counts. For each origin and phase, adding the direct branch count to the remaining generic decodes reproduced the baseline total. Adding three operand cells per direct branch also reproduced each original operand-cell count. These measurements count removed decoder work. Both paths still use the existing branch controller. [Direct and remaining generic decodes](admission-summary.json) · [Raw count-only transcript](admission-replay.json) · [Raw counts](admissions.tsv)

## Release guardrails

All 264 native tests passed. Six focused WASI tests passed with AOT enabled and six with it disabled. The wider suite matched 840 expectations, and both sides met 75 of 84 benchmark targets. The sole timing flag was public eight-item append (+15.13%, overlapping ranges), selected for a counterbalanced repeat alongside the earlier short and long 512-cell append controls. Cached launcher medians were 0.910 and 0.909 s, and all ten warm captures returned identical prompt bytes. [Native suite](native-full.log) · [WASI on](wasi-enabled.log) · [WASI off](wasi-disabled.log) · [Raw wider runs](wider-raw/) · [Launcher timings](launcher/startup-summary.json) · [Prompt parity](launcher/prompt-parity.json)

The public eight-item append recheck measured 1.416 → 1.500 µs (+5.93%) at its original size and 1.100 → 1.198 µs (+8.91%) at 30,000 calls. The longer case was slower in four of five pairs. The 512-cell append retained its short and long controls, improving 46.139 → 43.181 µs (6.41%) and 41.065 → 38.508 µs (6.23%). The checked 256-example submission moved from 13.216 to 12.788 ms, and locked Dungeon read from 2.958 to 2.845 ms. Both remain above their 1 ms targets. [Matched append controls](recheck/0-micro/summary.json) · [Complete workload timings](wider-summary.json)

The release accepts the repeatable eight-item append cost alongside the Dungeon gains. The zero-nano suite includes the measured truthy branch with the same expression and iteration count.

To reproduce the release runs, build the specified revisions with the repository development shell and `sh coworkers/rbel-bootstrap/build.sh /absolute/path/to/executable`. Pass the archived fixture to each executable with `--benchmark`. From the repository root, run `projects/rbel-performance/results/dungeon-moves/ordinary-macro-and/replay-prebuilt-short-shutdown.py` with a fresh JSON output path and the executable path. Alternate the executable order in paired runs and exclude the prime for each executable. To reproduce the counts, decode the hex bytes in the observer archive, apply the patch to the measured production commit and set `RBEL_OPERAND_PROFILE` to a fresh output path for the same replay. [Exact observer patch and checksum](admission-observer.patch.json)
