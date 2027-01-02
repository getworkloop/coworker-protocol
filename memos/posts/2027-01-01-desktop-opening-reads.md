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
