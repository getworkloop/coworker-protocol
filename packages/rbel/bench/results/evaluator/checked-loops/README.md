# Checked numeric loops and quasiquote expansion

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

| First call | Previous compiler | Checked compiler | Guest pairs before and after |
| --- | ---: | ---: | ---: |
| `(nchar 65)` | 23.43 ms | 1.83 ms | 13,247 → 124 |
| `(nof 10 (rand 10))` | 56.28 ms | 44.35 ms | 266,902 → 216,040 |

Four alternating pairs of processes measured each expression. Each VM initialized the world and then ran its requested expression first. The timer includes any compilation or linking triggered by that call. The harness verified all ten numbers and the following coin against an independent generator. Separate runs covered seeds 0, 42 and 99. Initialization medians were 247.32 ms and 246.53 ms. The module grew from 2,791,946 to 2,938,521 bytes. Private memory grew from 235 to 256 pages. [Raw measurements](first-calls.json)

The original character expression ran a 66-iteration compiled loop and allocated 124 guest pairs. The counter stays in Wasm while list traversal retains real pair identity. Boxed arithmetic uses the standard library's shared final unary cell and fresh outer pairs. The same loop compiler also accepted newly written functions that walk two list cells per iteration or count upward. The numeric path accepts canonical nonnegative integers through 128 when the VM has ample remaining capacity. Other numbers and configurations follow the ordinary evaluator.

Compiled virtual application looks up the live table, calls the selected expander with quoted operands, and evaluates the returned form. The quasiquote compiler emits Bel constructor calls from simple templates and retains unchanged subtrees. The reference graph covers the ordinary library, including the definitions and registrations involved in macro expansion. Collection or a write to the checked cells causes the compiler to examine the live world again. Rebuilding the ordinary library produced the reference byte for byte. [Reference comparison](reference-match.log)

Arithmetic primarily improved the character expression. Enabling compiled loops alone measured 5.54 ms for the character and 55.11 ms for ten digits, against 22.61 ms and 53.16 ms in its own paired comparison. Compiling quasiquote expansions helped the digit expression. The final paired measurement in the table used the same previous module for both workloads. [Loop-only comparison](loops-paired.json)

Collecting ten constants took 11.14 ms and collecting ten coins took 11.47 ms in separate first-call probes. Reading the four-character base-two string took 10.07 ms, four random bits took 11.04 ms, and one complete random digit took 13.70 ms. These medians each include first-use costs on their own initialized VM. The times overlap across expressions. [Independent timings](costs.json)

## Verification

The guide passed 217 assertions and showed 13 observations. The optimization guide with imports passed 253 assertions and showed 13 observations. Of 350 evaluator transcripts, 344 matched the guide and six reproduced known source differences. The recursive append observation retained all eight continuation depths. [Guide](guide.log) · [Optimization guide](optimization.log) · [Transcripts](corpus.json)

The resource matrix matched on all 144 configurations. Numeric probes compared pair identity against all globally reachable pairs and both input operands on 112 calls, including fractions and signed inputs. They also exercised rebinding and mutating the callee during argument evaluation, editing an arithmetic dependency, restoring it, dynamic shadowing, nested and spliced quotes, and local and global virtual-function tables. [Resource matrix](limits.json) · [Numeric and macro probes](numeric-probes.json)

## Reproduce

Run from `packages/rbel` with the toolchain described in the experimental compiler README.

```sh
backend=experiments/compiled-call-chains
results=target/bench/experiments/checked-loops
previous=target/bench/experiments/dynamic-scopes
trial=$(mktemp -d)
python3 "$backend/reference.py"
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial/candidate.wasm"
python3 "$backend/compare.py" "$previous/candidate.wasm" "$trial/candidate.wasm" -o "$trial/first-calls.json"
for seed in 0 42 99; do
  node bench/evaluator-cases.mjs "$trial/candidate.wasm" "$seed" --first=digits --time-link
done
target/rbel-wasm-bootstrap/bin/rbel emit "$backend/numeric-loops.rbel" -o "$trial/reference.wat"
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm "$trial/reference.wat" -o "$trial/reference.wasm"
python3 "$backend/build.py" "$backend/numeric-loops.rbel" -o "$trial/numeric.wasm"
node "$backend/numeric-loops.mjs" "$trial/reference.wasm" "$trial/numeric.wasm"
python3 "$backend/build.py" "$results/call-costs.rbel" -o "$trial/costs.wasm"
node "$results/call-costs.mjs" "$trial/costs.wasm" ten-coins
python3 target/bench/experiments/compiled-temporaries/verification_bundle.py . "$backend" "$trial/verification"
"$trial/verification/bin/rbel" check literate/bel.rbel.md
"$trial/verification/bin/rbel" check literate/bel-optimization-checks.rbel.md
python3 literate/verify-bel-compatibility.py --rbel "$trial/verification/bin/rbel" --corpus all --evaluator --sessions --jobs 3 --examples-file target/bel-compatibility/belexamples.txt --report "$trial/corpus.json"
```
