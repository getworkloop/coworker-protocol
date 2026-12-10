# JSON notification decoding, December 10

Baseline: PR #172 head `76c1e1f6d92dc10166dadc6cc05e5d2627486956`.
The benchmark checks the complete value once, then times the same decode once,
with the input and library loading outside the timer. All measurements use the
same optimized native executable, macOS ARM64, and the synthetic notification
in `areas/rbel/benchmark-json-decode.rbel.md`. Other builds were active.

The native CPU sample (`cpu-sample.txt.gz`) covers 3,928 samples at 1 ms during
both the untimed check and timed execution; it is not a Bel-level attribution.
Focused uninstrumented probes measured an ordinary control-character check at
73.8 ms, a 14-character string read at 1.220 s, and parsing the complete node at
4.398 s (one sample each). The original check searches all of `chars` and then
compares the position with 33, though only the first 32 entries can match.

The first bounded-search trial rebuilt those 32 entries for every character;
one checked sample was 2.019 s. The next trial prepared them once per string.
Its five-pair screen and ten-pair confirmation are in `pairs.txt` and
`confirm.txt`. That candidate was superseded because calling the public reader
helpers with an additional argument broke rebinding those helpers. The retained
candidate falls back to the original one-argument calls when either helper is
rebound. Final measurements and checks are recorded separately.

Reproduce a focused sample from the relevant checkout with:

```sh
direnv exec . ./coworkers/bin/rbel --benchmark areas/rbel/benchmark-json-decode.rbel.md
```

For paired comparisons, build once with the same optimized toolchain and run
separate baseline and candidate document trees in alternating order, keeping the
benchmark input, loaded schema, and executable fixed. The screening threshold
is 2% median paired improvement and at least four of five pairs improving;
the confirmation requires at least eight of ten improving. The requested
absolute target is a median below 500 ms.

## Final candidate

`final-pairs.txt` contains five screening pairs followed by ten new confirmation
pairs, alternating baseline-first and candidate-first. The screen median was
4.610 s → 0.302 s, with five of five pairs improving. Confirmation was 4.562 s
(range 4.501–4.824) → 0.298 s (range 0.294–0.610), with ten of ten pairs
improving and a median paired reduction of 93.46%. One candidate sample missed
500 ms; the requested median target passed. The optimized document differs
from the measured candidate only in whitespace and additional example blocks.

`correctness.rbel.md` collects the affected document examples in a form the
benchmark harness can check; `correctness-final.txt` records the 16 passing
checks, including all 32 control entries, the next table entry, an absent Unicode
character, escapes, raw control rejection, both rebound helpers, duplicate keys,
conversion callbacks, and a schema-guided object. Run it with:

```sh
direnv exec . ./coworkers/bin/rbel --benchmark projects/rbel-performance/results/json-decode-2026-12-10/correctness.rbel.md
```

The baseline-versus-baseline noise check was started after the candidate trials,
so it cannot serve as a predeclared threshold for those trials. The observed
improvement is much larger than the variation in the recorded samples.
The later five-pair A/A run (`aa.txt`) had a 3.72% median absolute paired
change and a 29.21% maximum; one baseline sample coincided with other work.
The candidate's median paired gain exceeds both, but this post-hoc A/A check
does not replace a noise threshold chosen before the screen.

All five native correctness-suite runs passed: 146.50, 140.36, 150.25,
158.95 and 147.47 s (median 147.47 s). The five-sample candidate benchmark suite also completed successfully. Its
JSON median was 354.602 ms (range 339.801–516.977 ms). The report lists
other workloads that miss their targets; the clean baseline suite is running
for comparison. The optimization remains **unconfirmed** under the experiment
protocol until that comparison is complete. See `suite-candidate.txt.gz`.
