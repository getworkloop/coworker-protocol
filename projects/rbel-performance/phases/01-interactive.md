# Phase 1 · Interactive performance

**Current assignment.** Bring the full schema-checked [thread/start response](../benchmarks/thread-start.rbel.md) to 1 ms on clean merged main. Continue the current experiment and verification sequence. Keep the existing public call, 1,785 input bytes including LF, schema, expected value and timing boundaries.

## Work in order

1. **Finish decoding.** The 100 ms checkpoint is complete. Follow the [compiler initiative](../compiler-initiative.md) on the latest merged baseline. Track 25, 20, 15, 10 and 1 ms separately. Use five warm samples, report the median and range, and keep the schema-free control beside it. Confirm the nine [original decode cases](../roadmap.md#1-json-decoding) separately. Use fresh profiles to rank list walks, callbacks, binding and allocation. Test general VM changes against unrelated programs.
2. **Start encoding when the full decode reaches 1 ms.** Add checks for the [three public calls](../benchmark-design.md#the-three-public-calls) and the small cases before optimizing. Establish the encoding baseline with the typed writer schema described in the [measurement design](../benchmark-design.md#the-three-public-calls). Check all 1,784 output bytes. Keep the adapter schema for decode. Label the current encoder as host-assisted.
3. **Measure the composition.** Reach 1 ms for encoding the small cases, notification and full value. Measure decode followed by encode directly, passing the intermediate value inside the timer. Track 20, 5 and 2 ms. Keep the individual results alongside it.
4. **Close the other interactive goals.** Follow [goals 3–9](../roadmap.md#3-file-reading) for file reads, serialization, matching, integers, captured mutation, checked REPL submissions and graph operations including Dungeon moves. Re-rank by measured cost after each merge. Take a shared optimization early when it helps the active case.

## Evidence for the next phase

Keep one active reference workload and follow the [experiment protocol](../experiment-protocol.md). Use the existing authorization for machines, publication and merges. Preserve the original suite and apply the [material regression policy](../experiment-protocol.md#material-regression-policy). Precheck earlier failures and isolate the offending optimization after two consecutive material failures. A branch result can guide exploration. Only a clean merged result closes a checkpoint.

At the 1 ms decode checkpoint, record the revision, five samples, schema-free control and remaining small-case misses. Continue with encoding without waiting for a phase change.

For Phase 1 completion, show on a single clean merged revision that all original 130 workloads meet their targets, including the strict Dungeon targets, and that the new decode, encode and round-trip goals pass. Include native/Wasm checks, CI, any regression rechecks and paths to raw evidence in the [experiment log](../experiment-log.md) and the orchestrator's status update. Identify any missing evidence explicitly. Carry that revision and the frozen fixtures into Phase 2.
