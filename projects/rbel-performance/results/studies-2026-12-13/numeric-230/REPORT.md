# General predicate and loop execution in full JSON decode

[process list omitted]

**Stop before implementation.** The new #230 schema median is **42.824875 ms**. Ten percent is **4.2824875 ms**. I found no credible way for one general lowering of predicate calls and loop tests to save that much. A generous model that halves selected evaluator work projects **1.135 ms** saved per call. Even deleting all selected evaluator work after charging small transition costs yields **2.342 ms**. Both numbers model the retained #229 clock. Neither is a measured improvement on #230.

## Reference and constraints

I confirmed live main at `b14a23608bce4d9eccb792e9cd27119f84e3c12c` before and after the clean Studio work. A clean isolated checkout used Rust 1.100.0, the pinned lockfile, the project environment, `build.sh --standard`, the merged runner’s lock, power checks, `measure_focus` and paired trial code. Preflight found AC, no thermal or performance warning, 92.73% idle CPU and no competing build, profiler or benchmark. The standard native SHA-256 is `003014a17dc4c1517e1d12ed1cf75aa4712d581704ecaf7b0a75dc2605e9b9e3`.

Automatic approval review rejected the proposed SSH transfer of private source and the temporary recorder to the Studio for a build and measurement. It cited the earlier offline-only restriction. I did not retry it. The planned [fresh observer comparison](PLAN.md) could not run. The local diagnostic patch was never used. All new Studio data below come from the clean executable. All event attribution is an offline analysis of retained #229 Studio observations.

The old build at `b6f76fd2c2b6ac91516026a56b79107ad4d33901` has the same host fingerprint, Rust, lockfile, build mode, workload files and runtime tree `5734425753307917cade84d2f8687b710020bd8b`. Only four tooling files changed. The two clean executable digests differ. [Provenance](audit/provenance.json) records both. The paired clean #229 schema median was 43.4615 ms, so its own 10% screen was 4.34615 ms. I use the new, lower screen for the decision. No pooling of timings across revisions or hosts.

## Clean controls

Five checked samples per input, then five alternating identical-binary A/A pairs. Medians and full ranges are ms per public call. A/A shows median absolute differences followed by the largest. One-field samples already divide the ten calls in the benchmark.

| Case | Median | Range | A/A % |
|---|---:|---:|---:|
| Schema, 1,785 bytes | 42.824875 | 42.578792–43.108875 | 0.334 / 3.184 |
| Plain, same input | 42.662875 | 42.360584–43.449958 | 0.552 / 12.926 |
| One field | 2.167704 | 2.146504–2.180775 | 0.486 / 1.190 |
| Notification | 3.344083 | 3.308708–3.357417 | 0.886 / 1.539 |

The 48.046666 ms plain observation is retained. All nine micro siblings and suffix controls are in [fresh-ms.tsv](audit/fresh-ms.tsv). Each benchmark invocation checked its documented expectation before timing. I separately compared [each entire public value](control/output/checks.json) twice. All eight equality checks returned `t`. The unchanged public response includes its final LF and has SHA-256 `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`.

All [21 untimed results](semantic.stdout) match [the expressions and expectations](semantic-expected.json). These include `id` of each of the six original tails after advancing ten cells, −5/4, 1/16, 120, signed zero, four malformed inputs with `invalid-json-number`, unrelated `keep` and `all`, dynamic replacement of `snoc` and `digit?`, an escaping predicate with ordered effects, a live tail edit between calls, and exactly one effect from a false initial `while` test. These exercise the unchanged native runtime. No optimized path or Wasm equivalence is certified.

### Tail length

The same ten digits `1796998502` occur three times with 1,140, 1,117 and 1,094 bytes remaining. The prepared [suffix controls](../../json-pending/numeric-suffix.rbel.md) vary only the unread tail. Each nonempty tail starts with a comma. The following contrasts pair the same sample index in each block.

| Tail | Median ms | Median minus zero within five, ms | Same contrast within ten A/A runs, ms |
|---:|---:|---:|---:|
| 0 | 3.916542 | 0 | 0 |
| 128 | 4.064125 | 0.158292 | 0.145667 |
| 512 | 4.097792 | 0.195375 | 0.174855 |
| 1,094 | 4.204333 | 0.279000 | 0.271270 |
| 1,117 | 4.191625 | 0.278125 | 0.285917 |
| 1,140 | 4.205541 | 0.287916 | 0.274750 |

