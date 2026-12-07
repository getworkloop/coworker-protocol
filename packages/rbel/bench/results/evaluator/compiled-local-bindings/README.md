# First calls for compiled local bindings and exact arithmetic

The opt-in compiler brings three-place `swap` and the literal expression `(^w 2+3i 3)` below 1 ms on an initialized VM in default Node. Each cell below gives the medians for two independent batches, A / B, in milliseconds. The p90 column gives the 90th percentile of first calls. The warm column gives the median of the five-call medians from each VM. [Raw samples, execution counters and Wasm hashes](measurements.json)

| Workload | Checkpoint first | Candidate first | Candidate first p90 | Candidate warm |
| --- | ---: | ---: | ---: | ---: |
| Three-place `swap` | 8.003 / 7.989 | 0.403 / 0.397 | 0.415 / 0.427 | 0.114 / 0.112 |
| `(^w 2+3i 3)` | 5.558 / 5.560 | 0.672 / 0.668 | 0.708 / 0.686 | 0.124 / 0.124 |
| `(+ .05 (/ 19 20))` | 0.530 / 0.533 | 0.538 / 0.534 | 0.573 / 0.541 | 0.114 / 0.114 |
| User-defined mutually recursive walk | 1.002 / 0.984 | 1.002 / 0.992 | 1.054 / 1.020 | 0.117 / 0.114 |

