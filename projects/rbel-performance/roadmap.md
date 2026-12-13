# RBel performance roadmap

**The next checkpoint is 25 ms for the full schema-checked response.** On December 13, clean M4 Max main [#229](https://github.com/getworkloop/coworker-protocol/commit/b6f76fd2c2b6ac91516026a56b79107ad4d33901) measured **32.244 ms** over five warm samples (31.742–35.139 ms). The plain control measured 32.031 ms. The latest runtime change was #226. Both subsequent merges changed tooling.

Follow the [compiler initiative](compiler-initiative.md) through 25, 20, 15 and 10 ms, then reassess the path to 1 ms. Reaching 10 ms from #229 requires removing 22.244 ms, about 69% of elapsed time. Start encoding once full decode reaches 1 ms. Keep [#213](results/json-decode-2026-12-13/revisions.tsv) as the frozen reference (620.194 ms on M4 Max).

| Phase | Outcome | Evidence required to finish |
| --- | --- | --- |
| [1. Interactive performance](#phase-1-interactive-performance) | Finish the nine existing goals and measure a complete in-memory round trip | Original targets met, full decode and encode each ≤1 ms, decode followed by encode ≤2 ms |
| [2. Faster execution](#phase-2-faster-execution) | Make the same calls ten times faster and reduce setup and allocation costs | Decode and encode each ≤100 µs, round trip ≤200 µs, 2 KiB file read ≤1 ms and memory checks pass |
| [3. Sustained throughput](#phase-3-sustained-throughput) | Process large values with predictable time and space | At least 100 MB/s in each direction on both large response arrays, with bounded memory and the Bel implementation verified |

The later targets are design goals. Keep them separate from the original 130 classifications. The [measurement design](benchmark-design.md) defines the inputs, implementation boundaries, sample counts and memory budgets. The [compiler plan](#compiler-and-runtime-experiments) applies across all three phases.

Use one execution brief at a time. Start with [Phase 1](phases/01-interactive.md), then move to [Phase 2](phases/02-execution.md) and [Phase 3](phases/03-throughput.md) as the preceding results are verified on merged main. Each brief names the first experiment, the evidence for completion and what to hand forward.

## Phase 1. Interactive performance

Start with JSON decoding. Use one goal at a time on the reference machine. When a profile points to a shared cost, take the relevant milestone from another goal, then measure its effect on the original workload. For example, if matching spends most of its time incrementing offsets, test integer addition against both the offset loop and the full search.

The [December 11 suite at 9e40623](results/9e40623-suite.txt) recorded 130 workloads. **107 met target, 3 used a buffer and 20 exceeded their limit including any buffer.** The tables below assign each of the 23 above-target workloads to one goal. They show five-sample medians in milliseconds. A dagger (†) marks a result within its reporting buffer. All three still need to reach target.

| Order | Goal | Above target | Finish line |
| --- | --- | ---: | --- |
| 1 | [JSON decoding](#1-json-decoding) | 9 | Small inputs, notification and the schema-checked 1,785-byte response within budget |
| 2 | [JSON encoding](#2-json-encoding) | New coverage | Encode the representative value in 1 ms and complete a round trip in 2 ms |
| 3 | [File reading](#3-file-reading) | 3 | 1 byte and 616 bytes in 1 ms each, 2 KiB in 10 ms |
| 4 | [Text serialization](#4-text-serialization) | 3 | Plain strings, nested strings and three-message histories in 1 ms each |
| 5 | [Source matching](#5-source-matching) | 1 | Find the same clause at either end of the source in 1 ms |
| 6 | [Integer interchange](#6-integer-interchange) | 1 | Roundtrip 999 in under 1 ms and preserve adjacent cases |
| 7 | [Captured list mutation](#7-captured-list-mutation) | 1 | Push eight items through a captured binding in under 1 ms |
| 8 | [Checked REPL submissions](#8-checked-repl-submissions) | 1 | Submit and check all 256 examples in 1 ms |
| 9 | [Graph access and Dungeon moves](#9-graph-access-and-dungeon-moves) | 4 | Both graph operations in 1 ms each and both moves below 20 ms each |

Use [parallel exploration and acceptance](experiment-protocol.md#parallel-exploration-and-acceptance) within each goal. Three agents can investigate independent bottlenecks while the coordinator manages the reference machine and [merge criteria](#shared-experiment-and-merge-criteria).

The order after decoding is a starting priority. Revisit it after each goal using the remaining measured costs. Keep existing [suite targets](../../areas/rbel/benchmark.rbel.md) fixed. New sizes are diagnostic probes unless a milestone gives them a target. Record fixed costs, the extra time per added element and how elapsed time changes as the input doubles.

## 1. JSON decoding

Decode the complete sanitized response with `std/json/decode` and its schema in **1 ms or less**. Keep the [small values](../../areas/rbel/benchmark-json-decode-micro.rbel.md) and [notification](../../areas/rbel/benchmark-json-decode.rbel.md) as independent checks.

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

- [x] **Establish the real workload.** Recovered the [response](benchmarks/thread-start.rbel.md) from the [Hello Assistant handoff](hello-assistant-decode-handoff.md) and verified the complete expected result independently. The [five-sample baseline](results/json-regions/response-baseline.txt) at 9e40623 was 3.641 s with the schema and 3.604 s [without it](benchmarks/thread-start-plain.rbel.md). Keep preparation outside the timer. Use the [scaling probes](benchmarks/decode-scaling.rbel.md) to isolate size and shape.
- [ ] **Isolate dispatch and schema cost.** Measure `{}`, `[]`, Booleans, null and small integers with and without the relevant schema. Bring each small case below 1 ms. Start with the difference between plain `{}` (0.590 ms) and the same input with a schema.
- [ ] **Isolate string costs.** Start at the empty string, then 1 and 8 ASCII characters, each below 1 ms. Measure longer strings, escapes and Unicode separately. Check malformed input and [reader rebinding](results/json-binding-fix-2026-12-10/README.md).
- [ ] **Increase object width.** Hold Boolean values and key length fixed. Grow from one to two, four and eight keys. Compare no schema, object type and property checks at each width. Reach below 1 ms on the small objects.
- [ ] **Increase depth.** Hold leaf count fixed and test nested objects and arrays before the mixed notification. Reach 1 ms on the notification and verify all nine rows above.
- [x] **Break one second.** Confirmed on [merged main after #212](results/json-typed-traversal/main/thread-start.txt).
- [x] **Reach 100 ms.** Confirmed on [merged main after #223](after-work-report-2026-12-13.md).
- [ ] **Reach 25 ms.** Record the first clean merged revision and evidence here for each checkpoint.
- [ ] **Reach 20 ms.**
- [ ] **Reach 15 ms.**
- [ ] **Reach 10 ms and reassess coverage.**
- [ ] **Reach 1 ms and start encoding.** At every checkpoint use five warm samples and report the schema-free control alongside the checked result. The schema-checked median decides completion. The separate live exchange belongs to the integration team.

The fixture was absent from `main` at 9e40623. The handoff copy of `codex-thread-start-sanitized.json` contains 1,784 JSON bytes plus LF. Its SHA-256 is `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. Preserve the newline. The small notification and the full response measure different inputs.

## 2. JSON encoding

Measure [`std/json/encode`](../../areas/rbel/stdlib/json/json.rbel.md) after decoding. The suite has no dedicated encoding baseline. Target 1 ms for each small case, the notification and the representative value. Record these separately from the 23 original objectives.

- [ ] **Freeze expected output.** Prepare Bel values and schemas outside the timer. Check exact emitted text against reviewed examples and independently verify decoded values. Record encoded byte counts. Time the complete public encode call.
- [ ] **Scale leaf values.** Test Booleans, numbers, empty and short strings, then quotes, backslashes, line breaks and Unicode. Check schema errors separately.
- [ ] **Scale containers.** Use empty containers, 1, 2, 4 and 8 fields, then nested arrays and objects. Keep all small cases within 1 ms. Separate time building the encoded structure from time rendering text.
- [ ] **Verify the application shape.** Encode the notification and the prepared response value from goal 1. Track the latter through 100, 10 and 1 ms. Rerun decoding and public text serialization to catch shared regressions.
- [ ] **Time the round trip directly.** Decode the full response, then pass the returned value straight to the encoder. Reach 20 ms, 5 ms and 2 ms. Check every field and byte using the [two schema definitions](benchmark-design.md#the-three-public-calls). The separate call medians cannot certify this result.

## 3. File reading

Read and return the entire file through `std/io/read-text`. Include opening, reading, constructing the Bel string and closing the file. Use the existing [one-byte](../../areas/rbel/benchmark-read-text-one.rbel.md), [616-byte](../../areas/rbel/benchmark-read-text-1ms.rbel.md) and [2 KiB](../../areas/rbel/benchmark-read-text-10ms.rbel.md) fixtures.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `read-text-single-byte` | 2.143 | ≤1 |
| `read-text-small-616` | 445.641 | ≤1 |
| `read-text-large-2048` | 1,609.830 | ≤10 |

- [ ] **Separate setup from growth.** Repeat the [noise check after PR #202](results/text-read-after-202/README.md). Compare empty, 1, 2 and 8 bytes. Profile open, first character, EOF and close. Reach 1 ms for one byte.
- [ ] **Reduce per-character cost.** Add 32 and 128 bytes, then profile the 616-byte read. Compare time spent delivering characters, binding calls and constructing the result. Track 100, 10 and 1 ms on 616 bytes.
- [ ] **Check scaling.** Bring 2 KiB through 100 ms to 10 ms. Sample a larger file to detect disproportionate growth. Verify line endings, multibyte text across boundaries, missing files and cleanup after errors.

## 4. Text serialization

Bring each [public `prs` workload](../../areas/rbel/benchmark-text.rbel.md) within 1 ms with byte-for-byte output.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `prs-string-64` | 18.027 | ≤1 |
| `prs-nested-string-256` † | 1.167 | ≤1 |
| `prs-proposal-history-three` | 3.029 | ≤1 |

- [ ] **Compare paths.** Print the same 0, 1, 8 and 64 characters alone and inside a one-element list. Trace the first divergence. Nested 64 took 0.370 ms. Preserve quoting and escaping specific to each output. Reach 1 ms for plain 64.
- [ ] **Scale length.** Measure both paths at 128 and 256 characters. Reach 1 ms for nested 256. Retain the standalone formatter as a control.
- [ ] **Scale message count.** Move from the thread key to one, two and three messages. Reach 1 ms on the original three-message fixture. Verify full whitespace, quotes and newlines. Check a longer history and the [nested reply](../../areas/rbel/benchmark-print-json-reply.rbel.md) for regressions.

## 5. Source matching

Find the first exact clause in the [1,006-character source](../../areas/rbel/benchmark-source-match.rbel.md) within 1 ms at either end.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `source-match-late-1006` | 233.895 | ≤1 |

- [ ] **Isolate the first skip.** Keep the source length and six-character needle fixed. Compare offsets 0, 1, 2 and 8. Preserve the early match (0.277 ms).
- [ ] **Separate traversal from counting.** Compare offsets 32, 128, 512, 999 and 1,000. Profile prefix comparison, advancing the list and incrementing the offset separately. Use goal 6 if numeric work dominates.
- [ ] **Verify the original search.** Reach 100, 10 and 1 ms at offset 1,000. Check exact offsets with overlapping candidates, repeated partial prefixes, two valid matches and the original missing-clause error.

## 6. Integer interchange

Bring [the 999 roundtrip](../../areas/rbel/benchmark-0-micro.rbel.md) under 1 ms. Preserve exact arithmetic across the representation boundary.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `integer-roundtrip-999` | 2.148 | <1 |

- [ ] **Locate the cost.** Measure parsing and formatting separately at 0, 1, 10, 100, 998, 999, 1,000 and 1,001. Compare the complete 999 and 1,000 calls (1,000 took 0.325 ms). Review [prior trials](results/integer-hill-climb/experiments.md).
- [ ] **Cross the boundary.** Check positive and negative neighbors, addition across the boundary, comparison and cancellation. Preserve exact results, error behavior and ordinary Bel access to the representation.
- [ ] **Confirm interchange.** Reach below 1 ms on 999 while keeping 1,000 and the large negative case below 1 ms. Run the [large integer checks](../../areas/rbel/benchmark-large-integers.rbel.md) and remeasure source matching.

## 7. Captured list mutation

Complete the original [eight captured pushes and reversal](../../areas/rbel/benchmark-0-micro.rbel.md) in under 1 ms.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `captured-list-push-8` | 1.731 | <1 |

- [ ] **Measure one write.** Compare a captured read, assignment, explicit `set` with `cons`, and `push`. Keep the map and final reversal identical in paired cases.
- [ ] **Scale mutation.** Compare 1, 2, 4 and 8 writes against the existing eight-item `set` control (0.721 ms). Profile generalized place handling, binding lookup and allocation before choosing a change.
- [ ] **Verify behavior and scaling.** Reach below 1 ms on the original `push` and retain the passing `set` case. Check two closures sharing a binding, alias identity, evaluation order and exact list order. Probe 16, 32 and 128 items alongside ordinary traversal.

## 8. Checked REPL submissions

Check [256 examples in one submission](../../areas/rbel/benchmark-1ms.rbel.md) in 1 ms, including the complete result from the public submission call.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `repl-checked-submission` | 8.387 | ≤1 |

- [ ] **Separate fixed work.** Compare 1, 2, 4 and 8 examples. Keep the single checked example (0.228 ms) and reader-only 2,000-line paste (0.436 ms) within 1 ms each.
- [ ] **Measure growth.** Scale to 16, 64 and 256. Attribute parsing, evaluation, expectation checking and transcript assembly. Reach 5 ms, then 1 ms for all 256 together.
- [ ] **Verify the session.** Check acceptance, output count and every marker. Compare real terminal transcripts on success, mismatch, malformed input and the following valid submission. Probe 1,024 examples for growth and stack safety.

## 9. Graph access and Dungeon moves

Bring each [graph operation](../../areas/rbel/benchmark-graph.rbel.md) within 1 ms and each [real Dungeon move](../../areas/rbel/benchmark-workflows.md) below 20 ms. Measure each move from terminal submission through the next prompt.

| Benchmark | Dec 11 ms | Target ms |
| --- | ---: | ---: |
| `authorize-gm-read-resource-lock-err` † | 1.327 | ≤1 |
| `dungeon-read-resource-lock-err` † | 1.840 | ≤1 |
| `examine_bell` | 47 | <20 |
| `leave_crypt` | 52 | <20 |

- [ ] **Establish the component costs.** Profile both moves and count repeated work. Check [prepared lookups](../../areas/rbel/benchmark-graph-micro.rbel.md), session binding, checkpoint and version selection. Vary record count, grant count and history depth independently.
- [ ] **Confirm authorization and reads.** Reach 1 ms for each original call with lock and error bindings intact. Verify authorized, denied, missing and stale cases, actor identity, selected version and exact data.
- [ ] **Confirm both complete moves.** Prime once, then run five provider-free [terminal replays](../cwp-launch/repro-dungeon-repl.py). Reach 30 ms, then below 20 ms for each move independently. Compare submitted text and rendered output with the clean reference. Require zero provider calls. Keep real startup within 1 s and adventure load within 60 s.

## Phase 2. Faster execution

Keep the Phase 1 fixtures and expressions frozen. Capture a new baseline on the revision that closes Phase 1. Run the memory probes before changing the value representation. Use the largest measured cost to choose the first experiment.

| Workload | First checkpoint | Second | Phase exit |
| --- | ---: | ---: | ---: |
| Schema-checked full decode | 500 µs | 250 µs | ≤100 µs |
| Full encode | 500 µs | 250 µs | ≤100 µs |
| Direct round trip | 1 ms | 500 µs | ≤200 µs |
| Public 2 KiB file read, including open and close | 5 ms | 2 ms | ≤1 ms |

- [ ] Measure fixed call overhead, cost per field and cost per byte separately. At 100 µs the whole 1,785-byte decode has about 56 ns per input byte, including setup inside the call. If the empty case consumes that budget, start with dispatch and binding.
- [ ] Reduce the dominant variable cost. Cross-check changes against string serialization, source matching and file reading. Track native allocation traffic and peak live bytes for both directions and the composed call.
- [ ] At each checkpoint rerun the original small, notification and full cases. Check [tail latency and memory](benchmark-design.md#latency-and-memory) before claiming phase completion. Retain the original 10 ms file tier in historical reports and score 1 ms separately.

## Phase 3. Sustained throughput

A 100 µs decode of this response is only 17.85 MB/s. A 100 MB/s decoder has 10 ns per byte on large inputs. Measure whether larger calls amortize setup or expose repeated traversal. A small-message latency result alone cannot establish throughput.

| Step | Work | Exit test |
| --- | --- | --- |
| 1. Establish scaling | Run the [fixed corpus](benchmark-design.md#large-values) from 64 KiB upward. Measure decode and encode separately. | Verified output, bytes, elapsed time and memory for every feasible size. Record the first failure and its cause. |
| 2. Remove repeated work | Profile 64 and 256 KiB arrays, long strings, numeric arrays and wide objects. Check suffix scans, key lookup and copying. | Reach 10 then 25 MB/s on both response arrays. Eliminate growth beyond the scaling budget. |
| 3. Raise throughput | Extend to 1 and 4 MiB. Compare the current public path and an implementation with all JSON logic in Bel. | Reach 50 then 100 MB/s on **each** large array in **each** direction. Retain the smaller checkpoints. |
| 4. Sustain it | Repeat the large cases in a long-lived evaluator. Stress 16 MiB separately after checking memory headroom. | Pass the sustained rate, memory and recovery checks. Publish any size limit and preserve the Phase 2 latency results. |

The 100 MB/s goal applies to a single evaluator using ordinary Bel code, with general VM compilation allowed. The current encoder calls a host renderer. Report that path independently until a Bel implementation also qualifies. Review any change to the public implementation or host boundary before adopting it.

## Compiler and runtime experiments

These are hypotheses. Start with a fresh profile of the latest merged build at each step. A change that removes half of a stage consuming 20% of the call can save at most 10% overall. Estimate that bound before building, then test the complete operation.

| Priority and trigger | Experiment | Evidence and failure cases |
| --- | --- | --- |
| 1. Repeated list walks | Count visits to pairs inside length checks, field lookup and scans of remaining input. Try single-pass cursors and defer materializing temporary lists in [local loops](../../coworkers/rbel-bootstrap/local_assignment.rs). | Compare identical prefixes with increasing unread tails and first versus last keys. Test improper lists, mutation, aliases and exact errors. |
| 2. Evaluator re-entry | Count calls, fallbacks and time by callee. Extend [supplied arguments](../../coworkers/rbel-bootstrap/supplied.rs) and [loop dispatch](../../coworkers/rbel-bootstrap/loop_dispatch.rs) over one measured hot call boundary. | Require fewer transitions and a gain on the public call. Check optional defaults, callbacks, dynamic scope, arity errors, continuations and pending threads. |
| 3. Repeated validation | In [closure preparation](../../coworkers/rbel-bootstrap/closure_regions.rs), share proofs only while all relevant definitions and cells retain their identities and versions. | Count guard work, misses and invalidations. Warm, edit from each evaluator, restore and reattach. Verify results and error order against the interpreter. |
| 4. Allocation and copying | Count pair creation, temporary vectors and bytes copied. Try local slots and reusable output builders, then compact storage for values proven unable to escape. | Check identity and later mutation of exposed values. Measure allocation and retained memory. Abandon representations that trade lower latency for unbounded retention. |
| 5. Text and numeric operations | Compile ordinary Bel loops over characters, escapes and exact decimal digits. Compare reader, writer, public printer and file paths. | Test Unicode boundaries, malformed escapes, negative fractions, large integers and exact decimal errors. Require an unrelated Bel example to exercise each general optimization. |

Before a speculative operation can produce a visible effect, prove the fast path is safe or fall back. After an effect, resume at a valid continuation without replaying the effect. Compare interpreter and compiled execution with tracing off for timings. Keep public definitions, error handling and native/Wasm behavior consistent with the [project constraints](INTENT.md#constraints).

## Shared experiment and merge criteria

Use the [experiment protocol](experiment-protocol.md), [project intent](INTENT.md) and [RBel constraints](../../areas/rbel/INTENT.md#constraints) for every goal. Prioritize architectural experiments with a plausible tenfold gain. Batch compatible improvements to one bottleneck for verification and merge each batch before the family reaches its final target.

1. **Pin a clean baseline.** Record main revision, machine, toolchain, build flags and input identities in the [experiment log](experiment-log.md). Start with a full run on an idle machine. For subsequent baselines, follow the [merged main procedure](experiment-protocol.md#refresh-merged-main). Use the same optimized build settings throughout. Keep compilation outside the measurements. Record five-sample medians and ranges.
2. **Choose one experiment per agent.** Profile the smallest failing case and check its contribution to the complete workload. Record each hypothesis, primary metric and risks before editing. Prioritize 10% exploration gains or specific enabling work. Prefer reusable VM or plain Bel improvements. Keep the published Bel and RBel definitions unchanged. Preserve original inputs, checks, timing boundaries and iteration counts.
3. **Separate signal from noise.** Run baseline against itself. Set the required median paired gain to at least 2%, raising it above observed noise as needed before the trial. Alternate order on the same machine. Require the declared gain and at least 4 wins in 5 pairs, then the same gain and at least 8 wins in 10 fresh pairs. Keep all samples and decisions, including failed trials.
4. **Verify before merging.** Run focused checks, one complete correctness pass, five samples per performance workload, affected CLI and REPL paths, and native and Wasm checks for shared behavior. Require passing repository checks and no newly missed target. Apply the [material regression policy](experiment-protocol.md#material-regression-policy) against current main and the frozen baseline. Block repeatable slowdowns above 10% that cost at least 500 ns per operation, and any demonstrated material harm to a real workload. Include reader paste, bootstrap closure and full-suite time. Document smaller regressions. Leave incomplete evidence marked unconfirmed.
5. **Merge and remeasure.** Pin the merged main commit and compare its Git tree with the verified candidate. On an exact match, carry forward the full suite and run a clean rebuild and focused five-sample measurements. Otherwise rerun the full suite too. Use the [experiment runner](pipeline/README.md) for JSON decoding. Rank remaining costs and request [independent review](experiment-protocol.md#merge-confirmed-progress) every five merges.
6. **Escalate substantive decisions.** Raise any change to Bel semantics, the host boundary or native/Wasm equivalence before proceeding with it. If competing work prevents reliable timing, retry once under quiet conditions and record unresolved contention. Report confirmed gains, rejected and unconfirmed work, and the next supported experiment.

## Phase reviews and project completion

Close each phase on one clean merged revision. Rerun the full suite and all fixtures required through that phase. Publish original and current medians, ranges, ratios, memory results where applicable and pass status. Recheck every original ID, including the 107 previously within budget. All 23 original misses must reach their targets without relying on buffers. Apply the stricter [Dungeon acceptance rule](experiment-protocol.md#dungeon-performance-acceptance) even when the runner labels exactly 20 ms a pass.

Keep a phase open for missing evidence, incorrect output or a missed budget. Retain verified intermediate gains. If a target requires changing Bel semantics or the host boundary, present the measured limit, the affected program and the decision needed. The project finishes when all three phases pass together.
