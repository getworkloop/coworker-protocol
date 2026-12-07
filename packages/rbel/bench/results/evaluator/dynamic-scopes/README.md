# First Bel calls with dynamic bindings

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

The seed-0 comparison times the first requested expression after world initialization. Each observation gets a fresh process and VM. The timer includes compilation and linking triggered by the call. The harness checks the full returned value and compares the following coin with an independent random generator.

| Expression | Previous compiler | This compiler | Guest pair allocations |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 24.59 ms | 23.28 ms | 16,972 → 13,247 |
| `(nof 10 (rand 10))` | 119.75 ms | 56.74 ms | 599,218 → 266,902 |

The table gives medians from four alternating pairs per expression. Median initialization took 246 ms on the previous build and 244 ms on this build. The standalone module grew by 29,212 bytes. Both reserve 235 private Wasm pages.

## What changed

Compiled calls now consult the live dynamic bindings before their lexical slots. Pure calls can reuse a result across two dynamic scopes when the names and immediate values in the entire scope match. A pair-valued binding follows the ordinary lookup. When a pending call has read a dynamic binding, the evaluator keeps its ordinary continuation for that scope.

The compiler can now check a library operation's existing binding requirements on first use. It compares the current definitions with the same Bel templates the evaluator uses and invalidates its private answer on a write to the protected definitions. Small primitive calls take their evaluated operands directly from Wasm locals. Random draws and writes run through the ordinary evaluator.

## Experiments

On the previous build, 95.5% of the discarded evaluator steps for ten digits came from hitting a recursion or temporary-pair limit. Increasing those limits extended unsuccessful attempts. A trial that executed the real coin inside those attempts rolled back all 180 draws. Compiling individual source functions into Wasm and collecting their unreachable pairs at return improved single-run timings modestly. Passing the existing dynamic scope through a compiled call and resuming the original continuation produced the larger reduction in the paired benchmark.

The rejected dynamic implementation shortened the trace of a genuinely recursive guest program. The retained compiler exposed all eight successive append calls with the reference continuation depths of 8 through 15. This uses the same compiled call boundaries in instrumented and ordinary modules.

The separate character probe measured three fresh processes per expression. Calling `(car (nth 66 chars))` directly took 21.42 ms, against 23.25 ms for the full `nchar` call in that module. The first, eighth, and 32nd entries took 4.66, 6.41, and 9.84 ms. These independent timings include overlapping first-use costs. Four CPU profiles put unary quotient, pair validation, and constructing memoization keys among the largest individual costs.

[Raw paired samples](first-calls.json) · [Character probes](character-costs.json) · [CPU samples](profile-summary.json) · [Exploratory trials](trials.json)

## Reproduce

From `packages/rbel`, use the toolchain in the experimental compiler README.

```sh
backend=experiments/compiled-call-chains
results=target/bench/experiments/dynamic-scopes
previous=target/bench/experiments/compiled-temporaries
trial_dir=$(mktemp -d)
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial_dir/candidate.wasm"
python3 "$backend/compare.py" "$previous/candidate.wasm" "$trial_dir/candidate.wasm" -o "$trial_dir/first-calls.json"
node bench/evaluator-cases.mjs "$trial_dir/candidate.wasm" 42 --first=digits --time-link
python3 "$backend/build.py" "$backend/dynamic-bindings.rbel" -o "$trial_dir/bindings.wasm"
node "$backend/dynamic-bindings.mjs" "$trial_dir/bindings.wasm"
python3 "$backend/build.py" "$results/character-costs.rbel" -o "$trial_dir/probes.wasm"
node "$results/character-costs.mjs" "$trial_dir/probes.wasm" nth
python3 "$previous/verification_bundle.py" . "$backend" "$trial_dir/verification"
"$trial_dir/verification/bin/rbel" check literate/bel.rbel.md
"$trial_dir/verification/bin/rbel" check literate/bel-optimization-checks.rbel.md
python3 literate/verify-bel-compatibility.py --rbel "$trial_dir/verification/bin/rbel" --corpus all --evaluator --sessions --jobs 3 --examples-file target/bel-compatibility/belexamples.txt --report "$trial_dir/transcripts.json"
```

The build digests, memory measurements, and correctness totals are in [results.json](results.json). The two `number-off` runs disable the existing checked numeric predicate in both the compiled library and the guest entry point. The source changes, a discarded-work profiler for the previous compiler, and the separate source-function experiment are saved as patches.
