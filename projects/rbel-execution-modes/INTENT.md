# RBel execution modes intent

## Purpose

Make it easy to discover when RBel uses an optimized path and when it falls back to a reference implementation. A coworker investigating correctness or performance should be able to run the same workload normally, require the optimizations it exercises, or exercise the reference paths deliberately.

## Current State

RBel has generated compiled-function tables and dependency checks, but other optimizations and their decision points live elsewhere. Some invalidation checks use broad revision counters, which do not necessarily identify the changed binding. A fallback can therefore be difficult to locate or explain. `RBEL_AOT_DISABLE` disables compiled optimizations; it is not a mode that rejects fallback.

## End State

RBel provides an execution mode with three behaviors:

- **`auto`** is the default. Use applicable optimizations and fall back when needed, preserving current behavior.
- **`optimized`** reports an error when an optimization that applies to the operation cannot be used and execution would take its reference path. Identify the operation or optimization and the reason, such as an invalidated dependency or a declined applicable fast path.
- **`reference`** runs the reference paths for the optimizations covered by the mode, so their behavior can be exercised intentionally.

The optimizations covered by these modes are discoverable in one place, along with their applicability and dependencies. Their selection and invalidation decisions use a common policy, including separately installed shortcuts as well as generated compiled functions. A person can see what the modes cover; unsupported or uncovered paths are not presented as having been checked.

It is possible to apply the mode to the workload after evaluator initialization, so startup does not obscure the fallback being investigated. The supported entry points and mode selection are documented. `RBEL_EXECUTION_MODE` with the values above is a candidate interface; choose the interface that best fits native and Wasm use.

## Constraints

- Preserve Bel results, errors, evaluation order, side effects, mutation, redefinition, and continuation behavior in `auto` and `reference`. A diagnostic must not cause an operation or its effects to execute twice.
- Ordinary user-defined functions may run through the interpreter. Their existence alone is not a failed optimization; distinguish an applicable optimization that was declined or invalidated from an operation with no applicable optimization.
- Report ordinary program errors as program errors, not as fallback errors. Identify a changed dependency when the runtime knows it; otherwise report the available reason without inventing precision.
- Define the scope of reference execution clearly. Compiled optimizations and native primitives are different: for example, compact equality may remain a native primitive in reference mode.
- Keep the checked-in Bel source authoritative and preserve supported native and Wasm behavior. A diagnostic mode may intentionally stop execution, but it must not silently change language semantics.
- Account for existing uses of `RBEL_AOT_DISABLE` when choosing migration or compatibility behavior. Reject invalid mode settings clearly.
- Keep optimization decisions inspectable without imposing unnecessary work on normal execution. Do not require a particular registry shape or implementation technique.

## Tradeoffs and Guidance

Start from the existing compiled-function inventory and dependency checks, but include other optimization paths in the coverage assessment. Prefer the smallest shared policy that makes decisions visible and dependable. Do not claim complete coverage merely because the top-level evaluator is instrumented.

A fallback diagnostic identifies where execution changed paths; it does not by itself measure the cost or prove a correctness bug. Preserve a way to time the workload separately from initialization.

## Verification Steps

- Run an applicable optimized operation in all three modes. Check that `auto` and `optimized` use the optimization, that `reference` exercises the reference path, and that successful results agree.
- Change a dependency in a way that invalidates an applicable optimization. Check that `auto` preserves the reference behavior and that `optimized` stops with a useful operation and reason. Exercise a declined fast path as well as a dependency invalidation.
- Exercise an ordinary interpreted user function, an ordinary program error, and a case with side effects. Check that diagnostics do not misclassify the function or error, repeat effects, or change their order.
- Check representative generated compiled functions, the public planner, and separately installed shortcuts. Verify that the documented inventory and mode coverage match the decision points exercised.
- Check selection after initialization, invalid settings, the default, and the existing disable switch's documented behavior. Exercise supported CLI and REPL paths and native and Wasm execution where applicable.
- Compare the normal-mode behavior and performance of representative existing workloads with the baseline, and run relevant correctness checks for rebinding, mutation, and continuations.

## Activation / Revalidation

Use this intent for the execution-mode and optimization-visibility work. Revisit coverage as new optimization paths are added, and keep their selection and invalidation visible under the same policy.

## Appendix

- [RBel performance intent](../rbel-performance/INTENT.md)
- [RBel language intent](../../areas/rbel/INTENT.md)
- [Compiled optimization attachment](../../coworkers/rbel-bootstrap/aot.rs)
- [Evaluator](../../coworkers/rbel-bootstrap/eval.rs)
