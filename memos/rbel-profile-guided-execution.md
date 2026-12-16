# Profile-guided execution in RBel

December 15, 2026

Keep LLVM profile-guided optimization (PGO) enabled for native releases.
Give the RBel execution planner a separate decision to make at runtime.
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
the median per-call time across seven batches of five executions. Native
RBel still runs the original program. The experiment shows why to choose
a strategy at runtime. Native performance remains an open question.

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

## First native experiment

Start with repeated membership checks during pack composition or CWR
runtime assembly. Observe unchanged programs to find out how often a
list is searched, how far each search goes and how often the list changes.
Pick a case where repeated scans account for measurable time. Limit the
first index to one computation so later calls cannot see stale results.

Keep the LLVM training inputs fixed. Build the same revision twice and
run each binary with the planner off and adaptive. Use observation mode
separately to explain decisions and measure its overhead.

| Native build | Planner off | Planner adaptive |
| --- | --- | --- |
| Without LLVM PGO | Baseline | Planner alone |
| With LLVM PGO | Current default | Combined |

The release question is whether the combined configuration improves on
the current default. Compare across each row to see how LLVM PGO changes
the planner's contribution. Check results and effects against ordinary
evaluation. Report end-to-end latency, planning and index costs, memory,
fallbacks and regressions on short searches. Keep [Echo](../projects/rbel-performance/echo-performance.md)
out of training as an independent workload.

Use cases where the planner chose poorly to decide what to measure next.
AI coworkers can test new strategies and improve the training examples
while the [execution planner](../areas/rbel/performance/projects/execution-planner/INTENT.md)
chooses among the strategies available in the running interpreter.
