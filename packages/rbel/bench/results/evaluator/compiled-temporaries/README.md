# First Bel calls with temporary pairs

The commands below use the saved benchmark inputs. From `packages/rbel`, extract the [checkpoint archive](../../../evaluator-checkpoints.tar.xz) with `mkdir -p target/bench/experiments` and `tar -xJf bench/evaluator-checkpoints.tar.xz -C target/bench/experiments`.

The comparison uses the original Paul Graham functions. Each timed observation
starts with a freshly initialized VM. The harness checks the full returned
value and advances a separate random generator to verify the next coin.
The previous binary is in the adjacent guarded-call-reuse directory.

From the performance checkout's `packages/rbel`, run the following commands
with the toolchain described in the compiler README. The repository compiler
accepts `WABT_BIN` and `WASM_LD` when the tools are outside PATH.

```sh
results=target/bench/experiments/compiled-temporaries
backend=experiments/compiled-call-chains
trial_dir=$(mktemp -d)
python3 "$backend/build.py" bench/evaluator-cases.rbel -o "$trial_dir/candidate.wasm"
python3 "$backend/compare.py" "$results/../guarded-call-reuse/candidate.wasm" "$trial_dir/candidate.wasm" -o "$trial_dir/first-calls.json"
node bench/evaluator-cases.mjs "$trial_dir/candidate.wasm" 42 --first=digits --time-link
python3 "$backend/build.py" "$results/sharing.rbel" -o "$trial_dir/sharing.wasm"
node "$results/sharing.mjs" "$trial_dir/sharing.wasm"
```

The temporary verification bundle uses the bootstrap reader, example selector
and transcript runner. Its assembler calls the experimental compiler for
each module containing the guest evaluator. It derives instruction shapes
from that module's source and uses the guide for directly emitted transcript
harnesses. The log lists each module assembled this way.

```sh
python3 "$results/verification_bundle.py" . "$backend" "$trial_dir/verification"
"$trial_dir/verification/bin/rbel" check literate/bel.rbel.md
"$trial_dir/verification/bin/rbel" check literate/bel-optimization-checks.rbel.md
python3 literate/verify-bel-compatibility.py --rbel "$trial_dir/verification/bin/rbel" --corpus all --evaluator --sessions --jobs 3 --examples-file target/bel-compatibility/belexamples.txt --report "$trial_dir/transcripts.json"
```

The binary SHA-256 and the source digests are in `results.json`. The fresh-call
samples are in `first-calls.json`. The compressed CPU profiles were collected
on a separate build with Wasm debug names and a 200-microsecond sampling
interval. The profiling run also verified the result and the next coin.

The two `handoff` measurements came from a rejected alternative that could
restart partially evaluated expressions. The `number-off` measurements are a
single seed-0 trial with the evaluator's checked numeric predicate disabled
in both the native library and its guest entry point. The ordinary benchmark
uses the checked numeric predicate.
