# RBel integer regression suite

Run from a clean checkout of Coworker Protocol on macOS or Linux with Python 3.10+ and the development shell. The suite uses a temporary SQLite database and a scripted provider. No graph credentials or live model are required. Each series holds the shared RBel timing lock.

~~~sh
suite=projects/rbel-performance/benchmarks/integers
python3 -B "$suite/test_regression.py"
mkdir -p tmp
nix develop -c sh coworkers/rbel-bootstrap/build.sh "$PWD/tmp/rbel" --no-pgo
python3 -B "$suite/literals.py" tmp/rbel
nix develop -c sh "$suite/build.sh"
python3 -B "$suite/regression.py" tmp/integer-results --standard tmp/standard --measured tmp/measured --save tmp/integer-summary.tsv
~~~

The rbel-log build script uses a disposable archive of HEAD in tmp/measure. Start in a fresh worktree so existing measurements are safe. Leave FIXTURE_IMAGES unset to build startup images from source. For a fast check against an existing ordinary rbel-log, use a new output directory and select only the desired series.

~~~sh
python3 -B "$suite/regression.py" tmp/short --standard tmp/standard --sets inputs replay
~~~

With only --measured the runner selects the heap series. With only --standard it selects the ordinary series.

For a matched comparison, measure the reference revision first and pass its results directory or summary file with --baseline. Use the same host and build profile for both. The included baseline is an exploratory snapshot from 06e870f7 on shared M2 Max machines. Its absolute times are not portable. An invocation with an existing output directory and no binary arguments compares saved data without re-running the workload.

## What gets checked

The [literal check](literals.py) uses the standalone RBel CLI. It reads a history checkpoint and fractions directly from source. A comparison with a small result runs before the matching large output so a stall in printing is easier to distinguish from a stall in reading.

Two more cases edit digit 1,025 in separate processes. One changes a fresh cell in a length of 1,026. The other writes the existing symbol to the shared final cell in a length of 1,025. Both check cell identity and read the digit again through the number.

Pass a WASI CLI file ending in `.wasm` to run the same checks with Wasmtime. Each invocation must return the expected line within 12 seconds including startup. This check runs separately from the timed rbel-log series.

- Before timing, inputs runs [a private integer check](wire.rbel.md) in a separate process. It reads the same digits twice, edits one numerator and checks both values.
- inputs compares the private wire reader, saved datum reader and JSON. grid adds conversion, typed JSON, the existing log codec, SQLite append/read and length. The second request in each process supplies the summary. The raw rows retain the first request.
- scalar includes comparison, arithmetic, signed wire inputs and adjacent boundaries. loops checks every batch of 32 increments for 1,024 total. controls substitutes self-assignment or writes out the 32 increments. Batch timings are summed per pass.
- replay drives the real hosted adapter with fixed message text, a fixed checkpoint and either zero or 16 rows. The provider checks item order, cursor, final save and answer. recovery runs the Hello Assistant fixture from the repository through three successive opens, including a retry.
- heap series count Rust global allocator calls, cumulative requested bytes and live byte differences. The private meter is compiled into a disposable copy only. For replay, it wraps input decoding and delivery separately. For scalar operations it excludes output formatting. For retention, it includes the full request and output. After two warmup batches it measures 15 more, then checks the retained list length and clears it. The control deliberately retains one value per batch at 65,535 and 65,536 or eight at smaller sizes.

Each set runs three passes, reversing case order on the second where order is independent. The runner stops on mismatched results, missing inputs or added timeouts and flags fivefold increases reaching 50 ms or 1 MiB for byte metrics. It also checks whether at least 1 MiB of measured growth remains after clearing, using the same fivefold threshold against the baseline. It reports historical timeouts separately. The baseline contains 42 one-second expirations across 14 cases, counting ordinary and diagnostic modes separately. An unchanged timeout is still unresolved. Inspect the raw data and use the performance experiment protocol before accepting a change. The broader Wasm and large replay surveys remain separate from this native screen.

## Count scheduler turns

Run the checked integer operations with one dispatch per turn from the repository root.

~~~sh
RBEL_BUILD_MODE=planner cargo run --release --locked --manifest-path coworkers/rbel-host/Cargo.toml --example count-turns
~~~

The probe creates a host per input length. It prepares the text, count, step and
limit before starting each group. Each output row reports how many calls to
`resume` completed one expression. A wrong answer or an expression exceeding
500,000 turns stops the run.

Compare `add` (one plus the count) with `right` (count plus one) to check
operand order. Compare `limit` with `count-limit` to include finding the length.
Use `count-print` and `count-next` for the complete expressions with decimal
output. These correspond to the [large integer benchmarks](../../../../areas/rbel/benchmark-large-integers.rbel.md)
but use repeated text as the input. A fixed dispatch count can hide a growing
scan or allocation inside one turn. Measure the longest turn separately before
drawing conclusions about latency.

### Measure scheduler pauses

Append `-- --timings` to include the longest pause and total time spent in
`resume` for each evaluation. Run under the [experiment protocol](../../experiment-protocol.md)
when comparing builds.

~~~sh
RBEL_BUILD_MODE=planner cargo run --release --locked --manifest-path coworkers/rbel-host/Cargo.toml --example count-turns -- --timings
~~~

The tab-separated rows keep the first three columns and add `pass`, `peak_ns`
and `total_ns`. Treat passes 0 and 1 as warmups. Compare the median of passes
2 through 6 for each length and operation. Every pass checks the result.
By default each call to `resume` gets one dispatch. The timer excludes setup,
parsing, result checks and printing. Reading the clock adds overhead, especially
for small operations.

Use `--timings --budget 4` to give the same executable up to four dispatches
per resume. The budget must be a positive integer. Above one, the third column
is labeled `resumes` because the final call can finish early. Keep the budget
with each result file. Compare builds at the same budget and check both peak
and total time. A yield that shortens one dispatch can fall inside a longer
resume when the scheduler allows more work per call.

Timing mode also compares two independently computed equal counts (`distinct`)
with two names for one count (`shared`). Both use `>=`. The `strict-equal` case
checks that `<` returns false for equal lengths. Compare `strict-limit` and
`reverse-limit` with `count-limit` to see how the operator and operand order
affect pauses. The `strict-reverse` case checks that one is never greater than
the saved length at these sizes.
