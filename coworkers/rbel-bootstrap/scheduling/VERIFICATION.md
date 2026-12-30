# Process runtime verification

The synthetic Linux run started with runtime revision `618bc0ad` based on
`a31ddf52`. It included the Project/Task fixture from `ee524f60`.
The transcript comparison was added in `908f5a37`. The final scheduling
revision was `38c3b780`.
Machine type was GCP n2-standard-16, Linux x86_64, Rust 1.95.0 with
wasm32-wasip1, Deno 2.9.8 with JSPI and Python 3.11.2. The source
bundle contained only runtime, build, test and synthetic fixture sources.
No customer data or credentials were inputs.

## Reproduction

Run from the repository root using Bash. Keep the image cache in a
private directory. These commands build both modules from source.

```sh
mkdir -p tmp
export RBEL_IMAGE_CACHE="$PWD/tmp/images"
export RBEL_WASM="$PWD/tmp/release.wasm"
export RBEL_SANDBOX_WASM="$PWD/tmp/release-child.wasm"
export CARGO_TARGET_DIR="$PWD/tmp/target"
ts=areas/rbel/integrations/typescript
sh "$ts/build-wasm.sh"
sh "$ts/build-sandbox.sh"
python3 "$ts/run-task-acceptance.py" --quantum
deno test --allow-env=RBEL_WASM,RBEL_SANDBOX_WASM \
  --allow-read=areas/cwr,areas/rbel/sandbox.rbel.md,areas/rbel/sandbox-preview.rbel.md,"$ts","$RBEL_WASM","$RBEL_SANDBOX_WASM" \
  "$ts"/{process_test,sandbox_eval_test,sandbox_test,sandbox_memory_test,sandbox_preview_test,test}.ts
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml \
  --test processes --test process_wait -- --test-threads=1
cargo test --locked --manifest-path projects/rbel-log/Cargo.toml --test process_wait -- --test-threads=1
cargo test --locked --manifest-path projects/rbel-log/Cargo.toml --test process_wait -- --ignored --nocapture
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
python3 projects/rbel-log/test_process_pool.py "$CARGO_TARGET_DIR/debug/rbel-log"
sh coworkers/rbel-bootstrap/build.sh tmp/integrated --no-pgo
python3 projects/metal/check-readers.py serial image3 root1 root3 root3-slow
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml --test process_parity -- --ignored
sh coworkers/rbel-bootstrap/build.sh tmp/librbel_host.rlib --crate-type rlib --crate-name rbel_host
rustc --edition 2021 -O --test --cfg 'feature="scheduling"' \
  --extern rbel_host=tmp/librbel_host.rlib coworkers/rbel-host/tests/scheduling.rs -o tmp/scheduling
tmp/scheduling --test-threads=8
```

## Observations

The first pair of modules exported the grant and quantum functions. SHA-256 values
identify these particular binaries. Toolchain and source paths can
affect the hashes.

| Build | SHA-256 |
| --- | --- |
| Ordinary | `7b50b4e6108f82594b58c0bc552d8a66be115a84b17561f50f68062155e7748b` |
| Imported memory | `625e8f0ff9a98b4f636e972ae8e0ab34d10cfd8cc9f7d44aa7f5e0b103e0c0bb` |

All 49 WASM regressions passed. The integrated Project/Task run
finished in 75.5 seconds with a sampled peak of 229,828 KiB. A pending
query was cancelled and its pin released. Reusing its slot rejected
the old completion. Session change and withdrawal blocked commit.
A sibling read checkpoint 3 during CPU pressure. Only the authorized
completion advanced the graph to 4. Replay was stale and subscriptions
closed. The step, time, memory and call probes returned their respective
limit tags after 1,217, 2,503, 76 and 59 ms. These single observations provide
no latency bounds. The outer process exited with the test. Worker
termination inside arbitrary synchronous code remains cooperative.

All three native wait tests and six process tests passed. The tests
covered duplicate effects, stale and foreign handles, blocked and
fuel-exhausted siblings, bounded FIFO delivery, child attenuation and
parent exit. The combined debug Cargo invocation initially also selected
the scheduler suite. That suite alone was stopped during its large list
cancellation test and rerun separately with optimization as above.

The cross-placement transcript was identical at quanta of 1,024 and
65,536. Each run reported exactly `query clé`, `propose clé!`, `ok clé!`.
No retry entered the grant twice. The pipe test used the newline-aware
test fixture in `ad9a5440`. Its first draft waited for a marker because
it omitted the line terminator. The corrected test passed against the
same binary, including a pin mismatch, a blocked reader, independent
sibling progress, foreground reaping, request ID reuse and shutdown.

The deterministic SQLite lock test passed. The separate 30-second trial
measured a 43.5 ms read while the writer remained blocked for 30 seconds.
Serial, three image workers, one shared reader and three shared readers
passed the synthetic graph delivery checks.

The slow shared reader also verified an old immutable root after a
newer write. Publication suppressed that stale result. A sibling
delivered a healthy result during an injected error and during a
separate 60-second reader timeout.

## Scheduler regression and final verification

The first optimized scheduler run passed 48 of 49. A matched control
using the same startup images and unchanged scheduler sources from
`a31ddf52` failed the same 1,000-turn assertion on `take`. With a
32,768-element input, 999 completed promptly. Compact counts starting
at 1,000 bypassed the unary walker. The same 2,048 count supplied as a
prebuilt unary length completed promptly. The fix in `38c3b780` checks
the canonical compact descriptor, keeps the existing definition guards
and copies at most 256 cells per dispatch. All 50 optimized scheduler
tests passed, including the unmodified assertion and a new cyclic input,
short input and redefinition test.

For the final rebuild, rustc used the same scheduling and WASM flags
and the VM's existing startup images. The image builder compiles with
scheduling disabled. The change affects the scheduler only. The original
CLI image and shared-reader probes therefore exercise the same CLI code.

| Final build | SHA-256 |
| --- | --- |
| Ordinary | `9cf84655806ae49e91d2d3e2b4b17ccdd09eaac87bac3c5ef7434ce089cc6529` |
| Imported memory | `75a79a98dd359c17bbc4574705ef2159fbb578472e873c7658eadfd3297c0ad9` |

The final pair passed 49 WASM tests and the native versus inline and
worker transcript comparison. All nine native process and wait tests
passed again against the rebuilt optimized library.

The final Project/Task run passed in 76.2 seconds with a sampled peak
of 224,108 KiB. It produced the same checkpoint change and denials.
The four limit probes took 1,210, 2,503, 78 and 59 ms respectively.
The final reader binary and SQLite tests linked the rebuilt optimized
library with the dependencies from the locked Cargo build. Pipe cleanup
and both lock tests passed. A read took 16.19 ms while the writer waited
30 seconds. Build profiles differ between trials. Do not interpret
those latencies as a speed comparison.

See [the runtime contract](PROCESSES.md) for the limits of cancellation,
authority and memory isolation. The synthetic runs establish behavior
for these cases only. They do not qualify untrusted programs, provide
general preemption or demonstrate rollback of external effects.
