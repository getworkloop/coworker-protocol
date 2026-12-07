# Compiling short Bel call expressions

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

| First call after initialization | Previous compiler | Compiled call expressions | Guest pairs |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 1.94 ms (1.90–2.31) | 0.63 ms (0.62–0.66) | 124 |
| `(nof 10 (rand 10))` | 33.93 ms (32.57–35.05) | 33.75 ms (33.71–34.02) | 86,748 |

The values are medians and observed ranges from four alternating fresh-process pairs. Each expression ran first on a newly initialized VM with default Node settings. The timer includes any compilation or linking triggered by the expression. Both builds allocated the same number of pairs on these calls. The ten-digit timings overlap. The output and following coin agreed with the seeded generator for seeds 0, 42 and 99. [Paired timings](first-calls.json)

The compiler emits Wasm for short nested calls using their live operators, lexical bindings and literals. It can pass a computed number through the ordinary virtual-function table to the existing compiler for arithmetic loops. A completed pure call returns directly to its caller before the runtime builds a result-cache key. Changing a function body or introducing a dynamic override keeps ordinary Bel behavior. Calls requiring effects or continuations can continue through the evaluator. The user-written lookup, its alias and a closure capturing a selector all used the new code. [Composition and edit checks](compositions.json)

The module grew by 27,434 bytes. In a separate comparison, constructing the module took 2.18 and 2.35 ms. World initialization took 247.96 and 247.24 ms. The next character lookup took 0.27 and 0.11 ms. [Startup and repeat timings](startup.json)

## Digit experiments

The previous checkpoint set a 24.74 ms decision point for two reader experiments. Letting the reader advance a shared cursor, then reclaiming unreachable private pairs, took the full first digit call from 33.05 to 28.49 ms. Guest allocations fell from 86,748 to 23,090. The saving was 13.8%. Faster range and equality checks helped the empty-input reader, but a seed-0 digit trial took 35.62 ms. [Paired reader trials](reader-trials.json) · [Reader stages](reader-stages.json) · [Reader experiment patch](reader.patch)

A separate prototype resumed at a pending effect or operand using ordinary Bel continuation frames. On seed 0 it paused 23 times, saved 39 frames and carried 43,619 steps of evaluation through those pauses. Ten digits took 34.89 ms against 34.41 ms in its matched control. These prototypes remain experiments. [Paired resume trials](resume-trials.json) · [Counters](resume-counters.json) · [Resumption experiment patch](resume.patch)

## Next decision

Compile the complete loop produced by macro expansion. Keep its lexical variables in Wasm across ordinary calls and expose a Bel continuation when guest code captures one. Use `(nof 10 'x)`, `(nof 10 (coin))` and the four-character binary reader to locate the gain. Keep the character lookup under 1 ms and compare all ten digits and the following coin on fresh VMs.

Give one measured bottleneck two experiments to take at least 25% off the full first call. Keep the existing digit decision point of 24.74 ms as the next target. Reconsider earlier if eliminating the measured work could not recover the roughly 8 ms needed. If compiling expanded loops misses that mark, profile a standalone compiled loop against its guest calls before adding more compiler cases.

## Behavior checks

The guide passed 217 assertions and the optimization guide passed 253. Each displayed 13 observations. All 350 transcript outcomes agreed with the comparison results, including the six known differences from the published guide. All 144 resource outcomes matched. The numeric suite checked 112 value and pair-identity graphs. The new composition suite checked eleven cases on three seeds plus three constrained configurations. The effect suite compared 24 runs with twelve following coin flips each. [Guide](guide.log) · [Optimization guide](optimization.log) · [Transcripts](corpus.json) · [Resource outcomes](limits.json) · [Numeric checks](numeric.json) · [Effects](effects.json) · [Composition checks](compositions.json)

With the existing `number` shortcut disabled in both evaluator paths, the first character and digit medians were 0.62 and 34.56 ms. The matched enabled artifact took 0.62 and 34.60 ms. The isolated predicate previously showed a benefit from keeping that shortcut. [Toggle comparison](number-off.json) · [Isolated predicate timings](../compiled-local-effects/rebuild-and-predicate.json)

## Reproduce

Run from `packages/rbel` with the toolchain in the backend README.

```sh
backend=experiments/compiled-call-chains
previous=target/bench/experiments/compiled-local-effects
result=target/bench/experiments/compiled-compositions
trial=$(mktemp -d)
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial/candidate.wasm"
python3 "$backend/compare.py" "$previous/candidate.wasm" "$trial/candidate.wasm" -o "$trial/first-calls.json"
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/composed-calls.rbel" -o "$trial/reference.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/reference.wat" -o "$trial/reference.wasm"
python3 "$backend/build.py" "$backend/composed-calls.rbel" -o "$trial/compositions.wasm"
node "$backend/composed-calls.mjs" "$trial/reference.wasm" "$trial/compositions.wasm"
python3 "$backend/build.py" "$result/reader-probe.rbel" -o "$trial/reader.wasm"
node "$result/reader-probe.mjs" "$trial/reader.wasm" read-four
```