The 1,140-character contrast spans 0.232499–0.323416 ms in the five samples. The initial change also introduces the comma and nonempty-tail behavior. Differences across the three real lengths are small against variation. These are standalone reader times and cannot be multiplied into a full-call saving. The actual six length applications in the full schema recording occupy 0.226 ms together, including 0.215 ms inside their existing library implementation.

## Reconstruction and exclusive timing

partition.py (local only, `numeric-230/partition.py`) joins recorded call ordinals, VM, operation, target, ordered tags, counter positions and return states. The [schema boundaries](audit/schema/numbers.tsv) are `[7916,13515)`, `[14267,19866)` and `[20618,26217)` from entry of the first `len` through the nonshared `integer-spelling` return to its caller. The [plain boundaries](audit/plain/numbers.tsv) match the same 5,599-interval sequence each time. This reproduces **8.05542 ms** (7.79050–8.58150) for schema and 7.99379 ms for plain. The nested integer-spelling portion is 5.69238 ms in schema. The earlier scanner and later public list result lie outside the planner’s window.

Every adjacent interval belongs to one stage and one deepest active phase. The script checks disjointness and recomputes unions per trace before medians. Ten-operation traces are divided once. The same event order and counters hold across all 15 detailed captures per case. Detailed time is discarded. All 15 sparse records align with the ordered sparse tags, and all 15 slot records align independently with their common subsequence. The four calls have separate complete-result proofs. The dense audit found unstable interior returns, including `yc`, and shared recursive `split` returns. I bounded the two zero-trip loops by expansion entry, first comparison and subsequent sibling anchors, and counted each terminal split once. These are stage estimates. I exclude ambiguous, shared and unmatched edges from the narrow claim.

Five initial and ten exchanged-slot observer pairs alternated AB/BA on #229. Schema median sparse overhead was +1.272 ms, or +2.913% (0.607–5.173%). Slot overhead was +4.425%, detailed overhead +38.031%. The historical clean A/A was 0.348%. Sparse overhead medians for plain, one field and notification were +2.824%, +4.058% and +2.675%. Small changes below this scale remain uncertain. There is no fresh #230 observer overhead estimate.

### What the three conversions do

The [Bel source](../../../../../areas/rbel/stdlib/json/json.rbel.md) scans at lines 300–327 and converts at 360–403. The [library definitions](../../../../../areas/rbel/bel.rbel.md) implement `keep`, `compose`, `cor`, `split`, `yc`, `loop` and `while`. Existing guarded routes include [literal predicate scans](../../../../../coworkers/rbel-bootstrap/library.rs) and [live callback loops](../../../../../coworkers/rbel-bootstrap/predicate_loop.rs).

| Disjoint selected stages in the schema recording | Median ms | Interpretation |
|---|---:|---|
| Earlier require/skip digits bracket | 0.364 | Compiled selection before the planner’s window |
| Scanner exit through first length entry | 0.451 | Surrounding transition and punctuation checks |
| Two lengths per number | 0.226 | Includes suffix walking |
| Subtract and first through split entry | 0.407 | Includes spelling creation |
| Six split operations | 2.073 | Composition, first predicate, snoc, then six guarded prefix continuations |
| Six keep operations | 0.361 | Already successful helpers, independent live callback and result lists |
| Six zero tests using all | 0.196 first, 0.028 second | First three ordinary, next three successful helpers |
| Six zero-trip loop preparations | 2.261 | Expansion, binding and construction included |
| Initial shift tests | 0.275 | Real comparisons retained |
| Loop exit brackets | 0.690 | Includes further expansion and control |
| Integer conversion through return of from-text | 0.911 | Includes three validation calls to all totaling 0.170 ms |

These are selected rows. Medians are nonadditive. [All stages and totals](audit/schema/regions.tsv) preserve intervening work, exponent and sign checks, reversals and return handling. Within split, `compose` through `cor` costs 0.935 ms, first predicate through `snoc` 0.913 ms and the terminal helper brackets 0.171 ms. Across terminal split, keep, second zero and validation tests, 0.652 ms runs inside existing library or prefix code. None is credited as free.

