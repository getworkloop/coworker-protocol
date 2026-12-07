# Compiled calls reclaim temporary Bel pairs

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

| First call on an initialized VM | Previous compiler | Reclaiming temporaries | Guest pairs (seed 0) |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 0.63 ms (0.62–0.64) | 0.63 ms (0.62–0.64) | 124 → 124 |
| `(nof 10 (rand 10))` | 33.98 ms (33.73–36.85) | 17.71 ms (17.62–17.96) | 86,748 → 535 |

Four alternating pairs ran each expression first in a separate Node process and VM with default Wasm settings. Timings include compilation and linking triggered by the expression. The host checked the character, all ten digits and the following coin outside the timed interval. The ten-digit median fell 47.9%, clearing the 24.74 ms decision point. A separately written recursive collector calling a user-defined random function went from 25.72 to 16.33 ms. [First calls](first-calls.json) · [Source of the independent collector](../expanded-loop-states/explicit-state.rbel) · [Independent collector timings](explicit-paired.json)

## Why the full expression got faster

With a limit of 96 levels, one intermediate compiler threw away 639,925 evaluator steps across 44 retries. A successful evaluation of the same expression reached 206 levels. Increasing the work allowance alone repeated the same failures. Reclaiming dead pairs at completed calls fit the whole computation into the existing 4,096-pair scratch arena. The compiler traces the return value and any new edges from older private pairs that the callee mutated. Compaction preserves identity and cycles within the call. It runs more often near capacity. [Retry counters](retry-diagnosis.json) · [Implementation](../../../../experiments/compiled-call-chains/local-compaction.h)

A call with sufficient guest resources can now use up to 256 nested applications. Returning scratch space earns more evaluator steps, capped by available guest heap. The compiler checks its private Wasm stack while descending. Trial writes are confined to private cells, and control capture, externally visible writes and escaping forward edges can return to the ordinary evaluator. A discarded trial restores the random state and lookup caches. The emitted module grew by 6,082 bytes. Private Wasm memory grew by seven 64 KiB pages, including a stack increase from 128 to 512 KiB. [Build sizes and hashes](build.json)

On seeds 0, 42 and 99 all seven compiled trials per digit expression succeeded. Each returned the expected sequence and following coin. The guest heap received 530–535 pairs across the three seeds. On seed 0 the compiler also reclaimed 309,819 private scratch pairs and performed 408,811 evaluator steps. [Seeds and counters](seed-checks.json)

## Next decision

Keep the character first call below 1 ms. Give direct compilation of ordinary closure calls and lexical reads two experiments to take the full first digit call from 17.71 to **13.29 ms**. Switch earlier if measurements show the remaining candidate cost cannot yield 4.43 ms. Require the normal expression, seeded output and following coin, preserved behavior on edited functions and continuations, and a gain on an independent user-written workload. If the two experiments miss, prototype ahead-of-time lowering of complete expanded functions to Wasm, with code regeneration on redefinition and a continuation path.

The sampled Wasm time was spread across call dispatch, form evaluation, lookup of lexical rows, and building cache keys. No single Wasm function accounted for a quarter of the samples. An independent same-seed probe took 17.83 ms on the first call and 10.36 ms on the following call after reseeding. Forcing eager engine compilation gave a first call of 13.99 ms. The 1 ms target continues to use the first call with default engine settings. [CPU samples](cpu.json) · [Guest call counts](calls.json) · [Preparation and same-seed repeat timings](same-seed-costs.json)

## Controls and compatibility

Ten constants went from 7.67 to 3.62 ms and ten coins from 7.90 to 3.62 ms. Reading four binary digits took 10.18 and 9.66 ms. A short user-written mutation probe took 2.32 and 2.37 ms with overlapping ranges. The isolated `number` predicate took 6.37 ms with its existing shortcut and 8.38 ms with it disabled. The complete digit medians from that comparison were 18.00 and 18.43 ms. [Component timings](component-costs.json) · [Mutation timings](user-defined.json) · [Isolated predicate](number-predicate.json) · [Shortcut comparison](number-off.json)

The Bel guide passed 217 assertions and the optimization guide passed 253. Each displayed 13 observations. All 350 compatibility outcomes agreed with the checkpoint, including the six known differences from the published sources. All 144 constrained-resource outcomes agreed with the ordinary evaluator. The reference also agreed on 112 numeric value and identity graphs, 24 effect and random-state comparisons, 33 loop and continuation comparisons, and 21 new private-pair comparisons. The new cases include mutations across an allocating call, aliases, cycles, publication, continuation escape and a closure referring to a generated private variable. [Bel guide](guide.log) · [Optimization guide](optimization.log) · [Compatibility](corpus.json) · [Resource limits](limits.json) · [Arithmetic](numeric.json) · [Effects](effects.json) · [Collector behavior](loop-behavior.json) · [Private-pair checks](temporary-stores.log)

## Reproduce

From `packages/rbel` with the toolchain in the compiler README, build into a new temporary folder.

```sh
backend=experiments/compiled-call-chains
previous=target/bench/experiments/compiled-compositions
trial=$(mktemp -d)
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial/candidate.wasm"
python3 "$backend/compare.py" "$previous/candidate.wasm" "$trial/candidate.wasm" -o "$trial/first-calls.json"
node bench/evaluator-cases.mjs "$trial/candidate.wasm" 42 --first=digits --time-link
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/temporary-stores.rbel" -o "$trial/reference.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/reference.wat" -o "$trial/reference.wasm"
python3 "$backend/build.py" "$backend/temporary-stores.rbel" -o "$trial/temporary-stores.wasm"
node "$backend/temporary-stores.mjs" "$trial/reference.wasm" "$trial/temporary-stores.wasm"
```
