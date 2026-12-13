# RBel after-work report · JSON decoding, second pass

December 12, 2026 · 1:46–9:30 pm Eastern · [`2128b04e` through `69f518f3`](https://github.com/getworkloop/coworker-protocol/compare/2128b04e...69f518f3) · [Previous report](after-work-report-2026-12-12.md)

**The complete response with its schema fell from 2,468.490 ms to 141.649 ms
on clean merged main.** That saves 2,326.841 ms per decode, a **17.43×
speedup** and a **94.26% reduction** in latency. Five of the nine original
JSON cases now meet their targets. At the start, none did.

We closed this effort after seven runtime merges and one verification
merge. [#212](results/json-typed-traversal/README.md) crossed one second
and accounted for about 64% of the total time saved between snapshots.
The 100 ms, 10 ms and 1 ms checkpoints remain open. Reaching 100 ms
requires another 41.649 ms, or 29.4% of the current time. Reaching 1 ms
requires a further 141.65× speedup.

## What changed for callers

These are five-sample medians in milliseconds on the same M4 Max
with the pinned Rust 1.100.0 toolchain and profile-guided native builds.
The [sample table](results/json-decode-2026-12-12/samples.tsv) includes
each reading, range, machine and merged commit. The nine original cases
appear first. The full response is a separate goal.

| Warm public decode | Start · #210 | Finish · #219 | Target |
| --- | ---: | ---: | ---: |
| Empty object with schema | 1.291 | **0.735** | <1 |
| `true` | 1.796 | **0.647** | <1 |
| `true` with Boolean schema | 2.178 | **0.899** | <1 |
| One-character string | 7.420 | **0.831** | <1 |
| Eight-character string | 13.366 | **0.835** | <1 |
| One Boolean field | 12.212 | 2.539 | <1 |
| One field with object schema | 12.716 | 2.922 | <1 |
| One field with property schema | 13.768 | 3.466 | <1 |
| Notification | 82.275 | 6.238 | ≤1 |
| Full response without schema | 2,431.203 | 141.105 | Control |
| **Full response with schema** | **2,468.490** | **141.649** | **≤1** |

We timed [`std/json/decode` on the complete response](benchmarks/thread-start.rbel.md)
with an initialized evaluator, prepared input and prepared schema. The
1,785 bytes include the final newline. Each run checked the entire result.
The final schema readings ranged from 140.660 to 148.094 ms. Transport,
startup, encoding and live integration were outside the measurement.

The [previous pass](after-work-report-2026-12-12.md) ended at 2,445.001 ms
on #209. We started this comparison with a fresh run after the
[#210 verification change](https://github.com/getworkloop/coworker-protocol/pull/210).
The public JSON code, benchmark expressions and host operation set stayed
the same throughout this pass.

## Where the time went

| Merge | Main change | Clean main, ms | Original targets met |
| --- | --- | ---: | ---: |
| #210 · `2128b04e` | Starting reference | 2,468.490 | 0/9 |
| [#211](results/json-handoff/README.md) · `371ce045` | Hand typed arguments to the next call without rebuilding the argument list | 2,372.256 | 0/9 |
| [#212](results/json-typed-traversal/README.md) · `1c0f33b3` | Compile checked traversals and local loops across repeated calls | 892.735 | 0/9 |
| [#213](results/json-pending/README.md) · `31fdaf43` | Compile countdowns and combine pending integer additions | 620.194 | 0/9 |
| [#214](results/json-scope-guards/README.md) · `a3f7b9a9` | Reuse guarded loop predicates and reduce lexical scope work | 370.399 | 3/9 |
| [#215](results/json-branch-operands/tooling-baseline/README.md) · `07ff4846` | Check absolute regression cost and caller impact | 366.950 | 3/9 |
| [#217](results/json-payload-scans/README.md) · `d04264b5` | Avoid repeated scans while preserving the original list tails | 242.042 | 4/9 |
| [#218](results/json-call-processing/README.md) · `ca404a11` | Reduce repeated function application, stack and expression work | 170.745 | 5/9 |
| [#219](https://github.com/getworkloop/coworker-protocol/pull/219) · `69f518f3` | Compile list traversals while preserving every local assignment in order | 141.649 | 5/9 |

These are separate clean builds. We assign no runtime gain to #215.
In the [paired verification of #219](results/json-decode-2026-12-12/verification-219.json),
the candidate won all five screening pairs and all ten fresh confirmation
pairs after swapping executable locations. The paired median saving was
15.96%. After the merge, the Git tree matched the verified candidate.
We reused its full suite, rebuilt main and took 305 fresh measurements
across 61 cases.

## What held up under review

The [130-workload suite](results/json-decode-2026-12-12/suite-219.txt)
moved from **107 to 115 targets met**. Two other cases finished inside
their reporting buffers and 13 exceeded their limits. No previously met target
was lost. Outside decoding, integer round-trip 999 and two graph resource
lock-error cases reached target. The single-byte file read moved into
its buffer and still misses its target.

The final full correctness run passed in 87.46 seconds. Verification
included 87 focused Rust tests, four checks with compilation disabled,
29 examples, 35 native command comparisons, 11 terminal submissions and
65 comparisons across both native builds and Wasm. [All three CI jobs](https://github.com/getworkloop/coworker-protocol/actions/runs/49050287790)
passed. An earlier [supplemental count-of-600 check](results/json-pending/count-check.md)
timed out with compilation disabled on both revisions and remains inconclusive.

**A small lookup regression remains visible.** On #219, the first-row
lookup took 146 ns more per call (+17.45%) against #218 and 83 ns more
(+10.03%) against frozen #213. Ten paired replays of 8,000 lookups
improved by 1.93% and 16.64% respectively. The [regression policy](experiment-protocol.md#material-regression-policy)
keeps the 10% recheck trigger, blocks repeated increases above 10% that
also cost at least 500 ns per operation, and separately blocks caller
harm or lost targets.

**Shared state ruled out some fast changes.** We closed [#216](results/json-branch-operands/README.md)
after live edits changed results. Its second revision also added
[7,875 ns (+10.68%)](results/json-branch-operands/second-head/README.md)
to request-ID printing against #213. An early procedure and predicate
scan combination saved about 35% in discovery but changed what one
evaluator observed after another edited shared syntax. We discarded
those results as candidates for release.

## How the work ran

We ran [125 distinct five-pair discovery screens](results/json-decode-2026-12-12/screens.tsv).
Of these, 116 ran on the M2 Max Studio and nine on the M4 Max. **79
cleared their initial timing threshold.** This count includes individual
parts, combinations and revisions. It excludes duplicate archives and
builds that failed before timing. Correctness checks and the measured
contribution of each part determined which changes advanced.

Up to three agents explored separate changes while one coordinator
managed acceptance. Each machine ran one timing job at a time. The
[independent review after five merges](experiment-log.md#december-12-apply-the-material-regression-rule-and-review-five-merges)
found no blocker and recommended reducing repeated evaluator calls and
suffix scans.

Over 7 hours 44 minutes, the full response improved by **301 ms per
elapsed hour**, compared with about 65 ms per hour in the previous pass.
That includes failed trials, builds, review and work after the final merge.
We did not separately measure active engineering hours. The seven accepted
runtime candidates took a median 13.9 minutes each in the verification
runner, excluding discovery, CI wait and the post-merge refresh.

## What remains

The final full response took only 0.544 ms longer with its schema than
without it, well inside the spread of the five readings. The best
evidence points to work shared by both calls. In a [separate diagnostic
on #218](results/json-local-traversal/discovery/README.md), parsing alone
took 150.991 ms of a 170.708 ms full call. Converting a prepared node
took 17.896 ms. Those phases need fresh measurements before attributing
the remaining cost on #219.

- **Open correctness issue.** A separate [two-iteration
  `while` probe](results/json-decode-2026-12-12/while-order.rs.txt)
  recorded two writes where the control recorded four on both #218
  and #219. When another evaluator first ran a shared template with
  a different primitive binding, two subsequent calls returned different
  answers. The [isolated correction](results/json-decode-2026-12-12/while-order.tsv)
  matched the control and remains unmerged. To reproduce, append the
  probe to `coworkers/rbel-bootstrap/base.rs` in a separate test checkout,
  build with `--test` and run the `order_while_peer` test.
- **Unmerged compiler work.** The revised procedure and predicate scan
  combination matched 455 recorded histories. The cursor-loop follow-up
  also matched 100 additional exit cases. The outer-procedure version
  differed in 10 of those 100, all for two string-node inputs across
  five starting states. Those differences in cached evaluator state
  need investigation. No corrected variant completed performance
  verification or entered the merged results.
- **Separate Studio reference.** When the laptop could no longer stay
  on AC, we established an independent M2 Max Studio series. Clean #219
  took **153.571 ms** with schema and **153.559 ms** without it.
  Four of nine original targets passed. The Boolean with schema took
  1.031 ms. The already-running frozen #213 reference finished after
  the cutoff at 9:35 pm, with a median of 679.686 ms with schema.
  Both Studio references passed correctness and completed all 130
  benchmarks. We kept power checks enabled and all timings separate
  by machine. We stopped the queue
  before the next experiment began. The proposed runner with parallel
  build preparation has no measured speedup from this pass.

The highest-value follow-up would be to reproduce the two-write
discrepancy first, then measure the corrected cursor and procedure
paths separately against the same clean reference. Keep the complete
public call as the decision metric. The 1 ms goal and four remaining
M4 Max decode cases stay open on the [roadmap](roadmap.md#1-json-decoding).
