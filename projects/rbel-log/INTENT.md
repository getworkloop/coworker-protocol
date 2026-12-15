# Durable RBel log intent

## Purpose

Let independent RBel programs share an ordered history and resume work after
a restart. This gives [TeamWorkloop](../teamworkloop/INTENT.md) a way to
catch up on missed activity and follow new work through the same interface.

## Desired outcome

A writer learns the position of each committed record. A reader can ask for
the next record after any saved position or wait for it to arrive. Neither
process needs to stay alive for the other to make progress.

## Constraints

Use a local SQLite file selected by the host. Keep records opaque to storage
and decode them as data in RBel. Keep the library independent of CWR and
preserve Bel's existing stream semantics.

## Measures

Restart both processes, append during catch-up, then resume live observation.
Check the positions and values against the original sequence. Race two
writers at one position and verify that only one advances the log.
