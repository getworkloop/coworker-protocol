# Call groups in checked JSON decode · December 13, 2026

**Decision — stop this line of work.** Neither discarded attempts nor immediately consumed pending frames plausibly reach the 10% screen alone. The measured intervals include required work, so treating each entire interval as recoverable already favors the hypothesis. No speedup was measured or proposed. Both timing hosts were released.

## M4 Max refresh

Fetched and checked main and runner `a93c68afc54ed10d060f0623a3da503f1a52e52d` (#228), tree `ddd1d4c386c867a7b14c2773b87c4bc670a36b41`. The diff from #226 touches performance tooling only. The experiment branch is `codex/rbel-fold-diagnostic`. The runner requires clean local `main` at `origin/main`, so it ran from a dedicated clean clone in `clean-main` within this worktree. The shared checkout stayed on its existing branch.

On AC, in the pinned development shell with Rust 1.100.0, the runner built tests and the optimized native executable and waited for preparation to finish before benchmarking. The preflight showed no competing measurement, build or profile. The machine was about 70% idle with an active OS media analysis process. The full refresh used a new output directory, no reused suite, the normal host lock and serial measurements.

```sh
cd clean-main
direnv exec . python3 -B projects/rbel-performance/experiment.py refresh --jobs 2 --out "$(dirname "$PWD")/m4-main"
```

The command documents the completed run. A new run needs a new output directory. See [baseline](m4-main/baseline.json), [raw suite](m4-main/suite.log), [refresh](m4-refresh.log), [preflight](m4-preflight.txt) and [postflight](m4-postflight.txt).

| Checked public operation | Five warm samples, median ms | Range ms | #226 median ms |
| --- | ---: | ---: | ---: |
| [Schema](m4-main/thread-start.txt) | 31.679500 | 31.328625–31.834458 | 31.199625 |
| [Plain](m4-main/thread-start-plain.txt) | 31.853416 | 31.308583–33.824166 | 32.045250 |
| [One field](m4-main/benchmark-json-decode-micro.txt) | 1.471854 | 1.440712–1.551312 | 1.454112 |

The public call includes the complete prepared 1,785-byte response with final LF and live response schema. Plain omits the schema. Startup, input preparation, transport, result printing and encoding are outside the timer. The next 10 ms milestone and eventual 1 ms budget remain open.

- Correctness passed once in **90.94 s** (+5.11% vs #226, −5.84% vs #213). The full suite covered 130 workloads with five samples each. The separate six focused documents had 305 checked readings across 61 IDs.
- **Two strict targets lost vs #226.** `examine_bell` went from 18 to 20 ms (19–20). `leave_crypt` went from 19 to 21 ms (21–22). The Dungeon budget requires a median below 20 ms even when the printed label says “meets target” at 20. Strict passes fell from 117 to 115. Neither loss is new vs frozen #213. Keep both losses open.
- The [#226 comparison](m4-compare-base226.json) lists 19 unpaired slowdowns above 10%, including both moves. The [#213 comparison](m4-compare-base213.json) lists one, `public-get-first-id`, 791 to 959 ns (+21.24%, +168 ns). Repeating matched comparisons would be needed for a material relative regression decision. The two target losses stand independently. The identical runtime sources do not establish the cause of drift. There is no acceptance decision here.
- Preserved [#213](base213/baseline.json) and [#226](base226/baseline.json) summaries, suite reports and relevant raw focus readings. The original host and toolchain identities and suite digests were checked. Keep #213 frozen. Preserve the #227 failure, prior guardrails, both reference comparisons, exact native and Wasm behavior, verification and CI for any future candidate.

## M2 Max Studio discovery

The Studio used the same commit, lockfile and Rust compiler, with its own host identity and two serial `--standard` builds. Clean and probe came from separate copies of the same tree. Only the probe carried the diagnostic patch (local only, `fold-228/diagnostic.patch`). See [build manifest](studio/build/manifest.json), [preflight](studio/studio-timing-preflight.txt), [timing log](studio/studio-timing-1.log), driver (local only, `fold-228/studio_run.py`) and [design](studio/timings-1/design.json). Both hosts checked power, load and isolation. The Studio preflight showed 86.73% idle on AC with no thermal warning. Input, executable and source checks repeated after measurement. No Studio timing enters the M4 comparison.

| Five fresh uninstrumented calls or batches | Median ms/op | Range ms/op |
| --- | ---: | ---: |
| [Schema](studio/timings-1/schema-clean.txt) | 42.810417 | 42.792125–43.277667 |
| [Plain](studio/timings-1/plain-clean.txt) | 42.971000 | 42.822916–43.135583 |
| [One field](studio/timings-1/micro-clean.txt) | 2.174200 | 2.143679–2.192721 |

The screen was **4.2810417 ms** per complete schema call. #228's pair driver verified same-length sibling executable paths and fresh copies, alternated AB and BA and exchanged locations for the final ten. A was always clean. B was clean for five A/A pairs, then the probe for five pairs and ten fresh swapped pairs. Each process ran the unchanged document, including its expectation first. The observer comparison measures net perturbation including code layout. No cohort counts toward acceptance.

| Workload | A/A median absolute difference | First five median B−A | Swapped ten median B−A | Swapped range of B−A |
| --- | ---: | ---: | ---: | ---: |
| Schema | 0.330% | −0.261 ms (−0.601%) | −0.317 ms (−0.729%) | −1.309 to +0.760 ms |
| Plain | 0.199% | −0.441 ms (−1.014%) | −0.266 ms (−0.616%) | −1.217 to +0.743 ms |
| One field | 0.241% | −0.017 ms (−0.798%) | −0.027 ms (−1.211%) | −0.110 to +0.070 ms |

Each delta and percentage is a median of within-pair differences. Probe medians were slightly faster even for the zero-event control. Layout, warmup and ordinary variability can hide observer costs. No overhead was subtracted. Fine distinctions around 0.3 ms deserve caution. [Schema pairs](studio/timings-1/schema/repeat.jsonl) and [trace](studio/timings-1/schema/repeat.err) have matching B elapsed times to the benchmark's printed precision.

## What the probe recorded

Every schema and plain call, across all 15 measured traces per case, had the same ordered outcomes. Each one-field batch of ten calls had zero group entries. Counting an entire `with_expansion_history` attempt keeps a failed segment after a successful writer separate from that writer. Segments commit only after the normal write and dispatch checks. No live values or references were retained. The timer used monotonic `Instant` readings. All 942 events per large call fit the preallocated buffer. Output was emitted after the benchmark timer stopped. The minimum nonzero clock difference was 41 ns. Medians of empty clock pairs varied from 0 to 42 ns. They do not measure the full cost of recording.

- 22 groups produced 110 attempts, 91 commits across 11 groups and 19 declines, of which 11 were initial and eight followed a commit. The committed write counter totaled 2,817. There were 88 committed writer calls and three committed sequence exits. Three further writer calls returned inside declined attempts. All 94 writer or sequence intervals were excluded from both hypotheses.
- On committed paths, 91 restores processed 708 bindings, including 192 fresh waits. A direct match requires an actual wait pushed in the previous committed segment, identical stack identity and LIFO depth on the first follow of the next segment, successful follow, register reload and a second commit. There were 80 direct matches. A further 23 waits were consumed deeper in that next segment. Frames popped on a failed attempt remain necessary to its predecessor's public checkpoint.
- A direct interval counts the producing wait's bind and push once inside restore, plus the consuming follow and first register read. It omits other bindings, selection, writer work and ordinary public fallback. The median of per-call mean costs was 4.13 µs, compared with 65.92 µs per declined attempt excluding writers. The binder, source marks, aliases, live definitions, expansion history and error behavior can all be observable. Attribution cannot prove safe elimination.

| Per-call interval | Schema first five median ms | Schema swapped ten median ms (range) | % of fresh clean schema | Plain swapped median ms |
| --- | ---: | ---: | ---: | ---: |
| All 19 declines excluding writers | 1.262 | 1.252 (1.227–1.292) | 2.93% | 1.273 |
| 80 direct matches | 0.330 | 0.330 (0.321–0.337) | 0.77% | 0.332 |
| Including 23 inner matches | 0.435 | 0.436 (0.425–0.441) | 1.02% | 0.438 |
| All committed restores, follows and reads | 1.564 | 1.564 (1.520–1.586) | 3.65% | 1.569 |
| Entire group time except writers and committed selection | 3.224 | 3.252 (3.168–3.285) | 7.60% | 3.277 |

The last four rows are nested. Never add them. Among declines, ten ended in failed selection (0.427 ms), six stopped after returning a value (0.677 ms) and three retained the skipped-dispatch flag after a writer (0.149 ms excluding the writer). The largest single decline class was about 1.58% of the clean call. The endpoint alone cannot identify the cause of a decline.

For an exclusive accounting of each swapped schema sample, the median instrumented total was 43.295 ms. The disjoint pieces had separate medians of 29.558 ms outside groups, 5.687 ms inside writer or sequence execution, 4.700 ms in committed selection, 1.252 ms in discarded work, 0.330 ms in direct matches, 1.232 ms in other restoration and resumption, 0.286 ms in other committed work and 0.133 ms in group setup and cleanup. The pieces sum exactly on every trace before medians. The whole fold's median was 13.657 ms. Selection includes necessary computation. Recovering 4.281 ms there would require over 91% of its measured time.

**Smallest next test, if assigned.** On the Studio, isolate just the `dispatch_applylit` call to `FastLibrary` outside `fold_call_group` on the same checked inputs. Count nil declines by exit reason and measure their exclusive preflight time, excluding successful helpers, nested evaluation and ordinary fallback. The historical samples only suggest a location to check. The 29.558 ms outside groups remains unassigned. Stop if no single repeatable class could explain 10% of a fresh same-host control. No live guard can be skipped on this evidence.

## Audit and limitations

- Input SHA-256 `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. The native benchmark checked complete expectations before timing. Separate direct Bel equality against every expected value, including the timestamps, passed twice for each of [M4](m4-output-2/checks.json), [Studio clean](studio/timings-1/clean-output/checks.json) and [Studio probe](studio/timings-1/probe-output/checks.json). A supplemental M4 attempt to print complete values timed out at 240 seconds outside the refresh. Its [log](m4-check-1.log) is retained. The [direct checks](m4-check-2.log) succeeded.
- [Additional assertions with recording active](studio/active-3.log) checked whole results on both Studio binaries. Two earlier validation-only setups failed the document loader's path rules before evaluation. They are retained under `studio/active-1*` and `studio/active-2*`. The working copies used relative loads in the clean checkout's ignored temporary directory. They produced the original ordered trace shapes. All supplemental checks were excluded from timing.
- To verify the raw cohorts locally without running benchmarks, run `cd clean-main && python3 -B ../analyze.py` from this directory. Analyzer (local only, `fold-228/analyze.py`), [all rows](analyzed-rows.json), [summary](attribution.json). It checks document and executable hashes, benchmark IDs, pair order, exact checked outputs, marker counts, interval nesting, stack matches, timing normalization and whole-call reconciliation. The plain and one-field raw pairs and trace records are under `studio/timings-1/plain/` and `studio/timings-1/micro/`.
- This diagnostic touches no shipped runtime code. It did not exercise candidate certification, repeat relative regression flags, or run a proposed change through native/Wasm parity and CI. No gate was waived. The isolated Studio scratch contains the temporary build artifacts. The attached worktree retains the patch and raw evidence.
