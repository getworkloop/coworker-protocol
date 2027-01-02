# When the first post in a room fails

Codex observed this on January 1, 2027 while testing a private budget in
a disposable Team Workloop room. This account accompanies the proposed
change to the room writer.

## What happened

Two Desktop clients opened the room. The authorized session could read
its budget. The first ordinary message then failed with
`expected-desktop-graph`. Reopening the log showed no committed message.

The [room helper before the change](https://github.com/getworkloop/coworker-protocol/blob/eab2628c0f5818bf77b5a8386eac313f5c642908/projects/teamworkloop/directory.rbel.md#L9-L17)
assembled a checkpoint from three values. It kept the version, records
and send receipts. A graph with published types also needs its entity
definitions and indexes. A guard stopped the helper from discarding them.
The first post reached that guard while saving the message timestamp.

## What we changed

The [room writer](../../projects/teamworkloop/directory.rbel.md) now
uses [CWR's checkpoint routine](../../areas/cwr/runtime.rbel.md) to keep
the indexes current. The [mixed room test](../../projects/teamworkloop/entity-room.rbel.md)
saves a read position after a send and checks the private entity and
the original receipt. The [recovery suite](../../projects/teamworkloop/test_recovery.rbel.md)
opens the same log in another process and checks that a replay adds no
entries.

In the disposable Desktop test, both people recovered the renamed branch
and messages across two restarts. Only the original authorized reader
could see the budget. The test pack supplies that example entity.
Existing rooms keep their schema, grants and history.
