# Checked submission runtime verification

The native phase audit uses the same 256-example fixture as the production benchmark. Build from `6aeadd6` and run from a checkout with a trusted development shell.

```sh
direnv exec . ./coworkers/bin/rbel --benchmark     projects/rbel-performance/results/repl-latency/checked.rbel.md
direnv exec . ./coworkers/rbel-bootstrap/bench.sh
```

The phase patch adds boundaries and counters around the existing work. The compiler regenerates its native routines from the instrumented Bel source. The benchmark checks all 256 results before enabling timers, then the timed work still evaluates or lowers the form and checks each expectation. Transcript and remaining work is calculated from each sample's total after subtracting the three measured phases. The phase gate uses `evaluate_check` and covers 256 checked
results. The separate `evaluate_calls` counter records calls through the
host fallback.

```sh
evidence="$(git rev-parse --show-toplevel)/projects/rbel-performance/results/repl-latency/runtime"
scratch=$(mktemp -d)
git archive 6aeadd6 | tar -x -C "$scratch"
gzip -dc "$evidence/phase-audit.patch.gz" | git -C "$scratch" apply
direnv exec . sh -c '
    set -eu
    cd "$1"
    fixture=projects/rbel-performance/results/repl-latency/checked.rbel.md
    sh coworkers/rbel-bootstrap/build.sh profiled
    for sample in 1 2 3 4 5; do ./profiled --benchmark "$fixture"; done
    sh coworkers/rbel-bootstrap/build.sh candidate.wasm --target wasm32-wasip1
    wasmtime run --dir . ./candidate.wasm --benchmark "$fixture"
' sh "$scratch"
```

`RBEL_AOT_DISABLE=1` selects the reference VM in the same executable. Native tests exercise both modes. The focused tests check coverage for pair identity, malformed and unsupported forms, equality rebinding, quote-handler mutation, and effects exactly once. Changes to user data can leave the compiler active. A change to an audited dependency leaves evaluation to the live reference path.

## Results from the default runtime

| Phase | Native median | Native range |
| --- | ---: | ---: |
| Markdown scanning and section grouping | 0.703 ms | 0.693–0.788 ms |
| Validation and parsing | 0.836 ms | 0.828–0.952 ms |
| Evaluation and expectation checking | 0.081 ms | 0.077–0.086 ms |
| Transcript assembly and remaining work | 0.649 ms | 0.627–0.675 ms |

The full benchmark median was 2.276 ms (2.184–2.325 ms). The normal
repository launcher median was 2.221 ms. All five instrumented native
runs met the budget in each phase. The checked Wasm run took 2.532 ms,
with all four phases also below 1 ms in that run.

The native suite passed all 51 tests with compilation enabled and
disabled. The production launcher accepted the full bracketed paste in
a real terminal and returned 256 check marks.

The previous 44 tests passed in all three matched pairs. Their median
was 6.06 s on the current runtime and 5.95 s at the previous checkpoint.
A build with the compiler command unavailable also accepted the checked
submission using the VM.
