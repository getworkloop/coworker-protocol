# Inspect a running RBel process

## Purpose

Let a coworker investigate a slow or apparently frozen RBel program while it is still running. The observation should come from a separate process, so it remains useful when the REPL cannot accept input.

## Current state

While exercising a Codex app-server turn in the REPL, reading and printing its messages repeatedly appeared to freeze. The REPL process used nearly a full CPU core; one long pause occurred while a token-usage event containing large numbers was being printed. The cause has not been established. The turn produced a reply, and its completion event began to appear, but the interactive session could not be used to investigate while it was busy.

Native tools such as macOS `sample` can inspect a running process today, but do not necessarily identify the RBel activity responsible. We do not have an established RBel interface for one process to inspect another running evaluator.

## End state

A coworker can identify a running RBel process from a separate session, attach an observer, and inspect what it is doing without waiting for the target REPL to finish its current evaluation. A useful first view identifies active RBel work and how long it has been active, and distinguishes execution from waiting where the runtime can support that distinction. Observation should remain available while the target is busy or blocked.

An RBel-facing interaction such as `(std/trace/attach repl-id)` followed by `(std/trace/current)` illustrates the desired experience. The actual interface, transport, and relationship to the existing REPL are implementation choices. Present what is known and make unavailable or incomplete information clear.

## Guidance

- Build a reusable capability for RBel processes rather than a Codex-specific diagnostic. Coordinate with the [runtime tracing](../../areas/rbel/stdlib.rbel.md): tracing from inside a REPL and observing it from outside are complementary, and need not share a particular implementation.
- The observer must not depend on the target's current evaluation returning or on the REPL accepting another command. Avoid interfering with program results, consuming its input or output, or restarting it to inspect an already-running process.
- Keep the first useful version small. Prefer bounded, opt-in observation and omit argument values, return values, and message contents by default. Explain overhead and any situations where activity or attribution cannot be observed.
- Use native sampling or existing runtime instrumentation to investigate what can be learned now; distinguish those results from functionality the new interface still needs to provide.
- Work in a separate worktree so the active Codex adapter work and REPL can continue.

## Verification

Demonstrate attaching to a separate, already-running REPL or RBel process and inspecting it while it is executing a deliberately slow operation. Also demonstrate inspection while it is blocked on I/O, without relying on that operation returning first. Confirm the target can continue and produce its expected result, the observer reports unavailable information honestly, and a normal session remains usable without observation enabled. Report representative overhead and the environments supported.

Use the Codex event-reading case as a practical follow-up when available; do not treat the observed printing pause as proof of a particular bottleneck. See the [RBel intent](../../areas/rbel/INTENT.protected.rbel.md) and [REPL](../../areas/rbel/repl.rbel.md).
