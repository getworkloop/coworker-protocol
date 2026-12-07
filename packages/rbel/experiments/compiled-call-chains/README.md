# Compiling mutable Bel call chains

This experimental backend compiles function bodies from a Bel source bundle to
standalone WebAssembly. Functions can call other compiled functions, including
callbacks supplied at runtime. The executable still uses the live Bel values for
functions, environments, operands, and returned pairs.

## Build and measure

From `packages/rbel` in the evaluator performance checkout, use the bootstrap
compiler built there, Node with Wasm multi-memory, Clang targeting wasm32,
`wasm-ld`, and WABT. The builder accepts `WASM_LD` and `WABT_BIN` for toolchains
installed outside PATH. It can also locate the linker in the active Rust sysroot.

```sh
python3 experiments/compiled-call-chains/build.py bench/evaluator-cases.rbel -o target/bench/call-chains.wasm
node bench/evaluator-cases.mjs target/bench/call-chains.wasm 0 --first=character --time-link
node bench/evaluator-cases.mjs target/bench/call-chains.wasm 0 --first=digits --time-link
```

Each process initializes the world, times one expression, then verifies the Bel
return value and the next random coin. The timer includes any compilation
triggered by the expression. The regular `rbel emit` command produces the
comparison build. For timings, alternate the two builds on the same machine
using fresh processes for each expression. This command runs the four paired
trials and saves the raw samples and module hashes.

```sh
target/rbel-wasm-bootstrap/bin/rbel emit bench/evaluator-cases.rbel -o target/bench/checkpoint.wat
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm target/bench/checkpoint.wat -o target/bench/checkpoint.wasm
python3 experiments/compiled-call-chains/compare.py target/bench/checkpoint.wasm target/bench/call-chains.wasm -o target/bench/first-calls.json
```

```sh
python3 experiments/compiled-call-chains/build.py bench/live-edit.rbel -o target/bench/call-chains-edit.wasm
node bench/live-bodies.mjs target/bench/call-chains-edit.wasm
python3 experiments/compiled-call-chains/build.py experiments/compiled-call-chains/mutation.rbel -o target/bench/call-chains-mutation.wasm
node experiments/compiled-call-chains/mutation.mjs target/bench/call-chains-mutation.wasm
```

## Archived comparisons

The saved benchmark builds, profiles, fixtures and raw results are available together. To rerun a historical comparison from `packages/rbel`, restore its inputs to the paths used by the original commands. [Benchmark checkpoints](../../bench/evaluator-checkpoints.tar.xz)

```sh
mkdir -p target/bench/experiments
tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments
```

## Execution

- The bootstrap reader resolves imports. The generator uses function and macro
  bodies to compile the branching and call structure of expressions. Runtime
  guards select those bodies using the current source pairs. The generator also
  covers short callbacks and expansions constructed by Bel macros.
- Parameters and intermediate values can stay in Wasm locals. When a callback,
  mutation, binding, or scheduler operation needs the existing evaluator, the
  compiled caller reconstructs its continuation with its chosen callee and
  already evaluated arguments. The ordinary evaluator resumes at that operation.
- Writes to source pairs invalidate cached code. Writes to data disjoint from
  the global definitions and macro templates can retain the existing library
  guards. Collection, a change of world, and a store affecting a protected
  definition invalidate the relevant caches.
- The private Wasm stack and guard tables occupy a second memory. The module has
  zero imports. This backend links against private symbols from the performance
  checkout's emitter. A different emitter layout needs a corresponding linker
  update.

## First-call milestone

Four alternating fresh processes per build and expression, on the same machine,
with seed 0 and the original Paul Graham definitions. The baseline was
`822de8502383`. Timings are medians, in milliseconds.

| Expression | Checkpoint | Compiled chains | Pairs allocated by compiled chains |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 238.82 | 90.74 | 791,499 |
| `(nof 10 (rand 10))` | 2,047.05 | 894.78 | 7,198,515 |

The compiled build passed 253 example assertions, displayed 13 observations,
and matched the checkpoint on the 350 published transcript cases, including the
six known differences from the guide. All 144 resource-limit outcomes matched.
The live-edit probe rebuilt the edited closure on its first call and reused
the new body on all 200 following calls.

## Reusing completed calls

The library compiler reads the first-order evaluator helpers from the same
source tree as the bootstrap compiler. It uses existing runtime checks on
the live definitions. Its temporary lists stay private until a Bel result
needs to retain them. Compiling this path and removing its temporary guest
pairs saved 22% on character lookup and 11% on ten digits across four paired
trials. This triggered a change of approach.

