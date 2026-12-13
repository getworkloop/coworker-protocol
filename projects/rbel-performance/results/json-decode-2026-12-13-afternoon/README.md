# December 13 afternoon evidence

[After-work report](../../after-work-report-2026-12-13-afternoon.md) · [Earlier clean builds and #227](../json-decode-2026-12-13/README.md) · [Comparison rules](../../experiment-protocol.md#material-regression-policy)

These tab-separated files preserve selected results from completed runs. They contain no new timings. They support the report and cannot certify a candidate. Times in different columns have different units. Positive paired changes mean slower execution.

## Clean M4 Max builds

- [Builds](builds.tsv) records the fresh native PGO builds, suite hashes, correctness duration and strict Dungeon medians. All three used Rust 1.100.0. #231 had no fresh run at the pause.
- [Samples](samples.tsv) preserves the five ordered warm readings in milliseconds for each of 11 calls on #228, #229 and #230. The source files were `thread-start.txt`, `thread-start-plain.txt`, `benchmark-json-decode-micro.txt` and `benchmark-json-decode.txt` in the corresponding `m4-main` directories. Recomputed median, minimum and maximum matched each stored baseline. The two full controls sit outside the original nine. Select the eight named micro cases and notification according to the [roadmap](../../roadmap.md#1-json-decoding). The bare empty object is an extra probe.
- [Full #230 suite](suite-230.tsv) preserves all 130 rows, original units and separate strict results. Use `strict_met` for #230, `H_met` for #229 and `F_met` for #213. The printed status alone can include a buffer. Count each workload once. The suite samples and focused samples are distinct.

## Candidate and attribution evidence

The [discovery rows](discovery.tsv) cover the paired focus comparisons on #229. The `fixed` arm contains the guard repair. The `core` arm includes the repair, constructors, rest handling and quotation. For the headline contrast select `schema-main-core-08` and `repeat`. Each of its ten groups used three pairs. The paired percentage and absolute saving are separate medians. Do not subtract the displayed arm medians to reconstruct either.

The [precheck rows](prechecks.tsv) cover the independently built core. They retain both concatenation sizes, two-list map, fraction addition and every repeat flagged above 10% across the 444 case comparisons. Here `main` is #229 and `frozen` is #213. [Caller repeats](callers.tsv) retain all 72 repeated family/reference measurements. `calls` counts test repetitions, `paired_ns` is per call and `batch_change_us` is per loop. A loop total does not establish an application's call frequency.

The [attribution extract](attribution.tsv) includes the four focal cases on both path lengths for each identical-copy control and swapped repeat, plus every other repeat flagged above 10%. It omits the screen, initial blocks and unflagged siblings. Each edge reads from left to right. FM compares #213 with #230. MM compares two copies of #230. Path lengths are bytes. The two core executables are historical controls only.

| Code | Executable | Native SHA-256 |
| --- | --- | --- |
| F | Frozen #213 | `78530feae3d91aa878bf2dfe099a82d9d57604cb47bd9518ae6d170bcbd5d1c2` |
| H | Clean #229 | `3018d32a38f642545872e8585542ae5082a28ceb3768b49d64d3f5665cfacb21` |
| M | Clean #230 | `e85f16c13d86e9f30146781fa29600dbe3ff1d6bcba2a53c09e98b818b7fdf47` |
| D | Core discovery build | `afd77bc20ae5b439194b8af95371394af6362d36cbd116b98fd5948076d61270` |
| V | Core verification build | `2bbcb7a647e740ef80b39d15e72cc1039ca63ac3b6fbd23abbdf8cfa27419de5` |

## M2 Max Studio discovery

[Study summaries](studio.tsv) use the standard build. Each screen is 10% of that study's clean schema median. A row can describe elapsed time in a region, an optimistic upper estimate or a modeled net saving. The report explains which. Rows reuse clocks, regions and traces. Never add them. In particular the numeric estimate uses #229 attribution and a #230 control. The runtime source matched, the executables differed and there was no fresh paired probe.

[Evaluator reentry](reentry.tsv) retains the separate sparse, detailed and slot views. Times are milliseconds per operation except percentage, count and batch fields. The `micro` row represents one field, normalized from batches of ten. Use `sparse_within_op` to exclude time between operations. Each timing view has its own observer cost.

## Coordination evidence

[Worker turns](turns.tsv) uses whole-second start and completion timestamps from the [performance thread](codex://threads/01a26fa5-d1a5-7d61-855a-79acc4741fae), Eastern time on December 13. Labels summarize each turn. The six-turn calculation starts at core precheck and ends at evaluator reentry. Sum the six elapsed values and only the five internal gaps. A turn includes analysis, commands, waiting and reporting. Gaps can include other workers, host reservations or manager review.

## Where the larger records remain

The table below identifies local worktree directories relative to their checkout names. Keep the original scratch records if replay is needed. The summary files here omit executables, full traces, machine-specific paths and build logs.

| Checkout | Records under `tmp/` |
| --- | --- |
| `rbel-fold-diagnostic` | `fold-228`, `fast-library-228`, `core-discovery-229`, `consumer-229`, `preparation-229`, `traversals-229` |
| `rbel-core-verification` | `verify-229` with the blocking repeats and four caller families |
| `rbel-attribution-230` | `attribution-230`, `numeric-230`, `reentry-229` with the matrix, clocks and cost models |
| `rbel-worker-tools` | `worker-tests/` with `sample-post-226`, `pty-study-229`, `caller-precheck-229` and `focus-summary-230` |
