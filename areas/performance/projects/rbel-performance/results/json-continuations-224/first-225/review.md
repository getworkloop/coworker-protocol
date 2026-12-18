# M4 repeats after the initial #225 trial

The first M4 run at `e52e39aa` stopped at primary confirmation.
[The original report](report.md) records 8.76% against a 9.36%
floor. Keep the [identical-build control](primary/noise.jsonl),
[screen](primary/screen.jsonl) and [confirmation](primary/confirm.jsonl)
as a failed run. Those process pairs are excluded from the new design.

The [additional repeats](micro-locations/) showed a 10.67% slowdown
on the round trip of 999 against #224 at length 40, and slower
32-item and 16-item list traversals against #213 at lengths 8 and
40 respectively. During those repeats the M4 had background
media and photo analysis activity. No cause is assumed.

The [original dispatch counts](../discovery/arc103-counts.txt) show
390 evaluator steps for the 32-item walk. A general tail call that
tests and then reuses the same field can walk the interior while
leaving the real exit to Bel. The [separate counters](../discovery/arc105-counts.txt)
show 18 steps with that change. The walk still reads each pair.

[New PGO builds on the M4](../w225b/summary.tsv) separate the tail
recurrence, traversal plus recurrence, and all call changes plus
recurrence. Each block includes all 65 cases. The summary includes the focus cases
and siblings beyond 10%. The raw comparisons include
every case. Also check [both larger builds against #213](../frw225b/summary.tsv).
Five controls, five screening pairs and ten new swapped pairs per
executable length keep the same source and executable names.

The larger combination added 6.021 µs (+10.37%) in the ten-value
random case against #224 at length 40 and 959 ns (+11.91%) on
two-list map against #213 at length 8. Drop it. The smaller arm
removes local expression reuse and the private cold constructors
together. Reconsider those separately after a new clean profile.

The surviving traversal and recurrence build reduced the 32-item
walk 89.78–90.13% relative to #224 and 89.14–89.36% relative to
#213. Round-tripping 999 improved 1.98% and 3.54% against #224.
The random workload changed +3.10% and −6.28%, and two-list map
changed −1.18% and −2.32%. Against #213 two-list map changed
+6.11% and +7.12%. Check the smaller append flags on real callers.

The [first eight checks](../w225b/checkTail.jsonl) used an unavailable
function in one expression. All four builds agreed on its error.
[Using three cdr calls](../w225b/checkTailB.jsonl) verifies the
identity of the terminal pair directly. Output order is #224,
recurrence alone, traversal plus recurrence and the larger combination.

Use the documented grouping method once on this new revision, keeping the prior failure. Each new group contains three fresh alternating process pairs. Use the median paired change within each group. Calibrate with five new identical-build groups, then require at least four wins in five screening groups and eight in ten fresh confirmation groups with locations swapped. Both stages must meet the greater of 2% and twice the median absolute grouped A/A change rounded up to 0.01 percentage point. Keep all other inputs, correctness checks, caller review, CI and regression requirements unchanged.
