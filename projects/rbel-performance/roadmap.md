# RBel performance roadmap

Use one goal at a time on the reference machine. When a profile points to a shared cost, take the relevant milestone from another goal, then measure its effect on the original workload. For example, if matching spends most of its time incrementing offsets, test integer addition against both the offset loop and the full search.

The [December 11 suite at 9e40623](results/9e40623-suite.txt) recorded 130 workloads. **107 met target, 3 used a buffer and 20 exceeded their limit including any buffer.** The tables below assign each of the 23 above-target workloads to one goal. They show five-sample medians in milliseconds. A dagger (†) marks a result within its reporting buffer.

| Order | Goal | Above target | Finish line |
| --- | --- | ---: | --- |
| 1 | [JSON decoding](#1-json-decoding) | 9 | Small inputs, notification and the schema-checked 1,785-byte response within budget |
| 2 | [JSON encoding](#2-json-encoding) | New coverage | Measure the reverse path with checked output and meet the proposed encoding targets |
| 3 | [File reading](#3-file-reading) | 3 | 1 byte and 616 bytes in 1 ms each, 2 KiB in 10 ms |
| 4 | [Text serialization](#4-text-serialization) | 3 | Plain strings, nested strings and three-message histories in 1 ms each |
| 5 | [Source matching](#5-source-matching) | 1 | Find the same clause at either end of the source in 1 ms |
| 6 | [Integer interchange](#6-integer-interchange) | 1 | Roundtrip 999 in under 1 ms and preserve adjacent cases |
| 7 | [Captured list mutation](#7-captured-list-mutation) | 1 | Push eight items through a captured binding in under 1 ms |
| 8 | [Checked REPL submissions](#8-checked-repl-submissions) | 1 | Submit and check all 256 examples in 1 ms |
| 9 | [Graph access and Dungeon moves](#9-graph-access-and-dungeon-moves) | 4 | Both graph operations in 1 ms each and both moves below 20 ms each |

Use [parallel exploration and acceptance](experiment-protocol.md#parallel-exploration-and-acceptance) within each goal. Three agents can investigate independent bottlenecks while the coordinator manages the reference machine and [merge criteria](#shared-experiment-and-merge-criteria).

Keep existing [suite targets](../../areas/rbel/benchmark.rbel.md) fixed. New sizes are diagnostic probes unless a milestone gives them a target. Record fixed costs, the extra time per added element and how elapsed time changes as the input doubles.

The [Echo performance plan](echo-performance.md) extends graph access coverage with list search, value packing and complete conversation turns.

## 1. JSON decoding

Decode the complete sanitized response with the host `json/decode` and its schema in **1 ms or less**. Keep the [RBel fallback for small values](../../areas/rbel/benchmark-json-decode-micro.rbel.md) and [notification](../../areas/rbel/benchmark-json-decode.rbel.md) as independent checks.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `json-decode-empty-object-schema` | 1.534 | <1 |
| `json-decode-true` | 2.972 | <1 |
| `json-decode-true-boolean-schema` | 3.362 | <1 |
| `json-decode-string-1` | 16.261 | <1 |
| `json-decode-string-8` | 24.260 | <1 |
| `json-decode-one-field` | 23.343 | <1 |
| `json-decode-one-field-object-schema` | 22.814 | <1 |
| `json-decode-one-field-property-schema` | 24.097 | <1 |
| `json-decode-notification` | 136.116 | ≤1 |

The [sanitized response](benchmarks/codex-thread-start-sanitized.json) contains 1,784 JSON bytes plus LF. Its SHA-256 is `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. Preserve the newline. The small notification and the full response measure different inputs.

## 2. JSON encoding

Measure [`std/json/encode`](../../areas/rbel/stdlib/json/json.rbel.md) after decoding. The suite has no dedicated encoding baseline. The **proposed** target is 1 ms for each small case and 1 ms for the representative value. Record these separately from the 23 original objectives.

## 3. File reading

Read and return the entire file through `std/io/read-text`. Include opening, reading, constructing the Bel string and closing the file. Use the existing [one-byte](../../areas/rbel/benchmark-read-text-one.rbel.md), [616-byte](../../areas/rbel/benchmark-read-text-1ms.rbel.md) and [2 KiB](../../areas/rbel/benchmark-read-text-10ms.rbel.md) fixtures.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `read-text-single-byte` | 2.143 | ≤1 |
| `read-text-small-616` | 445.641 | ≤1 |
| `read-text-large-2048` | 1,609.830 | ≤10 |

## 4. Text serialization

Bring each [public `prs` workload](../../areas/rbel/benchmark-text.rbel.md) within 1 ms with byte-for-byte output.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `prs-string-64` | 18.027 | ≤1 |
| `prs-nested-string-256` † | 1.167 | ≤1 |
| `prs-proposal-history-three` | 3.029 | ≤1 |

## 5. Source matching

Find the first exact clause in the [1,006-character source](../../areas/rbel/benchmark-source-match.rbel.md) within 1 ms at either end.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `source-match-late-1006` | 233.895 | ≤1 |

## 6. Integer interchange

Bring [the 999 roundtrip](../../areas/rbel/benchmark-0-micro.rbel.md) under 1 ms. Preserve exact arithmetic across the representation boundary.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `integer-roundtrip-999` | 2.148 | <1 |

## 7. Captured list mutation

Complete the original [eight captured pushes and reversal](../../areas/rbel/benchmark-0-micro.rbel.md) in under 1 ms.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `captured-list-push-8` | 1.731 | <1 |

## 8. Checked REPL submissions

Check [256 examples in one submission](../../areas/rbel/benchmark-1ms.rbel.md) in 1 ms, including the complete result from the public submission call.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `repl-checked-submission` | 8.387 | ≤1 |

## 9. Graph access and Dungeon moves

Bring each [graph operation](../../areas/rbel/benchmark-graph.rbel.md) within 1 ms and each [real Dungeon move](../../areas/rbel/benchmark-workflows.md) below 20 ms. Measure each move from terminal submission through the next prompt.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `authorize-gm-read-resource-lock-err` † | 1.327 | ≤1 |
| `dungeon-read-resource-lock-err` † | 1.840 | ≤1 |
| `examine_bell` | 47 | <20 |
| `leave_crypt` | 52 | <20 |

## Shared experiment and merge criteria

Use the [experiment protocol](experiment-protocol.md), [project intent](INTENT.md) and [RBel constraints](../../areas/rbel/INTENT.protected.rbel.md#constraints) for every goal. Prioritize architectural experiments with a plausible tenfold gain. Batch compatible improvements to one bottleneck for verification and merge each batch before the family reaches its final target.

1. **Pin a clean baseline.** Record main revision, machine, toolchain, build flags and input identities in the project workspace’s experiment log. Start with a full run on an idle machine. For subsequent baselines, follow the [merged main procedure](experiment-protocol.md#refresh-merged-main). Use the same optimized build settings throughout. Keep compilation outside the measurements. Record five-sample medians and ranges.
2. **Choose one experiment per agent.** Profile the smallest failing case and check its contribution to the complete workload. Record each hypothesis, primary metric and risks before editing. Prioritize 10% exploration gains or specific enabling work. Prefer reusable VM or plain Bel improvements. Keep the published Bel and RBel definitions unchanged. Preserve original inputs, checks, timing boundaries and iteration counts.
3. **Separate signal from noise.** Run baseline against itself. Set the required median paired gain to at least 2%, raising it above observed noise as needed before the trial. Alternate order on the same machine. Require the declared gain and at least 4 wins in 5 pairs, then the same gain and at least 8 wins in 10 fresh pairs. Keep all samples and decisions, including failed trials.
4. **Verify before merging.** Run focused checks, one complete correctness pass, five samples per performance workload, affected CLI and REPL paths, and native and Wasm checks for shared behavior. Require passing repository checks and no newly missed target. Apply the [material regression policy](experiment-protocol.md#material-regression-policy) against current main and the frozen baseline. Block repeatable slowdowns above 10% that cost at least 500 ns per operation, and any demonstrated material harm to a real workload. Include reader paste, bootstrap closure and full-suite time. Document smaller regressions. Leave incomplete evidence marked unconfirmed.
5. **Merge and remeasure.** Pin the merged main commit and compare its Git tree with the verified candidate. On an exact match, carry forward the full suite and run a clean rebuild and focused five-sample measurements. Otherwise rerun the full suite too. Use the [experiment runner](pipeline/README.md) for JSON decoding. Rank remaining costs and request [independent review](experiment-protocol.md#merge-confirmed-progress) every five merges.
6. **Escalate substantive decisions.** Raise any change to Bel semantics, the host boundary or native/Wasm equivalence before proceeding with it. If competing work prevents reliable timing, retry once under quiet conditions and record unresolved contention. Report confirmed gains, rejected and unconfirmed work, and the next supported experiment.

## Project completion

On one clean merged revision, rerun the full suite and the added fixtures. Publish a final table of original and current medians, ranges, ratios and pass status. Recheck every original ID, including the 107 previously within budget. All 23 above must reach their targets without relying on buffers. Apply the stricter [Dungeon acceptance rule](experiment-protocol.md#dungeon-performance-acceptance) even when the runner labels exactly 20 ms a pass. Report the representative decode and the separate encoding milestones explicitly.
