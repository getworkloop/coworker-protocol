# Profile-guided execution in RBel

December 15, 2026

Use **combined** by default for the native launcher. It enables LLVM
profile-guided optimization (PGO) and the first native planner decision.
LLVM can make each pass through a list cheaper. RBel can decide when to
stop walking that list and build an index. Measure the combination on an
unchanged application before training the planner itself.

## Why the decision belongs in the running program

Consider eight membership checks against 1,024 distinct keys. Looking up
the first eight keys takes 36 row visits in total. Looking up the last
eight takes 8,164. Building an index reads 1,024 rows in either case.
The program and input sizes are identical. Where the matches occur
changes which strategy wins.

| Eight lookups | Always scan | Always index | Adaptive |
| --- | ---: | ---: | ---: |
| First eight keys | 9 µs | 104 µs | 10 µs |
| Last eight keys | 544 µs | 103 µs | 170 µs |

These are local [Python prototype](../areas/rbel/performance/projects/execution-planner/physical.py)
measurements at `ddf670d3`, including index construction. Each figure is
the median per-call time across seven batches of five executions. The native
launcher now supports a narrower membership optimization. The [native comparison](#what-the-first-run-tells-us) measures that rule separately.

The adaptive plan kept scanning in the first case. In the second, it
paid for one long scan and built the index on the next lookup. That first
observation can mislead it. When one late match preceded seven early ones,
the adaptive plan took 170 µs and scanning took 74 µs.

## What each profile can teach us

**LLVM already learns how to run the interpreter.** The [native build](../coworkers/rbel-bootstrap/build.sh)
instruments the Rust interpreter, runs [training programs](../coworkers/rbel-bootstrap/pgo/train.sh),
merges the profiles and recompiles with LLVM's feedback. Once both
strategies exist in Rust, LLVM can optimize the code that implements them.

**RBel could learn starting costs during training.** The prototype assumes
that indexing a row costs 1.5 times as much as visiting one during a scan.
Measure both strategies on the same inputs in the finished native binary.
Include build time for the index, lookup time and retained memory. Start
with the existing training programs where they exercise both strategies.
Keep the resulting cost estimates separate from LLVM's profile. Ship
them as defaults only if they improve decisions on independent programs.

**The running program supplies current evidence.** Use observed scan depth
and the number of lookups left to estimate the cost of finishing the
computation each way. The planner should follow the computation across
function boundaries. Two helpers that express the same search can use
the same strategy.

A profile can predict cost. Correctness depends on the live program.
For example, taking the first result of a filter may still require
running a later predicate that raises an error. Preserve order, identity,
errors and effects. Check the relevant definitions and mutable inputs
before relying on them. Use ordinary evaluation whenever those checks
cannot establish that a plan is safe.

## What changes for performance work

In the [shared-pair experiment](../projects/rbel-performance/experiment-log.md#scoped-marks-on-shared-compact-scan-nodes-after-28c03da6),
coworkers traced a slow Echo inbox check to repeated hashing. They tried
temporary marks, checked that mutation still worked and timed the same
conversation. A 512-row lookup slowed by 32% in one trial. That finding
held up the patch even though turn 20 got faster on both machines.

Keep that discipline. The planner adds a decision inside each run.
Coworkers design and test an alternative. RBel decides whether this
particular search has done enough work to justify switching. For a short
search, continuing to scan can be the right outcome. For a long one,
a faster index only helps if RBel recognizes the search in time to use it.

## How to compare native builds

Start with repeated membership checks during pack composition or CWR
runtime assembly. Observe unchanged programs to find out how often a
list is searched, how far each search goes and how often the list changes.
Pick a case where repeated scans account for measurable time. Limit the
first index to one computation so later calls cannot see stale results.

Keep the LLVM training inputs fixed. Set [`RBEL_BUILD_MODE`](../coworkers/rbel-bootstrap/README.md#profile-guided-builds)
on the same native launcher command for each comparison. The launcher
shares each compiled binary across the two planner settings.

| Native build | Planner off | Planner adaptive |
| --- | --- | --- |
| Without LLVM PGO | `baseline` | `planner` |
| With LLVM PGO | `pgo` | `combined` (default) |

The release question is whether `combined` improves on `pgo`. Compare
across each row to see how LLVM PGO changes the planner's contribution. Check results and effects against ordinary
evaluation. Report end-to-end latency, planning and index costs, memory,
fallbacks and regressions on short searches. Keep [Echo](../projects/rbel-performance/echo-performance.md)
out of training as an independent workload.

Use cases where the planner chose poorly to decide what to measure next.
AI coworkers can test new strategies and improve the training examples
while the [execution planner](../areas/rbel/performance/projects/execution-planner/INTENT.md)
chooses among the strategies available in the running interpreter.

## What the first run tells us

The [four-round experiment and reproduction command](../areas/rbel/performance/projects/execution-planner/FOUR-WAY.md)
answer three different questions.

1. **Can the rule help?** On a deliberately long search, the planner
   built 101 indexes in 101 diagnostic traversals. With diagnostics off,
   median time fell from 38.02 to 31.58 µs per call with PGO enabled.
2. **Did applications use it?** Pack assembly had 12 eligible traversals
   and the Echo conjunction fixture had 42. All 54 ended before an index
   was built. The other fixtures produced no candidates. The counters
   miss searches outside this one interpreter path.
3. **Did users benefit?** We have no evidence of an application gain from
   indexing. Assembly times overlapped, and timing a local Echo fixture
   leaves [durable conversation latency](../projects/rbel-performance/echo-performance.md#continuous-conversations)
   unmeasured. Use the [experiment protocol](../projects/rbel-performance/experiment-protocol.md)
   for acceptance. These four rounds are exploratory.

## Where to pick up

Start with pack assembly and graph record lookup. Count scans **before**
the interpreter checks whether the planner recognizes them. Group visits
by call site and collection, recording scan depth, repeat visits and
whether the collection changed between searches. Rank sites by total
cells revisited and sample CPU time to check that the leader matters.

If one stable collection accounts for substantial repeated work, replay
that search with early hits, late hits, misses and an intervening edit.
Check the answer against ordinary evaluation, then measure the unchanged
caller with diagnostics off. If most visits touch new or changing data,
follow the next measured cost. Lowering the threshold cannot help a
search the planner never sees.

Leave the next coworker the caller and revision, the strategy RBel chose
and why, the paired timings and regressions, and the observation that
would change your recommendation. Link raw samples in the
[experiment log](../projects/rbel-performance/experiment-log.md).
