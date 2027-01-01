# RBel performance project intent

## Purpose

Make RBel fast enough to use interactively and to run small protocol rules repeatedly. A loaded evaluator should finish a small, in-memory Bel operation within 1 ms on the reference machine.

## Desired outcome

A coworker can start RBel, evaluate small rules, and submit checked examples within the project targets. The existing benchmark and correctness suite demonstrate the improvement through the supported entry points.

### Benchmark targets

For [Echo at 35 ms per turn through 1,000 turns](echo-performance.md#continuous-conversations), keep Echo, CWR and the standard training corpus fixed. Start Echo optimization in the [execution planner](../../areas/rbel/performance/projects/execution-planner/INTENT.md). Look for work the program can skip as history grows. Use the [Echo guide](echo-performance.md#choosing-the-next-optimization) to decide when a VM change is warranted.

See the [performance roadmap](roadmap.md) for the milestones, benchmark IDs and acceptance checks for each family.

Follow the current workload assignments and timing boundaries in the [benchmark tier documentation](../../areas/rbel/benchmark.rbel.md):

- **1 ms target (+1 ms buffer):** REPL submissions and large pastes, graph authorization and authorized resource reads, and prepared public text serialization.
- **20 ms target (+5 ms buffer):** Fresh native CLI invocations and two complete Dungeon moves.
- **1 s target** for real REPL startup and **1 minute target** for adventure load.
- The nanosecond and microsecond buckets share a strict target below 1 ms and report in their respective units. They cover small evaluator, reader, printer, and prepared graph lookup workloads.
- The 10 ms, 100 ms, and 10 s buckets are available for new workloads.
- The `long` bucket tracks workloads expected to take more than one minute without a latency cap.

Use five-sample medians on the same machine. Buffers are reporting allowances; each workload retains its assigned tier across runs.

### JSON performance direction

Make JSON processing fast generally, including decoding and encoding, with decoding first. Work up from smaller objects to progressively more complex inputs. The target for the representative 1,785-byte response with its schema is 1 ms. Measure complete decoding over five runs in an initialized evaluator, with input and schema prepared before timing. Include decoding with and without schemas, and address encoding after the decoding work. Continue until progress requires a decision about Bel semantics or the host boundary, or another substantive blocker prevents reliable work.

Start from a clean accepted baseline. Measure the larger workflow separately.

Use [parallel exploration](experiment-protocol.md#parallel-exploration-and-acceptance) within the current goal. Group compatible improvements to one bottleneck before verification. Merge each verified batch or independent improvement as soon as it passes the applicable correctness, performance, and regression checks on the reference machine and in CI. After each merge, [refresh the baseline](experiment-protocol.md#refresh-merged-main) before choosing the next experiment. When the Git trees match, reuse the verified full suite and rebuild and remeasure the affected workloads on clean main. After every five merges, ask an independent subagent, using the model and reasoning effort best suited to the review, to assess the evidence and suggest new directions.

## Context

This project puts the [RBel performance area intent](../../areas/rbel/performance/INTENT.md) into practice. Its benchmarks let coworkers compare successive implementations on the same programs.

## Constraints

Follow the [RBel performance policy](../../areas/rbel/INTENT.protected.rbel.md#constraints). Prefer the VM, and use plain `.bel` implementation files where appropriate. Avoid changes to `.rbel.md` files for performance where possible. Keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged. Benchmarks and regression tests may be added to verify performance and behavior.

Keep the checked-in Bel source authoritative for language behavior, keep the repository launcher as the entry point, and preserve behavior on native and Wasm builds. Preserve document and REPL behavior, including binding precedence, redefinition, pair identity and mutation, continuation behavior, and source-relative loads. Keep benchmark expressions, expected results, and timed boundaries stable when comparing before and after. Treat crashes, stack overflows, and wrong results on valid workloads as correctness bugs. Fix the underlying scenario and verify it with the original workload at its original size.

## Values

Land startup and evaluator changes independently so their effects can be measured. A faster execution path adds maintenance cost. Pursue it when the profile and the remaining gap justify it.

Keep changes small and reusable across ordinary Bel programs. Consider VM and plain `.bel` changes first when a `.rbel.md` implementation file looks like a candidate.

Use the benchmark tiers to evaluate each change. When a change falls within baseline variation, repeat the comparison under the same conditions before claiming a speedup. Keep the full warm workload as the acceptance measure when a narrow benchmark isolates an improvement.

## Risk Tolerance

Try different plans and yield points on fixed workloads. Accept variation in step counts within the [RBel guarantees](../../areas/rbel/INTENT.protected.rbel.md#values). Fall back to ordinary evaluation when a shortcut cannot preserve them.

## Escalation Conditions

Consult Randall before changing guaranteed Bel behavior, moving language policy into the host, or allowing native and Wasm to disagree on a required result or effect. Raise shortcuts that bypass the evaluator for particular Bel functions or document operations for review at the host boundary.

If the 1 ms target requires a larger execution change, use the warm profiles and the prototype comparison to define that work.

## Measures

- Run all correctness tests once and collect five samples per performance workload on the same machine and optimized toolchain before and after each milestone. Report medians and ranges against the active tier targets and buffers in the benchmark documentation, with compilation excluded. Run all three tiers with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh all`; the no-argument run also builds and times the optimized correctness suite.
- Exercise the affected CLI and REPL paths. For evaluator changes, use the language examples to check results and errors, including the semantics the change touches. Check matching native and Wasm results when the change affects shared execution.
- Check the reader-only benchmark against its active 1 ms target (+1 ms buffer) and compare the bootstrap closure and full-suite timings with the baseline for regressions.

## Activation

Use this intent for RBel startup, warm evaluation, and checked REPL performance.

## Revalidation

Revisit the targets after the clean baseline and after each checkpoint. Update the budgets explicitly if the reference workloads or machine change.

## Deactivation

This intent applies while these workloads and targets guide RBel performance work.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [Benchmark workloads and runner](../../areas/rbel/benchmark.rbel.md)
- [Language correctness examples](../../areas/rbel/tests.rbel.md)
- [CLI bootstrap and dispatch](../../coworkers/rbel-bootstrap/bootstrap.rs)
- [Bel evaluator](../../areas/rbel/bel.rbel.md)
- [Proposal text serialization coverage and evidence](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-performance/results/proposal-printing/README.md)
