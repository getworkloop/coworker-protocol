# First compiled fraction call below 1 ms

On an Apple M4 Max with default Node 26.12.0 and V8 14.6, the first call to `(+ .05 (/ 19 20))` took **0.632 ms** and **0.563 ms** in two independent batches. All 20 first calls returned the Bel number 1 in under 1 ms. A user function receiving all three operands from the host also met the target in all 20 runs. [Raw timings, counters, traces and verification](measurements.json)

## First call on an initialized VM

Each row gives the median in milliseconds. Each batch used ten new processes per workload per compiler, alternated compiler order, and rotated the workloads. Batch B reversed the order and used a compiler freshly prepared from the performance checkout. Its five standalone Wasm files reproduced the candidate hashes from batch A.

| Workload | Batch A before → after | Batch B before → after |
| --- | ---: | ---: |
| `(+ .05 (/ 19 20))` | 59.722 → **0.632** | 58.167 → **0.563** |
| `(def combine-fractions (x y z) (+ x (/ y z)))` with runtime operands | 62.380 → **0.522** | 60.532 → **0.564** |
| Empty branch in the fraction module | 0.110 → 0.111 | 0.101 → 0.107 |
| Three-way `swap` | 8.760 → 8.815 | 8.690 → 8.636 |
| Ten seeded digits | 0.639 → 0.636 | 0.600 → 0.605 |

The timer surrounds the exported `choose_args` call with an encoded, rooted argument list. Each process used default V8 compilation and the normal Node live linker, initialized Bel once with an input that skips the expression, and checked the result outside the timer. After three warmups, five timed calls gave warm fraction medians of **0.123 and 0.117 ms**. The empty branch took 0.096 and 0.092 ms warm. Fresh candidate calls ranged from 0.530 to 0.865 ms across both batches.

The benchmark reserved 4,194,304 guest pairs and 4,096 private evaluator slots. With the host’s default 2,097,152 guest pairs, eight more fresh processes measured 0.637 ms first and 0.124 ms warm. Startup remains separate. For the benchmark heap, Wasm module preparation took about 2.4 ms, VM creation about 53 ms, and Bel initialization 259–266 ms on the candidate.

## What the recursive walk showed

On the checkpoint compiler (`fa58eeabc4ea`), 9,234 calls to `map` reached 98 levels of nesting. The outermost calls spent 36.52 ms including their callees. An adjacent pair of clock reads across those intervals totaled 0.18 ms. Those traversals allocated 132,658 argument pairs and 158,873 binding or scope pairs. Zero pairs from either category appeared in results published from the private arena. The independent 128-element list copy published exactly the 128 result pairs it constructed.

| List-walk experiment | Fraction first, before → after | Caller-supplied first, before → after | Decision |
| --- | ---: | ---: | --- |
| Carry pending result heads in compact recursive frames | 60.72 → 51.01 ms | 60.00 → 50.87 ms | 16% on the target. Try the second approach. |
| Compile a whole traversal with a pure value-selecting callback | 58.05 → 41.47 ms | 58.60 → 41.38 ms | 29% on the target. Reprofile at this checkpoint. |

The second approach also took the independent list copy from 1.123 to 0.818 ms. On its instrumented fraction build, `map` still accounted for 14.5 ms inclusive. Calls through `apply` accounted for 27.1 ms inclusive. These timings overlap. The original walker trials also timed the host packing the single argument. Both walker prototypes are archived for separate list workloads. [Sources, diagnostic patches and replay driver](replay.tar.gz)

## What the compiler now does

The existing integer compiler recognizes the live standard arithmetic operators and checks their dependencies. It now also reads small nonnegative real fractions for binary `+` and `/`. Generated Wasm performs exact integer arithmetic, reduces the result by its greatest common divisor, and constructs the same Bel pair graph as `simplify`, including the shared final `i1` cell. Operands may come from variables, closures or the host. The operator and its arguments are still evaluated in their usual order. [Arithmetic implementation](../../../../experiments/compiled-call-chains/numeric-loop.h)

The arithmetic change alone delivered the final timings with the original list walker. Both runtime operators executed, speculative evaluator work fell from 694,475 steps to zero, and guest allocations fell from 54,008 pairs to **174**. Changing the caller’s input to 1/4, 1 and 2 produced 3/4 on the same compiled function.

The new path admits numerator and denominator components up to 32 and bounds expanded unary intermediates and result size. Larger values, division by zero, other numeric representations, edited definitions, dynamic overrides and constrained runs retain ordinary evaluation. The two guides passed 217 and 253 assertions. All 350 published transcript outcomes matched the checkpoint, including its six known differences from the published text. The numeric comparison checked 138 result graphs or errors against ordinary Bel. The 144 resource cases, 24 effect and rollback cases, 32 pair identity and edit cases, and 35 seeds of ten digits followed by eight coin flips also matched. [Numeric regression program](../../../../experiments/compiled-call-chains/numeric-loops.rbel) · [Graph and override checks](../../../../experiments/compiled-call-chains/numeric-loops.mjs)

## Reproduce

Use two checkouts with built bootstrap bundles and the opt-in compiler toolchain. Set `before_pkg` to the absolute `packages/rbel` path at `fa58eeabc4ea31935e31828e33fe45348364939c` and `pkg` to the corresponding path in the updated checkout. The driver builds the same ordinary RBEL entry programs, runs both fresh-process batches and writes their samples as JSON. Add `--walks` to include the recursive trace and both list-walk experiments. [Toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure) · [Replay kit](replay.tar.gz)

```sh
work=$(mktemp -d)
tar -xzf "$pkg/bench/results/evaluator/compiled-fraction-arithmetic/replay.tar.gz" -C "$work"
python3 "$before_pkg/experiments/compiled-effect-loops/prepare.py" "$work/before" --package "$before_pkg"
python3 "$pkg/experiments/compiled-effect-loops/prepare.py" "$work/after" --package "$pkg"
python3 "$work/replay/run.py" "$pkg" "$work/before" "$work/after" "$work/results"
```
