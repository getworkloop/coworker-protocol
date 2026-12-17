# Shared private expansions on 5135e1a

Reject this run. The guard resolved the case and projection errors
and survived reattachment. All three required CI jobs passed, but a
different row in the repeated micro document blocked acceptance.

## M4 Max PGO against #222 and #213

[Ten confirmation pairs](primary/confirm.jsonl) give a 12.684% gain
and a 12.598 ms median paired saving on the full public response.
The trial median was 87.974 ms. Plain decode gained 12.54%. No
previously met target was lost. See the [report](report.md) and
[five-sample suite](suite.txt).

The [repeat of the complete micro document](repeat/0/pairs.jsonl)
includes a new loss on character deduplication, 583 ns per call
and 11.28%, with eight slower pairs out of ten. The original suite
medians were 5.584 and 6.000 µs. A separate ten-pair comparison of
[1,000 calls](textcall/workloads.rbel.md) added 91.5 µs against
[#222](textcall/base222/repeat-totals.json), 2.15%. It saved 890.5 µs
against [#213](textcall/base213/repeat-totals.json), 16.95%. The
longer replay cannot replace the prescribed document repeat.

Against #213, 8,000 captured fixed calls cost 60 µs more, 10.88%,
and 8,000 uncaptured rest calls cost 96 µs more, 13.35%. Against
#222 the increases were 12 µs and 4 µs. The new trial should reduce
the cost of returning an atom from a closure. Stop the other caller
and supplemental parity work on this rejected build and start again
on the next revision.

## Additional correctness investigation

A second evaluator can populate a private static expansion with the
same descriptor and a different transformer. The ordinary path saw
the change, but the shortcuts for quasiquotation, conjunction and
image binding skipped it. These failures also occur on #222. Retain
each example as a regression test. Refusing every compiled call on a
foreign fill was too broad. It masked a pending expansion one write
ahead. Guard the affected operations and generated transformers,
including the let transformer reached through an alias. Check both
the current revision and changes one and two writes ahead.
