# RBel performance experiment protocol

Use this protocol for an unattended pass on RBel startup, warm evaluation, or checked REPL submissions. The [project intent](INTENT.md) sets the performance budgets. This protocol bounds the search and defines the evidence needed to keep a change.

## Threshold-driven Dungeon goal

The current Dungeon goal has no elapsed time limit. Finish when both provider-free moves are below 20 ms end to end in the median of five warm real PTY runs with exact output parity. Use the existing component tiers, correctness checks, and experiment retention criteria. End individual trials when the evidence supports a decision and rerank bottlenecks after each verified milestone.

## Historical time budgets for the 12 hour goal

All stage and trial budgets are ceilings. End a trial as soon as the evidence supports a decision. Move immediately to the next planned stage, including confirmation and debrief. Finish the goal as soon as the investigation, verification, and debrief are complete. Unused time is expected.

The collective cap is 12 hours of elapsed run time across all stages, including setup, builds, retries, verification, and reporting. Parallel work shares that clock. Leave up to two hours available for confirmation and debrief and start them earlier when ready. The 12-hour goal uses the agreed stage ceilings of one hour for baseline, two for startup, three for focused warm trials, three for a general evaluator experiment, one for REPL, and two for confirmation and debrief.

## Shorter 3 hour pass

Run in a dedicated worktree. Plan for up to **3 hours elapsed**, including builds, benchmarks, and retries. These are starting limits for the first pass.

| Stage | Budget | Deliverable |
| --- | --- | --- |
| Establish the baseline | 30 minutes | One clean five-sample run and a short startup timing breakdown |
| Test one bootstrap per CLI invocation | 30 minutes | A scoped candidate and a before-and-after cold startup comparison |
| Explore warm evaluation | Two experiments of up to 30 minutes each | A warm profile and up to two separate candidate decisions |
| Confirm and report | Reserve 45 minutes | Full verification for the best surviving candidate or candidate stack, plus the experiment log |

The stage budgets leave 15 minutes for setup and overruns within the overall cap. Use the first warm experiment to profile before choosing a patch. Move unused trial time to confirmation or finish early. Defer REPL-specific changes until warm evaluation has been remeasured, unless the phase breakdown shows a clear independent bottleneck.

## Run one experiment

Follow the [RBel performance policy](../../areas/rbel/INTENT.md#constraints). Start with small, reusable VM changes. Plain `.bel` implementation files are also in scope. Avoid `.rbel.md` changes where possible, and keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged. Use narrow workloads to test those changes. A shortcut for a specific Bel function or document operation requires a host boundary decision before prototyping.

1. Write down the hypothesis, the primary benchmark, the expected direction and size of the change, and the behavior the change could affect. Pin the comparison revision. Start each candidate from that revision or name the previously accepted candidate it builds on.
2. Make one reversible change. Build with the same optimized toolchain via `direnv exec .` and run the nearest correctness checks first. For warm evaluation, include the relevant language examples and check both results and errors. If a change reaches the time limit without passing those checks, save the evidence and move on.
3. Screen with three baseline and three candidate samples of the primary workload. Run samples serially on the same machine with the same inputs and timing boundaries. Alternate baseline and candidate when practical. The cold sample uses a fresh process. A warm sample uses prepared input and an initialized evaluator. Run the existing benchmark if a focused invocation cannot sample the same workload.
4. Keep a candidate for confirmation if the local checks pass and the primary median improves by **at least 10%**, or it crosses a project checkpoint. Treat overlapping ranges as inconclusive when ordinary run-to-run variation could explain the result. Spend at most one extra paired run on an inconclusive result within the experiment budget. A profile improvement alone can guide the next experiment.
5. Record the outcome before switching candidates. Keep promising changes as separate local commits or saved patches in the worktree. Drop losing changes from the candidate stack and keep their measurements in the log.

## Profile a slow workflow and benchmark its components

Start with the real workload and keep its end-to-end benchmark. Measure time spent waiting for I/O separately from computation. For repeated calls, record the call count, time per call and total contribution to the workflow. Use time excluding measured callees when adding up nested costs. Record any time the profile has yet to explain.

Give each distinct, repeatable bottleneck a representative case in the [benchmark suite](../../areas/rbel/benchmark.rbel.md). Reuse an existing case when it exercises the same input size, bindings and execution path. A small, warm, in-memory operation normally belongs in the 1 ms tier, even when it currently takes 10 ms or its caller has a 20 ms budget. Assign compound workloads their own target based on the work their timed interval includes. The buffers are reporting tolerances.

Work first on the components that account for the most total time. For example, if ten distinct small operations each take 10 ms, track all ten against the 1 ms target. When several share a VM cost, try one general change and measure each affected case. Optimize the caller itself when the profile attributes substantial time to its own work, such as redundant calls. After each confirmed change, rerun the original workload and rank the remaining costs again.

## Capture newly discovered slow cases

When profiling reveals a repeatable slow case that the existing suite misses, add a representative benchmark through the normal public entry point. Give it a stable ID, a fixed input and an expected result. Run the same new case on the baseline and candidate, preserve the existing comparison workloads, and record the reproducer and both timings in the experiment log.

Add a focused regression test when the discovery exposes an untested behavior, crash, or wrong result. Assert the observable behavior at the input size that triggered the issue. Keep elapsed-time comparisons in the benchmark suite so correctness tests remain reliable across machines.

## Handle correctness failures

If a valid workload crashes, overflows the stack, or gives a wrong result, record the exact input and failure. Check the pinned baseline to tell a preexisting bug from a candidate regression. A smaller reproducer can help diagnose the cause. Keep the original input, scale, and expected result as the acceptance check.

For a preexisting bug, prioritize an in-scope root-cause fix and measure it separately from the speed experiment. Verify the fix against the original workload before resuming the comparison. For a candidate regression, fix the candidate or drop it. If the fix exceeds the pass budget or requires a host boundary decision, record the blocker and continue with independent workloads.

## Confirm the result

Run the [full five-sample benchmark and correctness suite](../../areas/rbel/benchmark.rbel.md) on the best surviving candidate or candidate stack. Compare against the clean baseline. Refresh the baseline if machine load, build settings, or sample drift makes the original comparison unreliable. Check the affected entry points and native and Wasm behavior as described in the project intent.

Retain the change for review when the improvement repeats, correctness passes, and there is no repeatable regression greater than 10% on the other headline workloads or new miss of an already-met project target. Include the reader-only paste and bootstrap closure cases in the comparison. Document any smaller repeatable regressions. If the full validation cannot finish within the pass, leave the candidate labeled **unconfirmed**.

## Stop and report

Stop when the planned experiments and confirmation are complete, the overall cap is reached, or the remaining work requires a change to Bel semantics or the host boundary. If benchmark contention prevents a clean comparison, use the baseline budget to retry once or gather diagnostic evidence, then record the measurement blocker. Finish with the best confirmed result, any unconfirmed candidates, and the next experiment justified by the evidence.

Start each trial in the [experiment log](experiment-log.md) before editing and update it before switching candidates. Use the trial template and retain raw benchmark output where a later pass can access it. Save enough information to repeat the comparison in a later pass. An unattended pass delivers a reviewable change and evidence in the worktree.
