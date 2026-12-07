# Compiling closed calls that draw random values

This experimental compiler takes an ordinary library call with literal arguments and follows its Bel code at build time. When the code needs a coin, the compiler explores both possible answers. The generated Wasm draws from the live random generator and constructs the result for the path it actually takes. This works for closed calls inside user-written functions.

Builds read the input program as syntax. A separate compiler-owned Wasm instance evaluates the standard library against the candidate literal arguments. The runtime checks the identity of the live procedure, checked library, argument graph, dynamic bindings and available resources. Every returned pair refers to a checked library pair, an actual input pair, or a freshly allocated output node. An unsupported path returns to ordinary Bel evaluation. If it has drawn coins, the runtime first restores the generator to its state at entry to the call.

The prototype discovers calls reachable through named functions from the program's `run` definition. It emits decision tables for effectful calls to checked library closures. The default limit is 16 successive coin flips per call and 12,288 compiler evaluations across a build. Other calls continue through the existing backend. [Performance and course correction](../../bench/results/evaluator/compiled-closed-calls/README.md)

## Build a program

Run from `packages/rbel` with the bootstrap compiler and Wasm tools available. Preparing the experimental compiler builds the isolated library once. The resulting compiler builds a fresh decision table for each input program. [Toolchain setup](../compiled-call-chains/README.md#build-and-measure)

```sh
trial=$(mktemp -d)
backend=experiments/compiled-closed-calls
python3 "$backend/prepare.py" "$trial/compiler"
python3 "$trial/compiler/build.py" bench/evaluator-cases.rbel -o "$trial/digits.wasm"
node bench/evaluator-cases.mjs "$trial/digits.wasm" 57 --first=digits --time-link
```

Use `--depth` and `--budget` on the prepare command to change the exploration limits. Set `RBEL_CLOSED_REPORT` to a new file path for a per-program count of explored paths, generated branches and distinct outputs.

## Check a second program

The recursive collector in this program reads three random bits per element. It also edits procedures, shadows the coin primitive, captures a continuation and mutates an earlier result. The runner compares returned pair graphs and the next eight draws with the ordinary compiler on four seeds. [Program](behavior.rbel) · [Checks](behavior.mjs)

```sh
python3 "$trial/compiler/build.py" "$backend/behavior.rbel" -o "$trial/behavior.wasm"
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/behavior.rbel" -o "$trial/behavior.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/behavior.wat" -o "$trial/stock.wasm"
node "$backend/behavior.mjs" "$trial/stock.wasm" "$trial/behavior.wasm"
```
