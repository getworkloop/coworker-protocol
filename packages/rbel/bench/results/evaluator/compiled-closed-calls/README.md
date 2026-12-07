# Compiling closed Bel calls and the next loop milestone

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

Give the compiler **two experiments to get the first complete ten-digit expression below 2 ms**. Compare the same fresh-VM workload, keep the character below 1 ms, and include the independent collector and long-retry seeds. If the collector still takes 2 ms to return ten constants, that alone warrants investigating how the compiler represents the expanded loop. [Component timings](collector-costs.json)

| First expression, seed 0 | Previous compiler | Closed calls |
| --- | ---: | ---: |
| `(nchar 65)` | 0.96 ms (0.94–0.99) | 0.95 ms (0.94–0.97) |
| `(nof 10 (rand 10))` | 27.07 ms (26.54–28.62) | 5.72 ms (5.66–5.76) |
| User-written recursive collector of eight three-bit values | 15.27 ms | 1.89 ms |

Four alternating pairs ran each main expression in a fresh Node process and initialized VM with default Wasm compilation. Timings include compilation and linking triggered by the first expression. Each run checked its result and the following coin. Initialization medians were 383 and 384 ms. The character used 124 guest pairs and the ten-digit expression used 535 in both builds. The independent program has its own source-derived decision table. [First calls](first-calls.json) · [Independent collector](../../../../experiments/compiled-closed-calls/behavior.rbel) · [Collector comparisons](collector-costs.json)

## What the two experiments should change

1. Compile the body produced by a repetition macro into an ordinary Wasm loop. Keep the accumulator and counter in compiled code across a checked callback. Continuation capture and live edits must still observe the shared Bel cells. Include the existing re-entry and callback macro-replacement examples. Ten constants cost 6.11 ms and ten primitive coins cost 5.74 ms in the same probe program. The full digit expression in that program cost 5.51 ms. Those controls put the surrounding loop first.
2. Compile the retry in the random procedure as a loop with a branch back to an earlier point. On an unfamiliar path preserve progress at the outstanding coin or call. The first 32 consecutive seeds took the short path on 27 runs. The other 5 took 21.44–34.36 ms, including 3 slower than the previous compiler. Seed 57 rejects its first four candidates and took 19.62 ms. All 35 tested seeds produced the same ten values and next eight coins as the previous compiler. [Seed sweep](seeds.json)

Extending the decision tree from 12 to 16 coin flips increased build-time evaluations of this one call from 1,291 to 7,771. The final table contained 28 distinct branch nodes and ten result graphs. From a prepared compiler the benchmark module took 12.5 s to build previously and 70.5 s with closed calls. The module grew by 18,782 bytes. These costs justify changing how retries compile before extending the tree again. [Build data](build.json)

## Correctness and earlier experiments

The ordinary and experimental compilers agreed on all 32 comparisons of pair identity, mutations, continuation exit, dynamic overrides, callee replacement and the following eight draws. Twelve additional runs with the same optimized program covered normal and constrained resources. The guides passed 217 and 253 assertions. All 350 transcript outcomes agreed with the preceding compiler, including the six known published-source differences. All 144 existing resource cases also agreed. Other checks exercised 112 numeric identity graphs, effects and rollback, continuation re-entry, macro replacement and private pair mutation. [Identity and effects](behavior.json) · [Generated calls under resource limits](limits.json) · [Corpus](corpus.json) · [Other checks](checks.json)

The previous 13.29 ms decision point led here. Direct closure calls and lexical slots together took 19.55 ms against 17.16 ms. Compiling complete bodies and macro expansions reduced counted evaluator steps, but the measured first expression still took 16.54 ms against 17.12 ms. These trials justified investigating execution across calls. [Earlier timings](earlier-experiments.json) · [Source deltas and paired runs](earlier-experiments.zip)

## Reproduce

Use the opt-in compiler preparation and second-program commands from its README. From `packages/rbel`, compare the saved previous module with a newly built benchmark module. The validated candidate is also available for direct timing. [Compiler and setup](../../../../experiments/compiled-closed-calls/README.md) · [Archived Wasm modules](../../../evaluator-checkpoints.tar.xz)

```sh
evidence=target/bench/experiments/compiled-closed-calls
previous=target/bench/experiments/compiled-pair-lifetimes/candidate.wasm
python3 experiments/compiled-call-chains/compare.py "$previous" "$trial/digits.wasm" -o "$trial/paired.json"
python3 "$evidence/seeds.py" "$PWD" "$previous" "$trial/digits.wasm" "$trial/seeds.json"
node "$evidence/limits.mjs" "$PWD" "$trial/stock.wasm" "$trial/behavior.wasm"
```