The next experiment records completed calls to globally reachable Bel
closures. A candidate must finish with stable definitions and arguments,
without intervening writes, random draws, stream operations, or control
transfers. A later call can reuse the result while its inputs and the
reachable globals still match. The argument key records sharing by identity.
The result recipe points back into the new inputs and reconstructs fresh
pairs, including shared tails. Garbage collection invalidates records.
Oversized graphs and unknown object lifetimes use ordinary execution.

Four alternating trials for each build and expression used seed 0, a fresh
process and an initialized VM. Each timing includes any linking triggered
by the expression itself.

| Expression | Previous compiled chains | With call reuse and compiled helpers | Guest pair allocations |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 88.71 ms | 53.44 ms | 791,499 → 306,995 |
| `(nof 10 (rand 10))` | 880.65 ms | 219.48 ms | 7,198,515 → 1,306,185 |

The candidate reserved 170 pages of private Wasm memory, up from 41 pages.
This adds 8.06 MiB per instance. Median initialization time was approximately
425 ms for both builds. Each timed call checked the returned Bel objects and
the following coin. Seeds 42 and 99 also matched. The candidate passed all
253 example assertions, displayed 13 observations, and matched the previous
build on the 350 transcript cases and all 144 resource-limit outcomes.

To reproduce the freshness, identity, mutation and randomness checks, run
these commands from `packages/rbel`.

```sh
python3 experiments/compiled-call-chains/build.py experiments/compiled-call-chains/replay.rbel -o target/bench/call-reuse-probes.wasm
node experiments/compiled-call-chains/replay.mjs target/bench/call-reuse-probes.wasm
```

In the instrumented probe, the closure returning a shared pair was replayed
19 times. Two structurally equal inputs still received distinct results,
and each result retained its own input tail. The global-reading closure
was replayed 18 times before an edit. Both the write and coin probes
executed their effects on every call.

The next measurements used **27 ms for character lookup and 110 ms for ten
digits** as their targets. Compare both expressions independently. If two experiments on the
same measured cost save less than 25% together on a targeted expression,
profile that expression again and test a different mechanism. A gain on
either expression can be kept when behavior checks pass.

Four CPU profiles per expression put 17% of character samples and 32% of
digit samples in pair validation, value classification and symbol lookup.
Constructing the argument graph for reuse accounted for a further 12%
of character samples. A shared next experiment is carrying validated values
through compiled reads and calls. The character-specific alternative is
to compile more of the list traversal itself.

[Paired timings](../../bench/results/evaluator/guarded-call-reuse/first-calls.json) ·
[CPU profiles](../../bench/results/evaluator/guarded-call-reuse/profile-summary.json)


## Compiling calls with temporary pairs

Two changes reused validation of pairs and symbols. Together they reduced
first-call time by 6% for character lookup and 22% for ten digits. This
crossed the threshold for trying a different approach on both expressions.

The compiler now emits Wasm for expressions inside a Bel closure and can
follow calls to other closures while their intermediate pairs stay private.
A result can point into the original inputs and hold fresh pairs with shared
tails. When a call needs an effect or exceeds the available space, the
ordinary evaluator takes over. A real write invalidates records that depend
on the changed data. The compiler reads the evaluator helpers from the
bootstrap source tree passed to the build.

| First expression after initialization | Previous backend | Compiled calls | Guest pair allocations |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 53.96 ms | 24.97 ms | 306,995 → 16,972 |
| `(nof 10 (rand 10))` | 223.09 ms | 119.58 ms | 1,306,185 → 599,218 |

Each median covers four alternating pairs of fresh Node processes. Timing
includes compilation and linking triggered by the call. Seeds 0, 42, and 99
returned the expected Bel values and left the next coin in the expected state.
Private Wasm memory grew by 65 pages, or 4.06 MiB per instance.

The guide passed 217 assertions. The optimization guide, including its imports,
passed 253. Each displayed 13 observations. All 350 transcript outcomes matched
the reference, including the six known differences from the published examples.
All 144 resource-limit outcomes matched. Additional probes exercised redefinition
during an operand, callbacks, lexical shadowing, cyclic input pairs, input
identity, and fresh output pairs. A 32-element user-written walk returned the
original tail in both builds.

A separate trial handed partially evaluated calls back to the evaluator.
On seed 0 it took 4.78 seconds for character lookup and 441 ms for ten digits.
Repeated handoffs redid work. The saved compiler uses whole pure calls.

Character lookup passed the 27 ms milestone. That set the next targets at
12.5 ms for character lookup and 110 ms for ten digits. If two changes to the same cost
save less than 25% together on the affected first call, profile it again and
change approach. A profile can also rule out a proposed change before coding
when its maximum saving falls short of the milestone.

Four profiles attributed about 16% of character samples to constructing
argument keys. Eliminating that entire cost would save about 4 ms against the 12.5 ms needed.
The digit run allocated about 599,000 guest pairs and spent 6% of samples
entering frames. These costs motivated the following experiments with compiled calls and
their dynamic context.

