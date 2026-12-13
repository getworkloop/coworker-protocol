# Writer and traversal checks on 9e791c8

We rejected this head after independent peer tests. It passed the
[full suite](suite.txt), all three required CI jobs and the
[official timing and regression checks](report.md). That did not
resolve the semantic and caller findings below.

## Shared private syntax

Use an independent evaluator with the same operator descriptor,
a different primitive registry and an expansion at the same revision
or one or two writes ahead. Compare each route with an otherwise
identical process that holds back just that shortcut. Verify clean
calls, then change the shared expansion and compare values, errors,
write counts and the private expansion sites after return.

For one write, two writes and a writer behind a helper, 12 of 648
changed contexts gave the wrong result. Replacing a private branch of
`vref` could return a suffix and perform a write when ordinary Bel
returned nil without writing. Replacing a quote in `future-frame`
could skip `unknown-mark`. An `applyprim` change could also affect the
answer on the final write. Three additional optional-argument cases
returned data instead of nil. Local mapping, cursor and predicate
shortcuts also missed changes. Decline only the exposed operations for
the affected evaluator. Keep the public call and its continuation
intact. The runtime tests preserve direct reproductions.

## Reference measurements

The M4 Max trial took 87.323 ms at the median of
[ten confirmation pairs](primary/confirm.jsonl). The paired saving
was 11.770 ms, or 11.918%, with ten wins. The plain control gained
9.99%. The prior character deduplication loss fell to 0.70% and
41 ns in its ten-pair precheck. No suite target was lost.

Against frozen #213 the private branch added 20 ns, or 13.07%.
A thousand public maps with a branch saved 3.252 ms, or 14.54%.
Two [captured branch loops](choicecall/workloads.rbel.md) each ran
8,000 times. The five screening pairs showed a 1.81% loss on the
fallback and 2.34% gain on a supplied value. The ten swapped pairs
added 176 and 192 µs, or 10.50% and 10.12%. The comparable costs
against #222 were 32 and 96 µs, or 1.81% and 4.89%. The secondary
branch lookup added 20.5 µs over 1,000 calls against #213 and 14 µs
against #222. Preserve all [frozen](choicecall/base213/repeat.jsonl)
and [current](choicecall/base222/repeat.jsonl) pairs. These results
justify a cheaper path for a nested private branch in operand position.

The [location check](locations) used the same document, sibling paths
of eight and forty characters, five A/A pairs, five screening pairs
and ten swapped pairs at each length. Against #213, fallback added
108 and 152 µs and a supplied value added 116 and 88 µs. Against
#222, fallback added 24 and 16 µs and a supplied value added 100 and
72 µs. None of those repeats crossed both thresholds. Keep the
original losses. No timing outcome can offset the semantic failures.

The [peer comparisons](peer-checks.tsv) retain each incorrect value,
its expected result, and its result after the fix. The last columns
are SHA-256 hashes of the corresponding private expansion inventories.
The repaired writer and optional paths each matched the original
ordinary results and exit inventories on all 648 changed contexts.
