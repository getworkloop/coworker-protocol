# RBel performance experiment protocol

Use this protocol for an unattended pass on RBel programs, including [continuous Echo conversations](echo-performance.md#continuous-conversations). The [project intent](INTENT.md) sets the performance budgets. This protocol bounds the search and defines the evidence needed to keep a change.

## Parallel exploration and acceptance

Keep one [roadmap goal](roadmap.md) active. Use up to three independent experiments to attack its largest measured costs. Prefer changes with a plausible path to a tenfold improvement. For JSON decoding, estimate how much time each proposed change could remove from the complete schema-checked response as well as the smallest failing input.

The coordinator owns the reference machine, evidence, integration and
merges. Give each investigator a measured problem, the observable behavior
to preserve and a workload to check. Let investigators choose how to solve
it. Compare the cost of doing each operation faster with the opportunity
to avoid repeated work as inputs grow. Follow the
[performance area intent](../../../rbel/performance/INTENT.md).

Use the same evidence for each workload. Keep the real caller in the
comparison, test invalidation when earlier results can change and check an
independent program outside the discovery set. Record elapsed time, compute
used and human decisions alongside the result. A useful negative result
should help the next coworker rule out a specific approach.

For Echo, start with the [execution planner](echo-performance.md#choosing-the-next-optimization). Identify repeated work in a real turn and test whether a reusable rule can avoid it. Pursue VM tuning when a profile shows substantial work remains after planning, or when a missing runtime operation prevents a useful plan.

For [execution planner experiments](../../../../memos/rbel-profile-guided-execution.md#what-changes-for-performance-work),
check which strategy the caller actually used in a separate diagnostic run.
Time the same caller with diagnostics off and PGO held fixed. Report a
control win separately from any change in application latency.

Planner rules can follow the ordinary PR process. Request
[VM owner review](../../../../coworkers/rbel-bootstrap/README.md#who-reviews-changes)
for any accompanying changes to the evaluator, including guards and fallback.

### Schedule the machines

1. The coordinator pins one clean merged revision. Give each agent an isolated checkout and branch, a distinct hypothesis, a checked primary workload and a place for raw results. Record the owner, machine and scope in the [log](experiment-log.md) before editing. Agents return patches and evidence to the coordinator.
2. Use the two M2 Max Studios for independent trials. The third agent can use the local M4 Max when the coordinator releases it. Reserve that machine for final acceptance. Keep SSH aliases and checkout paths in local operator notes. If a machine is unavailable, queue its measurements and continue independent analysis.
3. Check the revision, pinned development environment, available tools and machine load before timing. Build both arms on the same host with identical flags. Allow one timing job per machine. Keep other builds, tests and profiling off that host while it measures. Never pool timings across machines or compare a Studio candidate with a laptop baseline.
4. For direct binary comparisons, use the same executable name under sibling directories of equal length. Calibrate A/A with verified copies at both locations. Swap locations for confirmation. If results depend on location, repeat at both original path lengths and report both comparisons. A [baseline copy](results/json-parallel/README.md#control-executable-location) reproduced a 15% arithmetic slowdown without a code change.

Before calibration and after timing, record the power source and active
energy mode on the machine running the benchmark. On macOS, use
`pmset -g batt` and `pmset -g`. Check Energy Mode in System Settings
if the output is unclear. A laptop on AC power can still use Low Power Mode.

If Low Power Mode is active, power settings change, or the machine
throttles, keep the samples for diagnosis only. Run both arms on a quiet
Studio for exploration while the laptop is unavailable. For acceptance,
recalibrate and repeat on the reference machine in its usual power mode.
If the result changes with run order, report each order separately and
repeat with balanced ordering before calling a regression.

### Decide what advances

- **Explore cheaply.** Use focused correctness checks and paired before-and-after probes. `no-pgo` builds are suitable for discovery. Aim for **10% or more on a representative workload**. A smaller result can advance if it enables a specific larger optimization. Record the missing capability and a test that demonstrates it. Drop losing trials promptly and retain their results.
- **Integrate selectively.** Keep each patch reversible. By default, batch compatible discoveries that address one bottleneck into a single reference verification. Measure the parts and the combined result against the same base. Remove redundant changes and isolate failures. Never add independent percentage gains together. Advance a standalone improvement when it has no compatible peer ready or needs separate attribution.
- **Accept on the reference machine.** Treat the exact proposed patch or batch as one candidate. Start fresh with the optimized build and the [trial procedure](#run-one-experiment) below. Exploration samples do not count toward acceptance. Require the predeclared noise-adjusted floor of at least 2%, four wins in five screening pairs and eight wins in ten fresh confirmation pairs. Keep all [correctness and regression gates](#confirm-the-result), including the full suite, native and Wasm behavior, and repository CI. Enabling work gets no exemption from merge criteria.
- **Overlap independent checks.** Start repository CI on a draft PR while the reference machine runs acceptance on that same commit. Use the [experiment runner](pipeline/README.md) for JSON decoding. Keep raw results and a report with the run. Attach the results to the review and record them in the log. A new commit needs verification of its own.
- **Refresh after merging.** [Rebuild and remeasure merged main](#refresh-merged-main) before selecting the next experiment. Rebase outstanding candidates and repeat comparisons against the refreshed baseline before accepting them. Reassign agents using the new profile. Count merges toward independent review, even when a PR contains several patches.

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

Follow the [RBel performance policy](../../../rbel/INTENT.protected.rbel.md#constraints). Start with small, reusable VM changes. Plain `.bel` implementation files are also in scope. Avoid `.rbel.md` changes where possible, and keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged. Use narrow workloads to test those changes. A shortcut for a specific Bel function or document operation requires a host boundary decision before prototyping.

1. Write down the hypothesis, the primary benchmark, the expected direction and size of the change, and the behavior the change could affect. Pin the comparison revision. Start each candidate from that revision or name the previously accepted candidate it builds on.
2. Make one reversible change. Build with the same optimized toolchain via `direnv exec .` and run the nearest correctness checks first. For warm evaluation, include the relevant language examples and check both results and errors. If a change reaches the time limit without passing those checks, save the evidence and move on.
3. Estimate paired noise with baseline-against-baseline measurements. Set the threshold before screening against the current baseline revision. Start at **2% median paired improvement**, and raise it when ordinary baseline variation would make that gain hard to distinguish. Use an absolute threshold only when an explicit workload budget makes that amount meaningful. Report both the paired percentage and the time saved so gains stay comparable as the baseline falls.
4. Screen with five serial baseline/candidate pairs on the same machine, with identical inputs and timing boundaries. Alternate order (AB, BA) and record every sample and within-pair change. Cold samples use fresh processes. Warm samples use prepared input and initialized evaluators. Run the existing benchmark if a focused invocation cannot sample the same workload. Require the predeclared gain, at least **four of five improving pairs**, passing correctness checks, and acceptable guardrails. For a close result, predeclare any additional cohort before running it. A profile improvement alone does not establish a performance win.
5. Record the outcome before switching candidates. Keep promising changes as separate local commits or saved patches in the worktree. Drop losing changes from the candidate stack and keep their measurements in the log.

## Profile a slow workflow and benchmark its components

Start with the real workload and keep its end-to-end benchmark. Measure I/O waits separately from evaluator work. For repeated calls, record the count, occurrence shapes, time per call and total contribution. Count dispatch transitions when the proposed change would remove interpreter work. Use non-overlapping intervals when adding nested costs within a profile. Keep the application spans, VM sampling estimates and compiler-stage timings as separate views because they can cover the same work. Record unexplained time, including work attributed only to an outer wrapper.

Use an uninstrumented baseline for end-to-end performance claims. Verify that a profile replay uses the original input and produces the original output. If the observer emits diagnostics, remove only its known records before comparing output. Report the observed timing interval and the observer's overhead separately. For sampled VM projections, retain event counts, sample rate and timer resolution. Keep the raw trace so attribution can be checked later.

Give each distinct, repeatable bottleneck a representative case in the [benchmark suite](../../../rbel/benchmark.rbel.md). Reuse an existing case when it exercises the same input size, bindings and execution path. Assign a bucket by the expected work inside the timer. Use `0-nano` for tiny fixed work, such as binding a prepared call or taking an immediate exit. Use `0-micro` for short traversals, arithmetic, formatting, and prepared graph lookups. Both currently require a median below 1 ms. The `1ms` bucket covers larger warm operations such as checked submissions and authorized resource reads. Keep the intended bucket when an operation misses its target. The buffers are reporting tolerances.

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

Confirm a promising result with ten fresh alternating pairs, the same predeclared gain threshold, and at least eight improving pairs. Rerun the relevant correctness checks. These screening and confirmation thresholds are practical heuristics. Use a design appropriate to the decision when the workload or stakes require it. For the best surviving candidate or batch, reuse that revision’s fresh test and native builds. Run all correctness tests once and take five samples of every [performance workload](../../../rbel/benchmark.rbel.md). Report correctness duration separately. A slowdown above 10% in that duration still blocks acceptance pending investigation. Use the standalone five-run command to investigate timing noise. Compare against the clean baseline. Refresh the baseline if machine load, build settings, or sample drift makes the original comparison unreliable. Check the affected entry points and native and Wasm behavior as described in the project intent.

When one timed invocation per process is noisy, group fresh alternating process pairs and use the median paired change within each group. Keep the original benchmark, expectation, warmup, and timed call in every process. Set the group size, calibrate noise with identically grouped A/A samples, and declare the group threshold and required wins before running the candidate. Record earlier cohorts when reporting the grouped result.

Retain the change for review when the primary improvement repeats and the [material regression policy](#material-regression-policy) passes. Include the reader-only paste and bootstrap closure cases in the comparison. If full validation cannot finish within the pass, label the candidate **unconfirmed**.

## Material regression policy

**Keep the 10% trigger for investigation.** For each slowdown above 10%, repeat the affected document in ten fresh alternating pairs with matched executable paths. Check every case in that document, including newly flagged siblings. Keep all original readings. Investigate cases without a standalone document, such as terminal replay and correctness duration, using the original workload.

| Finding | Decision |
| --- | --- |
| Wrong result, failed correctness or parity check, failed required CI, or a newly missed target | Block regardless of timing. A buffer does not preserve a met target. |
| Repeatable slowdown **greater than 10%** and **at least 500 ns per operation** | Block. Both thresholds must hold on the paired repeat. |
| Smaller change with demonstrated material harm to a real workload | Block regardless of the microbenchmark thresholds. |
| Smaller change with no demonstrated material harm | Record the delta and evidence, then proceed if all other checks pass. |

For each pair, compute `100 × (candidate − baseline) / baseline` and `candidate − baseline` per operation. Take the median of each series on the same pairs, using the predeclared grouping if applicable. Use unrounded values. In the runner these are `-gain_pct` and `-saving_seconds`, with 500 ns equal to 0.0000005 s. Exactly 10% does not cross the relative threshold. Exactly 500 ns meets the absolute threshold. This rule leaves primary win counts and noise floors unchanged.

**Check the caller.** Identify the affected public operation and cite its measured result. For a frequently repeated primitive, use a representative caller with realistic call counts. For example, a 125 ns loss across 8,000 lookups could cost 1 ms. Use that estimate to select a replay, then measure the caller directly. A repeatable caller regression meeting both thresholds, a lost target or a breached application budget blocks the change. A faster JSON decode cannot offset a regression in another workload. Record any gap in coverage and resolve credible impact concerns before acceptance.

**Catch failures early.** On a revision that follows a failed run, check the previously flagged cases first, as soon as matching optimized binaries are available. Keep these samples separate from confirmation. If two consecutive revisions fail for a material regression, isolate or remove the responsible optimization and remeasure the remaining batch before attempting another full run. A passing precheck still requires full validation.

**Track cumulative cost.** Keep the clean merged baseline at policy adoption (`31fdaf4`, #213) fixed alongside the usual moving main comparison. For new workloads, freeze their first verified baseline. Compare each candidate against both, and repeat suspected cumulative regressions using comparable builds on the same reference host. Apply the same decision table to the cumulative result. Log the revision, workload, relative and absolute deltas, caller evidence and disposition. If inputs or the toolchain change, document the break and establish a comparable reference before attributing drift.

**Preserve prior decisions.** Record the policy used for each run. Keep earlier reports intact. When an older runner reports a percentage-only blocker, retain the failure and evaluate the exact revision under the updated policy with validated evidence. Never edit a failed report into a pass or bypass certification.

## Merge confirmed progress

Merge each self-contained improvement or coherent batch as soon as its exact revision passes the acceptance checks. Do not wait for the entire roadmap goal to finish.

After every five merges, ask an independent subagent, using the model and reasoning effort best suited to the review, to assess the evidence and suggest new directions.

## Refresh merged main

1. Fetch and fast-forward clean main. Record its commit and root Git tree. Compare the tree with the exact candidate that passed the full correctness pass, five-sample benchmarks, focused checks and repository CI. A squash merge can change the commit ID while preserving the tree.
2. **Identical trees.** Reuse that candidate's verified full-suite report. Record the source commit and report digest. Rebuild the optimized executable from clean main and take five fresh checked samples of the affected workloads. For JSON decoding include the micro document, notification, full response with and without schema, scaling and string controls. Keep results keyed by document and ID.
3. **Different trees or missing evidence.** Run correctness once and all five benchmark samples on clean main as well as the focused refresh. If evidence is corrupt or measurements drift, investigate and establish a fresh full baseline before relying on it. Never count interrupted samples.
4. Keep the complete pre-merge checks for every optimization and the final clean run of the entire roadmap. The shortcut only removes the duplicate post-merge suite.

## Stop and report

For a bounded pass, stop when the planned experiments and confirmation are complete or the overall cap is reached. For ongoing work, use the active roadmap goal and continue until it is met or a substantive blocker arises. Hand off the last complete measurement and the next unanswered question between passes. Stop and raise a decision when the remaining work requires a change to Bel semantics or the host boundary. If benchmark contention prevents a clean comparison, use the baseline budget to retry once or gather diagnostic evidence, then record the measurement blocker. Finish with the best confirmed result, any unconfirmed candidates, and the next experiment justified by the evidence.

Start each trial in the [experiment log](experiment-log.md) before editing and update it before switching candidates. Use the trial template and retain raw benchmark output where a later pass can access it. Save enough information to repeat the comparison in a later pass. An unattended pass delivers a reviewable change and evidence in the worktree.
