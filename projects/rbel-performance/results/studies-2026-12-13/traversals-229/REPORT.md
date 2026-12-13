# Recursive traversals on #229 · offline Studio assessment

**Hold implementation.** The 14.771 ms inclusive window reproduces. It supplies no defensible 10% net case. The identifiable dispatch savings are tiny. Even deleting every interval in a much more generous dispatch and setup estimate would give 2.674 ms gross, leaving 1.682 ms to find before costs. Mixed work could change the conclusion for a broader compiler. The saved clocks cannot establish that saving. I would drop dispatch fusion alone and stop here.

This is an offline calculation on the retained M2 Max Studio standard build. No new measurements, builds, profiles, acceptance runs, branch lookups or changes to a candidate. Main, the Studio and the M4 Max remained released. The earlier compilation/validation direction stays closed and #227 and 0d910f6a stay withheld.

## Data and checks

The immutable input is consumer-229/evidence.tar.gz (local only, `consumer-229/evidence.tar.gz`), SHA-256 `6f3853ed6ef7fdc370400d215df89a543b799075022b7c2ce9811670f8fda54f`. This directory holds extracted copies and private analysis. Revision `b6f76fd2c2b6ac91516026a56b79107ad4d33901`, tree `b3a20ed8cff2811f7ed6e5c550108a44dca8ed51`, runtime tree `5734425753307917cade84d2f8687b710020bd8b`. Only immutable Git objects were read. I checked the four archived binary hashes, diagnostic patch hashes, environments, benchmark documents and sanitized 1,785-byte fixture. The JSON contains 7 objects, 61 properties, 7 arrays with 3 items in total, 51 atoms and no duplicate keys. This successful input gives no coverage of duplicate or error paths.

The saved schema, plain, one-field and notification equality forms and expected values match the pinned documents. Clean and each probe returned the same two truth values. Separate instrumented checks recorded a proof for every operation, including the ten-call batch. The small controls have identical archived library reassignment warnings across builds. Timed records omit the separate proof work. See [checks](alignment/verified.tsv), [control](raw/control/record.json) and [fixture census](support/fixture.json).

## Boundaries and clocks

I reconstructed the calls from raw records before using prior exclusions. An identity combines the benchmark operation, VM instance, ordered application, named live target, argument origin, arity and ordinary binding. Within one process the target, parameter and environment identities agree per target. Names come from the recorded live registration, including the default aliases. I matched the caller stack and previous results at application and binding, then took the first actual `.state` on that VM with the saved stack and a nonempty result whose tail is the saved prior results. The result head also matches the preceding state. A raw address alone never identifies a call across records. Shared returns remain ambiguous.

Sparse times run from the aligned `apply` frame immediately after `.apply` and its revision marker up to the returning state, excluding the consumer. Half-open intervals are merged on each trace, summed, divided by completed calls, then summarized across traces. All 15 schema detailed records agree on these zero-based ordinals and endpoints.

| Application | Sparse start | Return | Median ms | Forms | Allocated pairs |
|---:|---:|---:|---:|---:|---:|
| 82 | 3141 | 3926 | 0.450 | 76 | 1,766 |
| 832 | 27102 | 27887 | 0.380 | 76 | 1,587 |
| 972 | 32292 | 35360 | 2.613 | 205 | 4,887 |
| 1238 | 39531 | 40316 | 0.472 | 76 | 1,947 |
| 1335 | 42631 | 43416 | 0.397 | 76 | 1,649 |
| 1411 | 45056 | 46900 | 1.303 | 145 | 3,227 |
| 1516 | 47300 | 48412 | 0.699 | 109 | 2,231 |
| 1613 | 49969 | 71348 | 8.378 | 2,564 | 31,050 |

The seven one-argument `std/json/last-fields` calls return before the next operand. The next state stacks a new head on the returned spine, then the combined arguments are consumed. The two-argument outer `std/json/reader/default-node-value` result enters a local binding directly. Starting at argument construction gives 14.776 ms. Starting at the first body anchor after binding gives 14.572 ms. Extending through the next consumer marker gives 14.776 ms. The 16 three-argument recursive node applications are inside the outer window. Their union of 7.723 ms adds zero to it. Three share a return with another producer, so they receive no individual credit.

Across all applications I combined my cross-record instability flags with both archived exclusion sets. This disqualifies 120/2,283 schema, 138/2,256 plain, 24/1,710 one-field batch and 3/213 notification ordinals before further safety checks. A separate shared-return check still applies. The plain outer node at ordinal 1589 shares state 70640 with 1571–1574 in `codex-thread-start-decode-plain-69051.tsv`. Reuse or tail sharing cannot be resolved. I excluded that root across the entire plain comparison. No similar root issue occurs elsewhere.

