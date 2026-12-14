# Why the accepted batch includes shared predicate edits

The [first attempt](../first-head/README.md) failed the regression check.
A second head at f81cfbe3 passed the runner and CI. Its [checked
response](response.jsonl) improved by 18.16%. Both previous flags
cleared in the [micro](earlier-micro.jsonl) and [nano](earlier-nano.jsonl)
checks. The supplemental micro comparison showed a new 13.28% slowdown
on bel-append-eight in seven of ten pairs, after a tie in the suite.

An additional public case failed on both 371ce045 and f81cfbe3. In an
initialized evaluator evaluate (first 1 '(a b)). Use a second evaluator
to replace the body of the first evaluator's whole closure with nil.
The first evaluator should return mistype in its error handler. The
optimization incorrectly accepted the argument. The original evaluator
also reused its predicate after declining the traversal.

The [isolated check](guard.jsonl) on 371ce045 with only the shared
write guard passed this public case. The cost on `no-pgo` M4 Max
builds was 2.95% in five slower one-character pairs. All nine micro
cases were 0.34% to 4.12% slower. These are discovery measurements.

The first combined loop and traversal guard at 3ec9be3e failed
three of 79 focused tests and the same three of 498 in CI.
After an in-place edit and exact restoration, legitimate library
calls were still declined. A simpler design treating all local edits
as safe after reattachment failed to detect a predicate left changed.
The replacement checks exact restoration before reattachment.
A further test found invalid bootstrap argument list when reattaching
after a different evaluator edited the definition. The fix expires
the original image assumptions. The same public case now returns
mistype in both evaluators' edit scenarios.

For ab53d8b3 on an M2 Max, the [control](studio-noise.jsonl)
and [five pairs](studio-trial.jsonl) showed gains of 54.51% on
one character and 90.72% on 113 characters. Both won five pairs.
The [complete response](studio-response.jsonl) gained 63.29% in
three pairs. These are separate from the M4 Max reference numbers.

## Repeated lookup regression

On the M4 Max, ab53d8b3 passed both string lengths in all five
screening and ten confirmation pairs. The checked response took
892.610 ms. The [report](ab53d8b3-report.md) still blocked the
merge. In the [full suite](ab53d8b3-suite.txt) public-get-last-id
tied. The [micro repeat](ab53d8b3-benchmark-0-micro.jsonl) found
a 12.87% regression with eight losses. The default case lost
nine pairs by 8.47%. The next revision borrows pair heads in
compiled identity tests and live association walks.

## Borrowed pair heads

Compare matching `no-pgo` builds on the M2 Max. All 41 selected
tests passed. The [control pairs](borrow-aa.jsonl) set a high
18.75% discovery threshold. Five [comparisons](borrow-trial.jsonl)
with the prior implementation gained 10.00% on public-get-last-id
and 5.42% on public-get-last-default. Both won all five pairs but
neither establishes a standalone speedup. The relevant question for
acceptance is whether the regression still repeats on the M4 Max.
Relative to the #211 build, the [complete response](borrow-response.jsonl)
improved 63.66% in three pairs on the M2 Max. The arithmetic, scope
and later callback trials are excluded from this comparison.

See the [separate append investigation](append.md) for the conflicting suite and supplemental readings on 3168d1da and both path assignments.
