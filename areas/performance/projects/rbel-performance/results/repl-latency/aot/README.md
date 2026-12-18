# REPL compilation prototype

Replay the instrumented scanner, reader, and transcript prototype from `4d6f910`. Run the shell commands from a checkout with a trusted development shell.

```sh
repo=$(git rev-parse --show-toplevel)
evidence="$repo/projects/rbel-performance/results/repl-latency/aot"
scratch=$(mktemp -d)
git archive 4d6f910 | tar -x -C "$scratch"
gzip -dc "$evidence/prototype.patch.gz" | git -C "$scratch" apply
cp "$evidence/lower.py" "$scratch/lower.py"

direnv exec . sh -c '
    set -eu
    cd "$1"
    python3 lower.py
    sh coworkers/rbel-bootstrap/build.sh native
    for trial in 1 2 3 4 5; do
        RBEL_AOT_DISABLE=1 ./native --benchmark projects/rbel-performance/results/repl-latency/checked.rbel.md
        ./native --benchmark projects/rbel-performance/results/repl-latency/checked.rbel.md
    done
    sh coworkers/rbel-bootstrap/build.sh tests --test
    ./tests
    RBEL_AOT_DISABLE=1 ./tests
    sh coworkers/rbel-bootstrap/build.sh prototype.wasm --target wasm32-wasip1
    wasmtime run --dir . ./prototype.wasm --benchmark projects/rbel-performance/results/repl-latency/checked.rbel.md
    cp projects/rbel-performance/results/repl-latency/pty-check.py .
    python3 pty-check.py "$1/native"
' sh "$scratch"
```

To replay the evaluator leaf compilation, apply `evaluator-leaves.patch.gz` from the evidence directory after copying `lower.py` into the scratch directory and before running the development shell. Apply `symbol-span.patch.gz` after the evaluator leaf patch to replay the fused word and symbol construction. Apply `validation-sections.patch.gz` last to replay the three phase medians under 1 ms. Use the repository benchmark launcher under the development shell to reproduce the full suite.

The supplied phase pairs compare each prototype with its immediate predecessor, with the earlier build first. The two-loop and plain-run pairs compare the same build with compilation disabled and enabled. The earlier paired scan ranges are sequential observations and should be used for comparison within each file. Transcript time is total time less scanning, validation, and evaluation with checking in the same sample.

The emitter translates a bounded subset of the bundled Bel forms to Rust when building the prototype. It leaves Paul Graham's source untouched. The bridge checks primitive bindings and an evaluator revision. The prototype also depends on the expected named closures being installed and assumes the identities and effects of macros used to lower the source. A runtime version needs exact decoded-closure and dependency validation, preservation of literal pair identity, and explicit resumption around effects. The Python emitter and diagnostic patch stay in the experiment evidence.

For the evaluator call counts, extract `dcda5fe` into a different scratch directory. Extract and apply the coarse transcript patch, then the VM counter patch from the parent directory, followed by `eval-counts.patch.gz`. Build with the same native shell command and run the 256-example benchmark. The counts include only calls through the scheduler and are split between evaluation and the check with its surrounding wrapper.
