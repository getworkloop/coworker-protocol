# Reuse fixed primitive result symbols

The private VM shares the immutable strings for true identity and the four labels returned by `type`. Symbols compare by name in Bel. The result remains an ordinary `Value::Symbol`, including when a private global is rebound to another value. The native classification used by generated predicates and by the runtime primitive comes from the same value type. The false identity result remains `nil`.

## Prepared and counted workload on `d694d9f`

| Prepared case | Baseline | Candidate |
| --- | ---: | ---: |
| Pair classification | 87 ns | 64 ns |
| Symbol classification | 86 ns | 65 ns |
| True identity | 90 ns | 68 ns |
| False identity | 65 ns | 66 ns |

The separate count-only replay found 136,761 and 146,731 pair classifications, 41,649 and 43,239 symbol classifications, and 22,693 and 24,919 true identity results. Counts are exact for the instrumented provider-free fixtures. The measured per-case savings, including the false identity control, project 4.482 and 4.794 ms. [Prepared samples](prepared.json) · [Exact incidence](counts.json) · [Weighted projection](projection.json)

Recompute the projection with `python3 project-primitive-savings.py --prepared prepared.json --counts counts.json --moves merged-baseline.json`. [Raw count-only replay](observer-replay.json)

## Exact REPL comparison

The first pair primes both executables, followed by five alternating warm pairs. Every submission and rendered output matches the archived provider-free fixture. The wrapper's provider field declares the benchmark fixture provider-free. Measure each move from submission to the next prompt. The raw replay fields named `head` and `dirty` describe the fixture checkout. [Executable identities](builds.json) · [Raw observations and transcripts](replays.json)

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 145 ms | 137 ms | 10 ms |
| Leave crypt | 155 ms | 149 ms | 5 ms |
| Initial prompt from the direct binary | 19 ms | 19 ms | 0 ms |
| Prepared adventure load | 12.447 s | 11.935 s | 0.524 s |

The 256-example checked-submission control measured 24.139 → 24.219 ms. The companion reader-only paste and single-example submission measured 0.696 → 0.654 ms and 0.531 → 0.508 ms. [Checked-submission controls](checked-repl.json)


The five paired workload sweeps passed 830 expectations with zero new target misses. [Wider samples](workloads.json) · [Native and WASI results](correctness.txt)

The ten-call checked reader was initially 62.254 → 71.113 µs (+14.2%). Five new counterbalanced pairs measured 67.933 → 62.821 µs (−7.5%) at ten calls and 65.282 → 63.679 µs (−2.5%) at 1,000 calls, with the same source and expected results. The original flag did not repeat. [Reader recheck evidence](workload-rechecks.json)
