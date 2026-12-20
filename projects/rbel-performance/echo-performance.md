# RBel performance plan for Echo

How much faster can an unchanged Echo conversation run after improvements to RBel?
Start with the execution planner. Profile a complete turn as history grows,
then use the 256-record search and packing probes to isolate costs.
Keep CWR's history algorithm fixed.

## Choosing the next optimization

[PR #380](https://github.com/getworkloop/coworker-protocol/pull/380)
let the planner recognize pair construction through a helper in a recursive
map. In the [measurement build](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-performance/experiment-log.md#echo-results-for-pr-380),
median turn 60 fell from 757 to 326 ms. That still exceeds the 35 ms goal.

1. Profile late turns again on current main. A three-second sample starting
   at turn 49 on the measurement build found `compact_scan` at the top of
   the stack most often. Count calls and pairs visited by caller. Check
   whether successive calls revisit unchanged values.
2. If work repeats, test a [planner rule](../../areas/rbel/performance/projects/execution-planner/INTENT.md)
   that can skip it safely. Verify the rule runs in Echo, declines when
   assumptions fail and preserves behavior after mutation or redefinition.
   Compare `pgo` with `combined` for the whole planner. To isolate one rule,
   keep planning enabled and toggle only that rule. Time with diagnostics off.
3. Consider VM work if a useful plan needs a missing operation or if
   unavoidable work still dominates the profile. Measure the effect on
   complete replies and check recovery after restart.

## Continuous conversations

Sustain **35 ms or less per turn through turn 1,000** in unchanged Echo.
Keep CWR and the training corpus fixed. Give coworkers the observed scaling
problem and let them discover reusable RBel improvements. Preserve order,
identity, mutation, errors, redefinition, permissions and recovery.

1. Verify the project host actually used the standard
   [PGO training](../../coworkers/rbel-bootstrap/pgo/train.sh) and record
   its revision, toolchain, profile digest and build mode. Qualify the
   launcher separately against no PGO. For evaluator trials use standard
   PGO on both sides. Keep Echo out of training.
2. Start a fresh disposable SQLite log and one initialized project process
   per session. Submit `(ask 'echo "hello")` sequentially. Time each write
   through receipt of the complete `"HELLO"` reply. Separate build, startup
   and restart costs. Reopen the log and check all messages in order.
3. Record every latency. Report turns 1, 10, 20, 100 and 1,000, total
   time, worst turn, memory growth and the first missed target. Across
   five fresh sessions take the median at **each** turn. Every median
   must meet the target. Keep partial runs with the last completed turn
   and cause. Shorter or synthetic runs can guide trials but cannot
   establish the 1,000-turn result.
4. Use separate diagnostic runs to count rows visited and repeated work
   on empty inbox checks. Measure writes and memory too. Test pending
   requests that complete, multiple eligible requests and changes in
   access. Verify a second program benefits from the general strategy.

For each change declare the primary measurement before screening. Use the
[shared acceptance procedure](experiment-protocol.md#run-one-experiment)
for incremental wins. Report the full conversation goal separately.
The component probes below help locate the next cost.

## Baseline

The [history benchmarks](benchmarks/history/README.md) separate the
empty poll after a reply, its session reads and the underlying record
searches. Use the Dungeon Crawler checkpoint reads as a second workload.

See the [five-sample results](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-performance/results/echo-f61c2c61.md) and
[checked workloads](benchmarks/echo-probe/README.md). The two full
256-row searches now run in the 1 ms bucket. Run the remaining controls
directly to investigate a change.

## Starting measurements

One optimized sample on `f61c2c61` reproduced the slow search without a
graph, session or database. These numbers guide the first experiment.
Collect fresh five-sample medians and ranges before comparing changes.

| Workload | Discovery ms/op | Proposed finish line |
| --- | ---: | --- |
| `echo-find-last-256` | 299.728 | <1 ms |
| `echo-find-missing-256` | 296.067 | <1 ms |
| `echo-find-last-32` | 1.632 | Scaling check |
| `echo-find-first-256` | 1.238 | Fixed cost check |
| `echo-rev-256` | 0.026 | Preserve performance |
| `echo-pack-ref` | 0.919 | Stay under 1 ms and reduce full record cost |

The separate development profile measured 288 ms for the first durable
turn and 674 ms for turn 20. Packing took 219 ms on turn one and pending
work took 292 ms on turn 20 in instrumented runs. Those runs used a
different checkout and build. Reproduce them on a pinned app revision
before attributing any savings to RBel.

## 1. Find the cost of a full scan

**First hypothesis.** The work per comparison grows with the integer in
the key. The [current fixture](benchmarks/echo-probe/echo-setup.rbel.md)
changes both row count and key magnitude. If that explains most of the
slowdown, holding keys constant should cut the 256-row miss time by at
least half. Test this before changing the evaluator.

1. Measure first, last and absent keys at 8, 16, 32, 64, 128, 256 and
   512 rows. Prepare inputs outside the timer. Check the returned row
   against an independently selected list cell and check misses against
   nil. Include duplicate keys to verify first-match behavior.
2. Repeat misses with a fixed small integer in every row and a fixed
   absent key. At a fixed length, vary integer size alone. Compare with
   symbol keys, an always-false predicate, and captured versus global keys.
   Time equality separately on prepared key pairs. Keep row shape stable.
3. Plot or tabulate elapsed time, time per visited row and doubling ratios.
   For the last two doublings, aim for at most 2.5× per doubling on
   full scans. Treat that proposed bound as a diagnostic until noise is
   measured. Investigate any depth failure separately.
4. Profile the smallest size where the curves diverge and the original
   256-row search. If fixed keys remove the growth, inspect numeric
   representation and equality. If even a trivial predicate scales poorly,
   inspect traversal, closure calls, allocation and evaluator fallback.
   Measure the share of total search time before choosing a change.

Keep the original search as the primary benchmark. Keep the last and
missing searches in the [1 ms suite](../../areas/rbel/benchmark.rbel.md). Keep the size sweep available for diagnosis.

## 2. Reduce the cost of packing a turn

Use [one reference](benchmarks/echo-probe/benchmark-echo-pack.rbel.md) as a
control. Capture the three actual records written on turns 1 and 20 from
a fixed Echo session. Check tagged output and the decoded values, including
symbols, strings, characters, integers and nested lists. Time packing alone
on prepared records. Report total time across the three writes and cost per
value as the message list grows.

Compare type checks, integer conversion, recursive mapping and list
construction on the same inputs. Pursue the largest measured cost. Aim
for at least 10% less total packing time on turn 1 and check turn 20 for
regressions. Measure JSON and SQLite separately to explain the durable result.

## 3. Verify the effect on conversations

The Echo app and profiler were absent from main at `f61c2c61`. Pin the
same runnable app, host configuration and fixtures for both evaluator
builds. Use the rbel-log project's PROFILE.md, profile_echo.py and
history_probe.py when available together. Record their revision or content
hashes. Keep application results unconfirmed until this comparison runs.

- Run five fresh projects per build and mode. Compare uninstrumented
  memory and durable turns 1, 10 and 20. Use instrumented runs for
  attribution. Check replies, checkpoints and receipts.
- Repeat the memory probe after 19, 99, 199 and 499 synthetic exchanges.
  Report these separately from continuous sessions. Verify the
  [5,500-cell reversal](benchmarks/echo-probe/benchmark-echo-depth.rbel.md)
  and the complete 499-history request independently.
- Report milliseconds saved per turn and remaining growth. If search
  becomes linear but pending work still scales quadratically, measure the
  repeated work and investigate how RBel could avoid it with CWR unchanged. Claim an Echo speedup only
  where paired whole-turn measurements support it.

## Running and accepting experiments

From the repository root, run one checked sample of each starting workload.

```sh
probes=projects/rbel-performance/benchmarks/echo-probe
direnv exec . ./coworkers/bin/rbel --benchmark "$probes/benchmark-echo-search.rbel.md"
direnv exec . ./coworkers/bin/rbel --benchmark "$probes/benchmark-echo-pack.rbel.md"
```

Follow the [shared criteria](roadmap.md#shared-experiment-and-merge-criteria)
and [experiment protocol](experiment-protocol.md). Use the document runner
for focused Echo measurements. The automated comparison pipeline currently
targets JSON decoding.

- Pin a clean baseline with identical probes on both builds. Save raw
  samples, build settings, reference machine and revisions. Record the
  hypothesis, primary ID, predicted gain and behavior at risk in the
  project workspace’s experiment log before each reversible change.
- Prefer reusable evaluator improvements. Preserve published definitions,
  dynamic rebinding, errors and evaluation order. Stop for a decision on
  semantics or host boundaries before adding special handling.
- Seek 10% gains in exploration. Measure baseline against itself, then
  predeclare a median paired gain above noise and at least 2%. Alternate
  optimized builds on one quiet machine. Require that gain and 4 wins in
  5 pairs, then repeat with 8 wins in 10 fresh pairs.
- Run focused correctness checks, the complete correctness suite, five
  samples per suite workload, affected native and Wasm paths and repository
  CI. Apply the [regression policy](experiment-protocol.md#material-regression-policy)
  against current main and the frozen reference. Record rejected trials too.
- Remeasure merged main. Publish before and after medians, ranges, ratios,
  scaling and failures for each milestone. Separate confirmed evaluator
  gains from measured application gains and identify the next largest cost.
