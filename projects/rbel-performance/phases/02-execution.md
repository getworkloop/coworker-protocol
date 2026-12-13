# Phase 2 · Faster execution

**Start after Phase 1 is verified.** Use the recorded Phase 1 close as the comparison point. If main has moved, also refresh the current revision before experimenting. Retain the original workloads, public expressions, timed boundaries and typed output checks.

## First assignment

Before changing the runtime, add independent per-call timing and allocation measurement to the runner. Test it against a partial sample series, a timer below resolution and an intentionally retained result. Reproduce Phase 1 on the reference machine and save the unoptimized allocation and tail-latency results for that exact revision. Capture all three public JSON calls and the 2 KiB file read. Keep instrumentation out of timing runs.

## Work in order

| Operation | First checkpoint | Second | Finish |
| --- | ---: | ---: | ---: |
| Schema-checked full decode | 500 µs | 250 µs | ≤100 µs |
| Full public encode | 500 µs | 250 µs | ≤100 µs |
| Direct round trip | 1 ms | 500 µs | ≤200 µs |
| 2 KiB public file read including open and close | 5 ms | 2 ms | ≤1 ms |

1. Separate fixed setup, per-field and per-byte costs. Compare empty, short and full inputs. Use the largest measured contribution to select a [compiler experiment](../roadmap.md#compiler-and-runtime-experiments).
2. For fixed costs, investigate binding, guards and interpreter re-entry. For growth, count visits, copies and temporary objects. Test each optimization on another Bel workload. Preserve identity, effects, errors, continuations and redefinition across evaluators.
3. Recheck all four operations after shared changes. Measure the composed round trip separately. Retain the original file tier in historical reports. Check the stricter file target separately.
4. Evaluate the [proposed memory and p95 budgets](../benchmark-design.md#latency-and-memory) against the frozen baseline. Surface measurement limitations or infeasible targets with the raw evidence before changing a budget.

## Evidence for the next phase

On one clean merged revision, report all four five-sample medians and ranges. For each operation, report five p95s from 200 calls each and require their median to stay within twice the target. For each JSON call, show at least 50% less allocation traffic versus Phase 1 and no increase in incremental peak live bytes. Preserve zero where the baseline was already allocation-free.

Include the Phase 1 rerun, CI, parity and regression decisions under the [experiment protocol](../experiment-protocol.md). Record revision, build hashes, fixture and schema hashes, implementation paths, counters, raw results and remaining costs in the [log](../experiment-log.md). Hand the verified revision and measurement tools forward to Phase 3. Flag any host-boundary decision separately.
