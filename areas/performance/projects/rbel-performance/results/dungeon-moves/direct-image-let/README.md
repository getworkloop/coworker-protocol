# Direct binding for a restored private `let`

The VM can enter the body of a one-symbol `let` after evaluating its initializer. The ordinary macro path constructs an intermediate function and immediately calls it. The fast path is available when the restored source and the live `let` and `fn` transformers meet the checks in `base.rs`. It retains the selected body and the caller’s scope across initializer effects.

## Full Dungeon moves

Both optimized executables used main revision `3fe8e0a`, the same embedded images and the same Rust toolchain. The candidate included direct binding. An excluded prime preceded five alternating warm pairs.

| Phase | Baseline median (range) | Candidate median (range) | Median paired saving |
| --- | ---: | ---: | ---: |
| Prebuilt REPL to first prompt | 20 ms (19–21) | 21 ms (20–22) | −1 ms |
| Load adventure | 15.059 s (14.730–15.614) | 13.747 s (13.214–13.970) | 1.813 s |
| Examine bell | 182 ms (169–183) | 150 ms (147–160) | 29 ms |
| Leave crypt | 194 ms (182–197) | 164 ms (163–174) | 26 ms |

Both moves improved in every measured pair. All twelve runs matched every phase, submitted form and rendered response from the frozen reference. Each REPL reached its final prompt and was terminated after the one-second EOF wait. Startup here begins at launch of the prebuilt executable. [Measurements and hashes](moves.json) · [Raw samples](pairs/)

## Prepared workload

The prepared `begins` call uses the binding marker and an explicit `id` comparator. On the runtime from PR #80, three warm pairs gave medians of 5.793 and 3.390 µs, a 41.3% median paired reduction. The candidate took three direct entries per prepared call. Operand preparation is outside the timed section. [Fixture](begins.rbel.md) · [Prepared samples](prepared.json)

For the full replay, build optimized executables at the base and candidate revisions with `direnv exec . ./coworkers/rbel-bootstrap/build.sh OUTPUT`. Copy them and the two [paired replay scripts](../ordinary-macro-and/) to a scratch directory. From the repository root run `python3 SCRATCH/paired-replay-short-shutdown.py pairs CANDIDATE BASELINE`, using the executable basenames. The document workload uses `BINARY --benchmark projects/rbel-performance/results/dungeon-moves/direct-image-let/begins.rbel.md` on each executable.

## Correctness

All 227 tests passed in the optimized native suite. The four focused tests also passed on native with AOT disabled and on Wasm in both modes. The focused cases cover a captured binding after return, an initializer that edits pending syntax, a changed or shadowed macro, and the depth limit. [Native suite](native-full.log) · [Disabled native path](native-disabled.log) · [Wasm enabled](wasm-enabled.log) · [Wasm disabled](wasm-disabled.log)

The repository can build with an empty generated native table. Both the candidate and its parent have unrelated tests that reference unavailable generated functions in that configuration. The production candidate compiled with the empty table. The four direct-binding cases also passed against it in an isolated harness that omitted the unrelated test module. The timed binaries predate a test-only change that accounts for this fallback. [Focused empty-table results](empty-focused.log)

## Wider workloads

Five alternating pairs passed all 750 expectations across 75 representative cases. No previously met target was missed and no median regressed by more than 10%. The REPL example paste slowed in all five pairs, from 663 to 701 µs (+5.6%), within its 1 ms target. Nested bootstrap arguments went from 109 to 117 µs (+7.5%, overlapping ranges). Native CLI cold startup went from 12.76 to 13.10 ms, and all seven fresh-process CLI cases remained within 20 ms. [Paired samples](workload-samples.json) · [Case-by-case comparison](workload-analysis.json)

The real launcher-to-prompt comparison ran from Nix invocation through the first REPL prompt. With both executables cached, the five-pair medians were 0.918 s on main and 0.920 s on the candidate. Both met the 1 s target. The excluded candidate prime built its executable. [Launcher samples](startup-samples.json) · [Startup summary](startup-summary.json)
