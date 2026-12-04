# Audited ordinary bootstrap macro transformer

This change adds an audited ahead-of-time entry for the live ordinary
`and` descriptor. The transformer still creates a fresh expansion for
each invocation and returns through the existing macro continuation.

## Exact REPL replay

Each comparison used one excluded prime and five alternating warm pairs on
the same arm64 machine. The inputs, rendered outputs, and provider counts
matched the archived reference in every phase. Latency ran from the real
PTY submission through the next prompt. The post-measurement shutdown had
a one-second wait. The columns report milliseconds.

### Standalone on merged main

| Phase | Baseline median and range | Candidate median and range | Median paired saving |
| --- | ---: | ---: | ---: |
| Startup | 19 (18–47) | 17 (17–18) | 2 |
| Adventure load | 16,393 (16,150–16,807) | 15,873 (15,480–16,228) | 577 |
| Examine bell | 191 (174–216) | 175 (170–190) | 10 |
| Leave crypt | 209 (191–219) | 186 (183–266) | 19 |

One candidate exit sample took 266 ms.

[Raw standalone pairs](standalone-moves/) · [Build identities](standalone-builds.json)

### With the retained compiler-walk experiment in both binaries

| Phase | Baseline median and range | Candidate median and range | Median paired saving |
| --- | ---: | ---: | ---: |
| Startup | 18 (16–18) | 17 (16–19) | 1 |
| Adventure load | 15,994 (15,825–16,702) | 15,398 (15,149–15,722) | 561 |
| Examine bell | 186 (173–188) | 168 (166–179) | 8 |
| Leave crypt | 205 (190–212) | 182 (182–201) | 23 |

[Raw combined pairs](combined-moves/) · [Build identities](combined-builds.json)

## Prepared work and correctness

Three alternating prepared screens measured 1.324 → 0.250 µs for the
two-operand transformer and 1.338 → 0.281 µs for three operands. The
two `or` controls used ordinary macro dispatch. A separate observer
matched every live `and` admission to the compiled path, with 9,001 on
bell and 9,669 on exit. [Component samples](prepared-screen/),
[live admissions](live-admissions.json)

The native suite exercised fresh expansion and rest spines, shared
operand identity, caller scope, computed operator mutation, source edits,
arity fallback and exactly-once effects. The standalone Wasm build passed
the two focused tests. [Native results](native-tests.txt), [Wasm results](wasm-tests.txt)

See the paired [combined workload samples](combined-workload-samples.json)
and [standalone workload samples](standalone-workload-samples.json) for
the other targets. The two append timing flags were rechecked at their
original iteration counts and with longer batches.
[Combined append results](combined-append-guard/),
[standalone private append results](standalone-append-guard/),
[standalone public append results](public-append-guard/)

## Reproduction

Generate optimized host executables with
`direnv exec . ./coworkers/rbel-bootstrap/build.sh OUTPUT` at the base
revision and at this commit. Put the paired replay scripts and executables
in one scratch directory. From the repository root run
`python3 SCRATCH/paired-replay-short-shutdown.py move-pairs CANDIDATE BASELINE`.
Use executable basenames in those arguments. The replay requires exact
equivalence to the archived reference. Run
`python3 SCRATCH/paired-documents-follow-on.py CANDIDATE BASELINE` for the
paired document cases.
