# First-call cost of lexical bindings and local effects

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

| First expression | Previous compiler | Compiled bindings and local effects | Guest pairs |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 1.85 ms | 1.94 ms | 124 → 124 |
| `(nof 10 (rand 10))` | 44.26 ms | 32.98 ms | 216,040 → 86,748 |

The ten-digit expression saved 25.5% across four alternating pairs of fresh processes. Seed 0 produced the expected ten numbers and the following coin on every run. The digit ranges were 43.80–44.96 ms before and 32.83–33.20 ms after. The initializer medians were 247.56 and 247.37 ms. Both Wasm modules ran with the default engine settings, with any first-use compilation and linking inside the timed call. [Paired measurements](first-calls.json)

The compiler executes ordinary lexical binding forms, including sequential bindings that capture a new `scope`. It can update a newly created binding cell and call the actual seeded coin primitive. If an enclosing call has to run again in Bel, the compiler restores the random generator and both symbol-cache cells. An escaping cycle through a mutated binding goes through the ordinary evaluator. Argument binders and quasiquotes that can retry partway defer effects to the evaluator. A prototype that took 27.90 ms consumed an extra coin on argument rejection and captured the wrong lexical scope. The retained compiler passed both cases. [Effect and binding checks](effect-probes.json)

On separate fresh VMs, collecting ten constants went from 11.51 to 7.68 ms and collecting ten coins went from 11.54 to 7.82 ms. Reading four binary characters took 9.58 ms and one random digit took 14.20 ms. These first-use times overlap. Seed 0 attempted 256 coin draws inside the compiler and restored 184 of them when trials fell back. [Control timings](call-costs.json) · [Digit counters](seed-0-digits.json)

The same artifact took 1.90 ms for its first character lookup and 0.26 ms for the next lookup. Running Node with `--no-wasm-lazy-compilation` gave 0.46 and 0.27 ms. Module construction took 2.16 ms with default settings and 19.35 ms with eager compilation. The measurements also include separate instance and world initialization timings. [Engine comparison](engine.json)

## Next experiment

Try compiling the reader's input traversal across evaluator calls. Measure the four-character reader and the original ten digits together. After two experiments on that cost, investigate a compiler that resumes directly at the next instruction after an effect if the two experiments together save less than 25% of the full digit call. That puts the decision point at 24.74 ms. The nearer milestone remains 28 ms and the final target is 1 ms. For character lookup, measure the cost of preparing executable Wasm alongside first-call latency.

## Behavior checks

The guide passed 217 assertions and the optimization guide with its imports passed 253. Each displayed 13 observations. Of 350 evaluator transcripts, 344 matched the published guide and six reproduced known source differences. All 144 constrained resource outcomes matched the reference. The numeric checks covered 112 pair-identity comparisons. Eight effect and scope cases ran on three seeds, each followed by twelve additional coin flips. [Guide](guide.log) · [Optimization guide](optimization.log) · [Corpus](corpus.json) · [Resource limits](limits.json) · [Numeric probes](numeric-probes.json) · [Effect probes](effect-probes.json)

Disabling the existing `number` predicate shortcut in both the compiled library and the guest evaluator gave 1.79 ms for the character and 33.03 ms for digits. The enabled artifact in that matched comparison took 1.88 and 32.86 ms. [Number predicate comparison](number-off.json)

## Reproduce

Run from `packages/rbel` with the compiler toolchain in the backend README. The ordinary bootstrap provides the reference module for the behavior probes.

```sh
backend=experiments/compiled-call-chains
result=target/bench/experiments/compiled-local-effects
previous=target/bench/experiments/checked-loops
trial=$(mktemp -d)
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial/candidate.wasm"
python3 "$backend/compare.py" "$previous/candidate.wasm" "$trial/candidate.wasm" -o "$trial/timings.json"
node "$result/cold-call.mjs" "$trial/candidate.wasm"
node --no-wasm-lazy-compilation "$result/cold-call.mjs" "$trial/candidate.wasm"
python3 "$backend/build.py" "$previous/call-costs.rbel" -o "$trial/costs.wasm"
node "$previous/call-costs.mjs" "$trial/costs.wasm" read-four
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/effect-rollback.rbel" -o "$trial/reference.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/reference.wat" -o "$trial/reference.wasm"
python3 "$backend/build.py" "$backend/effect-rollback.rbel" -o "$trial/control.wasm"
node "$backend/effect-rollback.mjs" "$trial/reference.wasm" "$trial/control.wasm"
```
