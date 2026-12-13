# Measuring latency, memory and throughput in RBel

Use this design with the [roadmap](roadmap.md) and [experiment protocol](experiment-protocol.md). The current suite measures decode and the original interactive cases. This document specifies new measurements. The proposed fixture generator (`benchmarks/json-corpus.py`, implementation excluded from this archive) prepares inputs and expected bytes. It performs no RBel timing.

## The three public calls

Keep the [existing decode document](benchmarks/thread-start.rbel.md) unchanged. Prepare the evaluator, input text, expected values and both schemas before timing. Include every check performed by the public functions inside the timer. Validate the entire returned value after stopping the timer.

| ID | Timed expression | Required result |
| --- | --- | --- |
| `codex-thread-start-decode` | `(std/json/decode text response-schema)` | The existing expected Bel value, including timestamps and field order |
| `codex-thread-start-encode` | `(std/json/encode value writer-schema)` | Exactly 1,784 UTF-8 bytes, without a final LF |
| `codex-thread-start-roundtrip` | `(std/json/encode (std/json/decode text response-schema) writer-schema)` | The same 1,784 bytes, with the intermediate value created inside this call |

`text` is the original [1,785-byte response](benchmarks/codex-thread-start-sanitized.json) including LF. For encode alone, prepare `value` independently from the checked literal in the decode document. Keep the timed value separate from the expected output. Check the emitted text with an independent JSON parser and compare the typed structure with the original. Check exact bytes too. A decoder and encoder can share the same mistake.

