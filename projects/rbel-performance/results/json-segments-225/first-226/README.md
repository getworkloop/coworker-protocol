# First linked build withheld

The [initial M4 report](report.md) covers `f8f9b1422be045205a8d857e35ada3c82f507310`
against `5a6a409d6f8260f34880e630ec2b98c9e29b64db` (#225).
The primary passed the 2.68% floor with 5/5 and 10/10 groups,
saving 9.3101 ms (24.19%) on the complete response. All 130 workloads
retained their targets. The local pipeline passed before the additional
checks below. These samples do not count toward acceptance of a repair.

## Costs still visible

The first-row lookup added 187.5 ns and the direct end test added
16 ns against #213. Across 8,000 end tests the latter added 164 µs
(14.86%). With 1,000 public maps of one or eight elements the total
increases were 199.5 µs (6.97%) and 983.5 µs (6.43%). Both prepared
maps improved by over 7%. Left and right folds improved by over 22%.
All 49 repeats stayed below the combined material threshold against #225.

The shorter [branch location](locations/base213/8/repeat-totals.json)
flagged a second issue against #213. A thousand lookups cost 34 µs more
(11.70%). The [longer path](locations/base213/40/repeat-totals.json)
added 21 µs (7.00%). Both locations stayed below the combined threshold
against #225. Retain both comparisons. Repeat against both references
after repairing the evaluator.

## Reproducing the semantic failure

An independent macro-constructor trial called the real `while` transformer
with `((conditional x) (f y))`, reattached the bundled compiler, called
`uvar` twice, then called the transformer again. The control with the
binding template removed reported `invalid bootstrap argument list`.
The constructor shortcut masked that failure. Neither the new constructor
nor a source edit was necessary to reproduce it.

In a fresh document evaluator, evaluate `(while nil (err 'unreachable))`
and `(if nil 'wrong t 'selected)`. Expect nil and selected. Invoke
`activate_bundled_compiler(false)` on the same evaluator and repeat.
The public loop then failed with `Bel evaluator: invalid bootstrap argument list`.
We also reproduced it with `(while nil (f y))` before the fix on #225,
the linked build and the constructor trial. A fresh image load and the
REPL reload control both succeeded.

The conditional handler survived reattachment. Its replacement literal
pool omitted the original parameter and body cells for a pending function.
The real continuation supplied three arguments to an empty parameter list.
Read both cells from the authenticated handler each time the pool is built.
The new tests cover the public loop, an ordinary `letu` expansion and exact
source identity. The identity assertion is specific to compiled mode.
An extended instrumented compiler-disabled trace timed out at 240 s per
arm and contributes no pass. The focused disabled checks ran separately.

See [focused checks](reattachment.tsv) and the [separate M4 comparisons](isolation/summary.tsv).
The latter use five control pairs, five screening pairs and ten fresh
swapped pairs. Each pair measures one complete checked benchmark per arm.
A positive change in these tables means added time. Only the later full
acceptance run can qualify a revision.

## Reading the discovery comparisons

`base225` and `base213` are the two clean M4 references. `fixed` adds
the repair to #225. `linked` adds the cross-function compilation and
shared stack walks to that repair. `guard` also declines the scan when
its required captures are absent. These M4 binaries used the same
optimized build. The [build records](isolation/builds.tsv) identify
the revisions, runtime trees, executables and documents for the
[raw pairs](isolation/pairs.tsv). Control compares two baseline copies.

The reattachment table lists `pre` and `before` for tests without a repair.
The M4 trial and Studio linked arms include both the repair and linked
calls. The Studio late arm adds the separate constructor experiment.
The earlier failing replay passed after the repair. That extra compiler
experiment remains outside this candidate. In disabled mode the two
observable behavior tests run and the plan identity check returns early.
