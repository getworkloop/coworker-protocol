# Execution planner

Part of [RBel performance](../../INTENT.md).

## Purpose

Let a programmer write a search once. RBel should choose how to run it as
the workload changes and explain why the choice was worth its cost.

## First decision

When [Echo asks for work](../../../../../projects/rbel-performance/echo-performance.md),
CWR looks for the oldest eligible request still waiting for a response.
How much of the previous search can RBel safely reuse?

- **Scan** when the history is short or the search happens only once.
- **Build an index** when repeated lookups justify the cost of recording
  which requests have responses. The search still has to check eligibility
  in the original order.
- **Maintain the answer** when small changes arrive between searches and
  RBel can track everything that affects the result.

Suppose A and B are waiting, in that order. Completing A makes B next.
Completing B leaves the inbox empty. A new request must become visible on
the next check. Changing access can also make an older request eligible
without adding any requests. A plan that watches only new requests would
miss that change.

## First experiment

Compare ordinary evaluation with one reusable alternative for a repeated
lookup. Record how many records each search visits, how often the lookup
recurs, and what it costs to build, update and retain the index. Use those
observations to decide when to switch plans and when to discard the index.
Show the decision alongside its predicted and measured costs.

Choose plans from properties of the computation. Leave Echo and CWR
unchanged. If RBel cannot establish that reuse preserves results, identity,
errors and effect order, resume ordinary evaluation before skipping work.

## Success

Demonstrate a workload where scanning wins and another where reuse pays
for itself. Check both against ordinary evaluation through completions,
access changes, mutation, redefinition and recovery. Repeat on an independent
program to test whether the choice generalizes.

Measure complete Echo turns and empty inbox checks at turns 1, 10, 100 and
1,000. Report memory and write costs alongside progress toward the shared
35 ms per turn goal. Use cases where the planner chose poorly to guide the
next experiment.
