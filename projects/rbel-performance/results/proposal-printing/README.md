# Proposal text serialization and benchmark coverage

December 7, 2026. Investigation of the supplied `proposal-latency-merged-repro` package after PR #104.

## Finding

The proposal graph spends seconds serializing small in-memory values through public `prs` before it calls Codex. The earlier benchmark suite had short numeric formatting, standalone narration, and an atom/numeric request ID, but lacked conversation records containing nested strings and a string-valued recording identity. A fast standalone formatter result does not cover public `prs` on these inputs.

This investigation adds seven prepared cases to the normal `1ms` bucket through [benchmark-text.rbel.md](../../../../areas/rbel/benchmark-text.rbel.md). Each has a fixed input and a literal complete expected string. They cover a top-level string, two nested-string sizes, a standalone formatter control, a thread key, and one-message/three-message histories. The original 1 ms target and 1 ms buffer apply; slow observed results do not move cases into a slower tier.

No runtime optimization or model call is part of this change. The result establishes missing coverage and a concrete workload for a printer experiment.

## Supplied reproduction

The package describes a source snapshot at `fcfaf4b1ad83e2fce32041e12862d9961b582840` with an uncommitted Abracadabra integration overlaid. Its verified run used Callrec, a persistent proposal graph, CWR, and the Codex adapter. The second batch includes the first transcript, a proposal reply, and the next transcript message.

The saved stage timestamps give the following single-run intervals. They are evidence from the supplied run, not fresh measurements on this checkout or statistical latency estimates. The copied [stage lines](source-trace.txt) and [computed intervals](source-stage-summary.json) retain the evidence without the build warnings or proposal metadata.

| Interval | First batch | Second batch |
| --- | ---: | ---: |
| `history_ready` through `history_serialized` | 4.043 s | 20.191 s |
| `history_serialized` through `key_ready` | 2.575 s | 2.576 s |
| `prompt_ready` through `model_returned` | 6.958 s | 4.289 s |
| `batch_start` through `batch_return` | 13.667 s | 27.138 s |

History and key serialization account for about 84% of the second interval. The adapter interval includes model time; this investigation makes no claim that the model itself took that entire interval. Parsing and saving proposals occur after `batch_return` and are outside that table's batch boundary.

The proposal responder's actual expressions are:

```text
history-text = (prs history)
key = (prs (list 'abracadabra abracadabra/session-id conversation))
```

Both compute strings in memory. These markers do not measure terminal rendering, live audio, viewer approval, or dispatch of an approved proposal. The graph serializes the full history on each batch.

## Provider-free reproduction on current main

The tested executable was built at `ab9065894e20b4eb1cd6985b652fbe68f046edcd` with the repository's optimized standard build, embedded images, and the pinned Nix toolchain. It uses AOT support and no native PGO. [Manifest](manifest.json), [toolchain](toolchain.txt)

[capture-fixtures.rbel.md](capture-fixtures.rbel.md) reconstructs the supplied graph using this checkout's CWR. It replaces the model call with fixed synthetic proposal JSON and fixes the recording path to `/tmp/abracadabra-latency-fixture`. The original code-fence definitions and prompt were extracted from the supplied proposal document. The source timestamps came from a different machine, so agreement in scale is a reproduction of the problem, not a cross-machine performance comparison.

The capture executes two graph turns and exports the `prs` output at the relevant boundaries. Its [stdout](capture.stdout.txt) retains the exact serialized values, and its [stderr](capture.stderr.txt) is empty. The literal benchmark expectations were extracted from those marked outputs. Top-level expressions in the capture also print `nil`, so the marker extraction excludes those `nil` results; they are not part of the history strings.

The benchmark then constructs equivalent records outside the timer. All three messages share their conversation-reference value, and the first message is reused across the one-message and three-message histories. The fixed inputs contain:

| Input | Size or shape |
| --- | --- |
| First transcript text | 72 characters, including its protocol line ending |
| Next transcript text | 49 characters, including its protocol line ending |
| Frozen proposal text | 269 characters of JSON |
| Serialized one-message history | 162 characters |
| Serialized three-message history | 807 characters |
| Serialized thread key | 86 characters |

