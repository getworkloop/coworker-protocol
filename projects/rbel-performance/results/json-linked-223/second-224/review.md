# Second linked revision and isolated follow-ups

Do not certify `be468d713265a58d595956fd6a03a32e829fa236`.
The [pipeline report](report.md) and all three repository checks passed.
Independent macro tests and the additional path comparison below prevent
acceptance.

## M4 Max on AC

Against #223, screening gave +46.88% (5/5). The ten fresh confirmations
all favored the candidate, with 90.754 ms and 48.039 ms as the marginal
medians. Paired medians saved 42.2911 ms or 47.24%, above the 5.77% floor.
Plain decoding improved 46.72%, notification 47.87% and one field 27.71%.
See [raw pairs](primary), the [summary](summary.json) and [suite](suite.txt).

The native suite took 89.93 seconds against 89.40 for #223. There were
201 targeted tests, 92 focused and four disabled controls. We compared all
62 additional inputs across native #223, native candidate and candidate Wasm.
The original checked Wasm response also passed. The 130 workloads kept
their previously met targets.

The initial repeat on #223 found no material slowdown. The early narration
recheck was 6.52% faster. Frozen #213 first-row lookup added 188 ns
both early (+24.34%) and in the final repeat (+26.55%). Repeating 8,000
actual public first-row lookups saved 404 µs on the frozen comparison
(−15.73%) and added 36 µs (+1.66%) on the current comparison.
None of the 34 callers per reference exceeded both limits. The populated scope caller added
8 µs (+0.63%) versus #223 and 84 µs (+7.05%) versus #213.
See [callers](callers), [sort](sortcall), [text](textcall),
[branches](choicecall) and [location controls](locations).

## Additional paired investigation

All comparisons kept the intact microbenchmark document and both
implementations at the same path length. Each length had five A/A,
five screening and ten location-swapped pairs. On the [first comparison](micro-locations),
narration added 5.17 µs (+19.13%) at length 8 and 0.56 µs (+1.90%)
at length 40 versus #223. Prefix append also rose at length 8 by
3.13 µs (+10.17%). Against frozen #213, narration rose 9.01% and
7.29%. None of the original readings was replaced.

[Separate builds](isolate224/plan.json) against #223 isolated the effect.
The earlier binary is this revision. The other arms all include the
additional live checks and ordinary first-expansion fallback described
below. Bounded and dispatch have one family each. Linked includes both
and the recursive arithmetic. See the [paired deltas](isolate224/summary.tsv)
and samples in the adjacent directories. The table uses percentage
changes in duration. Positive numbers are slower.

| Arm | Narration 8 | Narration 40 | Push 8 | Push 40 |
| --- | ---: | ---: | ---: | ---: |
| Earlier | +15.38% | −7.51% | −7.03% | −5.11% |
| Bounded | −3.32% | −9.60% | +204.79% | +203.11% |
| Dispatch | −0.38% | −10.91% | +179.68% | +168.53% |
| Linked | +0.17% | −12.46% | +180.46% | +182.86% |

The linked arm added 2.906 ms and 2.843 ms per eight-item list built
with `push`, with ten slower pairs in each cohort. The corresponding
`set` program was 7.90% and 10.92% faster. Reject the fallback even
though the narration and prefix checks cleared on this build.

## Shared transformers

In the [extra tests](live.txt), plain is clean #223 plus the named tests
and second is the draft plus those tests. We changed the private
conditional through a peer, followed the start and completion of
constructor calls under profiling, and passed the actual registered
transformer to a second evaluator. The tests exercise shared language
values inside the runtime. The external JSON interface was unchanged.

The source guard alone missed a peer replacing a private conditional
at the same revision. The compiled path also returned no profiler
rows for the `atomic` constructor, where ordinary execution reported
six distinct routines. Declining on displacement or observation fixed
both. Calling the shared transformer later revealed the missing first
expansion even when no displacement occurred before the owner's call.
Allowing the ordinary first invocation fixed that symptom on both builds.
A separate test after two calls showed a later helper could still see
a different result. The helper returned a different variable name
from the ordinary `rbel/arguments`. Reject this version independently
of the material push slowdown.

The first Studio attempt to test the fallback on #223 checked the
wrong intermediate tree and stopped that arm before compilation.
The later fresh checked builds passed all 11 targeted checks on #223
with the fallback, and 207 with the linked changes. See [Studio rows](../discovery/arc93-summary.tsv).
The linked trial saved 43.54% versus #223, while the fallback itself
cost 3.12% on #223 and 5.69% on top of the earlier linked code.
These are discovery results on the Studio only.

## Later M4 isolation

Calling the actual private transformer on the certified operands
passed the 15 focused checks on its own and 27 with later call
handling. The [native build comparisons](pub224run/summary.tsv) still
showed +22.47% (+349.0 µs) and +20.38% (+312.0 µs) on push. Adding
the independent cold call experiments left +11.65% (+183.3 µs) and
+12.59% (+193.9 µs). Reject both.

The next experiment compiled the checked private pattern and backquote
sites, using the real expansion continuation, original operands and
same-epoch immediate targets. Compare [all matched locations](site224run/summary.tsv).
On the sites arm the push changes were +2.60% and +0.04%. Narration
fell 0.73% and 10.56%. The eight-item Bel append change was +146 ns
and +229.5 ns. Keep the 8,000-call public workload for acceptance.
There were no material flags on either repeat of the sites arm.
The separate calls arm flagged integer addition (+542 ns) and
32-item traversal (+1,292 ns) at length 8. With traversal added,
the group still flagged 32-item traversal at length 40 (+13.91%,
+1,569.5 ns). Keep both out of the proposed build.

The [earlier component study](../discovery/arc96-summary.tsv) used the
rejected first-invocation fallback on the Studio. Cold calls improved
the full response 2.69%, continuations 9.56% and both together 12.78%.
A further experiment that kept 21,939 transfers inside the loop lost
0.50% and all five pairs directly against both. Drop that experiment.

## Primitive dispatch after sharing

A later peer calling a shared primitive dispatcher returned a wrong
value on #223 and both versions above. Both ordinary calls and the
frame checks passed. The corrected control list now includes the
actual dispatcher conditions and frame targets. The checks in
[live.txt](live.txt) include the failure on the earlier build and
the successful separate rerun. No mismatch remained in the three
atomic histories. The wider diagnostic compares internal work,
including evaluator routines avoided by the existing template
compiler. Those internal call sets are not generally identical.
The final corrected version requires separate full verification.
