# Reusing pair reads in compiled Bel calls

The generated Wasm runtime calls three helpers to read a pair’s head, read its tail, and test whether a handle denotes a live pair. Each helper only reads the guest heap. Declaring them `pure` lets Clang reuse a result across repeated reads where a possible write has not intervened. The reads still depend on heap state, including changes made through another reference to the same pair.

On main revision `4dfffa919897`, the change removed 132,037 of 518,978 pair-validity checks in three-place `swap` (25.4%) and 50,232 of 245,356 checks in complex power (20.5%). Those counts cover the whole exported call, starting after argument encoding and ending before result decoding. Separate instrumented modules increment a counter in the Wasm function exported as `pair_valid`. The timing runs use normal modules.

## Default Node first calls

Each of 16 pairs per example used separate fresh Node 26.12.0 processes, default V8 14.6 settings on an Apple M4 Max, a 4,194,304-pair VM, and seed zero. The runner initialized Bel, rooted the input, and timed the first `choose_args`. It verified the result outside the timed interval, then ran three warmups and five measured calls. Compiler order alternated within each workload. The paired saving is the median of within-round differences. Warm results are medians of the per-VM medians. [Raw samples and module hashes](measurements.json)

| Workload | First call, main → change (ms) | Paired first-call saving (ms) | Warm, main → change (ms) |
| --- | ---: | ---: | ---: |
| Three-place `swap` | 12.247 → 11.745 | 0.399 | 3.717 → 3.463 |
| `(^w 2+3i 3)` | 8.390 → 8.224 | 0.115 | 1.949 → 1.881 |
| `(+ .05 (/ 19 20))` | 0.826 → 0.819 | 0.006 | 0.173 → 0.173 |
| User-defined mutually recursive walk | 1.544 → 1.528 | -0.001 | 0.178 → 0.178 |

Both compilers returned `(b c a)`, the exact Bel value for `-46+9i`, the number `1`, and the symbol `odd`, respectively. Compiled attempt counts, successful attempts, and evaluator steps matched throughout. The candidate passed 217 guide assertions and 253 optimization assertions, showing 13 results in each guide. The 350 transcript outcomes retained the six known differences from the published sources, and the published evaluator passed. Seven dynamic-binding and five mutation probes also passed.

## Reproduce the comparison

Use the package’s bootstrap and opt-in Wasm toolchain in a checkout of the parent revision and a checkout of this checkpoint. Set `before_pkg` and `after_pkg` to their absolute `packages/rbel` directories. Each compiler is prepared with its own package sources. The shared frontend and kernel sources for the timed builds come from the checkpoint. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
work=$(mktemp -d)
python3 "$before_pkg/experiments/compiled-effect-loops/prepare.py" "$work/before" --package "$before_pkg"
python3 "$after_pkg/experiments/compiled-effect-loops/prepare.py" "$work/after" --package "$after_pkg"
bench="$after_pkg/bench/results/evaluator/compiled-pair-reads"
python3 "$bench/measure.py" "$after_pkg" "$work/before" "$work/after" "$work/samples"
python3 "$bench/count_checks.py" "$after_pkg" "$work/samples"
```
