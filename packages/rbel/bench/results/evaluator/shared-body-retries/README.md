# Sharing expensive failures across Bel closures

The opt-in compiler ran `(bel '(rev "able"))` in **1.47 s**, down from **2.53 s**. It discarded **47.1% fewer evaluator steps**. The warmed three-way `swap` took **2.36 ms**, compared with **2.40 ms** at the checkpoint. [Measurements and Wasm hashes](measurements.json)

| Wasm call | Checkpoint | Shared failure history | Sample |
| --- | ---: | ---: | --- |
| Nested Bel reversal | 2,527 ms | 1,472 ms | 4 alternating process pairs |
| Guide `swap`, first call after initialization | 15.40 ms | 15.46 ms | 24 alternating process pairs |
| Guide `swap`, warmed | 2.399 ms | 2.364 ms | 21 calls per median in the same pairs |
| Direct reversal | 0.119 ms | 0.117 ms | 5 trials per build |
| File load | 124.5 s | 74.8 s | 1 full load per build |
| Independent recursive ten-digit program | 16.46 ms | 16.53 ms | 14 alternating process pairs |

The checkpoint is the opt-in compiler at `37054f59b394`. The paired reversal and swap measurements used fresh Node processes on an Apple M4 Max with seed 0 and 4,194,304 initial pairs. Each reversal returned `"elba"`. The reversal timer starts on the second call. The swap test calls the guide’s assertion that rotating `(a b c)` returns `(b c a)`. Its first call follows initialization. The warm median follows the first call and 24 more calls. Both builds completed four successful compiled attempts, took 108,901 evaluator steps, allocated 173 pairs and discarded zero steps per first swap. The paired median timing difference was +0.2% on the first call and −1.1% warmed. The 95% paired bootstrap intervals were −1.2% to +1.7% and −3.5% to +0.8%, respectively. [Guide example](../../../../literate/bel.rbel.md#L7368) · [Timing harness](time.mjs)

## Which failures to share

During the nested reversal, 28 body addresses failed expensively across closures, accounting for 21.8 million discarded steps. Comparing complete body contents found 49 groups and 57.4 million steps. The largest group contained 1,262 closures with 1,262 separate copies of their body. The four largest groups contain branches from the macro expansion of Bel’s `ev`, which checks for a variable, a malformed form or a special form before dispatching a call. Together they discarded 24.2 million steps. The saved trace lists all 49 groups, with fingerprint-verified Bel forms for 41. An implementation keyed only by address took 2.03 s against a 2.64 s paired control. [Bel evaluator](../../../../literate/bel.rbel.md#L3045) · [Body groups](measurements.json)

After a compiled closure fails having spent more than 1,024 steps, the evaluator records its body fingerprint and identity in a 256-entry history for the current generation. A sibling with the same body can try a 1,024-step allowance immediately. The first closure keeps its usual allowance until a sibling also fails. Every 64th eligible trial gets its usual allowance, and a longer success clears the hint. The evaluator hashes complete bodies up to 256 nodes with an explicit stack. Oversized or cyclic bodies keep their original allowance. Each call evaluates its own bindings, and failed trials use the existing rollback and fallback paths. [Retry policy](../../../../experiments/compiled-effect-loops/trial-budget.h)

The nested reversal discarded 60,413,205 steps at the checkpoint and 31,935,291 with this rule. Both builds completed 70,854 of 84,818 compiled attempts and allocated 2,865,735 guest pairs. A separate instrumented build shortened 7,981 attempts. All ran in a different closure from the one that first recorded the failure. The guide swap triggered zero shortened attempts.

The first policy also shortened the original closure’s next attempt. That version took 1.47 s on the reversal, but increased `(map charn "abc")` from 53,088 to 73,850 allocated pairs. Waiting for two full-budget failures first took 1.77 s on the reversal. The retained rule restored `map charn` to 53,088 pairs and kept its paired time at 9.42 ms against 9.64 ms at the checkpoint.

In the same paired sample, the guide’s `(nof 10 (rand 10))` went from 36.9 to 25.8 ms. One quasiquote example used 2,012 pairs against 1,575 at the checkpoint and took 2.77 ms against 2.61 ms. [Quasiquote example](../../../../literate/bel.rbel.md#L1006)

## Language and example checks

The two normal guide checks passed 217 and 253 assertions, respectively, and each displayed 13 results. The full sweep verified 449 distinct assertions and 13 displays across 15 source files. Across three trials per example, 399 of 462 ran in under 1 ms at the median, compared with 394 at the checkpoint. The overall median went from 0.502 to 0.479 ms. The two full sweeps ran separately. Two nested `bel` examples that exercise dynamic binding went from 3.24 s to 1.17 s and from 3.85 s to 1.27 s. [Dynamic-binding examples](../../../../literate/bel-optimization-checks.rbel.md#L258)

All 350 transcript outcomes matched the checkpoint, including its six known differences with the published examples. The candidate matched 24 rollback comparisons, 32 identity and mutation comparisons, 2 edits after collection and 144 runs under resource limits. The closure fixture covered two different captures, a continuation, replacement of a live function and restoration. Its nested capture case returned both expected tags while 41,788 shortened attempts ran in other closures. Rebuilding the compiler from the performance checkout reproduced the Wasm for the evaluator, guide checks, closure fixture and named benchmarks using the same inputs. The fixture also passed with the checkout’s own bootstrap. [Closure fixture](../../../../experiments/compiled-effect-loops/shared-body-retries.rbel) · [Expected results](../../../../experiments/compiled-effect-loops/shared-body-retries.mjs)

## Reproduce

From the candidate’s `packages/rbel` directory, set `checkpoint` to the absolute path of the checkpoint’s `packages/rbel`. Run `make bootstrap` in each package if needed. Both compilers read the same Bel definitions and closure fixture. [Wasm toolchain setup](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
out=$(mktemp -d)
backend=experiments/compiled-effect-loops
timer=bench/results/evaluator/shared-body-retries/time.mjs
python3 "$checkpoint/$backend/prepare.py" "$out/checkpoint"
python3 "$backend/prepare.py" "$out/candidate"
for build in checkpoint candidate; do
  python3 "$out/$build/build.py" literate/bel-evaluator.rbel -o "$out/$build-bel.wasm"
  python3 "$out/$build/build.py" "$backend/shared-body-retries.rbel" -o "$out/$build-fixture.wasm"
done
node "$backend/shared-body-retries.mjs" "$out/checkpoint-fixture.wasm" "$out/candidate-fixture.wasm"
node "$timer" bel "$out/candidate-bel.wasm"
node "$timer" swap "$out/candidate-fixture.wasm"
```

Run the timer once per fresh process, alternating build order for each pair. The standalone fixture returns the rotated list directly. To time the exact guide assertion in this measurement, set `evidence="$PWD/target/bench/shared-body-retries-37054f59-AVAH71UQ"` to the saved run and use `node "$timer" swap "$evidence/candidate/guide.wasm" "$evidence/guide-groups.json"`, and substitute `checkpoint/guide.wasm` for the comparison.
