# RBel after-work report · JSON decoding through #227

December 12–13, 2026 · [Previous report](after-work-report-2026-12-12-evening.md) · [Merged changes](https://github.com/getworkloop/coworker-protocol/compare/69f518f3...0894e647) · [Measurements and replay notes](results/json-decode-2026-12-13/README.md)

**The last verified clean main is [#226](https://github.com/getworkloop/coworker-protocol/pull/226) at `0894e64784a8951dc9c5096879be98a4f31fe994`. Full decode measured 31.199625 ms on the M4 Max.** From 141.649250 ms at #219, that saves 110.449625 ms per response, a 77.97% reduction and a 4.54× speedup. #223 passed 100 ms. Reaching 10 ms requires another 21.200 ms saving. The 1 ms goal still requires a 31.2× speedup.

[**#227 remains a draft**](https://github.com/getworkloop/coworker-protocol/pull/227). It saved another 5.388 ms in paired confirmation. Both Dungeon moves missed targets, string concatenation regressed on repeat, and the correctness suite took longer. Those failures block the merge even though CI and the result checks passed. Keep the 27.528 ms candidate reading out of the clean-main series.

## What shipped

We measured the [complete public call](benchmarks/thread-start.rbel.md) on warm native builds with profile-guided optimization, Rust 1.100.0 and the M4 Max on AC. The input is the same 1,785-byte thread/start response including its final LF. `std/json/decode` receives the prepared input and `codex-app-server/response-schema`. Each sample checks the complete result. The plain control omits the schema. Startup, transport and encoding are outside the timer. The public decoder, Bel definitions and host operations stayed unchanged.

| Merged revision | Main change | Full, ms | Plain, ms | Original suite targets met |
| --- | --- | ---: | ---: | ---: |
| [#219](https://github.com/getworkloop/coworker-protocol/pull/219) · `69f518f3` | Previous handoff | 141.649 | 141.105 | 115/130 |
| [#220](https://github.com/getworkloop/coworker-protocol/pull/220) · `88ef4874` | Shared startup images and parallel preparation for verification | 135.784 | 138.080 | 115/130 |
| [#221](https://github.com/getworkloop/coworker-protocol/pull/221) · `9dbe072e` | Compiled guarded traversal prefixes and preserved live source ownership | 121.660 | 121.226 | 115/130 |
| [#222](https://github.com/getworkloop/coworker-protocol/pull/222) · `305a843f` | Kept closed procedures in temporary slots across helpers and ordered writes | 100.706 | 97.344 | 115/130 |
| [#223](https://github.com/getworkloop/coworker-protocol/pull/223) · `fe5ba05d` | Compiled row callbacks and bounded recursive insertion | **88.078** | 86.705 | 115/130 |
| [#224](https://github.com/getworkloop/coworker-protocol/pull/224) · `def60fb2` | Carried live arguments across calls, assignments and recursive returns | **47.067** | 46.851 | 115/130 |
| [#225](https://github.com/getworkloop/coworker-protocol/pull/225) · `5a6a409d` | Resumed list traversals from actual callback results and deferred arguments | 39.057 | 38.251 | 116/130 |
| [#226](https://github.com/getworkloop/coworker-protocol/pull/226) · `0894e647` | Compiled through pending initializers and shared validated stack walks | **31.200** | 32.045 | 117/130 |

Each entry is a [fresh five-sample median](results/json-decode-2026-12-13/samples.tsv). #220 changed verification, so its timing difference carries no evaluator claim. At #222 the trial reached 98.591 ms but clean main took 100.706 ms. Only #223 established the checkpoint. #224 made the largest change, with a [44.85% paired improvement](results/json-decode-2026-12-13/acceptance.tsv) over #223.

While the laptop was on battery, the M2 Max Studio completed a separate [#220 optimized reference](https://github.com/getworkloop/coworker-protocol/blob/0894e647/projects/rbel-performance/results/json-architecture-220/README.md). Full and plain took 151.408 and 150.645 ms. The Studio finished that run before acceptance returned to the M4. Its later **standard builds** measured full and plain at 72.385 / 70.859 ms on #224, 60.413 / 60.057 ms on #225, and 46.067 / 45.774 ms on #226. These series are separate. Only within-host, same-build comparisons inform selection.

## What remains for callers

Five of the nine original cases meet their budgets. Times are warm M4 medians in milliseconds.

| Public call | #219 | #226 | Target |
| --- | ---: | ---: | ---: |
| Empty object with schema | 0.735 | 0.511 | <1 |
| True | 0.647 | 0.361 | <1 |
| True with Boolean schema | 0.899 | 0.586 | <1 |
| One-character string | 0.831 | 0.395 | <1 |
| Eight-character string | 0.835 | 0.391 | <1 |
| One Boolean field | 2.539 | **1.454** | <1 |
| One field with object schema | 2.922 | **1.681** | <1 |
| One field with property schema | 3.466 | **2.190** | <1 |
| Notification | 6.238 | **2.253** | ≤1 |

The full input on #226 ranged from 30.710 to 33.099 ms, plain from 30.348 to 35.140 ms. Their proximity makes work shared by parsing and evaluation the better target. In the [initial diagnosis](https://github.com/getworkloop/coworker-protocol/blob/0894e647/projects/rbel-performance/results/json-architecture-220/README.md), all 89 string loops were already optimized. Every enclosing string call still returned to the evaluator. That directed the work toward whole procedures, their callees and the continuation that receives the result.

## Why #227 stopped

Candidate [`6916a219`](https://github.com/getworkloop/coworker-protocol/commit/6916a219160eec2412504462a5e911dad016d35b) checks finite helper and marker shapes before inspecting protection marks. It carries fresh rest arguments through constructors, follows guarded private searches and reuses checked source paths. [Isolated builds](https://github.com/getworkloop/coworker-protocol/blob/6916a219160eec2412504462a5e911dad016d35b/projects/rbel-performance/results/json-forwarding-226/README.md) showed a benefit from both constructors and the extra traversal work. The finite guard repair alone split five wins and five losses. Preserve it as a separate correctness concern.

- **Primary.** The [M4 run](results/json-decode-2026-12-13/draft-227/primary.tsv) used seven alternating pairs per group. Five identical-build groups set the floor at 4.36%. Screening won 5/5 at 17.67%. With paths swapped, confirmation won 10/10 at 16.29%. The two arm medians were 33.153 and 27.528 ms. The 5.388 ms saving is the median of paired group differences. Plain improved 11.18%, one field 22.06% and notification 24.31%.
- **Strict targets.** [Clean #226](results/json-decode-2026-12-13/suite-226.txt) had 18 and 19 ms for `examine_bell` and `leave_crypt`. [#227](results/json-decode-2026-12-13/draft-227/suite.txt) measured 20 and 21 ms. Both must be below 20 ms. The printed label at exactly 20 and the reporting buffer do not satisfy the rule. The count fell from 117 to 115 of 130.
- **Material repeats.** For a 25-character prefix the [ten-pair repeats](results/json-decode-2026-12-13/draft-227/repeats.tsv) added 3.855 µs (+11.35%) over #226 and 4.417 µs (+13.54%) over frozen #213. At five characters the frozen comparison added 1.042 µs (+11.33%). Each crosses both 10% and 500 ns. The one-byte read flag cleared on repeat against #226.
- **Correctness cost.** All 849 tests passed in 105.93 s, up 22.43% from 86.52 s. The 48 added tests took 3.84 s in isolation. Concurrent test execution makes subtraction unreliable. The standalone five-run investigation measured a [96.63 s median](results/json-decode-2026-12-13/draft-227/standalone.txt), range 95.06–97.46 s. That is 11.69% above #226 and 0.05% above #213. The cause remains unresolved.
- **Follow-up evidence.** The independent standalone suite also measured 20 and 21 ms. [Matched-path checks](results/json-decode-2026-12-13/draft-227/location-checks.tsv) reproduced both concatenation slowdowns at both lengths against both references. Against #226 the 25-character case added 5.730 and 3.521 µs (+16.48% and +10.68%). The five-character case added 1.313 and 1.229 µs (+14.01% and +13.52%). Prefix append, bracket shorthand, multiline narration and two-list map also crossed both thresholds at one placement each. Keep those signals for the next precheck.

The [paired terminal replay](results/json-decode-2026-12-13/draft-227/terminal/base226/repeat-totals.json) changed the diagnosis. Even the two identical copies of #226 measured 20 / 20 ms on the bell and 22 / 21 ms on the exit. In the ten swapped pairs, #226 and #227 measured 20 versus 19 ms for the bell and 22 versus 21 ms for the exit. Median paired changes were −0.5 and −1.0 ms. Retain the failed target checks. These pairs leave the cause of the higher suite medians unresolved. In the [frozen comparison](results/json-decode-2026-12-13/draft-227/terminal/base213/repeat-totals.json), #213 and #227 measured 46 versus 18.5 ms and 52 versus 20.5 ms. All 84 sessions used identical submissions, produced the same visible transcript and made zero provider calls.

All three repository checks passed. The local checks included 386 targeted, 94 focused and four compiler-disabled Rust checks and 65 comparisons involving Wasm. Counts overlap. The failed [local decision](results/json-decode-2026-12-13/draft-227/decision.json) stopped certification. The supplemental full-response Wasm run, extra three-way examples and full caller battery remain outstanding on this head.

## What to keep and what to reject

**Guard work that can change under another evaluator.** Check the first matching registry cell, owner and actual expanded operands. Even at the same revision a peer could substitute a private conditional or quote expansion and suppress a `bad-clo` error. The [#223 adversarial cases](https://github.com/getworkloop/coworker-protocol/blob/0894e647/projects/rbel-performance/results/json-callbacks-222/README.md) rejected a candidate after certification. Recheck the reached callee after suspension. An ordinary callback may edit the unread tail, capture a continuation or replace an operator. Preserve completed writes, lexical identity, dynamic precedence and the precise error point on fallback.

**Measure actual callers.** The 16 µs scope-miss increase in the first #221 trial was the total across 8,000 misses, about 2 ns each. That trial saved 19.518 ms on one full decode. Its peer-edit defect still required a repair. On #226 an isolated end test cost 124 µs more per 8,000 calls against #213. Repeated public maps with one and eight items rose 7.10% and 6.68% against #213 and 1.00% and 1.32% against #225. Folds improved against #213. Keep the aggregate readings and the public caller checks together. #227 crossed explicit material and target gates.

**Count eliminated work.** One unmerged experiment cut scheduler visits from 78,175 to 33,522 but evaluated all 35,698 forms. Park it. Direct delivery with pending bindings saved only 1.91% on the Studio. A separate source-marker experiment failed its caller-frame assertion and must stay out. The [unmerged diagnostics](results/json-decode-2026-12-13/studio/README.md) record these failures and the limits of the counters.

## Handoff

Independent reviews followed #221 and #226. The latter caught a broad change between candidate and clean medians. We retained all original observations and repeated all six affected documents at both placements. No matching-tree case moved by 5% or more across the two placements. The matching-tree full result shifted +2.33%. Preserve the compatible M4 #213 baseline and compare against refreshed main as well.

A runtime warning shared one #226 Rust result line. The verifier rejected that transcript and the unchanged rerun passed. Separate tooling owns stream isolation, automatic caller replays and drift reporting. No tooling patch was mixed into #227. The #227 verification took 869.9 seconds through the failed decision. All 84 terminal sessions waited ten seconds for EOF before cleanup. That added 14 minutes outside the timed operations. The tooling follow-up should preserve the submission-to-prompt boundary, transcript comparison and cleanup guarantees. Keep timing jobs serialized on each host.

**Smallest next assignment.** Refresh clean main on the M4 and verify the actual Dungeon submissions. Then isolate 25-character concatenation, which failed at both path lengths and against both references. Compare the finite guard repair, constructor-only arm and combined runtime at matched paths. The [benchmark](../../areas/rbel/benchmark-0-micro.rbel.md) calls `benchmark-reverse-onto` twice, making it a short reproducer for repeated dispatch. Check actual call counts, pairs and reads at lengths 5 and 25 before changing code. The precise cause is unknown. Keep the untouched #227 failure as evidence. A future revision needs the prior regression precheck, full fresh acceptance, both references, CI and clean-main verification.

For larger gains, follow the selected functions through binding and return so that fewer forms and operand lists are built. The unmerged counters found 1.93 million pair reads, including 57,972 of original input cells. The compact-number checks alone made 38,442 repeat visits to input cells. Measure the whole call before investing in a narrower scan. Any change to live Bel semantics or the host boundary needs review.

This pass ends with the handoff. The active goal was cleared during the investigation. All measurements and refreshes for this pass have ended on both hosts. Further experiments belong to bounded check-ins. Refresh the main reference after any intervening tooling merge.
