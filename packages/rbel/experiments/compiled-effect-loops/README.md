# Compile Bel loops and random retries to Wasm

This opt-in compiler expands the standard `nof` macro in a compiler-owned Bel instance. It follows the expanded code with an opaque result for every callback. For each count from zero through 32 it checks that the macro calls its operand in order, only mutates private accumulator cells, and returns a fresh list containing those exact results. The generated Wasm can then keep the counter and the list under construction in local values.

The compiled loop accepts a literal or bound value, the original coin primitive, or a closed call whose effects the compiler has checked. It checks the live macro identity so the same code works through an alias. Callbacks that edit definitions, capture continuations, inspect the local scope, or otherwise need the evaluator can run through ordinary Bel from the start. Dynamic overrides, reachable evaluator caches, and limited resources also preserve the existing execution path.

For a closed call that draws random bits, the compiler explores both possible values of each coin. At every fourth bit it can compare the stock evaluator’s suspended task, including its continuation, bindings, queue, and changes to the initial heap. A one-to-one correspondence between fresh pairs preserves identity and sharing. Reaching the same state allows a branch back to the earlier decision. The resulting Wasm still calls the real coin primitive for every draw. A per-call limit of 128 draws returns an unusually long path to the ordinary evaluator after restoring the generator. For a deterministic call whose arguments match, the compiler can return a known value or allocate a fresh result graph that preserves shared references. [Measurements and compatibility checks](../../bench/results/evaluator/compiled-effect-loops/README.md)

For supported `let`, `with` and `withs` bodies, the compiler can read operands from the caller, perform local assignments and construct the result directly. It resolves nested macros in their registered library environment. Calls with changed bindings, unsupported effects or too little space use the ordinary evaluator. [First-call measurements and runtime-input tests](../../bench/results/evaluator/compiled-local-bindings/README.md)

When the original ordered predicates are in scope, the compiler can compare chains of three to 32 integers from 0 through 128. The reader uses this path to check its base, including when printing a symbol. [First-call measurements and compatibility checks](../../bench/results/evaluator/compiled-ordered-comparisons/README.md)

## Build and measure

From `packages/rbel`, use the bootstrap compiler, WABT, Clang and `wasm-ld`. Preparing the compiler builds the two isolated library images. Each input program then supplies its own literal call sites. The build never executes the input program's entry point. [Toolchain setup](../compiled-call-chains/README.md#build-and-measure)

```sh
trial=$(mktemp -d)
backend=experiments/compiled-effect-loops
mkdir -p target/bench/experiments
tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments \
  compiled-closed-calls/candidate.wasm
python3 "$backend/prepare.py" "$trial/compiler"
RBEL_CLOSED_REPORT="$trial/plans.json" python3 "$trial/compiler/build.py" \
  bench/evaluator-cases.rbel -o "$trial/benchmark.wasm"
python3 experiments/compiled-call-chains/compare.py \
  target/bench/experiments/compiled-closed-calls/candidate.wasm \
  "$trial/benchmark.wasm" -o "$trial/first-calls.json"
node bench/evaluator-cases.mjs "$trial/benchmark.wasm" 57 --first=digits --time-link
```

## Try another program

The following program calls an alias of the macro from a user function with a runtime count. Its tests cover zero, one, seven, 32 and 33 iterations, shared mutable results, replacement of the macro, and constrained resources. Each comparison checks the returned values and the next eight coins against ordinary Bel. [Bel program](counts.rbel) · [Comparison](counts.mjs)

```sh
python3 "$trial/compiler/build.py" "$backend/counts.rbel" -o "$trial/counts.wasm"
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/counts.rbel" -o "$trial/stock.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/stock.wat" -o "$trial/stock.wasm"
node "$backend/counts.mjs" "$PWD" "$trial/stock.wasm" "$trial/counts.wasm"
```
