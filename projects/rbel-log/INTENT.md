# Durable RBel log intent

## Purpose

Let independent RBel programs share an ordered history and resume work after
a restart. This gives [TeamWorkloop](../teamworkloop/INTENT.md) a way to
catch up on missed activity and follow new work through the same interface.

## Desired outcome

A writer learns the position of each committed record. A reader can ask for
the next record after any saved position or wait for it to arrive. Neither
process needs to stay alive for the other to make progress.

## Context

A TeamWorkloop reader may be catching up on earlier messages while a
writer commits new ones.

## Constraints

Use a local SQLite file selected by the host. Keep records opaque to storage
and decode them as data in RBel. Keep the library independent of CWR and
preserve Bel's existing stream semantics.

## Values

Favor an interface that lets a reader resume from a known position even
when the writer has restarted.

## Risk Tolerance

Try competing writes on disposable logs. A failed write must leave the
committed sequence intact.

## Escalation Conditions

Use the [RBel escalation conditions](../../areas/rbel/INTENT.protected.rbel.md#escalation-conditions)
for changes to stream behavior that existing readers depend on.

## Measures

Restart both processes, append during catch-up, then resume live observation.
Check the positions and values against the original sequence. Race two
writers at one position and verify that only one advances the log.

## Activation

Use this intent for the log’s read, append and resume behavior.

## Revalidation

Recheck when a storage or stream change affects ordering or restart.

## Deactivation

This intent applies while programs depend on the log interface.

## Appendix

[RBel log](README.md) · [Implementation](log.rbel.md)