[Paired timings](../../bench/results/evaluator/compiled-temporaries/first-calls.json) ·
[CPU profiles](../../bench/results/evaluator/compiled-temporaries/profile-summary.json) ·
[Reproduction commands](../../bench/results/evaluator/compiled-temporaries/README.md)

## Compiled calls under dynamic bindings

| First expression after initialization | Previous compiler | Compiled dynamic calls | Guest pair allocations |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 24.59 ms | 23.28 ms | 16,972 → 13,247 |
| `(nof 10 (rand 10))` | 119.75 ms | 56.74 ms | 599,218 → 266,902 |

These medians include any linking triggered by the call. Each expression ran first in four paired, fresh processes per build. Compiled calls now honor dynamic shadowing and can check the original library definitions on first use. If an unfinished call read a dynamic binding, the evaluator retains the ordinary continuation. The guide and optimization guide passed, all 350 transcript outcomes agreed with the reference, and all 144 resource-limit outcomes matched.

The ten-digit run passed 110 ms. Its next target is 28 ms. Character lookup still targets 12.5 ms. A separate fresh-call probe took 21.42 ms to fetch the same character through `nth` directly. The next experiment should reduce the cost of checked arithmetic inside compiled list loops. Measure both the short and long traversals so first-use costs stay visible.

After two changes aimed at the same bottleneck, switch approach if their combined saving is below 25% on the affected first call. From this baseline that means 17.46 ms for the character or 42.56 ms for ten digits. Re-profile sooner when a cost accounts for too little time to reach the milestone.

[Paired timings](../../bench/results/evaluator/dynamic-scopes/first-calls.json) · [Traversal measurements](../../bench/results/evaluator/dynamic-scopes/character-costs.json) · [Experiments and verification](../../bench/results/evaluator/dynamic-scopes/README.md)

## Checked arithmetic in Bel loops

| First expression after initialization | Previous compiler | Checked loops and quasiquotes | Guest pair allocations |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 23.43 ms | 1.83 ms | 13,247 → 124 |
| `(nof 10 (rand 10))` | 56.28 ms | 44.35 ms | 266,902 → 216,040 |

Each median covers four alternating pairs on separate initialized VMs. The timed call includes any compilation and linking it triggers. Initialization medians were 247.32 and 246.53 ms. The new module uses 146,575 more bytes and 21 additional private Wasm pages.

The compiler recognizes pure tail-recursive functions from their live bodies and argument patterns. A counter can stay in a Wasm integer while the other arguments keep their Bel handles. The standard library's arithmetic constructs the same observable pair graph when a number escapes the loop. Ordinary virtual-function lookup and simple quasiquote expansion can also finish inside a compiled call. Dynamic overrides, edited dependencies, nested quasiquotes, unsupported values, and tight resource limits use the evaluator wherever the compiler cannot establish equivalence.

The accelerated arithmetic relies on an exact comparison of the initialized library's pairs, symbols, bindings, and macro registrations. The independent reference contains 15,002 pairs and can be regenerated from the ordinary compiler with `python3 experiments/compiled-call-chains/reference.py`. A write to a checked field invalidates the comparison. An unrelated edit to a standard library definition can also disable the optimization.

The next milestones are **1 ms for the character and 28 ms for ten digits**. After two experiments on one measured bottleneck, try a different approach if their combined reduction is below 25% on the affected expression. From this checkpoint that means 1.37 ms and 33.27 ms respectively. Re-profile sooner when eliminating the measured cost would still miss the milestone.

In separate fresh-VM probes, collecting ten constants took 11.14 ms and collecting ten real coins took 11.47 ms. The next digit experiment should compile the loop produced by macro expansion and resume it after each effectful call. The constant and coin loops give it a test independent of the random-number implementation.

[Paired timings](../../bench/results/evaluator/checked-loops/first-calls.json) · [Independent probes](../../bench/results/evaluator/checked-loops/costs.json) · [Verification and reproduction](../../bench/results/evaluator/checked-loops/README.md)

## Compiled lexical bindings and local effects

| First expression | Previous compiler | Compiled bindings and local effects | Guest pairs |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 1.85 ms | 1.94 ms | 124 → 124 |
| `(nof 10 (rand 10))` | 44.26 ms | 32.98 ms | 216,040 → 86,748 |

The compiler can retain updates to fresh binding cells across real random draws. Four alternating fresh-VM pairs measured a 25.5% saving on ten digits. The two guides, all 350 transcript outcomes, 144 constrained resource outcomes and 24 additional scope and random-state comparisons agreed with the reference. The first character lookup took 0.46 ms in a separate eager engine compilation experiment. Module construction took 19.35 ms in that mode.

