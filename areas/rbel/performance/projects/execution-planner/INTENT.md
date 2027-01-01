# Execution planner

Part of [RBel performance](../../INTENT.md).

## Purpose

Let programmers divide their work into functions that make the program
easy to understand.

## Desired outcome

RBel should plan the computation across those boundaries.
Extracting a helper or writing a new abstraction should leave the same
efficient ways to run the program available.

## Context

See [Profile-guided execution in RBel](../../../../../memos/rbel-profile-guided-execution.md)
for how to measure the native planner alongside LLVM PGO.

## Constraints

Preserve the [behavior programs can rely on](../../../INTENT.protected.rbel.md#values)
when skipping or reordering work. Check [when a plan is valid](#when-a-plan-is-valid)
before applying it.

Planner and VM changes follow the [ordinary PR process](../../../../../coworkers/rbel-bootstrap/README.md#who-reviews-changes).

### Graph workloads

For graph workloads, start with the [CWR data planner](../../../../cwr/memos/graph-query-architecture.md#data-planning-and-execution-planning).
It can remove work using facts about graph relationships, reader access
and checkpoints. Then profile the remaining RBel program. A reusable
execution rule must justify its behavior from language semantics alone.
For example, CWR decides which task changes invalidate a reader's count.
RBel can fuse a filter and a count wherever evaluation order, effects
and errors are preserved.

## Values

When two plans preserve the same guarantees, favor the one that lets the
programmer keep clear abstractions and costs less over the full workload.

## Risk Tolerance

Try speculative plans on fixed inputs. Decline the plan when a callback,
mutation or redefinition could invalidate it before an effect.

## Escalation Conditions

Follow the [performance intent](../../INTENT.md#escalation-conditions) for
decisions about changing a guarantee. Planner choices remain local.

## Measures

### Moving planning decisions into RBel

The goal is to add useful optimizations by changing RBel alone. RBel
chooses a strategy. Rust supplies reusable operations, checks that the
plan is still valid and falls back to ordinary evaluation when needed.

For every phase, check [observable behavior](#when-a-plan-is-valid)
against ordinary evaluation. Confirm that the rule runs, then time the
unchanged application with diagnostics off and the same compiler profile.
Count planning time in the result. Look for a gain that exceeds run-to-run
variation across repeated comparisons. Include a case where the rule
should decline and check what that decision costs.

#### 1. Discover what RBel needs

Start here. In the [four-way benchmark](FOUR-WAY.md), only the synthetic
control built an index. Count repeated scans in Echo record searches and
Text Adventuring assembly, including searches the current rule never sees.
Rank them by cells visited and check which inputs stay stable.

Prototype a promising rule in Rust. If it speeds up the application,
move the decision into RBel and measure again. Repeat until the native
operations are useful beyond the first rule.

**Exit when** an RBel rule retains a measurable application gain over
planning disabled, and a second, distinct opportunity can be expressed
using the same native operations. Compare the Rust and RBel versions
on the same inputs to show the cost of moving the decision.

#### 2. Write new rules in RBel first

Implement the next rule directly in RBel. Extend Rust only when a
missing operation prevents the planner from using a useful strategy.

**Exit when** a new rule improves an unchanged application with no Rust
changes. Disable just that rule and verify that the gain disappears.

#### 3. Let the planner optimize itself

Profile the RBel planner as an ordinary program. Start it with planning
disabled, then use an existing rule to reduce work in the planner itself.

**Exit when** the planner starts from ordinary evaluation, finishes
without recursively invoking itself indefinitely, and makes the same
decisions on the same inputs. Show lower planning time and a net
application gain compared with running the same planner unoptimized,
including startup.

### Native comparison

Run the [four-way benchmark](FOUR-WAY.md) to check activation and cost on unchanged programs.

The [native launcher](../../../../../coworkers/rbel-bootstrap/README.md#profile-guided-builds)
selects `combined` by default. Compare it with `pgo` to isolate the planner
in a profile-guided binary, or compare `planner` with `baseline` without
LLVM PGO. The native rule handles one captured symbol list per guarded
conjunction. Since the traversal stops at the first successful row, the
number of remaining probes is unknown. The initial heuristic waits until
scans have visited twice the 64-cell limit before building an index.
The RBel examples below cover a wider range of computations.

### Counting matching rows

[Count open requests](conditional-count.rbel.md) compares two loops over the
same rows. The first can keep the count in a machine integer until it returns.
The second tests the current count on every row, so the rule must decline.
Run both with planning enabled and disabled to check the difference.

### First experiment

Find the first ten distinct email addresses of active employees who were
invited and have not declined. Keep the order in which those addresses
first appear among active employees.

```lisp
(pipeline employees
  (filter active?)
  (map email)
  (intersection invited)
  (difference declined)
  (take 10))
```

The last line changes how much work the earlier steps may need to do.
If ten qualifying addresses appear near the beginning, a single pass
could stop there without building intermediate lists. If matches are
rare, the same program might examine every employee. In that case,
indexing invitations and declines could pay for itself.

Write a second version with a user-defined eligibility predicate and
a recursive search. Can RBel discover the same opportunities in both
versions from how values are produced and used? Function names alone
cannot establish what a computation does.

### When a plan is valid

A later call to `email` might raise an error that ordinary evaluation
would report even after finding ten matches. A single pass might also
interleave effects that the original program performs in separate stages.
Only skip or reorder work when RBel can establish that the change
preserves equality, identity, required ordering, errors and termination.
If mutation or redefinition breaks an assumption, fall back
to ordinary evaluation before behavior can diverge.

### Success

- Show both versions making the same work disappear across function
  boundaries. Compare each with its own ordinary evaluation, including
  duplicate addresses, fewer than ten matches, late errors and effects.
- Vary the workload while keeping the source fixed. Show when scanning
  wins and when indexing pays. Explain each choice with predicted and
  measured costs, including planning time, records visited, memory and
  index maintenance.
- Test how far the approach carries over to [Echo’s inbox search](../../../../../projects/rbel-performance/echo-performance.md)
  with Echo and CWR unchanged. Check whether the planner can avoid
  revisiting completed requests while still returning the oldest eligible
  request as completions and access change.

## Activation

Use this intent when choosing or testing an execution plan across function
boundaries.

## Revalidation

Recheck when a plan changes a required result or effect, or when the cost
of planning outweighs the work it saves.

## Deactivation

This project ends when the planner meets the measures above or the
performance area retires this approach.

## Appendix

### Address examples

[Three RBel programs](addresses.rbel.md) isolate the first part of the
problem. They read an ordered list of active flags and address symbols,
keep active rows, and return up to ten addresses including repeats.
This leaves membership and deduplication for a later experiment.

### Broader corpus

The [programs](corpus.rbel.md) and [behavior examples](test-corpus.rbel.md)
give the planner seven questions with three implementations apiece. Run
the examples from the repository root in the development shell.

```sh
RBEL_BUILD_MODE=baseline coworkers/bin/rbel test --dir areas/rbel/performance/projects/execution-planner
```

Each row has a case that distinguishes a valid shortcut from a change in
behavior. The examples check ordinary RBel results before any planner runs.

| Question | Implementations | What a plan must preserve |
| --- | --- | --- |
| First ten active addresses | Pipeline, helpers, recursive search | Count matches, including repeated addresses. |
| Shared members | Ordered intersection, filter then deduplicate, recursive scan | Keep the first left object even when an equal right object exists. |
| Department counts | Count per key, fold, recursive tally | Count repeats and emit groups in first-seen order. |
| Employee offices | Map and append, right fold, nested recursion | Keep every matching pair in employee then office order. Missing keys produce no pairs. |
| Top five | Full sort, bounded insertion, recursive ranking | A late high score displaces the last tied player. |
| Reachable nodes | Successive frontiers, queue, handwritten queue and lookup | Visit each node once in breadth-first order through cycles and shared paths. |
| Oldest open request | Find, filter then first, recursive search | The same list yields A, B, no result, then A as its rows change through aliases. |

#### Independent checks

Keep these existing RBel programs out of rule development. Run them as
holdouts after choosing the representation. Check that a proposed plan
actually handles each case before counting it as coverage. A passing
fallback establishes behavior only.

```sh
RBEL_BUILD_MODE=baseline coworkers/bin/rbel test \
  gets-entry-identity \
  compact-equality-is-used-in-callbacks-and-collections \
  captured-callback-error-replays-public-handler-once
```
