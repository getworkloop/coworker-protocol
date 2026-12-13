# Successful Bel calls and their first consumers

**Stop before implementation.** No measured sequence supports a 10% net improvement on #229. The clean M2 Max Studio schema call took 42.437375 ms. The discovery screen was 4.2437375 ms. For 786 occurrences passing the conservative filter, the measured dispatch, operand and binding work and argument-list construction together took **1.154238 ms** (1.116413–1.172876), or 2.72% of the clean call. Halving all that work and charging additional checks and exits gives **0.415468 ms, about 0.98%**. This is an estimate across many different callers. No single caller approached it.

The best estimated individual sequence was `no` returning into a branch, at about 0.070 ms net over 72 occurrences. The nearly tied `list` returning into a local binding was the largest single gross opportunity at 0.156158 ms. Small differences are below the resolution of this experiment. Neither merits implementation. I recommend a separate diagnostic of reusable lowering and layout preparation if the compiler investigation continues.

## Reference and checks

The Studio independently verified live main at `b6f76fd2c2b6ac91516026a56b79107ad4d33901`, tree `b3a20ed8cff2811f7ed6e5c550108a44dca8ed51`, runtime `5734425753307917cade84d2f8687b710020bd8b`. The [fresh clean record](control/record.json) and [final main check](live-after.txt) agree. The isolated temporary branches differed only by census hooks (local only, `consumer-229/diagnostic.patch`), selected clocks (local only, `consumer-229/sparse.patch`) and slot clocks (local only, `consumer-229/slots.patch`). All builds used the same standard flag, pinned Nix shell, Rust 1.100.0 and Studio. See [clean preflight](control-preflight.txt), [control](control.log), [census manifest](build/manifest.json), [clock manifest](build/narrow-manifest.json) and [slot manifest](build/slots-manifest.json). Measurements were serial with power checks, AC, no thermal warning, the host lock and no overlapping builds, profiles or other benchmark jobs. The M4 Max stayed free for timing work and the preserved constructor arm stayed separate.

| Public decode | Clean median and range, ms | A/A absolute variation | Selected clocks, 5 pairs | Swapped, 10 pairs |
|---|---:|---:|---:|---:|
| [Schema](control/schema-clean.txt) | 42.437375 (42.343084–42.657875) | 0.348% | +2.484% | +2.920%, +1.271896 ms |
| [Plain](control/plain-clean.txt) | 42.154708 (42.061833–42.297042) | 0.136% | +2.434% | +2.831%, +1.225645 ms |
| [One field](control/micro-clean.txt) | 2.138554 (2.097279–2.179271) | 0.985% | +3.063% | +4.341%, +0.094879 ms |
| [Notification](control/notification-clean.txt) | 3.316833 (3.305625–3.526125) | 0.352% | +2.280% | +3.157%, +0.107708 ms |

