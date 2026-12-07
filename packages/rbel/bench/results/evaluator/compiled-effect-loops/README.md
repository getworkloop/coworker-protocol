# First-call latency for compiled Bel loops

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

Both first-call medians fell below 1 ms after normal initialization in the opt-in compiler. The two experiments proposed at the 5.72 ms checkpoint compiled the outer collection loop and the retry inside its callback. Across 35 seeds, all 350 digits and all 280 following coin flips matched an independent seeded reference. [Compiler and reproduction commands](../../../../experiments/compiled-effect-loops/README.md) · [Paired measurements](first-calls.json) · [Seed sweep](seeds.json)

| Complete first call | Previous compiler | Compiled loops |
| --- | ---: | ---: |
| `(nchar 65)` | 0.95 ms | 0.28 ms |
| `(nof 10 (rand 10))` | 5.56 ms | 0.88 ms |
| Eight three-bit values from user-written recursion | 1.92 ms | 1.94 ms |

The first two rows are medians of four alternating pairs per expression in fresh Node processes and Wasm instances. Timings include all lazy Wasm compilation and host linking triggered by the timed call. Each run verifies its decoded result and following coin. The benchmark starts the clock after initialization and encoding the operation selector. Separate initialization medians were 377 ms and 381 ms. The recursive collector uses its own program and three-bit generator. The independent loop controls took 0.69 ms for ten constants and 0.85 ms for ten primitive coins. [Collector controls](collector-costs.json)

### Seed sensitivity

The ten-digit sweep moved from 5.55 to 0.85 ms at the median and from 23.01 to 0.90 ms at the 90th percentile. 34 of 35 individual calls took less than 1 ms. The slowest took 1.05 ms. Seed 57 returned ten digits after 68 flips in 0.85 ms, down from 20.97 ms. Every seed used the compiled path for all ten digits. A separate sweep during concurrent builds and compatibility checks had a 1.29 ms 90th percentile. [Serial sweep](seeds.json) · [Sweep during concurrent builds](concurrent-build-seeds.json)

### Where the time went

The compiler expands the actual library macro and checks the shape, order, and identity of its result for an opaque callback. This lets Wasm keep the counter and list construction in locals. The first version that retained Bel's runtime bookkeeping took 2.42 ms. Resolving it during the build brought the call to 1.21 ms. On long random paths the compiler compares the ordinary evaluator’s suspended computation and emits a jump when the same state recurs. For this program that took 211 symbolic evaluations, 42 full state comparisons and 13 distinct coin decisions with ten different output graphs. The preceding compiler made 7,771 symbolic evaluations and still needed a runtime fallback on some seeds. [Intermediate paired results](intermediate-runs.json) · [Build data](build.json)

The benchmark took 39.4 s to compile from a prepared compiler, compared with 70.5 s before. Preparing the two trusted-library instances took 18.3 s. The standalone module grew by 20,887 bytes. A second clean preparation from the performance checkout produced identical Wasm. [Build timings, settings and module hashes](build.json)

### When to investigate a new approach

Keep these two expressions as regressions. Give general improvements to ordinary calls and returns two experiments on the separate recursive collector. A 20% reduction would move its first call from 1.94 ms to 1.55 ms. If neither experiment reaches that mark while keeping the ten-digit 90th percentile under 1 ms in the serial seed sweep, profile how recursive calls allocate frames and return values, then try a different representation. A repeatable rise above 1 ms across seeds is grounds to reopen the collection and retry path. [Recursive program](../../../../experiments/compiled-closed-calls/behavior.rbel) · [Component measurements](collector-costs.json)

The recursive collector subsequently reached 1.21 ms in a fresh VM. [Ordinary-call measurements and allocation profile](../recursive-call-guards/README.md)

### Language checks

The guides passed 217 and 253 assertions. All 350 transcript outcomes agreed with the preceding compiler, including six known differences with the published examples. All 144 constrained resource cases agreed. There were 32 separate comparisons of pair identity, mutation, dynamic replacement and subsequent draws. All 33 loop comparisons agreed, including resuming the same saved continuation twice and replacing a macro inside a callback. Seventeen checks used an alias from a user-defined function with different counts, shared mutable output and resource limits. Counts through 32 can use the compiled collector. A larger count continues through ordinary Bel. [Check summary](checks.json) · [Corpus](corpus.json) · [Pair identity](pair-identity.json) · [Loop behavior](loop-semantics.json) · [Alias and range checks](macro-alias.json) · [Additional resource cases](resource-limits.json)

Repeat the seed sweep from `packages/rbel` with the previous module first and the new module second. The runner alternates their order across seeds. [Seed runner](../compiled-closed-calls/seeds.py)

```sh
evidence=target/bench/experiments
python3 "$evidence/compiled-closed-calls/seeds.py" "$PWD" \
  "$evidence/compiled-closed-calls/candidate.wasm" \
  "$evidence/compiled-effect-loops/candidate.wasm" "$trial/seeds.json"
```
