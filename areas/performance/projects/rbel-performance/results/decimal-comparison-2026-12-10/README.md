# Compact decimal comparison, 2026-12-10

The baseline is optimized native `main` at `482a09d0`. The candidate adds a
VM shortcut for the canonical public `real` predicate on compact numbers,
using the existing library and dynamic-stack guards. It declines changed
bindings, invalid inputs, resource-limit errors, and noncompact values.

The checked [stage workload](stages.rbel.md) prepares `0.25` and `0.5`, then
times 100 calls per sample. `public-less` is the public `<` expression;
`public-bin-less`, `public-real`, and `native-less` are diagnostic paths,
not an additive decomposition. The standard microbenchmark document supplies
the independent `exact-decimal-compare` and guardrail measurements.

| Workload | Baseline median | Candidate median | Median paired change | Improved pairs | A/A median absolute drift |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stage public `<` | 7.46 ms | 4.10 ms | -40.1% | 10/10 | 12.8% |
| Existing decimal comparison | 5.43 ms | 3.16 ms | -41.8% | 5/5 | 15.9% |

After the test load cleared, a fresh ten-pair run of the existing decimal
comparison measured **2.764 ms baseline and 1.748 ms candidate**: a median
paired change of -36.3%, with 10/10 pairs improving and 5.7% median absolute
baseline drift. The same run measured mixed integer/decimal addition at
-0.8% and integer formatting at +2.0% median paired change; baseline drift
was 10.6% and 4.0%, respectively. [Raw samples](micro-confirmation.json).

Fresh [batched guardrails](guardrails-confirmation.json) used six baseline
pairs and ten alternating candidate pairs. Median paired changes were -2.2%
for integer formatting, -0.7% for fraction formatting, -0.8% for reading,
and +0.7% for bootstrap closure calls. Baseline absolute drift ranged from
0.8% to 2.6%; none showed a repeatable regression above 10%.

Five alternating pairs each for the nano, graph micro, 1 ms, graph, text,
and source-matching documents found no case with a median regression above
10% in at least four of five pairs. [Raw samples](neighboring-buckets.json).
These samples did not include a separate A/A cohort for each document. The
full native suite passed (411 tests), as did the Wasm numeric suite (38 tests).

The complete benchmark runner subsequently passed five native correctness
runs, median 142.32 s (range 123.89–166.15 s), and collected all benchmark
buckets. The [candidate report](full-175-report.txt) and [baseline report](full-baseline-report.txt)
were collected in separate cohorts under changing load and are not paired;
many unrelated cases were slower in the candidate cohort. The full candidate
report shows decimal comparison at 2.127 ms, above the 1 ms target. For the
newly missed targets, the existing alternating samples showed changes of
4.3% for `bel-pcase-number` (baseline drift 9.8%), -3.6% for
`authorize-gm-read-resource-lock-err`, and +0.6% for `prs-nested-string-256`.
Five alternating startup replays showed a -1.7% median change against 10.9%
baseline drift (three A/A pairs); [raw replay samples](startup-paired.json)
also include the other workflow phases. These results do not establish
absence of smaller regressions.

Samples were serial and alternated baseline/candidate order; five or six
baseline/baseline pairs estimated variation. [Raw samples](paired.json) are
seconds per operation. Other tests were heavily loading the machine, so the
absolute times and unrelated guardrails are noisy. In particular, this run
does not by itself establish whether smaller arithmetic and formatting
regressions are absent. The separate
[batched guardrail screen](guardrails-screen.json) used an earlier version of
the same shortcut, so it is diagnostic rather than final-candidate evidence.

A six-second macOS `sample` profile of 5,000 checked `<` calls in the baseline
showed substantial time in evaluator dispatch, compact-candidate scans,
and value allocation and release. The [raw profile](baseline-profile.sample.txt.gz)
is retained alongside these results. Separate five-sample stage medians before
the competing load rose were 2.36 ms for public `<`, 409 µs for public `real`,
and 8.1 µs for the native comparison call. These stages include their own
evaluator overhead; they are not a timing decomposition.

An earlier experiment replaced the Bel predicate's imaginary-part check with
a direct primitive call. Its median improvement was 3.3%, below the observed
7.3% baseline drift, and it was discarded. The current shortcut is specific
to the public `real` predicate and requires review of that host boundary.

Both binaries were built before timing with `build.sh` under the same dev
shell. SHA-256: baseline `06417f1529302046bb85d2a18f31f305facde8a3f0d697cac904f5670baedd05`;
candidate `5c9d157b08776dd593b234983e037b02ad86d1084f162e2b8b8413ea37b5bdf3`.
The candidate binary reflects the code in this change; the added tests do not
change the executable. Run a sample with:

```sh
rbel --benchmark projects/rbel-performance/results/decimal-comparison-2026-12-10/stages.rbel.md
rbel --benchmark areas/rbel/benchmark-0-micro.rbel.md
```
