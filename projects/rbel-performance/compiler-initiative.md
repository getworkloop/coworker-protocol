# Compiling successful Bel calls and their consumers

**Decision · December 13, 2026.** Measure how much work the evaluator could avoid by compiling a function together with the code that consumes its result. The current performance worker owns one experiment at a time. Strategy reviews the evidence at each stage. Use ordinary check-ins and keep goal mode off.

## Starting point

The [second independent review](codex://threads/01a26ff2-65d6-7ea3-ae1b-1c3132b52521) covers two negative experiments after runtime #226. Clean M4 Max main #229 (`b6f76fd2`) measured 32.244 ms for full decode and 32.031 ms plain. The first checkpoint needs a 7.244 ms saving. A 10% win alone would still leave about 29 ms.

On separate M2 Max Studio runs, immediate continuation reconstruction cost 0.330 ms of 42.810 ms and all declined library calls cost 2.814 ms of 42.822 ms, including required work. Neither explains the gap. A [prior scheduling experiment](results/json-decode-2026-12-13/studio/README.md) reduced scheduler visits while evaluating the same 35,698 forms. Look for forms, bindings and temporary values that disappear from the complete call.

The [performance worker](codex://threads/01a26fa5-d1a5-7d61-855a-79acc4741fae) retains the raw data under `tmp/` in its isolated checkout. Use `core-discovery-229/m4-main/baseline.json`, `fold-228/attribution.json` and `fast-library-228/studio/attribution.json` to check those measurements. The [after-work report](after-work-report-2026-12-13.md) documents the original #227 failures.

## First assignment

1. Finish the bounded #227 recovery test. Record the decision on the narrower constructor and rest-argument changes, remaining regressions and host release. Leave the combined draft withheld. Keep any promising subset separate. Use the actual merged runtime for discovery and recheck any opportunity affected by a later merge.
2. On the M2 Max Studio, pin clean main and a fresh standard build. Use the unchanged [1,785-byte schema call](benchmarks/thread-start.rbel.md), [plain control](benchmarks/thread-start-plain.rbel.md), one field and notification. Check complete results with recording on and off. Measure identical-build variation and paired observer overhead. Keep the M4 Max free for its separately coordinated work.
3. Trace successful calls from operand evaluation through binding, execution, return and first use of the result. Inspect the paths through `activation.rs`, `direct_scope.rs` and `dispatch_applylit` in `coworkers/rbel-bootstrap/aot.rs`. Include ordinary evaluator paths. For instance, when an initializer returns to a local binding, could its consumer read the result from a register without building an observable argument list?
4. Group by callee, consumer and sequence length. Record writes, expansion effects, captured state and reasons to leave compiled execution. Count eliminable forms and temporary pairs. Charge each interval once across dispatch, operands and binding, useful execution, compilation and guards, required effects, allocation and cleanup, fallback and unattributed time. Keep overlapping sequences separate. Reconcile each trace to the full call.
5. **Stop and return a decision before implementation.** Name the best sequence, raw evidence, control times, uncertainty, eligible share, guard and exit costs, realistic local speedup and predicted whole-call saving. A useful first design must plausibly save at least 10% of full decode. Halving a path that occupies 20% saves 10% before added overhead. Charge new checks and fallback costs too. If the observer obscures the answer, narrow it. If no sequence qualifies, rank the alternatives below and stop.

## Implementation stages

| Stage | Smallest change to test | Evidence before extending it |
| --- | --- | --- |
| A · One call | Keep one measured result in a register through its immediate consumer. Start with a case where the intermediate value cannot escape. | Show fewer form evaluations or temporary pairs and a paired full-call benefit. Compare ordinary execution, errors and exact fallback state. |
| B · Consecutive calls | Extend the same guarded path across one additional ordinary call. | Measure incremental benefit against A. Check live rebinding, dynamic scope, arity, expansion history and invalidation by another evaluator. |
| C · Recursion and callbacks | Extend one measured recursive path, then one callback if supported. | Check nesting limits, mutation of unread input, captured continuations, suspension and error order. Resume after completed effects exactly once. |
| D · Allocation and validation | Remove measured temporary allocations or reuse a proven layout while its dependencies remain current. Test each change separately. | Measure allocation traffic and retention. Check identity, aliases, edits and restoration. Preserve all live value and dependency checks. |

Use independently reversible PRs and remeasure after each merge. Advance only where the measured benefit or a demonstrated enabling capability justifies the next step. If preparation dominates, test reuse of validated syntax and register layouts. If recursive conversion dominates, test specialization of ordinary callbacks with absent optional arguments. Reconsider dispatcher changes only on exclusive evidence. Never specialize the host to this JSON input.

## Verification and checkpoints

The 10% estimate selects an architectural experiment. The [experiment protocol](experiment-protocol.md) governs acceptance. Precheck previous failures, especially string concatenation at both path lengths, Dungeon moves and correctness duration. Keep both reference comparisons, realistic caller checks, native/Wasm parity, all 130 workloads, independent review and CI. Preserve live Bel behavior, writes, expansions and observable identity. No new merge authority is implied.

Record verified crossings of **25 → 20 → 15 → 10 → 1 ms** in the [roadmap](roadmap.md#1-json-decoding) and [experiment log](experiment-log.md). Use clean merged M4 Max results, five warm samples, median and range, plain control, the nine original cases, revision and raw evidence. Keep discovery and candidate results separate. Multiple checkpoints may fall on the same revision. At 10 ms, measure remaining coverage again. At 1 ms, continue with encoding and the direct round trip under [Phase 1](phases/01-interactive.md).