The next digit experiment targets the reader and repeated evaluation after an effect. Two experiments should together bring the full first call to 24.74 ms or less. If they miss, compare a compiler that emits resumable blocks for expanded Bel functions. Character lookup calls for a separate experiment in executable preparation and startup.

[Measurements, checks and reproduction](../../bench/results/evaluator/compiled-local-effects/README.md)

## Compiled call expressions

`(nchar 65)` took **0.63 ms** on its first invocation, down from 1.94 ms. All four first calls returned `\A` in 0.62–0.66 ms with default Wasm settings. The compiler can finish a composition of ordinary calls before constructing a result-cache key. User-defined functions and captured operands use the same path. The ten-digit expression took 33.75 ms against 33.93 ms. The timings overlap.

Two reader experiments reached 28.49 ms for ten digits against 33.05 ms. Resuming individual operands also fell short of the 24.74 ms decision point. The next experiment compiles a complete macro-expanded loop and measures its lexical state, calls and effects together. Keep the character under 1 ms and change approach after two experiments on one cost when the full digit expression saves less than 25%.

[Measurements, behavior checks and reproduction](../../bench/results/evaluator/compiled-compositions/README.md)

## Resuming a compiled collector

An experimental compiler brought ten constants from 7.55 to 1.28 ms and ten coins from 7.30 to 1.35 ms. The full digit expression reached 25.90 ms against 32.23 ms when the compiled loop carried its state through ordinary Bel calls. A saved continuation observed the wrong accumulator on re-entry, and a callback could replace a macro that the compiler had already expanded. Limiting the optimization to closed expressions passed all 33 focused comparisons and took 29.84 ms. The checkpoint passed all 33.

Keep the 24.74 ms first-call target. The next compiler experiment should preserve a shared lexical cell through continuation capture and revalidate compiled definitions on return from a callback. The retained backend includes regression probes for both behaviors.

[Loop-state regression probes](loop-state.rbel) · [Measurements, source patches and reproduction](../../bench/results/evaluator/expanded-loop-states/README.md)

## Keeping temporary pairs across compiled calls

The first `(nof 10 (rand 10))` took **17.71 ms**, down from 33.98 ms across four alternating fresh-VM pairs. The first `(nchar 65)` took **0.63 ms**. A separate user-defined recursive collector improved from 25.72 to 16.33 ms. The compiler reclaims dead pairs when a call returns and preserves reachable lexical cells and mutations. That lets longer calls finish with their original macros and bindings. All 350 transcript outcomes and 144 resource outcomes agreed with the reference. The new pair tests and earlier continuation and macro replacement regressions passed.

The 24.74 ms decision point has been met. Keep the character under 1 ms and aim for **13.29 ms** for ten digits. Try compiling ordinary closure calls and lexical reads directly. Change approach after two experiments if they do not together save 25% on the full expression, or sooner when the measured cost cannot supply the 4.43 ms needed. A same-seed repeat still takes 10.36 ms.

[Private pair and lexical identity tests](temporary-stores.rbel) · [Timings, profile, compatibility and reproduction](../../bench/results/evaluator/compiled-pair-lifetimes/README.md)

## Compiling closed calls that use random values

An opt-in compiler reduced the first ten-digit expression from **27.07 to 5.72 ms** in alternating fresh VMs. A separately written recursive collector went from 15.27 to 1.89 ms. All 35 seed comparisons matched the ten values and the next eight coins. Five of the first 32 seeds exceeded the compiled decision tree, and three ran slower than the previous compiler.

Use **2 ms for the first ten digits** as the next decision point. Give the compiler two experiments on the surrounding loop and the rejection retry. The constant collector alone took 6.11 ms. Growing the tree by four coin flips already multiplied the build-time work sixfold. [Compiler](../compiled-closed-calls/README.md) · [Measurements and next experiments](../../bench/results/evaluator/compiled-closed-calls/README.md)

## First compiled character and ten-digit calls below 1 ms

The opt-in loop compiler returned the character in 0.28 ms and ten seeded digits in 0.88 ms on first use after initialization. All 35 seeds matched the ten results and the following eight coin flips. The next decision point is whether two general improvements can reduce the independent recursive collector by 20% while keeping the ten-digit 90th percentile below 1 ms. [Compiler](../compiled-effect-loops/README.md) · [Timings and compatibility](../../bench/results/evaluator/compiled-effect-loops/README.md)

## Compiled fraction addition and division

The compiler can run binary `+` and `/` on small nonnegative real fractions, including operands supplied at runtime. It checks the live Bel definitions, reduces the result exactly, and preserves the pair sharing produced by `simplify`. In two fresh-process batches on default Node, the first call to `(+ .05 (/ 19 20))` took 0.632 and 0.563 ms. [Recursive walk trace, first-call measurements and replay instructions](../../bench/results/evaluator/compiled-fraction-arithmetic/README.md)
