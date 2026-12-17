# Performance

## Purpose

Keep everyday work responsive as conversations, data and workloads grow.
Measure what a person waits for, then trace the cost through the application,
Coworker Runtime (CWR) and RBel.

## Current question

How much longer does Echo take to reply after 999 exchanges? Our goal is
35 ms or less at every turn through turn 1,000. The [Echo benchmark](projects/rbel-performance/echo-performance.md#continuous-conversations)
times each request through the complete reply and checks the saved history
after restart.

CWR [searches the graph for pending responses](../cwr/runtime.rbel.md).
Count how many records it revisits as the conversation grows and measure
how much time RBel spends on each visit. To test a change to CWR, hold the
RBel build fixed. To test a language change, keep CWR and Echo fixed.
Compare both against the same workload. Preserve response order, permissions
and recovery in either experiment.

## Projects

The [RBel performance project](projects/rbel-performance/INTENT.md) measures
how much faster unchanged programs can run. See its
[roadmap](projects/rbel-performance/roadmap.md) for workload targets and
[experiment log](projects/rbel-performance/experiment-log.md) for results.
The [RBel performance area](../rbel/performance/INTENT.md) guides work on
the language and its execution planner.
