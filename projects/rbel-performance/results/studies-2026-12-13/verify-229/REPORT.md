# Constructor and rest subset on #229 · December 13, 2026

**Stop at the cumulative regression precheck. Withhold the exact core and keep #227 withheld.** Two frozen-reference repeats independently crossed the material-v1 rule. Neither case crossed it against current main. Both crossings depended on placement. This is sufficient to block advancement. The data do not isolate a cause or establish the cost of core alone across hosts.

## Exact inputs

| Revision | Commit | Identity |
|---|---|---|
| Current #229 | `b6f76fd2c2b6ac91516026a56b79107ad4d33901` | Live main before and after. Canonical experiment runner, original Dungeon driver |
| Frozen #213 | `31fdaf4391196f55c854ac314e8bf0b8275a8462` | Fixed optimized executable and complete suite |
| Guard repair | `96ec9564a431fd153e5fbaf829699188a554503e` | First three patches, runtime `02ab282ce842f1f354baa64a159411a36546f12d` |
| Core | `0d910f6afa33165160ae4a871ea24192225e3012` | Eight further patches, runtime `fcd48b497bd21fdb6b75ff51c3a7513ab6223f3f` |
| Withheld #227 | `6916a219160eec2412504462a5e911dad016d35b` | Patch plan and prior failures only, unchanged |

The isolated branch `codex/rbel-core-verification` holds two local commits. [Reconstruction](reconstruction.log) checked the ordered eleven patch copies (local only, `verify-229/patches`) against the saved plan in #227 and the exact full and runtime trees for both steps in [the discovery manifest](../core-discovery-229/sources.json). The [new manifest](sources.json) records SHA-256 values and changed files. Only the aggregate core was measured. The guard repair remains separable, with no isolated timing attribution in this trial. No joined code or new compiler work entered the trial.

The M4 Max was on AC in the pinned development shell with rustc 1.100.0, default native PGO, a shared measurement lock, no competing builds or profiling and no reported thermal warnings. The [host check](isolation.log), [caller check](caller-isolation.log), [input hashes](references.json), [postflight](postflight.log) and [release record](release.log) cover these checks. Ordinary system activity and process variation were present. Build and test output are under [early](early). The fresh core native SHA-256 was `2bbcb7a647e740ef80b39d15e72cc1039ca63ac3b6fbd23abbdf8cfa27419de5`.