The frozen JSON is representative synthetic output reconstructed from the saved proposal fields. It is not claimed to be the original model completion byte for byte. The capture and fixtures preserve the relevant record fields, quotes, backslashes, numeric references, and transcript line endings.

### Five-sample measurements

The prebuilt baseline executable was measured serially with [measure.py](measure.py), using the native document benchmark runner. That runner evaluates and checks each exact expected result before starting its timer. Setup, graph construction, model execution, and terminal output are excluded. Each public serialization expression runs once per sample after its correctness check. The formatter control uses the existing `timing=format` mode.

| Case | Median (ms/op) | Five-sample range (ms/op) |
| --- | ---: | ---: |
| `prs-string-64` | 311.036 | 305.803–321.022 |
| `prs-nested-string-64` | 432.590 | 415.907–442.831 |
| `prs-nested-string-256` | 1,679.363 | 1,600.412–1,695.835 |
| `format-string-256` | 0.056 | 0.055–0.066 |
| `prs-proposal-thread-key` | 2,368.776 | 2,343.414–2,428.667 |
| `prs-proposal-history-one` | 4,237.298 | 4,181.935–4,338.638 |
| `prs-proposal-history-three` | 20,115.468 | 19,717.104–20,946.548 |

All 35 pre-timing exact-output checks passed. Six public `prs` medians exceed the 1 ms target and its reporting buffer; the standalone formatter control meets the target.

The five-sample summary and ranges are retained in [stock/summary.json](stock/summary.json); raw per-sample output and the benchmark-document hash are in [stock/](stock/). See that summary for measured values. No before/after speedup is claimed. The default text group currently takes about five minutes for five samples, including each sample's untimed output checks; this cost is intentional coverage of the reported slow path.

### Verification on the PR base after #104

Before submission, the branch was based on newer main `fcfaf4b1ad83e2fce32041e12862d9961b582840`. A fresh optimized executable passed all seven exact-output cases and all four admission diagnostics there. The [single-sample check](on-main-104/summary.json) measured 21.464 s for three-message history, 4.516 s for one-message history, and 2.532 s for the key. This confirms coverage and reproduction after #104; it is not a new five-sample estimate or an isolated comparison of the adapter change. [Build and input hashes](on-main-104/metadata.json), [diagnostics](on-main-104/serializer-path.stdout.txt)

## Why the existing coverage missed this

| Existing case or mode | What it covers | Missing behavior |
| --- | --- | --- |
| `bel-format-integer`, `bel-format-fraction` | Small numbers through the CLI/REPL formatter | Public `prs`, nested text, and history-size growth |
| `dungeon-format-multiline-narration` | One standalone string through the formatter | A string inside a record or reference |
| `dungeon-prs-roller-request-id` | Public `prs` on an atom/numeric tree | Nested character lists and recording-path strings |
| `repl-checked-submission` | Validation and checked output | Conversation-record serialization before a model turn |
| Dungeon move timings | Their original full workflows | The Abracadabra graph and its accumulated JSON reply |

The native `timing=format` mode calls `Evaluator::format_value`. The ordinary benchmark mode calls the public evaluator on `(prs value)`. These are distinct execution boundaries. The added control preserves that distinction rather than treating a fast formatter as proof that public serialization is fast.

## Implementation findings

### Fast serialization declines these shapes

The [library bridge](../../../../coworkers/rbel-bootstrap/library.rs) can dispatch eligible public `prs` calls to `rbel/prs-tree`. In [bootstrap-assignment.bel](../../../../areas/rbel/bootstrap-assignment.bel), that helper only attempts its tree path for a single, non-string pair argument. Its `rbel/tree-item` and `rbel/tree-items` traversal handles supported tokens and pair trees, but does not successfully emit a character-list string nested in a tree.

Consequently the thread key and histories are outside that supported shape. A root string also lies outside `rbel/prs-tree`'s entry condition. The [private admission diagnostics](serializer-path.rbel.md) separately check an atom tree, a root string, a nested-string decline, and the `prs` helper's root-string decline. All four diagnostics passed; [stdout](serializer-path.stdout.txt) records the results and [stderr](serializer-path.stderr.txt) is empty. These diagnostics explain coverage; their timings are not public-path performance measurements.

