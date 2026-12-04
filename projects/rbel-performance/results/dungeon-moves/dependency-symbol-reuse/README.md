# Memoize dependency-walk symbol observations

The region compiler walks a bounded syntax graph before admitting a public
closure. Repeated references to the same name only need one lookup and one
dependency observation per walk. The patch remembers bound and unbound names
and retains the canonical private error guard. Every pending node still
consumes the same budget.

## Results

The primary is time spent inside the named dependency walk. The known
`cwr/demo-request-message-invocation` case declined at the node budget once
per sample, and the warm control reused its admitted region 20 times.

| Screen | Baseline median and range | Candidate median and range | Improvement |
| --- | ---: | ---: | ---: |
| First three pairs | 193.375 µs (192.083–200.250) | 165.625 µs (146.625–192.000) | 14.4% |
| Three pairs with the isolated timer | 193.958 µs (193.542–214.916) | 161.917 µs (158.375–175.167) | 16.5% |

The isolated-timer full cold public call measured 1.484 → 1.507 ms in the
uninstrumented document sweep. The five exact provider-free REPL pairs measured
bell at 179 → 180 ms and exit at 195 → 196 ms, with overlapping ranges.
The repeated gain is in the dependency walk. All 850 paired document
expectations, 221 optimized native tests, and 29 focused Wasm tests passed.
[First screen](first-stage-screen.json), [isolated stage samples](isolated-stage-screen/),
[REPL replay](isolated-moves/), [document samples](workload-samples.json),
[native tests](symbol-reuse-isolated-native.txt), [Wasm tests](symbol-reuse-wasm-focused.txt)

## Reproduction

Use merged `1619841edc576b6f500f9195c5c76f1d36c94bda` and this commit as
the two versions. From the repository root, use `git apply --unidiff-zero /path/to/cold-fixture-timer.patch`
and run `python3 /path/to/instrument-stage.py .` in each scratch checkout.
Build with `direnv exec . ./coworkers/rbel-bootstrap/build.sh OUTPUT`.
The stage observer runs only when `RBEL_REPORT_BENCH_REGIONS` is set.
The archived builds used the optimized native settings on arm64.
[Diagnostic binary hashes](observer-binaries.sha256), [clean binary hashes](isolated-binaries.sha256)

Copy `stage-fixture.rbel.md` into `areas/rbel` in a checkout that will
supply the loaded graph and run
`python3 /path/to/screen-stage.py BASELINE CANDIDATE areas/rbel/stage-fixture.rbel.md OUTPUT`.
The driver starts a new process for every sample and checks both routes.
The recorded data used `recorded-stage-fixture.rbel.md`, which can be
copied into the same directory for the original document composition.
Keep the observer out of builds used for public call and REPL latency.
