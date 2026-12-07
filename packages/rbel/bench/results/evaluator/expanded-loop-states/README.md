# When to change the loop compiler

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

Use **24.74 ms** as the next decision point for the first complete evaluation of `(nof 10 (rand 10))`. That is a quarter off the 32.98 ms milestone. Give a mechanism two distinct experiments. Reconsider it sooner if eliminating its entire measured cost would save less than 8.24 ms, or a callback can observe a language change. Keep the first character lookup under 1 ms and compare all ten digits and the following coin.

## What changed the decision

Each timing below is a median of four alternating fresh-process pairs. Both sides used the same machine, seed 0, 4,194,304-pair initial VM, and default lazy Wasm compilation. The timer starts after ordinary VM initialization and includes compilation or linking triggered by the first invocation. The baselines in different rows are independently measured.

| Experiment | Paired control | Candidate | Candidate guest pairs |
| --- | ---: | ---: | ---: |
| Compile the expanded collector into a Wasm loop | 32.78 ms | 29.17 ms | 80,764 |
| Compile 200 expanded library procedures alongside that loop | 29.09 ms | 31.76 ms | 66,919 |
| Carry the collector through a slow call in an ordinary Bel closure | 32.23 ms | 25.90 ms | 70,802 |
| Carry the random rejection loop the same way | 26.06 ms | 25.95 ms | 70,208 |
| Allow only a checked small count and a loop body with closed primitive operations | 33.58 ms | 29.84 ms | 84,124 |

The ordinary macro expander produced the collector. Its generated code kept the counter and accumulator in Wasm locals. Collecting ten constants fell from 7.55 to 1.28 ms, and ten real coins from 7.30 to 1.35 ms. Reading a four-character number still took about 9.45 ms on that cold probe. The experiment recognized the standard collection macro. Its lowering derived the loop from the expansion, with the count and body supplied at the call site. A separately written source fixture reached 24.55 ms. The benchmark above uses the original program. [Loop controls](loop-controls.json) · [Expanded forms](expanded-forms.json) · [Lowered loop](native-loop.inc) · [Source fixture comparison](source-fixture-paired.json)

On the original digit program, the resumable collector took 25.38–26.00 ms and the character lookup took 0.55–0.60 ms. The closed version took 29.35–30.38 ms and 0.59–0.61 ms respectively. The native-only loop had one character observation of 1.29 ms. The seeded comparisons used seeds 0, 42 and 99 and checked the next coin after each first invocation. [Native loop](native-paired.json) · [Compiled callees](callee-paired.json) · [Resumable collector](resume-paired.json) · [Rejection loop](retry-paired.json) · [Closed iteration](closed-paired.json) · [Seeded checks](seed-checks.json)

## Two behaviors the compiler has to preserve

- A collector keeps its accumulator in a mutable binding. Capturing the continuation inside the callback, finishing the loop, and invoking that continuation twice grows the result from two elements to four and then six. The closure prototype returned two elements each time. It had saved the accumulator value at capture time.
- A callback can change the meaning of `push` before the collector uses it. Replacing it with a function that returns `nil` makes the reference collection return `nil`. The prototype returned all three items.

The checkpoint agreed with the ordinary emitter on all 33 focused comparisons. The unrestricted resumable prototype matched 27. Both differences reproduced on all three seeds, even though its ten digits, following coin, and the 24 pre-existing effect comparisons passed. Restricting the loop body to closed expressions and a small verified count restored agreement on all 33. These experiments stayed out of the retained compiler. [Checkpoint comparisons](checkpoint-behavior.json) · [Unrestricted comparisons](prototype-behavior.json) · [Restricted comparisons](closed-behavior.json) · [Existing effect checks](existing-effects.json)

The next experiment should preserve the actual accumulator cell across calls that can capture a continuation and recheck compiled definitions after callbacks that can edit them. On invalidation, resume the ordinary evaluator with the value the callback already returned. The regression probes exercise re-entry and macro replacement. Measure the full digit expression before spending another iteration compiling more library bodies. [Focused regression source](../../../../experiments/compiled-call-chains/loop-state.rbel) · [Regression runner](../../../../experiments/compiled-call-chains/loop-state.mjs)

## Reproduce

Run with the toolchain described in the compiled-call-chains README. The script checks the checkpoint source hashes, copies the compiler into a new scratch directory, and applies the archived diagnostic changes there. The `--variant` choices are `native-loop`, `callee-bodies`, `resumable`, `retry-loop` and `closed-iterations`.

```sh
cd packages/rbel
result=target/bench/experiments/expanded-loop-states
trial=$(mktemp -d)
python3 "$result/reproduce.py" "$PWD" "$trial/resume" --variant resumable
python3 "$result/reproduce.py" "$PWD" "$trial/closed" --variant closed-iterations
python3 "$result/reproduce.py" "$PWD" "$trial/controls" --variant native-loop --source "$result/costs.rbel"
node "$result/control.mjs" "$trial/controls/checkpoint.wasm" ten-coins "$PWD"
node "$result/control.mjs" "$trial/controls/native-loop.wasm" ten-coins "$PWD"
```

To run the two regressions against the retained compiler, compile the same probe with both emitters.

```sh
backend=experiments/compiled-call-chains
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/loop-state.rbel" -o "$trial/reference.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/reference.wat" -o "$trial/reference.wasm"
python3 "$backend/build.py" "$backend/loop-state.rbel" -o "$trial/checkpoint.wasm"
node "$backend/loop-state.mjs" "$trial/reference.wasm" "$trial/checkpoint.wasm"
```
