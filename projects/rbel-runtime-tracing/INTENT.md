# RBel runtime tracing intent

## Purpose

Make it easy to see where an RBel program spends time while working in the REPL. When an operation is unexpectedly slow or appears stuck, a coworker should be able to inspect what is running or waiting and decide where to investigate next.

## Current state

The Codex app-server adapter sends JSONL requests and reads responses from a subprocess. Initialization and thread requests have taken a long time, but we have no trace that separates RBel execution, subprocess I/O, and response processing for those requests. An earlier thread request eventually succeeded; its delay has not been attributed. `rbel/deadline` bounds a read but does not provide an elapsed-time report. RBel has benchmarks and tools for profiling the interpreter, but they are not a convenient way to trace an arbitrary operation in an existing REPL.

The [Codex app-server example](codex-app-server-example.rbel.md) captures the in-progress adapter code that prompted this work. In a REPL, load it, then call `(codex-app-server/start)`, `(codex-app-server/initialize)`, and `(codex-app-server/start-thread)` to exercise the path. It requires the Codex CLI and its configuration. Loading the document can run its examples, which start and stop a server; start a fresh server before the interactive calls. The observed delay is a reason to investigate, not a reliable benchmark or a guaranteed reproduction.

## End state

A coworker can start tracing in a running REPL, execute existing code, and inspect a useful account of the work without editing the code being investigated. An interface such as the following expresses the intended experience; the exact API and presentation can follow the implementation:

```lisp
(std/trace/start)
(codex-app-server/initialize)
(std/trace/stop)
```

The trace identifies calls and their nesting and elapsed time well enough to distinguish time in JSON encoding and decoding, subprocess reads and writes, and other application or evaluator work. It makes errors visible. It also provides a way to see an operation that has not returned while the REPL is blocked, such as an inspectable stream or file. A completed trace alone cannot explain a call that never returns.

Tracing is a reusable RBel capability, not a special feature of the Codex adapter. Its public interface follows standard-library naming conventions; interpreter and host support can live wherever they best fit the runtime. Make the behavior of interpreted, compiled, and host calls clear, including any limits on what the trace can observe.

## Judgment guidance

- Prefer automatic observation of existing calls so it is useful during interactive debugging. A way to focus on selected functions or namespaces can make large traces practical; choose the smallest useful first interface.
- Keep tracing opt-in and bounded. Capture names, timing, and relationships by default, rather than argument or return contents. Make truncation or dropped events visible.
- Preserve program behavior when tracing is disabled and avoid changing results or error behavior when it is enabled. Measure and communicate tracing overhead; tracing every small call may substantially distort a slow workload.
- Use a monotonic clock for elapsed durations. Distinguish time spent waiting for external I/O from time executing RBel where the available evidence allows it, and avoid claiming a more precise cause than the trace establishes.
- Prefer a practical first version over a general tracing platform. Explicit application spans or richer exports can follow if the automatic trace leaves a demonstrated gap.
- Work independently from the active Codex adapter checkout, for example in a separate worktree based on current main. Keep the existing REPL and uncommitted adapter work available to its author.

## Verification

Demonstrate a trace started and stopped from a REPL around existing nested calls, including a failing call. Exercise a deliberately slow or blocked subprocess read and show how its in-progress state can be inspected before the read returns. Check the behavior of the relevant interpreted, compiled, and host paths, and clearly report any unsupported paths. Verify bounded collection and default omission of values, and compare a representative workload with tracing off and on. Finally, use the Codex initialization or thread request as a real-world demonstration when the adapter is available, without treating an unmeasured delay as a known RBel bottleneck.

## Related work

The JSON standard-library bindings currently use `json/encode` and `json/decode`; the agreed nested naming convention points to `std/json/encode` and `std/json/decode`. That rename is a separate, small change and is not a prerequisite for tracing. Coordinate its callers with the active Codex adapter work.

See the [RBel intent](../../areas/rbel/INTENT.md), [standard library](../../areas/rbel/stdlib.rbel.md), [subprocess interface](../../areas/rbel/subprocess.rbel.md), and [performance experiment protocol](../rbel-performance/experiment-protocol.md).