Revalidated the earlier same-day clean [#229 refresh](../core-discovery-229/m4-main/baseline.json) against the live SHA, host, toolchain, benchmark inputs, binary, full suite and 305 focused samples. Verified [frozen #213](../core-discovery-229/base213/baseline.json) independently by the canonical frozen comparator. Reused these verified references and collected fresh comparison samples. The old candidate discovery numbers earn no acceptance credit.

| Clean reference | Correctness | Strict targets | Examine bell | Leave crypt |
|---|---:|---:|---:|---:|
| #229 | 90.64 s | 115/130 | 20 ms (19–22) | 21 ms (21–23) |
| #213 | 96.58 s | 107/130 | 48 ms (47–50) | 52 ms (51–55) |

Both Dungeon targets require strictly less than 20 ms. The current misses already existed on #229. The clean #229 checked 1,785-byte schema median was 32.244291 ms (31.742041–35.139375), plain 32.030875 ms (31.903208–33.011417). These are five fresh samples each from the clean refresh. There is no new full-decode speed result for the candidate.

## Predeclared decision

See the [plan](plan.md), [precheck scope](precheck-plan.md) and [full ordered matrix](documents/design.json). Canonical `--retry-of` requires the same base. #227 used #226, so the independent precheck (local only, `verify-229/guard.py`) calls #229's unchanged measurement lock, pair sampler, raw replay, baseline validators and material-v1 assessment directly. This produced no canonical verification or certification record.

The six documents in [#227's repeats](../../json-decode-2026-12-13/draft-227/repeats.tsv) contained 111 cases. Each ran against both references at matched 117-byte and 149-byte executable paths. Each of 24 contrasts had five A/A pairs, five screen pairs and ten fresh swapped pairs. Orders alternated AB and BA in each cohort. Each document kept its checked timing mode and every sibling. No change of group size, reweighting, rerun or selection after seeing results. The [replay](replay.log) checked 8,880 [paired case deltas](pairs.tsv) across 480 fresh process pairs. [Raw records](documents), [all stage summaries](totals.tsv) and [all ten-pair repeats](repeats.tsv) remain available. Positive values below mean slower. Absolute and percentage changes are medians of the corresponding within-pair differences and ratios, computed separately.

The gate blocks a repeat with both more than 10% slowdown and at least 0.500 µs added per operation, any lost target or established caller harm. The noise rule for the full-schema primary stays separate. Had prechecks passed, the primary required five A/A groups of five fresh pairs, a floor of at least 2% and twice median absolute paired group variation rounded up to 0.01%, 4/5 screen wins and 8/10 fresh swapped wins at that floor. That stage was never reached.

## Cumulative precheck

| Workload | Reference | Path bytes | A/A variation | Screen | Repeat | Added µs | Slower pairs |
|---|---|---:|---:|---:|---:|---:|---:|
| Concatenate 5 | #229 | 117 | 10.73% | +1.74% | +1.72% | +0.1670 | 6/10 |
| Concatenate 5 | #229 | 149 | 2.19% | −2.91% | +0.001% | 0.0000 | 5/10 |
| Concatenate 5 | #213 | 117 | 1.85% | +4.43% | **+15.83%** | **+1.4585** | 8/10 |
| Concatenate 5 | #213 | 149 | 3.65% | +9.09% | +2.47% | +0.2285 | 7/10 |
| Concatenate 25 | #229 | 117 | 0.49% | +0.97% | +1.10% | +0.3750 | 6/10 |
| Concatenate 25 | #229 | 149 | 1.35% | −0.49% | +0.49% | +0.1665 | 6/10 |
| Concatenate 25 | #213 | 117 | 1.26% | +4.84% | +4.95% | +1.6245 | 9/10 |
| Concatenate 25 | #213 | 149 | 16.51% | +8.31% | +5.10% | +1.6670 | 9/10 |
| Map two lists | #229 | 117 | 2.22% | +1.40% | +2.39% | +0.2085 | 7/10 |
| Map two lists | #229 | 149 | 0.95% | −0.91% | +1.18% | +0.1045 | 7/10 |
| Map two lists | #213 | 117 | 3.39% | +9.15% | +6.50% | +0.5630 | 8/10 |
| Map two lists | #213 | 149 | 14.60% | +10.91% | **+10.50%** | **+0.8545** | 10/10 |

The [five-character failure](documents/0-micro-frozen-08/repeat.jsonl) had medians of 9.2080 and 10.4375 µs. AB and BA median slowdowns were 21.20% and 11.23%. The [two-list map failure](documents/0-micro-frozen-40/repeat.jsonl) had medians of 8.2910 and 9.0415 µs, with +11.34% AB and +8.15% BA. Its A/A variation exceeded the repeat delta. A/A also crossed both numerical thresholds on `bel-tokenize-words` at that placement, while the actual repeat improved 22.12%. These controls show genuine measurement uncertainty. The predeclared rule preserves both [blocking observations](documents/done.json) without treating either as proof that one new helper caused the loss. The 25-character drift against #213 appeared at both lengths and stayed below the relative trigger.

One-byte read screened at +14.83% against #229 at 117 bytes. Its repeats were −4.61% (−96.5835 µs) and +2.42% (+52.3540 µs) against #229, −4.26% (−91.6455 µs) and −11.71% (−273.5625 µs) against #213. Candidate medians of 1.974–2.178 ms still missed the existing 1 ms target. `bel-reader-checked-example` screened at +11.58% against #229, then repeated at +1.10% and +4.44%. Twelve other relative crossings in the repeat table fell below 500 ns. There were [no additional target misses](potential-misses.json) among these repeated cases when compared to the corresponding clean suite. This is a partial screen, with no candidate suite target count.

The one-field sibling improved in 10/10 pairs at each placement against #229, by 15.95% (249.569 µs) and 17.62% (278.0815 µs). Its medians of 1.3252 and 1.3262 ms still exceeded 1 ms. These are separate precheck observations only.

## Semantics and callers

[Targeted Rust preflight](early/preflight.log) passed 444 tests covering finite guards, peer and live source edits, pending writes, helper and body replacement, reattachment, alias and identity preservation, quotation, expansion, error order, continuations and queued threads. [Four disabled-compiler cases](strings/disabled.log) and [17 compiler tests](strings/compiler.log) passed. These checks provide limited coverage until the complete suite and parity checks run.

The [candidate](documents/core-output/checks.json), [main](documents/main-output/checks.json) and [frozen](documents/frozen-output/checks.json) each returned Bel equality `t` twice against the complete expected schema, plain, one-field and notification results. Both concatenation expressions returned the exact expected strings twice natively, twice in a separate named observer and twice with compilation disabled on the verbatim two-definition setup. The [untimed observer](semantics.log) saw one concatenation and 12 or 52 calls to `benchmark-reverse-onto`, including both terminating calls. It did not run during timing. The helper only appeared in the [original benchmark](https://github.com/getworkloop/coworker-protocol/blob/94bdcea4ff6e5e07b0fb45d2d5378d2fcd584ab3/areas/rbel/benchmark-0-micro.rbel.md#L289) among live execution sources searched. No production frequency was established. There is no separate five-character application caller in this battery.

The caller precheck (local only, `verify-229/callers-precheck.py`) used #228's retained `design` and `collect` functions on #229 and verified the raw evidence by replay. The four relevant families had 36 checked examples per reference, each using 5 control, 5 screen and 10 swapped pairs. The full CLI expects a successful local verification. This scoped replay remains supplementary. See [all stages](callers.tsv) and [raw caller measurements](callers).

| Measured consumer | Calls in test | Change vs #229 | Change vs #213 |
|---|---:|---:|---:|
| 25-character concatenation | 128 | +1.08%, +367.5 ns/call | +4.11%, +1,363 ns/call |
| `(map cons '(a b c) '(1 2))` | 1,000 | −0.06%, −5 ns/call | +4.30%, +318.5 ns/call |
| Public single-list map, eight callbacks | 1,000 | +1.31%, +218 ns/call | +8.21%, +1,278.5 ns/call |
| First association lookup | 8,000 | +0.19%, +0.5 ns/call | −14.98%, −47.5 ns/call |
| Loaded sequential writes | 128 | +0.09%, +124 ns/call | −26.36%, −51,273 ns/call |

Two stress loops crossed the paired rule on their batch totals. A prepared scope miss added 2 ns/call (+33.33%, slower 9/10) against #229, or 16 µs across 8,000 calls. The populated-scope caller added 15 ns/call (+10.15%, slower 8/10) against #213, or 120 µs across 8,000 calls. Its paired median difference against #229 was zero. Keep the flags for caller review. No caller repeat crossed both thresholds per operation in this subset. The multipliers are test repetitions. They cannot establish application traffic or offset either blocking document result.

## Disposition and release

Stop at the two cumulative precheck blockers. The earlier draft and this recovered subset both have material failures. Do not rerun the same candidate to seek a pass. Hold the separable guard repair for independent correctness review. Any future speed attempt should first isolate the responsible change or remove it and remeasure the remaining batch as required by the protocol. No such work was performed.

The candidate did not reach original-driver Dungeon submissions, correctness duration or its standalone investigation, full suite, complete caller battery, native/Wasm parity, primary A/A, screening or confirmation. No clean candidate decision file, certification, CI, independent approval or post-merge verification exists for this revision. Neither strict Dungeon target is cleared. The [canonical driver](../../../../cwp-launch/repro-dungeon-repl.py) hash matched the saved original. No tooling-study copy was used.

[Live main](post-main.txt) was unchanged at release. **M4 Max and main released at 11:44:27 ET.** The [postflight](postflight.log) confirms the host lock was released, all executable slots were empty and reference, runner and source identities still matched. The [isolated checkout](release.log) was clean. No M2 Studio work, push, PR action, approval, merge, new goal or external publication.
