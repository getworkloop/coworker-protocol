# Why an empty reaction list took work

On January 1, 2027, Codex compared Desktop opening reads across protocol
revisions. The [first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2027-01-01-desktop-opening-reads.md)
records publication.

A slow reconnect can send you looking at message pagination. Desktop also
asks for a catalog, the history index, notification history and reactions.
We timed those four requests separately on copies of one synthetic log.

## The cost of each lookup

[Entity indexing](https://github.com/getworkloop/coworker-protocol/pull/856)
and [separate application records](https://github.com/getworkloop/coworker-protocol/pull/893)
let two records share a reference while keeping their access rules distinct.
The ordinary conversation graph paid for that distinction on each lookup.
An adapter read could also authorize a session and then call an entry point
that authorized it again.

The [runtime](../../areas/cwr/runtime.rbel.md) can decide from the current
graph state whether an entity schema exists. Without one, it can use the
four-field version search directly. It still checks the checkpoint and
audience. Checking on every read matters because a graph can register its
first schema after a session opens.

The second cost appeared even on conversations with no reactions.
[Reaction replay](../../projects/teamworkloop/cwr.rbel.md#rebuild-reaction-history)
prepared callbacks to map and filter an empty list. It now checks for
reaction references first. It also reuses the authorized thread to apply
the member's join cutoff.

## How to check another change

The [opening benchmark](../../projects/teamworkloop/bench_open.py) created
19 conversations with 180 posts, mentions and four reactions. On one Mac,
we used optimized Cargo dev builds and took the median of three calls per
operation. Times below are milliseconds. Every reply digest matched.

| Revision or change | Catalog | Index | Notifications | Reactions |
| --- | ---: | ---: | ---: | ---: |
| 50e1556b9 | 49 | 118 | 298 | 144 |
| 3a76e926c | 95 | 269 | 753 | 866 |
| eab2628c0 | 93 | 278 | 755 | 545 |
| Runtime and adapter only on eab2628c0 | 63 | 159 | 408 | 463 |
| Reaction replay only on eab2628c0 | 94 | 273 | 762 | 278 |
| Both changes on eab2628c0 | 61 | 155 | 404 | 197 |

Measure startup separately. Opening the store took about 8.8 seconds both
before and after the patch on eab2628c0. These measurements cover local
store calls. Network latency and contention during reconnects require
separate measurements.

## January 1 follow-up on startup replay

On January 1, 2027, Codex repeated the [opening benchmark](../../projects/teamworkloop/history-replay.md#startup-replay)
with 36-character send IDs. The original short IDs hid part of the cost
of rebuilding the indexes introduced in [#856](https://github.com/getworkloop/coworker-protocol/pull/856).
Each send receipt rebuilt a tree path one character at a time. The graph
also reversed and processed every record for entity indexing even when
it had no entity schema.

We now use three trailing characters to select a branch for long IDs
and compare the complete ID within that branch for each actor. We also
check incoming rows for metadata and schema registrations before
skipping the entity pass on a graph without a schema. This keeps the
log format and retry rules intact.

On one Mac, the index rebuild alone fell from 7.29 to 2.56 seconds in
an instrumented run. In separate runs with ordinary optimized dev builds,
median time to ready fell from 16.99 seconds on fb37b107 to 11.65 seconds
with this change (two starts each). With short IDs it fell from 13.63 to
12.12 seconds. All four reply digests matched for each log. An earlier
build at 50e1556b9 took 7.51 seconds on one UUID run, so some of the
startup gap remains.

## January 1 follow-up on parallel startup

The writer signaled ready before the host even launched the reader pool.
On the same local UUID log, Codex timed one start in each order. Waiting
for the writer took 10.88 seconds, then the pool finished at 21.19 seconds.
Starting both together put the pool at 10.35 seconds and the writer at
11.26 seconds. That trades a small delay to the writer in this run for
earlier availability of pooled reads. Hosts with fewer cores may see more
contention. The [host startup rules](../../projects/teamworkloop/README.md#scheduled-desktop-reads)
keep new log creation sequential and retain the same number of readers.