The independent slot record shows 36 digit predicate executions in the three scans. Three check the first digit and 33 are loop tests including the delimiters. The disjoint components are 0.119 ms in digit tests, 0.195 ms in the skip loop outside those tests and 0.011 ms in the enclosing require/other work. Their union is 0.326 ms. Another 27 compiled digit tests elsewhere cost 0.051 ms. Outside those scans, compiled `no`, digit and whitespace predicate/skip contexts together occupy 0.772 ms on this clock. The 63 compiled digit entries exclude callback activity in separate library evaluations. No slot time is added to sparse time.

## One compiler hypothesis and stop test

The proposed mechanism would lower a known predicate application consumed immediately by a branch or loop test into a guarded transfer to that continuation. Keep live binding and result behavior. The widest plausible sites include the first ordinary split arms with their composed callbacks, ordinary zero tests, both expansion and exit brackets for zero-trip loops, and the corresponding predicate and whitespace paths elsewhere. Outside the conversions, 30 short whitespace calls occupy 1.002 ms, the final whitespace head 0.088 ms and its extra loop bracket 0.480 ms. Two other ordinary digit checks take 0.021 ms. No other split, keep, all, compose or cor applications are recorded outside these numbers. The one additional ordinary `yc` is in the whitespace path. Existing compiled string and whitespace loops are separate.

**Narrow eligibility.** The three conversions contain 1,926 evaluated forms and 42,807 allocated pairs out of 7,891 and 177,317 in the call. Six splits account for 657 forms and 8,259 pairs. Loop brackets including tests account for 729 forms and 13,836 pairs. In the broader selected sites, 193 ordinary applications yield just 40 stable, nonshared known local/branch edges after the recorded origin, capture, protection, effect and revision exclusions. All 40 are outside numbers, comprising 21 whitespace tests and 19 short whitespace skips. Only 0.00400 ms of ordinary dispatch separates cleanly, with zero inside numbers. At most 40 adjacent consumer forms and 40 operand cells merit examination. None is proved disposable. No actual traversal, callback, required test or temporary pair is proved avoidable. Even the 588 inside and 297 outside operand cells in the wider screen lack escape and lifetime proof.

**Generous model.** I allow all selected dispatch, argument, binding, scheduling, application, local, handoff, branch, body, operation, literal and scope time, including the gaps containing only simple dispatch events. This knowingly includes work a real implementation must keep. I withhold helpers and compilation, explicit checks, effects, macro and capture frames, and all mixed and bootstrap fallback gaps. [The exact phase list](audit/schema/structure.json) and [per-trace costs](audit/schema/cost.tsv) are available.

| Schema reach | Inside numbers, ms | Elsewhere, ms | Per-trace union median, ms |
|---|---:|---:|---:|
| Entire selected intervals including useful work | 5.086 | 1.670 | 6.766 |
| Selected evaluator work under the generous model | 1.797 | 0.605 | 2.414 |
| Stable post-check dispatch only | 0 | 0.004 | 0.004 |

Costs use same-trace mean exclusive prices per invocation. The example charges 241 short checks for 48 roots and 193 ordinary entries (0.011 ms), 239 rechecks at macro, capture, mutable-borrow and eligible return boundaries (0.011 ms), an extra ordinary dispatch for each of 153 unqualified calls (0.019 ms), one argument list and binding at each root for materialization (0.023 ms), and one apply per root exit (0.007 ms). The total is **0.072 ms** (0.071–0.075). Existing fallback work remains. Cold compilation, real invalidation, escaping frames, reentry and rare exits could cost more. There is no measured miss distribution under edited definitions.

