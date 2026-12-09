# RBel performance experiment protocol

Use this protocol for an unattended pass on RBel startup, warm evaluation, or checked REPL submissions. The [project intent](INTENT.md) sets the performance budgets. This protocol bounds the search and defines the evidence needed to keep a change.

## Dungeon performance acceptance

The Dungeon performance objective is a median below 20 ms for each provider-free move. Measure from real PTY submission through the next prompt. Prime once, then record five warm samples with the original submitted source and rendered output identical to the clean reference. Use `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 20ms` for the repository suite. A prebuilt native binary is suitable for move-only comparisons when both revisions use the same launcher and input. Record the executable, commit, and timing boundaries. The 5 ms reporting buffer does not satisfy the Dungeon objective.

An unattended pass uses the time limit set for that pass, if any. End individual trials when the evidence supports a decision. After verified milestones merge, measure the actual combined runtime on a clean `main` and use that profile to rerank the bottlenecks. Independently measured gains can overlap. [Latest merged measurements and profiles](experiment-log.md#merged-dungeon-milestone-and-remaining-vm-costs)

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
3. Estimate paired noise with baseline-against-baseline measurements. Set the threshold before screening against the current baseline revision. Start at **2% median paired improvement**, and raise it when ordinary baseline variation would make that gain hard to distinguish. Use an absolute threshold only when an explicit workload budget makes that amount meaningful. Report both the paired percentage and the time saved so gains stay comparable as the baseline falls.
4. Screen with five serial baseline/candidate pairs on the same machine, with identical inputs and timing boundaries. Alternate order (AB, BA) and record every sample and within-pair change. Cold samples use fresh processes. Warm samples use prepared input and initialized evaluators. Run the existing benchmark if a focused invocation cannot sample the same workload. Require the predeclared gain, at least **four of five improving pairs**, passing correctness checks, and acceptable guardrails. For a close result, predeclare any additional cohort before running it. A profile improvement alone does not establish a performance win.
5. Record the outcome before switching candidates. Keep promising changes as separate local commits or saved patches in the worktree. Drop losing changes from the candidate stack and keep their measurements in the log.

## Profile a slow workflow and benchmark its components

Start with the real workload and keep its end-to-end benchmark. Measure I/O waits separately from evaluator work. For repeated calls, record the count, occurrence shapes, time per call and total contribution. Count dispatch transitions when the proposed change would remove interpreter work. Use non-overlapping intervals when adding nested costs within a profile. Keep the application spans, VM sampling estimates and compiler-stage timings as separate views because they can cover the same work. Record unexplained time, including work attributed only to an outer wrapper.

Use an uninstrumented baseline for end-to-end performance claims. Verify that a profile replay uses the original input and produces the original output. If the observer emits diagnostics, remove only its known records before comparing output. Report the observed timing interval and the observer's overhead separately. For sampled VM projections, retain event counts, sample rate and timer resolution. Keep the raw trace so attribution can be checked later.

Give each distinct, repeatable bottleneck a representative case in the [benchmark suite](../../areas/rbel/benchmark.rbel.md). Reuse an existing case when it exercises the same input size, bindings and execution path. Assign a bucket by the expected work inside the timer. Use `0-nano` for tiny fixed work, such as binding a prepared call or taking an immediate exit. Use `0-micro` for short traversals, arithmetic, formatting, and prepared graph lookups. Both currently require a median below 1 ms. The `1ms` bucket covers larger warm operations such as checked submissions and authorized resource reads. Keep the intended bucket when an operation misses its target. The buffers are reporting tolerances.

Work first on the components that account for the most total time. For example, if ten distinct small operations each take 10 ms, track all ten against the 1 ms target. When several share a VM cost, try one general change and measure each affected case. Optimize the caller itself when the profile attributes substantial time to its own work, such as redundant calls. After each confirmed change, rerun the original workload and rank the remaining costs again.

### Trace a slow or blocked REPL operation

Use runtime tracing to find where an operation spends time before changing the caller. In an initialized REPL, start a trace with a new file path. [RBel runtime tracer](https://github.com/getworkloop/coworker-protocol/blob/2813e133c1659019a2067129e3bb74e333eefe83/areas/rbel/stdlib.rbel.md#live-runtime-trace)

```lisp
(std/trace/start "/tmp/rbel-request.tsv")
```

Follow the file from another terminal, then run the slow operation unchanged in the REPL. Stop tracing with `(std/trace/stop)` after it returns.

```sh
tail -f /tmp/rbel-request.tsv
```

- While the REPL is blocked, a `begin` row without its matching `end` shows a pending span. Follow the parent IDs to place it in the request. An open `io/wait-readable` under `subprocess/read-line` means RBel is waiting for pipe readability. Use the child's own diagnostics to investigate what it is doing during that wait.
- Use monotonic timestamps and completed durations to account for the request. Separate the pipe poll from the rest of the line read, JSON conversion, and writes. Subtract nested intervals only once. Record the remaining time as unattributed until a narrower trace or benchmark identifies it.
- Keep the raw TSV with the workload, revision, inputs, outcome, and tracing state in the experiment notes. The file is self-contained and can be copied or renamed. Span IDs are local to one file. The tracer omits argument and reply contents by default and emits a `truncated` row after 1,024 spans. An unfinished span in a capture from an exited process is incomplete evidence.
- Use tracing for diagnosis and turn it off for baseline and candidate timings. Check the same result with tracing on and off and measure the observer's overhead separately. This tracer covers evaluation entry points and selected host operations. Use a narrower profile for individual Bel calls inside an entry.

In the first Codex app-server capture, the pipe wait accounted for 298 of 302 ms during initialization and 1,831 of 1,847 ms during thread start. The thread-start trace also showed 9.38 ms between decoding a notification and issuing the next read. To measure that RBel-side path separately, replay 0, 1, and 10 prequeued JSONL notifications before the same checked reply. Exclude pipe setup and writes from the timer. Use the 1 ms bucket for 0 and 1 notifications and the 10 ms bucket for the burst. Report the marginal cost per notification alongside the case medians. [Adapter example](https://github.com/getworkloop/coworker-protocol/pull/140) · [Tracer implementation](https://github.com/getworkloop/coworker-protocol/pull/141)

## Capture newly discovered slow cases

When profiling reveals a repeatable slow case that the existing suite misses, add a representative benchmark through its normal entry point. Use the public entry point for public behavior and the prepared bootstrap closure entry point for private VM call setup. Give the case a stable ID, fixed input and expected result. Prepare arguments, captures and input data outside the timed interval when measuring call overhead. Keep dynamic `lock` and `err` in the timed call when they are part of the observed path. For a compiler-admission case, verify the expected route and use a fresh template for each cold sample with a matching warm-reuse control. Run the same inputs on the baseline and candidate and record the reproducer and timings.

Add a focused regression test when the discovery exposes an untested behavior, crash, or wrong result. Assert the observable behavior at the input size that triggered the issue. Keep elapsed-time comparisons in the benchmark suite so correctness tests remain reliable across machines.

## Handle correctness failures

If a valid workload crashes, overflows the stack, or gives a wrong result, record the exact input and failure. Check the pinned baseline to tell a preexisting bug from a candidate regression. A smaller reproducer can help diagnose the cause. Keep the original input, scale, and expected result as the acceptance check.

For a preexisting bug, prioritize an in-scope root-cause fix and measure it separately from the speed experiment. Verify the fix against the original workload before resuming the comparison. For a candidate regression, fix the candidate or drop it. If the fix exceeds the pass budget or requires a host boundary decision, record the blocker and continue with independent workloads.

## Confirm the result

Confirm a promising result with ten fresh alternating pairs, the same predeclared gain threshold, and at least eight improving pairs. Rerun the relevant correctness checks. These screening and confirmation thresholds are practical heuristics. Use a design appropriate to the decision when the workload or stakes require it. Run the [full five-sample benchmark and correctness suite](../../areas/rbel/benchmark.rbel.md) on the best surviving candidate or candidate stack. Compare against the clean baseline. Refresh the baseline if machine load, build settings, or sample drift makes the original comparison unreliable. Check the affected entry points and native and Wasm behavior as described in the project intent.

When one timed invocation per process is noisy, group fresh alternating process pairs and use the median paired change within each group. Keep the original benchmark, expectation, warmup, and timed call in every process. Set the group size, calibrate noise with identically grouped A/A samples, and declare the group threshold and required wins before running the candidate. Record earlier cohorts when reporting the grouped result.

Retain the change for review when the improvement repeats, correctness passes, and there is no repeatable regression greater than 10% on the other headline workloads or new miss of an already-met project target. Include the reader-only paste and bootstrap closure cases in the comparison. Document any smaller repeatable regressions. If the full validation cannot finish within the pass, leave the candidate labeled **unconfirmed**.

## Merge confirmed progress

Use the Astra check-in after every five experiments as the default point to review the confirmed changes for merge. Merge sooner when a self-contained change clears the trial threshold, passes correctness and regression checks, and gives the next experiments a useful baseline. When several small changes address the same workload, batch them and consider merging once the registered benchmark shows about **5% median paired improvement** for the combined stack against the current main build. Keep the **2% or measured noise floor** for individual trials.

Verify the combined stack on the registered workload and applicable guardrails before merging. After the merge, pin the exact commit on main, rebuild it, and use its measured result as the baseline for the next experiment.

## Stop and report

Stop when the planned experiments and confirmation are complete, the overall cap is reached, or the remaining work requires a change to Bel semantics or the host boundary. If benchmark contention prevents a clean comparison, use the baseline budget to retry once or gather diagnostic evidence, then record the measurement blocker. Finish with the best confirmed result, any unconfirmed candidates, and the next experiment justified by the evidence.

Start each trial in the [experiment log](experiment-log.md) before editing and update it before switching candidates. Use the trial template and retain raw benchmark output where a later pass can access it. Save enough information to repeat the comparison in a later pass. An unattended pass delivers a reviewable change and evidence in the worktree.
