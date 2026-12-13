# Phase 3 · Sustained throughput

**Start after Phase 2 is verified.** Target 100 decimal MB/s in each direction for complete large JSON values on a single thread and evaluator. Keep the Phase 2 small-message and file budgets. Begin with the verified Phase 2 revision and its measurement tools.

## First assignment

Generate the [response arrays and schemas](../benchmark-design.md#large-values) outside timing. Verify their byte counts, every record ID and the final record. Add runner tests that reject truncated or repeated samples, wrong output and growing retention. Establish the first 64 KiB baseline before increasing the size.

Track the existing public encoder and an ordinary Bel implementation separately. The existing renderer calls the host. For the Bel result, verify the executed path with an untimed trace and compare output and errors, including escape handling and exact decimals. Keep general VM compilation available. Bring any proposal to change public semantics or the host boundary to Randall before adoption.

## Work in order

1. Measure 64 and 256 KiB cases at 10 then 25 MB/s per direction. Compare work per byte for long strings, escapes, numeric arrays and wide records. Find repeated scans, construction, copying and retention before extending the size.
2. Measure the 1 and 4 MiB cases at 50 then 100 MB/s per direction. Divide actual UTF-8 bytes by elapsed seconds and 1,000,000. Count full materialization and all public checks. Keep the two sizes and two directions separate.
3. Require five whole-value samples per case and five sustained windows of 20 calls. Check every result outside timing. Run separate instrumented memory windows and release every result. Measure a deliberately retained result separately for identity and mutation checks.
4. Verify headroom before attempting the optional 16 MiB probe. Record a skipped probe or failure and its cause. Investigate incorrect output, crashes and failure to recover on supported inputs.

## Evidence for completion

For both required large sizes, show a median of at least 100 MB/s and every sustained window at or above 100 MB/s for both Bel directions. Use the [growth and retention limits](../benchmark-design.md#large-values) and [live-memory checks](../benchmark-design.md#latency-and-memory). Report the implementation used, actual bytes, five rates, window rates, memory counters, peak resident memory and the first unsupported size if known.

On the same clean merged revision, confirm Phases 1 and 2 again, run the full suite and relevant native/Wasm checks, and include CI and recheck evidence under the [experiment protocol](../experiment-protocol.md). Publish the final comparison in the [experiment log](../experiment-log.md) with paths to the raw data and any decisions. Call out any incomplete target explicitly so roadmap status reflects what shipped.