The complete ordered detailed labels and per-event allocation and mutable-borrow counters agree across each set of 15 records. All sparse sequences match exactly, including closes and state anchors. Schema has 71,376 sparse anchors. The slot observer has 95,061 common anchors after accounting for sampled cleanup, lowering and marker differences. It timestamps dispatch but lacks the return state. Using the neighboring common anchors on either side gives lower and upper median unions of 15.097 and 15.117 ms **on that observer only**. The difference from sparse is credible given overhead. I never add times from different clocks. The sparse observer has no pointer payload, so correspondence rests on the full ordered event match.

| Workload | Matched clean ms | Fields ms | Outer node ms | Union ms, observed range | Sparse overhead |
|---|---:|---:|---:|---:|---:|
| Schema | 43.462 | 6.368 | 8.378 | 14.771 (14.464–14.938) | +2.91% |
| Plain | 43.126 | 6.355 | 8.384 uncertain | 14.754 (14.533–15.734) uncertain | +2.82% |
| One field | 2.186 | 0.379 | 0.664 | 1.043 (1.019–1.057) | +4.06% |
| Notification | 3.383 | 0.791 | 1.215 | 2.018 (1.981–2.077) | +2.68% |

Only 6.355 ms (6.274–6.821) is stable in plain. One-field contains 20 windows over 10 operations per trace. Notification has three windows. Each column is summarized independently. Ranges are empirical extrema.

Schema's 15 paired clean observations span 43.292–44.161 ms, yielding a 4.346 ms screen at the median. The separate original clean median was 42.437 ms. The sparse observed full median was 44.755 ms. Paired overhead was +1.272 ms (0.263–2.247), compared with +38.03% for detailed and +4.42% for slots. The archived clean A/A median difference was 0.148 ms in magnitude. I use detailed for identification and counts only. The first five and swapped ten sparse union medians were 14.600 and 14.793 ms. AB and BA medians were 14.750 and 14.789 ms. The swapped clean median alone gives a 4.354 ms screen. None of the decisions depend on pooling the placements.

## What a general traversal compiler could remove

I screened a single idea. Keep a traversal's live evaluator state across known ordinary call and return edges. Specialize only the dispatch to the existing binder when the target, operands, source, expansion history, dynamic environment, continuation and exact consumer are proved. A failed check must hand back the live state at that point. No host implementation of object lookup or traversal is assumed.

In the schema union there are 3,327 form evaluations out of 7,891 full-call forms, 48,344 of 177,317 pair allocations, 956 future consumptions and 258 ordinary bindings. These are event counts. The seven fields windows contain 763 forms, 17,294 allocations and all 244 mutable borrows. Every one shows three distinct sampled revision tuples. The node window contains 2,564 forms, 31,050 allocations and a single sampled revision tuple. Other effects remain possible there. There are 117 macro and 42 capture-frame entries across the union. The node window already executes 344 compiled field and 75 compiled node procedures. The 17 ordinary node applications and these compiled executions are distinct observations.

The 764 argument-list frames contain 1,419 operand cells plus 572 machine cells, checked frame by frame against operand counts. The allocation counter records neither lifetime nor escape. Preserving the original argument list through helper checks is necessary unless the same observations can be proved with a different representation. No pair is proved disposable by this trace.

**Conservative edge screen.** I intersected independently stable identities with the prior immediate-consumer checks for aliases, origin, argument scheduling, capture, effects, mutations and revision history. Only 42 ordinary calls pass, all to the field accessor. Ten feed further arguments. The 32 direct locals offer up to 32 consumer forms and 64 operand cells to investigate. Each first took a helper decline. I retain that helper invocation, the actual binding, result and local behavior. No recursive edge is proved safe end to end. The only narrowly separable work is the post-check ordinary dispatch step, at most **0.00554 ms** (0.00529–0.00579) for those 32 calls, even if erased entirely. Including the neighboring dispatch gap and whole argument-list frame would yield just 0.01058 ms. Both include work that may still be needed. No positive net saving or temporary pair deletion is established.

**Generous sensitivity check.** For each adjacent sparse interval I charged time to the deepest active frame exactly once. I also classified otherwise unassigned intervals from their detailed events. Erasing all handoff, apply, ordinary, leaf, schedule, closure-bind, local, local-bind and argument-list time gives 2.121 ms. Including gaps containing only completed-plan dispatch, future probes, cleanup, application and revision markers gives **2.674 ms** (2.637–2.732, paired median 6.13%). This deliberately overstates what can disappear. It includes required operations, uncertain identities and guarded work. This ceiling applies only to the selected intervals on this clock. Adding even complete, body and the entire mixed operation frame would give 3.839 ms (maximum 3.902). Uniformly scaling the main screen by paired clean/observed time gives 2.602 ms. Nonuniform probe distortion is unknown.

