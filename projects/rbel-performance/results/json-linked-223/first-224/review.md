# Rejected first linked build

[First measurements](report.md)
of 2814b0b6 on M4 Max AC improved full decoding by 47.21% and plain
by 47.24%. Ten of ten confirmation pairs won. Correctness and CI
passed, but the repeat after sorting by length flagged a sibling
case. Formatting a prepared multiline narration added 4.375 µs
(+15.60%). This blocks the candidate. Replays of the same document
at matched directory lengths 8 and 40 showed +9.62% and −8.16%
against #223 and +4.13% and −3.73% against #213. Retain the initial
block. The sensitivity to placement warrants rechecking the entire
document with fresh binaries.

An additional test confirmed a stale expansion on both the first
linked head and unchanged #223. After another evaluator changed
a live transformer body, all 14 compiled templates could return the
old expansion. The helper test also failed on spa. Check the existing
shared compiled-source write count before admitting a binding
template. Retain the actual source, untouched data writes, quote
identity and reattachment checks. All five targeted comparisons
passed with the repair, including the spa and uvar helper changes.
An earlier scratch probe missed its requested filters. Discard that probe and use only the rerun that
verified every patch and filter.

## Decision on 2814b0b6

M4 Max AC, PGO, #223 current, #213 frozen. Full decode saved a median
41.9533955 ms per pair from a reference median of 89.756604 ms to a candidate
median of 47.545729 ms. The screen won five of five and confirmation won
ten of ten with a 2.86% floor. Notification fell 46.33% to 2.7669 ms.
Correctness took 91.68 s (+2.55%). All 196 preflight checks and four disabled
controls passed, as did repository CI. See [primary and suite data](summary.json),
[paired replays](repeat), [frozen replays](repeat-frozen) and
[path-length controls](micro-locations).

The sort by length flag (about 18%) fell to +2.27% on repeat. The same repeat
showed nine of ten slower narration pairs. The frozen comparison was +3.75%.
With equal path lengths in each pair, the #223 narration deltas were +2.65 µs
and −2.44 µs, the #213 deltas +1.19 µs and −1.08 µs. These are diagnostics.
The original run still fails. Eight-item append showed +11.72% (+167.5 ns)
in Bel and +22.76% (+145.5 ns) in runtime against current. Runtime was
+14.38% (+98.5 ns) against frozen. Those are below the absolute threshold.
The pipeline stopped before supplementary caller certification.

The [targeted tests](peer-tests.txt) separately preclude this revision even if
all timing checks were to clear. These are selected output lines from the rerun.
The base and linked controls use the same reproducer as the guarded revision.
