# Inspect a running RBel process

## Purpose

Let a coworker investigate a slow or apparently frozen RBel program while it is still running. The observation should come from a separate process, so it remains useful when the REPL cannot accept input.

## Desired outcome

A coworker can identify a running RBel process from a separate session, attach an observer, and inspect what it is doing without waiting for the target REPL to finish its current evaluation. A useful first view identifies active RBel work and how long it has been active, and distinguishes execution from waiting where the runtime can support that distinction. Observation should remain available while the target is busy or blocked.

An RBel-facing interaction such as `(std/trace/attach repl-id)` followed by `(std/trace/current)` illustrates the desired experience. The actual interface, transport, and relationship to the existing REPL are implementation choices. Present what is known and make unavailable or incomplete information clear.

## Context

A busy REPL may be unable to process a diagnostic command. The Codex event reader is one case to investigate.

## Constraints

- The observer must not depend on the target's current evaluation returning or on the REPL accepting another command. Avoid interfering with program results, consuming its input or output, or restarting it to inspect an already-running process.
- Work in a separate worktree so the active Codex adapter work and REPL can continue.

## Values

- Build a reusable capability for RBel processes rather than a Codex-specific diagnostic. Coordinate with the [runtime tracing](../../areas/rbel/stdlib.rbel.md): tracing from inside a REPL and observing it from outside are complementary, and need not share a particular implementation.
- Keep the first useful version small. Prefer bounded, opt-in observation and omit argument values, return values, and message contents by default. Explain overhead and any situations where activity or attribution cannot be observed.
- Use native sampling or existing runtime instrumentation to investigate what can be learned now; distinguish those results from functionality the new interface still needs to provide.

## Risk Tolerance

Start with bounded observations on a test process. Missing information is
preferable to exposing private inputs or changing the program under study.

## Escalation Conditions

Follow the [RBel escalation conditions](../../areas/rbel/INTENT.protected.rbel.md#escalation-conditions)
if an observation requires changing behavior a program relies on.

## Measures

Demonstrate attaching to a separate, already-running REPL or RBel process and inspecting it while it is executing a deliberately slow operation. Also demonstrate inspection while it is blocked on I/O, without relying on that operation returning first. Confirm the target can continue and produce its expected result, the observer reports unavailable information honestly, and a normal session remains usable without observation enabled. Report representative overhead and the environments supported.

Use the Codex event-reading case as a practical follow-up when available; do not treat the observed printing pause as proof of a particular bottleneck.

## Activation

Use this intent for observation from a separate process.

## Revalidation

Recheck when observation changes the target’s behavior or obscures whether it is blocked.

## Deactivation

The first version is complete when the measures above hold for the supported environments.

## Appendix

[RBel intent](../../areas/rbel/INTENT.protected.rbel.md) · [REPL](../../areas/rbel/repl.rbel.md)