**Charges.** To test sensitivity I priced extra transitions using same-trace exclusive time per invocation. The compiler costs are unknown. One short branch check per root and ordinary entry costs 0.0128 ms. A recheck at each macro/capture boundary and qualified return costs 0.0092 ms. One argument list and binding per root for materialization costs 0.0045 ms. One extra ordinary dispatch on each of 226 unqualified edges costs 0.0306 ms. One apply step per root exit costs 0.0012 ms. Current fallback work stays in place. Per-trace total is 0.0582 ms (0.0561–0.0599). Checking each mutable borrow as well adds 0.0117 ms. Real invalidations, cold compilation, escaping frames, reentry and uncommon exits are unpriced beyond this illustration.

The narrow dispatch case models a **0.053 ms loss**, too small to resolve as a speed change. Even its gross amount with zero added cost misses the screen. Applying the same small charge to the generous screen leaves **2.616 ms** (2.579–2.672, paired 6.00%). This scenario favors the compiler. The screen is short by 1.740 ms after charges. No overhead or A/A adjustment turns an inclusive window into a measured saving.

## What remains unresolved

The 3.471 ms exclusive fast frame includes mixed work under map (1.767 ms), get (0.708 ms), spa (0.425 ms) and unnamed targets. The 1.810 ms project frame includes existing compiled work. I give neither a savings credit. Another 2.763 ms sits in mixed gaps. Of that, 315 gaps containing bootstrap fallback account for 2.383 ms. They include actual construction, binding, source and macro handling, anonymous calls and transfers. Charging every mixed gap as free would make 5.434 ms gross. The generous case would require about 63% of those mixed gaps to disappear if they alone supplied the remainder. The clocks do not separate required work from avoidable transfers there.

At pinned `areas/rbel/stdlib/json/json.rbel.md` lines 512–529 the reverse and forward scans preserve last value with first-key order. Lines 609–635 handle schema mismatch, number rules, recursive callbacks, required properties and conversion. `areas/rbel/stdlib.rbel.md` lines 26–28 distinguish an absent field from a present nil value. Live tail and alias edits, lookup order, binding and capture, callback count, expansion changes, source attribution, continuations, effects and precise error order must survive every transition and exit. No replay of already evaluated arguments or committed work is allowed. These records do not test altered definitions, exceptional exits or native/Wasm parity.

**Smallest missing measurement.** A matched low-overhead Studio observation inside the 315 schema gaps containing bootstrap fallback, with stable activation and return tokens. Split exclusive frame setup, dispatch and retirement from real binding, construction, checks, effects, nested evaluation and callbacks. Identify which temporary cells remain private until consumed or must materialize on exit. Compare the resulting guarded, eligible time against the remaining budget on that same clock and check observer cost. No further run was made.

## Evidence map

- [Boundary audit](audit-b/schema/raw-roots.tsv), [plain ambiguity](audit-b/plain/differences.json), [all schema applications](results/schema/applications.tsv) and [revision windows](support/revision-windows.tsv).
- [Detailed alignment](alignment/schema/detailed-identity.tsv), [slot brackets](alignment/schema/slot-alignment.tsv), [paired observers](results/schema/observers.tsv) and [per-window raw times](results/schema/sparse-individual.tsv).
- [Each sparse union and proxy](results/schema/sparse-by-trace.tsv), [exclusive intervals by phase](results/schema/phase-summary.tsv), [counts](results/schema/census-batch.tsv), [qualified edges](results/schema/local-edges.tsv), [dispatch-only sensitivity](support/strict.tsv), [fast targets](support/fast-summary.tsv) and [fallback names](results/schema/fallback-names.tsv).
- Individual summaries for [schema](results/schema/summary.json), [plain](results/plain/summary.json), [one field](results/micro/summary.json) and [notification](results/notification/summary.json). All four directories contain the corresponding raw and normalized ledgers. Plain `union` is sensitivity only. Its `stable` entries exclude the node.
- Offline analysis files in this directory are `windows_final.py`, `verify_saved.py`, `ledger.py`, `account.py` and `support.py`. The earlier audit-a pass left consumer tracking open too long after return. Audit-b closes it on the first correct transition and is used throughout. All evidence files remain private.
