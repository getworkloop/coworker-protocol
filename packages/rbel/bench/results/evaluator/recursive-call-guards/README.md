# First calls through user-written recursion

The first call to `draw-items` took **1.21 ms** after the opt-in compiler reused its table of verified library pairs. The checkpoint took **1.34 ms** in the same run, a 10.1% improvement. Both beat the 1.55 ms target from the earlier 1.94 ms measurement. The collector still takes longer than 1 ms. [Recursive Bel program](../../../../experiments/compiled-closed-calls/behavior.rbel) · [Raw samples, checksums and counters](measurements.json)

| First operation after initialization | Checkpoint | With table lookup |
| --- | ---: | ---: |
| Collect eight three-bit values, median of 12 runs | 1.344 ms | 1.209 ms |
| Return `(nchar 65)`, median of four runs | 0.189 ms | 0.190 ms |
| Return ten random digits, median across 35 seeds | 0.591 ms | 0.609 ms |
| Return ten random digits, 90th percentile across 35 seeds | 0.678 ms | 0.701 ms |

Each measurement started in a fresh Node process with a fresh Wasm instance, after initialization and selector encoding. For the collector, twelve groups exercised all six orderings of the three implementations twice. The first experiment copied the verified pairs into the ordinary scan's marks and took 1.266 ms. The second looked up membership directly and was faster than the checkpoint in eleven of twelve groups. All 35 ten-digit calls took less than 1 ms, with a maximum of 0.852 ms. Every digit and each seed’s following eight coins matched the saved checkpoint. Median initialization was 253 ms for both builds. [Historical measurements and decision point](../compiled-effect-loops/README.md)

## What the evaluator does

The compiler already checks the live standard library against a graph of pairs. Every pair in that graph links to another verified pair, an atom or the current world. When deciding which values are reachable from global bindings, the evaluator can stop at a verified pair. It still walks the world, user-defined bindings and additional templates. A write to a protected pair invalidates the scan. Collection or a new verification discards a scan that depended on the previous table. [Library verification](../../../../experiments/compiled-call-chains/certify.h) · [Global reachability scan](../../../../experiments/compiled-call-chains/runtime.c)

The two experiments fell short of a 20% improvement against the same-day control. A diagnostic build counted 135 temporary pairs during the collector call. The eight numeric results accounted for 93, and nine lexical bindings used another 18. The evaluator copied 101 pairs into the guest heap to publish the result, including the eight links of the returned list. It reached nine levels of nested execution and materialized zero suspended continuation frames or argument-list pairs. The next measurement should time construction and publication of the returned graph separately before changing how calls represent their frames. [Allocation counters](measurements.json)

## Compatibility

Both guides passed, with 217 and 253 assertions. All 350 transcript outcomes matched the checkpoint, including the same six differences with the published examples. All 144 constrained executions agreed on results or errors. The independent program passed 32 comparisons covering pair identity, dynamic binding, mutation and subsequent coins. Two additional sequences forced garbage collection, collected again, then replaced either the user-defined callee or the coin function. Both replacements took effect on the next call. [Independent checks](../../../../experiments/compiled-closed-calls/behavior.mjs)

## Reproduce

From `packages/rbel`, run the following commands once at the checkpoint revision recorded in the measurements and once at this revision. Give `results` a separate empty directory for each build. The compiler uses Clang targeting Wasm, `wasm-ld`, WABT 1.0.39 and Node with Wasm multi-memory support. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
make bootstrap
results=$(mktemp -d)
python3 experiments/compiled-effect-loops/prepare.py "$results/compiler"
python3 "$results/compiler/build.py" experiments/compiled-closed-calls/behavior.rbel -o "$results/collector.wasm"
python3 "$results/compiler/build.py" bench/evaluator-cases.rbel -o "$results/benchmark.wasm"
node bench/results/evaluator/compiled-closed-calls/first.mjs "$PWD" "$results/collector.wasm" collect 0 next
```

With `checkpoint` and `candidate` set to the two output directories, compare the first calls and the serial seed sweep.

```sh
python3 experiments/compiled-call-chains/compare.py "$checkpoint/benchmark.wasm" "$candidate/benchmark.wasm" -o "$candidate/first-calls.json"
python3 bench/results/evaluator/compiled-closed-calls/seeds.py "$PWD" "$checkpoint/benchmark.wasm" "$candidate/benchmark.wasm" "$candidate/seeds.json"
```