The standalone formatter has a different route: `rbel/print-text` can call `rbel/fresh-readable-text` directly for a root string. This is why a standalone string control matters.

### The fallback constructs output through repeated append

The authoritative definitions in [bel.rbel.md](../../../../areas/rbel/bel.rbel.md) provide the following chain:

```text
prs -> record -> pr -> prnice
                      | string: emit characters through prc
                      | other: print -> nested string printing -> presc -> prc
prc on a queue -> enq -> snoc -> append
```

`record` collects output in a queue. For a queue, `prc` enqueues a character; `enq` replaces the queue contents with `snoc` of the previous contents and that character. `snoc` calls `append`, which copies its prefix. A sequence of character-at-a-time writes can therefore repeatedly copy the already accumulated prefix. There is also evaluator and callback overhead along this route.

This identifies a concrete source-level scaling problem. It does not attribute a measured fraction of total time to `append`, the allocator, or any one VM case; no CPU or allocation profile was collected in this investigation. In particular, public `prnice` passes `nil` for the printer's `names` argument, so these `prs` timings should not automatically be blamed on `namedups`.

### Large-string screening observation

An initial standalone CLI screen completed `(prs (list <1,024 x characters>))` in 80.471 seconds. The corresponding 64- and 256-character nested screens took 0.462 and 1.657 seconds. These were single `--eval` process-wall observations, including startup and final CLI result formatting. They are not the five warm benchmark samples. [Screen observations](exploratory-cli-screen.json)

The [1,024-character stress document](stress-1024.rbel.md) makes the input and expected result reproducible, but stays outside the default tiers. Running it with the native benchmark command performs both an untimed correctness check and a timed execution, so it can take substantially longer than the single CLI screen. The default suite includes the actual three-message history and smaller size controls.

## Recommended first optimization experiment

For this workflow, investigate serialization before choosing a general closure/compiler experiment. The provider-free history reproduces the dominant delay using less than one kilobyte of output.

The first candidate should extend the existing guarded readable-text path to nested strings and build the output without repeated prefix append. That directly addresses the measured history and key shapes. Safely batching character emission for the canonical in-memory printer is another option if the existing renderer cannot cover the needed behavior. A host shortcut for public printing is a host-boundary decision under the existing performance policy; this investigation does not make that change.

Changing general `enq` to mutate a tail in place would need a separate argument about queue and prefix aliases: callers may observe list identity and mutation. Even a top-level `prs` string shortcut must preserve the required freshness of the output rather than simply return a mutable input list. Prefer a bounded printer-path experiment over a broad queue representation change as the first trial.

Keep public `prs` as the primary benchmark. Verify exact output, escaping, line breaks, top-level unquoted strings versus nested quoted strings, shared and cyclic structures, live printer/helper rebinding, mutation, custom output streams, and native/Wasm behavior as applicable. Unsupported shapes must retain the reference behavior without partially duplicated output.

The graph's full-history-per-batch behavior is a separate application scaling concern. Incremental model context or caching the session key could reduce work, but would not establish that ordinary public text serialization is healthy. Preserve these benchmarks when evaluating such application changes.

## Reproduce

From the repository root, build once before timing:

```sh
nix develop --command sh coworkers/rbel-bootstrap/build.sh /tmp/rbel-proposal-printing
python3 projects/rbel-performance/results/proposal-printing/measure.py \
  /tmp/rbel-proposal-printing --output /tmp/proposal-printing-samples
```

Run the provider-free graph capture or private admission diagnostics with the same executable:

```sh
/tmp/rbel-proposal-printing projects/rbel-performance/results/proposal-printing/capture-fixtures.rbel.md
/tmp/rbel-proposal-printing --benchmark projects/rbel-performance/results/proposal-printing/serializer-path.rbel.md
```

The regular suite now includes the text cases:

```sh
direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms
```

No Callrec installation, signed-in Codex, model request, or original cloud folder is required for these provider-free checks. Source/package hashes are in the manifest. The full supplied Callrec/model integration was inspected through its retained evidence, not rerun here.
