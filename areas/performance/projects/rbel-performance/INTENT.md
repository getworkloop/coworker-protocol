# RBel performance project intent

## Purpose

Make RBel fast enough to use interactively and to run small protocol rules repeatedly. A loaded evaluator should finish a small, in-memory Bel operation within 1 ms on the reference machine.

Part of the [Performance area](../../INTENT.protected.rbel.md), this project puts the [RBel performance area intent](../../../rbel/performance/INTENT.md) into practice. Its benchmarks let coworkers compare successive implementations on the same programs.

## Active Targets

The current research goal is [Echo at 35 ms per turn through 1,000 turns](echo-performance.md#continuous-conversations). Keep Echo, CWR and the standard training corpus fixed. The JSON direction below applies when working on that family. Existing workload budgets and acceptance checks remain in force.

Start Echo optimization in the [execution planner](../../../rbel/performance/projects/execution-planner/INTENT.md). Look for work the program can skip as history grows. Use the [Echo guide](echo-performance.md#choosing-the-next-optimization) to decide when a VM change is warranted.

See the [performance roadmap](roadmap.md) for the milestones, benchmark IDs and acceptance checks for each family.

Follow the current workload assignments and timing boundaries in the [benchmark tier documentation](../../../rbel/benchmark.rbel.md):

- **1 ms target (+1 ms buffer):** REPL submissions and large pastes, graph authorization and authorized resource reads, and prepared public text serialization.
- **20 ms target (+5 ms buffer):** Fresh native CLI invocations and two complete Dungeon moves.
- **1 s target** for real REPL startup and **1 minute target** for adventure load.
- The nanosecond and microsecond buckets share a strict target below 1 ms and report in their respective units. They cover small evaluator, reader, printer, and prepared graph lookup workloads.
- The 10 ms, 100 ms, and 10 s buckets are available for new workloads.
- The `long` bucket tracks workloads expected to take more than one minute without a latency cap.

Use five-sample medians on the same machine. Buffers are reporting allowances; each workload retains its assigned tier across runs. These active tiers supersede the November checkpoints and targets below.

## JSON performance direction

Make JSON processing fast generally, including decoding and encoding, with decoding first. Work up from smaller objects to progressively more complex inputs. For now, the goal is to decode the representative 1,785-byte response with its schema in 1 ms; the earlier 100 ms target is an intermediate milestone. Measure complete decoding over five runs in an initialized evaluator, with input and schema prepared before timing. Include decoding with and without schemas, and address encoding after the decoding work. Continue until progress requires a decision about Bel semantics or the host boundary, or another substantive blocker prevents reliable work.

Start from a clean accepted baseline. The experimental commit `444310f` is evidence, not an accepted improvement. Another team will test the larger workflow; a live Hello Assistant exchange is not required.

Use [parallel exploration](experiment-protocol.md#parallel-exploration-and-acceptance) within the current goal. Group compatible improvements to one bottleneck before verification. Merge each verified batch or independent improvement as soon as it passes the applicable correctness, performance, and regression checks on the reference machine and in CI. After each merge, [refresh the baseline](experiment-protocol.md#refresh-merged-main) before choosing the next experiment. When the Git trees match, reuse the verified full suite and rebuild and remeasure the affected workloads on clean main. After every five merges, ask an independent subagent, using the model and reasoning effort best suited to the review, to assess the evidence and suggest new directions.

## Historical Starting State (November 30, 2026)

The benchmark runner took five optimized samples per workload. The November 30, 2026 run provides the historical starting measurements and original checkpoints below. Another RBel benchmark process overlapped the run, so repeat the baseline with the machine idle before attributing a change to an optimization.

| Workload | Observed median | Historical first checkpoint | Historical project target |
| --- | ---: | ---: | ---: |
| Cold CLI evaluation of a trivial form | 15.70 s | ≤250 ms | ≤100 ms |
| Warm list traversal, 8 / 16 / 32 elements | 0.965 / 1.940 / 4.012 s | ≤10 ms each | ≤1 ms each |
| Warm list allocation | 128.7 ms | ≤10 ms | ≤1 ms |
| Warm string concatenation, 5 / 25 character prefixes | 2.308 / 9.899 s | ≤10 ms each | ≤1 ms each |
| Warm REPL submission, 256 checked examples | 9.65 s | ≤250 ms | ≤100 ms |
| Reader-only paste, 2,000 examples | 0.762 ms | ≤1 ms | ≤1 ms |

Bootstrap closure calls took 308 ns. The optimized correctness suite took 71.35 s, with a 52.57–84.14 s range. Track both as regression checks. The historical targets were medians for these specific inputs, with the executable built before timing. Cold CLI timing includes process launch and runtime initialization. Warm timing starts with a loaded evaluator and prepared input. The full REPL submission includes scanning, validation, evaluation, and transcript assembly.

## End State

A coworker can start RBel, evaluate small rules, and submit checked examples within the project targets. The existing benchmark and correctness suite demonstrate the improvement through the supported entry points.

## Constraints

Follow the [RBel performance policy](../../../rbel/INTENT.protected.rbel.md#constraints). Prefer the VM, and use plain `.bel` implementation files where appropriate. Avoid changes to `.rbel.md` files for performance where possible. Keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged. Benchmarks and regression tests may be added to verify performance and behavior.

Keep the checked-in Bel source authoritative for language behavior, keep the repository launcher as the entry point, and preserve behavior on native and Wasm builds. Preserve document and REPL behavior, including binding precedence, redefinition, pair identity and mutation, continuation behavior, and source-relative loads. Keep benchmark expressions, expected results, and timed boundaries stable when comparing before and after. Treat crashes, stack overflows, and wrong results on valid workloads as correctness bugs. Fix the underlying scenario and verify it with the original workload at its original size.

## Work Sequence

Use the [experiment protocol](experiment-protocol.md) for unattended passes. It sets time and trial limits, defines the evidence needed to retain a candidate, and gives the run a stopping point.

1. **Establish the baseline and split the timings.** Run the existing suite on an idle machine with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh`. Record the revision, machine, compiler, medians, and ranges. Time CLI routing, Bel initialization, reader installation, and the first evaluation separately. Profile a warm 32-element traversal and 25-character concatenation. For the REPL, separate scanning and validation, evaluation and expectation checks, and transcript assembly.
2. **Bootstrap once per CLI invocation.** Start with `--eval`, which initializes Bel for command routing and again for the requested evaluation. Preserve the document's own bindings and source context when sharing initialization. Remeasure before changing the next startup component. Use the timing breakdown to decide whether to defer setup that a command does not use or reduce the cost of loading the bundled runtime. Check the file, stdin, read, eval, and REPL entry points as the change applies to them.
3. **Reduce the cost of warm evaluation.** Use the warm profiles to choose a narrow first change. Candidates include walking the dynamic binding stack once, reducing list-to-vector conversions and temporary allocations, and reducing dispatch and parameter binding work. Measure the affected workload and the other warm cases after each change. If these changes leave a large gap to 1 ms, prototype a general VM improvement using common forms and the checked-in Bel evaluator as the reference. Compare results and errors on the same forms before extending coverage.
4. **Bring the checked REPL submission within budget.** Remeasure after the warm evaluator changes. Optimize the dominant remaining phase, using the timing breakdown from step 1. Keep validation before evaluation and verify that the same input produces the same transcript and display lines.

## Tradeoffs

Land startup and evaluator changes independently so their effects can be measured. A faster execution path adds maintenance cost. Pursue it when the profile and the remaining gap justify it.

## Judgement Guidance

Keep changes small and reusable across ordinary Bel programs. Consider VM and plain `.bel` changes first when a `.rbel.md` implementation file looks like a candidate. Treat shortcuts that bypass the evaluator for particular Bel functions or document operations as a host boundary decision to raise for review.

Use the active tier targets to decide which work to continue; retain the original intermediate checkpoints above as historical context. When a change falls within baseline variation, repeat the comparison under the same conditions before claiming a speedup. Keep the full warm workload as the acceptance measure when a narrow benchmark isolates an improvement.

## Escalation Conditions

Raise decisions that would change observable Bel behavior, move language policy into the host, or make native and Wasm execution diverge. If the 1 ms target requires a larger execution change, use the warm profiles and the prototype comparison to define that work.

## Verification Steps

- Run all correctness tests once and collect five samples per performance workload on the same machine and optimized toolchain before and after each milestone. Report medians and ranges against the active tier targets and buffers in the benchmark documentation, with compilation excluded. Run all three tiers with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh all`; the no-argument run also builds and times the optimized correctness suite.
- Exercise the affected CLI and REPL paths. For evaluator changes, use the language examples to check results and errors, including the semantics the change touches. Check matching native and Wasm results when the change affects shared execution.
- Check the reader-only benchmark against its active 1 ms target (+1 ms buffer) and compare the bootstrap closure and full-suite timings with the baseline for regressions.

## Activation / Revalidation

Use this intent for RBel startup, warm evaluation, and checked REPL performance. Revisit the work sequence after the clean baseline and after each checkpoint. Update the budgets explicitly if the reference workloads or machine change.

## Appendix

- [Workspace intent](../../../../INTENT.protected.rbel.md)
- [Benchmark workloads and runner](../../../rbel/benchmark.rbel.md)
- [Language correctness examples](../../../rbel/tests.rbel.md)
- [CLI bootstrap and dispatch](../../../../coworkers/rbel-bootstrap/bootstrap.rs)
- [Bel evaluator](../../../rbel/bel.rbel.md)
- [Proposal text serialization coverage and evidence](results/proposal-printing/README.md)
