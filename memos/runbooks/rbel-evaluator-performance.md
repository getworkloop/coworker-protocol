# Speed up the rbel evaluator

Use this runbook when a Bel program runs slowly and you suspect other programs
pay the same cost. A good experiment shows whether a user-written function gets
faster, how much time the original workload saves, and whether both still
behave the same way.

## 1. Pick one cost and predict the result

Name the operation, where the cost arises, and what you expect to measure.
For example, the Wasm compiler already has the evaluated arguments to a call
in rooted slots. For many calls it then allocates a Bel list to pass them to
the callee. Passing those values directly to a known two-argument function
should reduce pairs allocated per call. Whether that saves appreciable time
is a separate question. [Compiler call handling](../../packages/rbel/implementation/native/wasm/self-compiler.rbel.md)

## 2. Measure the baseline

From the repository root, run `make -C packages/rbel bench`. Save a copy of
`packages/rbel/target/bench/latest.json` before the next run overwrites it.
The suite exercises list reversal directly and through PG’s evaluator, plus a
file load. It records execution time and guest pair allocations per call, with
separate timings for compilation, assembly, and the first result.
[Benchmark commands and metric definitions](../../packages/rbel/README.md#benchmarks)

Use Node/V8 with its default Wasm compilation settings for routine experiments.
Record the Node and V8 versions and use the same configuration for both builds.
For the 1 ms target, time the first call on an initialized VM. Report warm
calls and startup separately. When investigating startup, time module
preparation and guest initialization as well. A second engine is useful when
the question concerns deployment or an apparent engine-specific cost.
[Cross-engine measurements and replay instructions](../../packages/rbel/bench/results/evaluator/standalone-engines/README.md)

Choose a few focused probes for the hypothesis and keep them the same across
builds. For the fixed-arity experiment, run these four probes alongside the
existing suite.

| Probe | What to check |
| --- | --- |
| Repeated calls to a user-defined function such as `(def pick (x y) y)` | Consume the returned value and measure time and pairs per call. |
| A user-written recursive walk over a fixed list | Check that it reaches the expected tail and whether the saving accumulates across calls. |
| `(nchar 65)` | Check for `\A` and time the complete character lookup. |
| `(nof 10 (rand 10))` | Reset to the same seed and starting state for each trial. Compare all ten draws and the following `(coin)`. |

## 3. Change one mechanism and rerun

Build the baseline and candidate with the same toolchain. For the example
above, change only how the compiler passes arguments. Keep the evaluator’s
`number` shortcut enabled in both builds. Use the same machine, runner, heap
settings, inputs, and warmup on both sides. Alternate baseline and candidate
trials. Time the call on an initialized VM and check its result outside the
timed interval. Report the median and spread across trials alongside pairs per
call. If the timing difference is within the observed variation, record the
timing result as inconclusive.

## 4. Check the behavior the change could break

Turn the most plausible failure into an executable example. For direct calls,
use operands with observable side effects and have one mutate the selected
callee’s code. Check that each operand runs once, left to right, and that
dispatch sees the mutation with the values already computed. Run this example
on both builds and compare the result.

With the candidate portable compiler from the benchmark build, run the guide,
the optimization regression examples, and the published Bel compatibility
corpus from the repository root.

```sh
cd packages/rbel
target/rbel-wasm-bootstrap/bin/rbel check literate/bel.rbel.md
target/rbel-wasm-bootstrap/bin/rbel check literate/bel-optimization-checks.rbel.md
make bel-compatibility
```

## 5. Keep, revise, or revert

Keep the change when ordinary Bel code improves, the behavior checks pass,
and the other workloads show no material regression. If allocations fall but
runtime stays flat, record that distinction. If only the motivating example
gets faster, investigate what makes it different before adding the complexity.

After a general improvement, run a second comparison on the improved build
with the existing `number` shortcut enabled and disabled. If its benefit has
become negligible, try removing it and rerun the behavior checks.

Save a short note alongside the benchmark results. Include the change and
build identifiers, the command and seed needed to reproduce the run, before
and after timings and allocations, the behavior check outcome, and the
decision. A reverted experiment is worth recording too.
