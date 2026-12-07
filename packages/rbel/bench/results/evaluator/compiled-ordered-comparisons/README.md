# First calls with chained integer comparisons

Printing the symbol, space and string in `(prs 'what \ "he said")` makes the reader check whether its base is between 2 and 16. The opt-in compiler now compares 3–32 already evaluated operands of `<`, `<=`, `>` and `>=` directly when each is a canonical Bel integer from 0 through 128. The same code handles arguments from a compiled call or an `apply` tail. If an operand or a live binding falls outside those checks, the evaluator receives the original arguments. [Compiler change](../../../../experiments/compiled-effect-loops/backend.patch)

| First call | Parent A / B (ms) | Checkpoint A / B (ms) | Faster pairs |
| --- | ---: | ---: | ---: |
| `prs` | 54.143 / 54.264 | 30.897 / 31.200 | 24/24 |
| `record` with three calls to `pr` | 54.707 / 54.193 | 30.380 / 30.275 | 24/24 |
| User-defined range predicate | 7.599 / 7.588 | 1.697 / 1.688 | 24/24 |
| Read the bracket-function form | 27.704 / 28.458 | 25.393 / 25.471 | 23/24 |
| Exact-fraction addition | 0.817 / 0.821 | 0.833 / 0.826 | 11/24 |
| Three-place `swap` | 0.601 / 0.603 | 0.601 / 0.608 | 13/24 |
| Complex power | 1.016 / 1.021 | 1.029 / 1.016 | 12/24 |

Complex power exceeded the 1 ms target in both batches on both builds. Parent medians were 1.016 and 1.021 ms. Candidate medians were 1.029 and 1.016 ms. Fraction and swap remained below 1 ms.

Each batch ran 12 adjacent parent/checkpoint pairs per workload. Each side ran first six times. Every measurement used a fresh default Node 26.12.0 process on an Apple M4 Max, V8 14.6.202.34-node.39, seed zero and 4,194,304 guest pairs. After neutral initialization, the timer surrounded the first exported `choose_args` call on rooted input. Each process checked the full result and a second invocation outside the timer. The reader consumes its input on the first invocation and returns `nil` on the second. [Raw samples, paired intervals, allocation counts and module hashes](measurements.json)

The printer’s speculative evaluator steps fell from 784,696 to 89,718. Both modules allocated 81,827 guest pairs and returned the same 12 characters, `what he said`. The range workload passed 10 from the host to a user-defined `(def in-range (x) (<= 2 x 16))`. [Timing probe](first.mjs)

## Corpus checks

- All 469 standalone examples across 16 literate files matched the parent’s values or signaled errors. That includes 465 existing cases, the four regressions added here and both examples that explicitly call `bel`. The sweep checked the original assertions, ran session prerequisites and compared the seeded observations. [Standalone inputs, expected outcomes and replay](corpus-replay.tar.gz)
- The Bel guide passed 217 assertions and the optimization guide passed 257. Each also displayed 13 results or errors. The four new examples cover adjacent comparisons and the length cutoff, left-to-right operand effects, mixed-type short-circuiting and changing the comparator while evaluating an argument. [Executable examples](../../../../literate/bel-optimization-checks.rbel.md#L333)
- The published evaluator passed. All 350 transcript outcomes agreed with the reference run. Of these, 344 matched the published transcripts and the same six retained their recorded differences. During the first parallel run the recurrence observer’s assembler hit its 10-second timeout. The isolated full rerun used the original timeout and observed the expected recurrence.
- Another 25 focused expressions matched their expected values twice on each compiler. Seventeen caller-supplied input cases covered all four predicates, ties, lengths 32 and 33, integers at 128 and 129, fractions, symbols and mixed types. A separate diagnostic build observed nine chains entering the new helper and eight taking the existing paths.
- The standard benchmark checked direct reversal, reversal through PG’s evaluator and file loading. Their guest allocations matched the parent at 101, 2,868,607 and 116,645,499 pairs per call, respectively. The isolated first-call timings above used a separate run after all corpus work finished.

## Reproduce

Use absolute paths for `before_pkg` and `after_pkg`, the `packages/rbel` directories of parent `ca1bf506afe1` and this checkpoint. Build each bootstrap and use the same WABT, Clang and Wasm linker. The build manifest matched all 24 compiler sources and the seed. A fresh build from the checkout reproduced all 54 compiler files used for the sweep. Only `numeric-loop.h` differed from the parent. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
work=$(mktemp -d)
make -C "$before_pkg" bootstrap
make -C "$after_pkg" bootstrap
backend=experiments/compiled-effect-loops
python3 "$before_pkg/$backend/prepare.py" "$work/parent" --package "$before_pkg"
python3 "$after_pkg/$backend/prepare.py" "$work/candidate" --package "$after_pkg"
results="$after_pkg/bench/results/evaluator/compiled-ordered-comparisons"
python3 "$results/measure.py" build "$after_pkg" "$work/parent" "$work/candidate" "$work/timing"
python3 "$results/measure.py" time "$after_pkg" "$work/timing"
```

To reproduce a corpus case, extract the source archive and pass the runner its index. Case 265 prints `what he said`. Cases 465–468 are the new regression examples. Passing indices 0 through 468 checks the complete standalone suite.

```sh
tar -xzf "$results/corpus-replay.tar.gz" -C "$work"
python3 "$work/replay/replay.py" "$after_pkg" "$work/candidate" 265 --trials 1
```

The verification bundle assembles the full guide checks and the published transcript suite with the candidate. The transcript input is Paul Graham’s `belexamples.txt`. [Verification bundle instructions](../compiled-temporaries/README.md)