Each batch ran 24 adjacent baseline/candidate pairs per workload. Each observation started a separate Node 26.12.0 process on the same Apple M4 Max with default V8 14.6 settings, seed zero and 4,194,304 guest pairs. The runner initialized the library, rooted the arguments, and timed the first public `choose_args` call, including any compilation it triggered. It checked every returned value outside the timer, then took three warmups and five warm samples. Compiler order alternated within each workload. Both batches used separately rebuilt modules with matching hashes. The baseline was the pair-read checkpoint at `74ed63ea4747`. [Runner and fixture sources](../compiled-pair-reads/measure.py) · [Baseline checkpoint](https://github.com/getworkloop/wlp-mono/pull/1518)

| Workload | Paired median saving A, ms [95% interval] | Paired median saving B, ms [95% interval] |
| --- | ---: | ---: |
| Three-place `swap` | 7.597 [7.536, 7.716] | 7.593 [7.463, 7.665] |
| `(^w 2+3i 3)` | 4.889 [4.871, 4.914] | 4.893 [4.868, 4.918] |
| `(+ .05 (/ 19 20))` | -0.004 [-0.016, 0.000] | 0.000 [-0.004, 0.012] |
| User-defined mutually recursive walk | -0.005 [-0.011, 0.002] | -0.008 [-0.013, 0.002] |

Savings are baseline minus candidate within each round. The intervals use 8,000 bootstrap resamples of the paired differences with seed 393. Acceptance required both target medians and the fraction control below 1.000 ms in each batch. The walk could increase by at most the larger of 0.050 ms and 5% of its baseline. Both target intervals cleared zero.

## What changed

The original three-place swap expanded through 12 calls to `<=` and nine to `+`. All ran under a captured `bquote` binding. Allowing the arithmetic compiler to recognize the original binding recovered 3.87 ms of the full swap in an earlier 24-pair experiment. The remaining work included setting up lexical bindings, expanding the rotation and compiling those paths on first use.

The compiler now turns supported `let`, `with` and `withs` bodies into a sequence of reads from the live operands and allocations for the result. It tracks assignments to local cells and uses the registered Bel macro expander for forms such as `swap`. The generated code checks the live library, lexical environment, argument shape and available resources before using the result. When a check fails, the ordinary evaluator handles the call. [Compiler](../../../../experiments/compiled-effect-loops/local-blocks.mjs) · [Runtime checks](../../../../experiments/compiled-effect-loops/local-blocks.h)

Complex power called `c*` and `buildnum` three times each, including six simplifications. Replaying results at both function boundaries saved 3.51 ms in an earlier 24-pair experiment on the full call. The compiler can now match exact complex literals and construct the fresh result pairs from a compiler-evaluated library call. The measured `(^w 2+3i 3)` returns the exact Bel value for `-46+9i`. Bases or exponents supplied at runtime may take a different path.

## Startup, allocations and runtime inputs

Eight additional pairs per workload separated Wasm module compilation, VM construction and the neutral Bel initialization call. The final column counts guest pair allocations inside the first workload call, using the change in live plus reclaimed cells. Times are median milliseconds, from the pair-read checkpoint to the candidate.

| Workload | Module compile | VM construction | Bel initialization | Guest pairs allocated |
| --- | ---: | ---: | ---: | ---: |
| Three-place `swap` | 2.229 → 2.238 | 49.258 → 49.125 | 243.047 → 244.680 | 261 → 120 |
| `(^w 2+3i 3)` | 2.273 → 2.230 | 49.453 → 49.204 | 244.130 → 244.307 | 187 → 187 |
| Rotation of runtime inputs | 2.318 → 2.288 | 50.162 → 50.284 | 248.847 → 247.691 | 120 → 120 |

A user-written `permute-input` accepted a host-supplied triplet whose first and third elements shared the same pair. Its first full call went from **7.653 → 1.271 ms**. The returned list retained both references to that pair. Repeated calls allocated fresh list spines, including after collection and with different payloads. [Bel fixture](../../../../experiments/compiled-effect-loops/local-bindings.rbel) · [Identity and fallback checks](../../../../experiments/compiled-effect-loops/local-bindings.mjs)

## Verification

The candidate passed 217 guide assertions and 253 optimization assertions, showing 13 results in each guide. The published evaluator passed. Across the 350 transcript outcomes, 344 matched the published sources and the six recorded differences remained, with zero new regressions. The dynamic-binding suite passed seven probes and the mutation suite passed five. Rebuilding all eight timed modules after checking lexical shadowing reproduced the hashes from both timing batches. The new comparisons also exercised a parameter named `run`, a shadowed operator, dynamic rebinding, changes through pair aliases, malformed arguments, simultaneous and sequential destructuring, and a smaller root capacity. A second literal power, `(^w 1+2i 3)`, returned `-11-2i`.

Against ordinary Bel, the existing suites passed 17 loop and resource cases, six closure and restoration calls, and 32 comparisons of pair sharing and random draws over four seeds. Both post-collection edits also matched. [Random-call checks](../../../../experiments/compiled-closed-calls/behavior.mjs)

## Reproduce

Set `before_pkg` and `after_pkg` to the absolute `packages/rbel` directories for the parent and this checkpoint. Build the current bootstrap in each checkout and use the same WABT, Clang and Wasm linker. Both sides here used a compiler core whose 24 source components and seed matched the checkout, with SHA-256 recorded in the samples. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
work=$(mktemp -d)
make -C "$before_pkg" bootstrap
make -C "$after_pkg" bootstrap
backend=experiments/compiled-effect-loops
python3 "$before_pkg/$backend/prepare.py" "$work/before" --package "$before_pkg"
python3 "$after_pkg/$backend/prepare.py" "$work/after" --package "$after_pkg"
runner="$after_pkg/bench/results/evaluator/compiled-pair-reads/measure.py"
for batch in a b; do
  python3 "$runner" "$after_pkg" "$work/before" "$work/after" "$work/$batch" --pairs 24
done
for side in before after; do
  python3 "$work/$side/build.py" "$after_pkg/$backend/local-bindings.rbel" \
    --rbel "$after_pkg/target/rbel-wasm-bootstrap/bin/rbel" \
    --kernel-sources "$after_pkg/implementation/native/wasm/command" \
    -o "$work/live-$side.wasm"
done
node "$after_pkg/$backend/local-bindings.mjs" "$work/live-before.wasm" "$work/live-after.wasm"
```

For one independent startup and allocation sample, run the following in a fresh Node process. The probe also accepts `swap` and `power` with the corresponding module from a timing batch. [Probe](profile-call.mjs)

```sh
probe="$after_pkg/bench/results/evaluator/compiled-local-bindings/profile-call.mjs"
node "$probe" "$after_pkg" "$work/live-after.wasm" live
```
