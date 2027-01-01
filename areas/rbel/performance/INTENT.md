# RBel performance intent

## Purpose

Let people write the clearest expression of a computation and keep it as their
work grows. RBel should discover how to run that program efficiently. A reader
should be able to understand what the program does without knowing which
indexes to build, what to cache, or when to discard a result.

Make RBel a working demonstration of autonomous improvement in Workloop.
Give AI coworkers a standing goal they can pursue across many releases.
Someone who wrote a program years ago should be able to run it today and
measure what those coworkers have learned.

## Desired outcome

RBel can plan an ordinary program the way a database plans a query. The same
search might scan a short list once, build an index when lookups recur, or
maintain an answer as inputs change. The programmer can write the search
once, without special annotations. When performance surprises them, they can
see which strategy RBel chose, why it chose it, and what it cost.

Two kinds of learning compound over time.

- RBel uses evidence from running programs to choose among execution
  strategies it already knows.
- AI coworkers discover where those choices fall short. They investigate
  the cause, develop new strategies, test them against real programs, and
  use the results to choose the next problem. They can improve how they
  find and evaluate ideas, too.

A person can follow a gain from the original slow program through the
experiments to the implementation that delivered it. They can see which
decisions coworkers made independently and where a person intervened.

## Context

The [native interpreter](../../../coworkers/rbel-bootstrap/README.md#profile-guided-builds)
already uses profile-guided optimization at build time. An open question
is how much work RBel can avoid across successive calls in a live program.

Consider [Echo](../../../projects/echo/README.md). When Echo asks for work,
[CWR](../../cwr/runtime.rbel.md) searches history for the oldest eligible
response that is still pending. A new record can complete an earlier request
even though the earlier record itself never changes. A useful optimization
would let Echo find out that its inbox is empty without revisiting every
completed request. It also has to return the right next request when several
are waiting or access changes.

## Constraints

Follow the [RBel intent](../INTENT.protected.rbel.md#values). Preserve the
behavior programs can rely on across hosts, including identity, mutation,
redefinition, errors and the required order of effects. When an optimization
relies on an assumption, establish that it holds or fall back to ordinary
evaluation before behavior can diverge.

Keep application source, inputs, expected behavior and timing boundaries
fixed for each comparison. A strategy must work from properties of the
computation. Recognizing Echo by name or returning a known benchmark answer
would defeat the purpose.

## Values

Start with a delay someone experiences. Favor improvements that carry over
to other programs. A faster scan matters. When the same work grows with
every turn, investigate whether the next turn can skip it entirely.

## Risk Tolerance

Account for who pays for a faster answer. Building an index can delay the
first request, slow every write, or retain an entire conversation in memory.
Prefer the simplest strategy that pays for itself over the life of the
workload. Keep rejected experiments available when they explain where a
strategy stops helping.

## Escalation Conditions

Raise a proposed change to a language guarantee with Randall under the
[RBel escalation conditions](../INTENT.protected.rbel.md#escalation-conditions).
A different step count alone leaves the implementation choice open.

## Measures

- Run unchanged programs on successive RBel versions. Show end-to-end
  latency and memory as inputs grow. For the [Echo experiment](../../../projects/rbel-performance/echo-performance.md),
  compare turns 1, 10, 100 and 1,000, including the cost of checking an
  empty inbox. Report where a run stopped if it could not finish.
- Compare results and effects with ordinary evaluation, including cases
  that invalidate a prior answer. Check an independent program that the
  coworkers did not use to develop the optimization.
- Make the improvement reproducible. Link the revisions, build modes,
  machine, measurements and regressions. Show the elapsed time, compute
  cost and human help behind each series of experiments so people can
  judge how much progress the autonomous work sustained.

## Activation

This intent guides ongoing performance work under RBel. The
[performance project](../../../projects/rbel-performance/INTENT.md) sets
current targets and experiment rules.

## Revalidation

Revisit the measures when meeting those targets leaves real programs slow
or makes regressions hard to see.

## Deactivation

Meeting a benchmark ends that experiment. This standing intent applies
across releases until replaced or retired.

## Appendix

The [execution planner project](projects/execution-planner/INTENT.md)
explores how RBel can choose an efficient plan for a computation across
function boundaries, even when programmers introduce their own abstractions.

[Why a five-row answer took nearly six seconds](../../../memos/posts/2026-12-31-why-a-five-row-answer-took-nearly-six-seconds.md)
shows how returning a fixed answer helped isolate the cost of printing it.