The unmodified benchmark checked its expectation before timing. The full fixture was 1,785 bytes including the final LF with SHA-256 `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. Independent complete Bel equality passed twice on the clean and all unrecorded diagnostic binaries, including timestamps. The [reference expressions and expected values](control/output/checks.json) match the [unrecorded](verify/off/checks.json), [narrow](verified-sparse/off/checks.json) and [slot](verify-slots/off/checks.json) checks. Each recorder also ran the original example and checked the actual returned value while recording. [Detailed](verify/schema2/verified.json), [narrow](verified-sparse/schema1/verified.json) and [slot](verify-slots/schema1/verified.json) proof runs, including each of ten one-field calls, were excluded from timing. The proof for notification uses the existing public JSON notification benchmark.

One control series of five fresh warm repeats and five identical-build pairs per input preceded the observer comparisons. All four modes used the #229 runner, equal-length sibling paths, verified executable copies, alternating AB and BA, five pairs then ten fresh location-swapped pairs. [Individual observed costs](audit-final/schema/paired-costs.tsv) include every sample. The detailed recorder added 37.985% on the schema repeat. The first lighter recorder added 9.423%. Their timings were unsuitable for the screen. The selected clocks reduced this to 2.920% (0.895–2.247 ms slower on the ten individual repeats). The separate slot observer added 4.244%. No overhead was subtracted. The swapped clean arm median of 43.538312 ms was 2.59% above the initial clean median. Even the smaller initial denominator leaves the measured opportunity well below 10%.

## Which calls and which costs

The census recorded raw identities without retaining Bel values. For each invocation it followed completed leaf operands or the actual argument future, the application and binding route, the result returned to the pending stack, and its first verified use. The return had to match the VM, operation, stack and actual previous result tail. A direct register result in an already compiled group is accounted for separately. Successful primitive completions, ordinary closures after library declines, and library wrappers containing a Bel nil were distinguished. An unrecognized path stayed outside the positive estimate.

The replay discovered address reuse at suspended or coalesced frames. Across the proof and the 15 detailed runs, 98 schema records had unstable identities or outcomes. A second audit found seven additional records with changing flags. All 105 were excluded, including one adjacent link whose consumer was excluded. [All retained identities](audit-final/schema/validated.tsv) agree in all 15 measured traces. The selected clock order matched all 71,376 retained timestamp positions per schema call. The independent slot view matched 95,061 common positions. Raw unmatched and excluded records remain in the archive.

| Schema route | Observed | Stable return | First use | Passed filter | Potential work, ms |
|---|---:|---:|---:|---:|---:|
| Successful library result | 984 | 967 | 641 | 463 | 0.621224 |
| Ordinary closure binding | 503 | 438 | 245 | 89 | 0.184506 |
| Already inlined primitive | 410 | 387 | 313 | 234 | 0.347576 |

Another 170 primitive routes and 216 unresolved applications had no positive eligibility claim. Of 2,283 observed application or direct primitive records, 1,792 had stable returns and 1,199 had a verified first consumer. Among the 786 passing the filter, 341 fed another argument list, 247 a local binding and 198 a branch. The result was 65.6% of matched immediate uses and 34.4% of observed records. These counts do not measure elapsed coverage.

[Exclusions](decision/schema/totals.json) overlap. They include 35 captured environments, 28 mutable pair borrows, 91 changed or uncertain revision windows, 109 events with effects or capture, 81 shared return tails, unresolved callees and opaque, unscheduled or unlinked arguments. The whole trace saw 3,070 mutable borrows, 125 slot writes, 91 group commits and seven new watched syntax cells. A mutable borrow can occur without a semantic write. Read dependencies, precise errors, alias identity, expansion publication and intervening effects remain required even on apparently eligible calls.

The [calls](decision/schema/calls.json) and [sequence table](decision/schema/classes.tsv) keep operand, invocation and delivery costs separate. The algorithm charges each interval to one active owner. For ordinary calls, the entry ends at binding and later delivery begins at the matched result. The intervening body and children retain their own charges. The broader population of all 1,199 immediate uses has 1.658210 ms in potentially relevant work, before any safety filter. For the filtered population, even the entire assigned span including useful execution and required checks was 3.486802 ms (3.377521–3.538811). The remaining parts of those calls cannot be presumed removable.

There were 602, 146, 23, 8 and 7 eligible starting positions with respective uninterrupted eligible chain lengths 1–5. Longer chains can share suffixes. Counts of starting positions are distinct from unique chains. The table's general length column follows immediate links even through an ineligible neighbor. The stricter lengths are in `totals.json`. No suffix cost is added to its predecessor.

The census saw 7,891 scheduler form visits and 177,317 fresh pair constructions. At most 786 pending result-use markers and 2,182 argument and result spine cells are direct candidates at the identified boundaries, including 1,396 argument cells. That is an optimistic structural count. No executable change established their removal. The consumer still needs the value, the procedure may need a real rest tail, and deferred cells can be observable. No credit was given for eliminating useful user forms.

## Exclusive time and uncertainty

Every [selected-clock schema row](decision/schema/ledger-ns.tsv) reconciles in nanoseconds to its own entire benchmark interval. Marker order was replayed against a separate instrumented source with full name and stack metadata. The medians below are independent across the 15 paired observations. Median components need not sum to the median total of 44.754750 ms. No full-census timing contributes to this ledger.

| Exclusive owner | Schema ms | Accounting boundary |
|---|---:|---|
| Dispatch and scheduler | 3.6283 | Remaining handoff, ordinary dispatch and application after subtracting nested entries |
| Operands and binding | 1.3782 | Leaf evaluation, scheduling, ordinary closure and local binding |
| Argument-list construction | 0.2076 | Explicit argument list, adjacent setup and its local cleanup |
| Useful execution | 5.8608 | Library, public code, projection, selected branch work |
| Preparation and guards | 11.5173 | Preparation, recognition, locations, literal and scope checks, guarded primitive routes |
| Protected effect-bearing regions | 11.4951 | Groups, activations, macro, publication and capture, including work inside those regions |
| Decline and fallback | 1.1962 | Residual declined library intervals after other charged children |
| Unassigned | 9.5316 | Other VM work, gaps between hooks, setup, destruction and measurement |

[Detailed phase names](decision/schema/spans-ns.tsv) describe enclosing Rust operations. Some contain mixed costs. The protected row is deliberately larger than the actual time issuing writes. The 10.937 ms exclusive group remainder in this view includes useful computation. The unassigned remainder carries no assumed saving. Allocation and release outside the instrumented list constructors stay with their owner. A [separate interval partition](decision/schema/slot-intervals-ns.tsv) samples one of every 16 operand-buffer cleanups, totaling 0.0795 ms in those sampled intervals. It does not extrapolate sub-clock costs. Its time cannot be added to the first view.

The slot view recorded 1,296 successful procedure returns, 894 under groups, 391 under projection and 11 elsewhere. These already use lexical slots. The [procedure-level view](audit-final/schema/executed-procedures.tsv) attributes nested executions to the innermost active procedure. 344 projected `std/json/reader/default-field` invocations had omitted arguments, 343 returned successfully. All those invocations together measured 0.701079 ms (0.646466–0.727670), including their useful work. One omitted-argument special case has little remaining scope here. The [group partition](decision/schema/group-interior-ns.tsv) includes 5.196 ms owned by child VMs and 2.257 ms by already compiled execution. [VM time by enclosing site](audit-final/schema/vm-exclusive-batch-ms.json) leaves 9.259 ms at outer or unidentified VM sites. Neither number alone establishes a dispatcher bottleneck.

## Savings model

For an optimistic first design, retain all identified useful execution, compilation, guard, fallback, effect and unassigned costs. Consider only the observed dispatch, operand and binding and explicit argument construction time at each filtered boundary. Assume a 2× local speedup for this portion. Charge two incremental checks on every possible entry at the mean measured branch-guard cost, about 45.5 ns per check. Charge an extra ordinary-dispatch transition, about 127 ns, on every rejected first use. These are proxy costs for a hypothetical implementation. Restoring a live stack after suspension can cost more. The model gives no free removal of existing fallback or successful callee work.

| Workload | Filtered / identified first uses per call | Potential work ms | Estimated 2× net ms | Optimistic 4× net ms |
|---|---:|---:|---:|---:|
| [Schema](decision/schema/models.tsv) | 786 / 1,199 | 1.1542 | 0.4155 | 0.7040 |
| [Plain](decision/plain/models.tsv) | 759 / 1,164 | 1.1030 | 0.3940 | 0.6697 |
| [One field](decision/micro/models.tsv) | 76.8 / 105.6 | 0.1145 | 0.0425 | 0.0711 |
| [Notification](decision/notification/models.tsv) | 92 / 119 | 0.1371 | 0.0537 | 0.0880 |

On schema, 0.577119 ms gross less 0.109154 ms in added checks and 0.052497 ms for 413 exits leaves 0.415468 ms. Even a perfect replacement of the identified work with zero overhead would save only 2.72%. These are scenario estimates. The observer overhead is larger than the estimated net benefit, so small rankings are uncertain. A deliberately adverse check adds the largest absolute swapped observer difference (2.247 ms) to the largest measured work for all immediate uses (about 1.685 ms). The resulting 3.932 ms remains below 4.244 ms. This calculation is a sensitivity check, without a statistical confidence claim. Unknown and deferred callers remain a coverage gap.

The one-field benchmark evaluates ten times per batch. Tables here use per-call units. Raw counts, slot procedure times and nanosecond ledgers in the files are per batch. The public call uses a single timed invocation for each other case.

## Ranked alternatives

1. **Measure repeat preparation for the same protected syntax and layout.** The slot view charged a median 4.278 ms (4.225–4.375) across non-overlapping form, procedure and projection lowering plus public region and helper preparation. The result includes required validation. It would take virtually all this time to reach 10%, even before new guard work. The next discriminator is to count repeated inputs at unchanged owner, syntax, expansion and layout versions and bound their exclusive rebuild cost *after* validation. Only a larger coherent path spanning this work and additional repeated construction would currently justify an implementation. Do not reuse live cells or bypass invalidation.
2. Omitted-argument recursive callbacks rank lower. The largest measured projected path already uses slots and its whole execution is under 1 ms.
3. Defer a dispatcher change. The exclusive dispatch row alone is below the screen. The unexplained VM remainder mixes unrelated work. No coherent removable dispatcher sequence was established.

## Evidence and release

[Final decision data](decision), [cross-run audit](audit-final), [observer design](control/design.json), analysis (local only, `consumer-229/decision.py`), ledger (local only, `consumer-229/ledger_final.py`), replay (local only, `consumer-229/replay.py`) and raw archive (local only, `consumer-229/evidence.tar.gz`) are retained. The SHA-256 checksum (local only, `consumer-229/SHA256SUMS`) verified on receipt. The raw archive contains the individual alternating orders, checked timings, observer records, builds, patches, scripts and logs. Use `decision/` and `audit-final/` for the final estimates. Earlier replays exposed an import error, the difference between proof and timed records, address reuse and changing aliases. The stricter audit supersedes their estimates. The original measured pairs were retained. Recording included no changes to guards, writes, exits or the host boundary.

The Studio completed all work and released its lock. No reference, runtime or tooling change was published. Main remained at #229. The M4 Max remained free throughout this diagnostic. Keep the constructor subset for separate verification and keep #227 withheld. The strict Dungeon, correctness duration, prior regressions, complete native/Wasm, CI and other acceptance gates stand.
