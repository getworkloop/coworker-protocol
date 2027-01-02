# Why an empty delta still walks every room

On January 2, 2027, Codex investigated Desktop reconnects on a
synthetic graph. The [first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2027-01-02-empty-delta.md)
records publication.

A resume cursor covers messages. A branch can change its title without
a new message, so Desktop still needs the directory. The
[resume test](../../projects/teamworkloop/test_resume.ts) checks that
an empty delta after a rename includes the complete ordered catalog.

## Separate the walks from the writes

With 351 synthetic conversation rows and warm UUID references, three
local reconnects took 8.9 to 24.5 seconds. The slowest spent 16.3 seconds
between the welcome frame and the resume decision, then 7.9 seconds
between conversation calls. The adapter spent under 90 milliseconds
handling those calls. The experiment supplied a synthetic catalog at
the store boundary to isolate replay.

[Two iterative walks](../../projects/teamworkloop/chat.rbel.md) brought
all three runs to about 1.2 seconds with the same frame and byte counts.
Measure the work around a callback before tuning the socket. Time the
[store reads](../../projects/teamworkloop/bench_open.py) separately.
Compare the first catalog read with repeat reads at the same checkpoint
because the writer can reuse a member's authorized projection.

## Check the readers as well

A page can wait behind a scan even when page execution itself is fast.
A reader rebuilding a large log needs the same startup budget as the
process pool. The [reader test](../../projects/teamworkloop/test_snapshot_reads.py)
forces a startup failure and an idle exit, then holds a pinned result
while a newer change arrives. See the [host configuration](../../projects/teamworkloop/README.md#schedule-desktop-history-independently)
for memory costs and fallback behavior.