The [adapter response schema](../../areas/cwr/adapters/codex-app-server.rbel.md) checks the outer object. The [writer](../../areas/rbel/stdlib/json/json.rbel.md#write-json-values) needs a type for each field. Load the generated schema with `std/json/schema/decode` outside timing. It describes just this fixture, requires its keys and distinguishes `false`, `null`, `""` and `[]` even though each becomes Bel `nil`. Empty arrays carry no item constraint. Keep schema-free decode and decode with the fully typed schema as separate diagnostics.

Start with the public calls. Today `std/json/encode` prepares the value in Bel and calls `rbel/json` to render it. For the Phase 3 Bel goal, implement and test a writer in ordinary Bel alongside that renderer, including escaping and exact numbers. Compare output and errors before considering adoption. Show which implementation ran using an untimed trace. A JSON-specific host parser or renderer within a timed call disqualifies that result from the Bel target. General VM compilation and host preparation outside timing are allowed.

### Coverage before optimization

| Family | Vary one dimension | Checks |
| --- | --- | --- |
| Scalars | Both Booleans, null, empty string, 999, 1,000, a compact timestamp, negative finite decimals | Exact representation, signed values, schema mismatch and rejection of nonterminating fractions |
| Text | 0, 1, 8, 64, 256 and 4,096 characters, then quotes, backslashes, controls, multibyte text and Unicode escapes | Record code points and UTF-8 bytes. Check malformed escapes and truncated input separately. |
| Containers | 0, 1, 2, 4 and 8 fields or items, then increasing depth at fixed leaf count | Distinguish empty kinds, missing required keys, duplicate input keys, duplicate output keys and callback order |
| Application | [Notification](../../areas/rbel/benchmark-json-decode.rbel.md), full response and arrays of responses | Original public entry points, exact order, all values, no provider or network calls |

Check malformed inputs, mutable bindings, edits after warmup, effects, aliases and recovery on the next valid call. Compare interpreted and compiled behavior on tractable cases and native and Wasm results on shared behavior. Preserve documented errors, including resource limits. Track failures explicitly even if no elapsed time is available.

## Latency and memory

Use the pinned M4 Max and optimized build for acceptance. Take five independent warm samples per workload and report the median and range in the existing units. For Phase 2, also capture five independent series of 200 individually timed calls after ten warmups per series. Retain each duration and check every result. Report each series' 190th sorted sample as p95. Require the median of the five p95s to stay within twice the respective Phase 2 latency target. Flag a noisy clock or unstable host and rerun under the protocol. Do not subtract an estimated overhead.

Use separate instrumented runs for allocation and retention. Keep the same inputs, output checks, allocator and build settings in both arms. Count allocation calls, total allocated bytes, peak live bytes and live bytes after dropping each result. Include runtime and renderer allocations. Record process peak resident memory separately because the allocator can retain free pages.

1. Start a fresh process per case. Prepare inputs, schemas and evaluator, prime it, release the warm result and record the live baseline. Keep checks and profiling buffers outside the allocation counters.
2. Measure the operation through materialization of its full result. Count the result in peak live bytes. Record the incremental peak over the live baseline. Check the output, release it and measure remaining live bytes. Report the prepared input footprint separately.
3. For Phase 2, propose a **50% reduction in allocated bytes per call** relative to the Phase 1 close for each of the three calls. Keep incremental peak live bytes at or below the corresponding Phase 1 baseline. Compare medians across five instrumented runs. Record any already allocation-free case at zero.
4. For Phase 3, after warmup run five consecutive windows of 20 calls in one evaluator for each large size and direction. Drop every result. End-of-window live bytes must stay within 1 MiB of the first window, with no continuing upward trend. If all five readings increase, double the run and investigate before signing off. A returned result must remain correct after later calls when deliberately retained in a separate alias test.

These memory and p95 budgets are initial engineering proposals. Record baseline feasibility and any proposed revision with evidence before choosing a candidate. Keep the original measurements visible if a target changes.

## Large values

Generate once outside the timer. From the repository root, the following commands write the reference output, its writer schema and an example large case into a fresh scratch directory.

```sh
work=$(mktemp -d)
fixture=projects/rbel-performance/benchmarks/json-corpus.py
python3 "$fixture" value > "$work/expected.json"
python3 "$fixture" schema > "$work/writer.json"
python3 "$fixture" value --kib 1024 > "$work/responses.json"
python3 "$fixture" schema --kib 1024 > "$work/responses-schema.json"
```

Each array holds as many compact responses as fit, in source order, with unique zero-based, 12-digit string IDs at the top level. Count brackets and commas. No trailing LF. Use an array of the adapter's object schema for decode and the full generated array schema for encode. Construct independent record values for encode. Check each record and its ID against the generator. Include a separate fully typed decode comparison. Never time fixture generation, file loading or checksum calculation.

| `--kib` | Records | Actual bytes | Time at 100 MB/s | Role |
| ---: | ---: | ---: | ---: | --- |
| 64 | 36 | 64,261 | 0.64261 ms | First scaling case |
| 256 | 146 | 260,611 | 2.60611 ms | Second scaling case |
| 1024 | 587 | 1,047,796 | 10.47796 ms | Required large case |
| 4096 | 2,349 | 4,192,966 | 41.92966 ms | Required large case |
| 16384 | 9,399 | 16,777,216 | 167.77216 ms | Stress probe |

Measure a complete value on one evaluator and one thread. Compute decimal MB/s as `UTF-8 bytes / elapsed seconds / 1,000,000`. Count bytes consumed for decode and bytes emitted for encode. Keep directions and sizes separate. Never count the same bytes twice for the round trip. Report a batch of independent messages separately from a single large JSON value.

- **Rate.** Collect five whole-value samples per size. For each required large size and direction, require median throughput ≥100 MB/s. Then run five warm windows of 20 calls each with instrumentation disabled. Divide total bytes by the sum of timed call durations in each window. Require every window to reach ≥100 MB/s. Keep all samples, including slow ones.
- **Growth.** From 64 KiB through 4 MiB, compare adjacent sizes using their actual byte ratio. For each of elapsed time, total allocated bytes and incremental peak live bytes, require the larger median to be at most `1.25 × byte ratio × smaller median`. Inspect zeros directly. Run equal-byte diagnostic cases with one long string, escape-heavy text, numbers, and many short fields to reveal shape-specific costs.
- **Safety.** Project memory from the smaller cases before each increase. Stop a probe before exhausting the host. Record skipped sizes, timeouts, resource errors or crashes, and verify recovery in a fresh process. A missing required size leaves the phase incomplete. Investigate a failure on a valid supported input even on the optional stress probe.

## Implementation order and evidence

1. **During decode work**, preserve the current five checked samples, schema-free control and all 130 original IDs. Profile the merged revision again after each improvement. Use the [compiler initiative](compiler-initiative.md) to distinguish removable work from required computation and track the [decode checkpoints](roadmap.md#1-json-decoding). Keep #213 frozen for cumulative comparisons.
2. **Before optimizing encoding**, add checked documents for the three calls and the small-case matrix. Test fixture hashes and negative cases, then establish clean baselines. Add the documents and expected IDs to the [runner](pipeline/README.md), including its regression, refresh and certification checks. Introduce benchmark changes separately from runtime candidates.
3. **Before Phase 2**, add raw per-call sampling and allocation counters, verify their overhead independently, and test rejection of partial series. Keep ordinary latency runs free of profiling.
4. **Before Phase 3**, add the corpus sizes, byte counts, implementation labels and sustained windows to the runner. Reject missing, duplicated or incorrectly sized samples. Test with a deliberately wrong final record and an intentionally retained result.

Store evidence under `results/<milestone>/` with the commit and Git tree, build hashes, toolchain, machine class, workload ID, public call, implementation, schema and input hashes, byte counts, raw samples, checks and decision. Publish a row per workload and size with the baseline, candidate, merged result, target and pass status. Follow the [paired acceptance rules](experiment-protocol.md#confirm-the-result) for individual changes. A single fast run or a Studio discovery result cannot close a milestone.