The narrow credit yields a modeled 0.068 ms loss. Halving the smaller dispatch and binding subset, including local handoff and scheduling, yields 0.751 ms net. Halving the wider screen gives **1.135 ms** (1.092–1.193, 2.65% of fresh schema), and eliminating two thirds gives 1.538 ms. These are sensitivity assumptions with no measured compiler speedup. Complete erasure gives **2.342 ms** (2.254–2.459, 5.47% of fresh schema, paired median 5.35% on #229). The initial and swapped medians are 2.276 and 2.345 ms. AB and BA yield 2.307 and 2.346 ms. Uniform clean/observer scaling gives 2.258 ms. Nonuniform distortion remains unknown.

**Can the missing work change this?** sensitivity.py (local only, `numeric-230/sensitivity.py`) checks separate alternatives on each sparse trace. Erasing all selected evaluator work leaves a 1.940 ms gap. Closing it from the 2.244 ms mixed intervals alone requires 87.0% of those intervals to vanish (76.7–93.1%). Of 617 such intervals, 64 contain source macro application, 21 fresh names and two assignment/expansion markers. Those 87 account for 0.917 ms and mix necessary work with overhead. Even erasing every other mixed interval as well gives only 3.664 ms (3.544–3.853). Separately, broadening the evaluator screen to every conversion, scan, transition and selected outside interval plus every other branch yields 3.322 ms after the same small charges. These stress cases overlap and cannot be added. This decision applies to the proposed mechanism.

| Caller | Evaluator screen inside / outside, ms | Half removed after charges, ms | All removed after charges, ms |
|---|---:|---:|---:|
| Plain | 1.781 / 0.600 | 1.125 | 2.322 |
| One field | 0 / 0.0768 | 0.0328 | 0.0712 |
| Notification | 0 / 0.0610 | 0.0265 | 0.0570 |

The smaller calls have no numeric conversion window. All ten qualifying edges per one-field call and six per notification are whitespace paths. Projected gains are small enough for guard costs or noise to overwhelm them.

## Remaining cost and release

The largest unexplained exclusive category on the sparse clock is [grouped execution](audit/schema/phases-ms.tsv) outside the selected intervals, **10.576 ms** (10.311–10.766). It contains already compiled and useful work. The separate slot clock locates 91 grouped string-reader executions, with 2.676 ms in nested evaluator VM frames and 2.070 ms in the execute frame itself under that reader, each exclusive of deeper recorded frames. Another 1.749 ms in grouped VM frames lacks an active execute identity. These values cannot be added to the sparse group or treated as savings.

If a different study is authorized, first distinguish evaluator reentry and environment reconstruction in grouped compiled string loops from real character handling, list construction, live control and escape callbacks, source checks and committed writes. This would address the largest unresolved category without retrying the prior speculative fold or assuming a parser shortcut. Preserve original tail and object identity, evaluation and error order, dynamic and lexical bindings, helper changes, macro history, aliases, continuations and effect counts. A failed guard must resume at the live state without replay. Native/Wasm parity and all ordinary verification, caller, target and CI gates remain open for any future change.

Studio and main released. M4 Max stayed free. #213 remains frozen at `31fdaf4391196f55c854ac314e8bf0b8275a8462`. #227 and core `0d910f6a` remain withheld, recovery retired, separate guard repair and previous failures preserved. Keep the [prior 149-byte fraction-addition flags](../attribution-230/REPORT.md) of +16.521 µs versus #213 and +18.8125 µs versus #229 for explicit review with both placements, all siblings and realistic callers before future acceptance. The clean absolute target passed. Same-runtime executables differed. Neither attribution nor a waiver is established.

## Evidence

- [Preflight](control-preflight.txt), [control log](control.log), [control results](control/record.json), [end checks](studio-end.log), [release](release.log) and fresh archive (local only, `numeric-230/clean-230.tar.gz`).
- Original observer archive (local only, `consumer-229/evidence.tar.gz`) with SHA-256 `6f3853ed6ef7fdc370400d215df89a543b799075022b7c2ce9811670f8fda54f`, [retained inputs](../traversals-229/raw), [ordered alignment](../traversals-229/alignment) and [checks](audit/retained-checks.tsv).
- [Schema](audit/schema/summary.tsv), [plain](audit/plain/summary.tsv), [one field](audit/micro/summary.tsv), [notification](audit/notification/summary.tsv) and [schema sensitivity](audit/schema/sensitivity-summary.tsv). Each case directory contains the individual observer pairs, windows, edges, counts, stage and phase times, slot partitions and cost calculations. Ranges show the observed extrema.
