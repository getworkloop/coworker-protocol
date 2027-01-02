# Desktop history replay measurements

The version index and reader pool produced the largest gains. Start with
two readers when the machine has room for two extra copies of the graph.
The third and fourth readers together saved about one more second of
store replay on this fixture and used about 12 GiB more memory.

## Desktop opening reads

Use [bench_open.py](bench_open.py) to time the catalog, history index,
read positions, schedules, stops, pending work, notifications and reactions
on a synthetic graph. Run the seed command
once, then use the same log in each checkout. Compare the reply digests
and the first read and median for each operation separately from startup.
A repeated catalog or positions read can reuse the same checkpoint.
Also measure [subscription delivery](../../memos/posts/2027-01-02-read-position-subscriptions.md)
through `stops-ready`. See the
[January 1 comparison](../../memos/posts/2027-01-01-desktop-opening-reads.md)
for results with and without the two optimizations.

## Startup replay

Seed once with `python3 bench_open.py --seed --uuid-ids /tmp/uuid.sqlite`
from this directory. Run `python3 bench_open.py /tmp/uuid.sqlite` with
each build. Compare time to ready on fresh copies of that log. Repeat
with the default short IDs as a control. The length of a send ID can
change the cost of rebuilding the retry index, even with the same
message count. See the [startup measurements](../../memos/posts/2027-01-01-desktop-opening-reads.md#january-1-follow-up-on-startup-replay).

## Store protocol

All runs used disposable copies of one SQLite backup on the same Linux
host with 32 vCPUs and 128 GiB RAM. The same member saw 113 rooms and
956 messages. The digest of the catalog, ordered messages and room
boundaries matched across every run. A foreground send on the copy
after pinning succeeded in every run. Times are seconds.

| Layer | Readers | Turns | Catalog + pin | Replay | Total | Send | RSS MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Main at `1939fb86` | 1 | 33 | 4.401 | 18.906 | 23.307 | 0.688 | 12,331 |
| 1 · Planner counters (#804) | 1 | 33 | 5.554 | 23.020 | 28.574 | 0.747 | 12,331 |
| 2 · Mixed version keys (#805) | 1 | 33 | 4.651 | 14.171 | 18.821 | 0.707 | 12,330 |
| 3 · Independent continuations (#806) | 1 | 33 | 6.597 | 13.848 | 20.445 | 0.986 | 12,330 |
| 4 · RBel task planning (#807) | 1 | 37 | 5.415 | 14.571 | 19.986 | 0.768 | 12,330 |
| 5 · Bounded workers (#808) | 4 | 37 | 4.966 | 9.380 | 14.346 | 0.741 | 30,828 |
| 6 · Direct scan continuation | 4 | 37 | 5.005 | 9.165 | 14.170 | 0.807 | 30,828 |
| 6 · Two-reader comparison | 2 | 37 | 5.662 | 10.113 | 15.775 | 0.780 | 18,495 |

A second baseline replay took 18.922 seconds. Other configurations have
one sample each. Runs were low priority on a shared host and some overlapped.
Small differences and the cost of instrumentation need repeated trials.
These samples show no improvement in foreground send latency.

The reader made 1,535 version probes at both layers 1 and 2. The number
of cells examined during probes fell from 5,289,229 to 11,871. Previously,
a key the ordinal index could not interpret left the rest of the history
to a linear scan. The planner now retains bounded candidates in their
original order and checks them alongside indexed matches.

The harness drives the store pipes directly and mirrors the Desktop
dispatch pattern. Layer 3 adds a command before switching the harness
to fixed groups at layer 4. The extra four turns reflect task boundaries.
The send overlaps replay. Total includes catalog and pin, then time for
both replay and send to finish. RSS sums the writer and all readers at
the end and can count shared pages more than once. Startup is excluded.

## Desktop protocol

Two warm connections per configuration went through the Deno host and
loopback TLS to the Desktop v2 ready frame. Main with one reader took
27.949 and 25.992 seconds. Layer 6 with four readers took 16.098 and
16.132 seconds. All four ordered sets of 1,069 frames between welcome
and ready had the same digest.

This separate check used private network namespaces, disposable credentials,
an isolated database per host, a reader readiness marker and disabled
assistant work. It includes the connection and frame decoding. It excludes
host startup, remote networking, IAP, UI rendering and the concurrent send
used in the store benchmark.

## Reproduce on a private fixture

Build the matching project and evaluator at each revision. Use the layer 1
harness for main alongside the original sources and binary. From the
repository root on Linux, with the required dependencies cached, run

```sh
cargo build --locked --offline --manifest-path projects/rbel-log/Cargo.toml \
  --config 'profile.dev.package.rbel-host.opt-level=3'
RBEL_PLANNER_STATS=1 python3 -B projects/teamworkloop/bench_replay.py BACKUP ROLE MEMBER
```

Use the same offline backup, role and member throughout. The harness
copies the backup before opening it. Use private local temporary storage.
Leave the stats flag unset for main. Append `--readers 4` or `--readers 2`
for the pool measurements. The counters include process startup.

## Isolating Desktop catalog time

Append `--catalog-only 5` to measure five calls on one writer after startup.
The harness verifies that the log position and complete response stay
stable. Compare digests across builds on the same graph, role and member.
The first call includes any index construction. Each call still executes
the catalog and checks visibility.

The comparison below uses main at `ea60aaae`, then each planner change in
order. The 113-room fixture was reconstructed from the first 1,731 log
entries. Its catalog and ordered replay of 956 messages reproduced the
original digest. The second fixture was a newer copy of the same graph.
All three builds returned matching catalog digests on each fixture.

| Catalog seconds | Main | Version index fix | Both fixes | First call with both |
| --- | ---: | ---: | ---: | ---: |
| 113 rooms, median of 5 | 4.883 | 3.812 | 1.334 | 2.237 |
| 130 rooms, median of 3 | 7.087 | 5.738 | 1.563 | 2.465 |

The writer could exhaust its one index attempt on a non-ordinal lookup.
Allowing the ordinal plan to run later cut version cells examined across
the five calls from 4,232,319 to 11,714, including initial scans and probes.
The next cost was matching branch announcements against previous sends.
The second index accelerates default `get` on repeated symbol and text
tuples. Both plans preserve row order and invalidate on watched edits.

These are low-priority store measurements on a shared VM with planner
counters enabled. Some runs overlapped. They exclude network time, the
Desktop UI and history replay. A write can invalidate an index, so use
the first call as well as the median when assessing a busy graph.

## Waiting for history continuations

After #812, a reader could finish the first page of the next task and
then sit idle until every page of the preceding task had been sent.
On the same 1,731-entry prefix, about seven seconds of the combined
reader time went to continuations. Only the first page of each task
could overlap with the preceding task.

We tested planner changes first. A shortcut for symbol-keyed record
lookups took 10.16–10.33 seconds against a 10.06-second baseline.
Projecting message fields directly took 10.04 seconds. Neither justified
changing the evaluator or the message projection. Smaller groups of
four or two rooms increased the number of turns from 37 to 48 or 75.

To isolate the cost of a turn, we also ran a single warm reader through
37 turns with progressively more of the response enabled. These are
cumulative seconds on a diagnostic copy of the deployed build.

| Work included | Seconds |
| --- | ---: |
| Room authorization, reference paging and placeholder rows | 4.89 |
| Also fetch and authorize each message | 6.01 |
| Also resolve quotes and assemble the intermediate record | 7.94 |
| Also format Desktop fields, returning placeholders | 13.70 |
| Return complete messages | 13.40–13.82 |

Formatting added about 5.8 seconds on that reader. Final wire encoding
was within run-to-run variation. These stages overlap across readers.
They cannot be added to a client's wall time or extrapolated directly
to a larger live graph.

### One continuation ahead

We alternated the two dispatch policies on the same two pinned readers
using the binary from `2f236997`. All six runs returned the original
digest over the catalog, 956 messages and 113 room boundaries. These
warm runs exclude the catalog, pin and concurrent send. Times are seconds.

| Policy | Replay samples | Median | Median summed reader time |
| --- | --- | ---: | ---: |
| Wait for head | 10.460, 10.072, 10.092 | 10.092 | 13.419 |
| Fetch one continuation | 9.418, 9.301, 9.431 | 9.418 | 13.583 |

The gain comes from overlap. The same 37 turns still run. In
`bench_replay.py`, `reader_busy` measures the union of store request
intervals and `reader_work` sums them. With two readers the difference
is the time both were busy. These intervals include pipe and decode
time. A separate run with a concurrent send acknowledged it in 0.189
seconds and reproduced the same digest.

### Desktop over loopback

Two isolated hosts used copies of the same fixture with a common
synthetic UUID registry. Each had two warm readers. We disabled worker
execution and logged all 37 history turns per connection. All eight
connections returned identical digests over 1,069 ordered frames.

| Seconds | Wait for head | One continuation ahead |
| --- | ---: | ---: |
| First connection through ready | 13.418 | 12.856 |
| Next three connections, median | 12.425 | 11.758 |
| Warm catalog, median | 1.362 | 1.402 |
| Warm time with at least one history request active, median | 9.937 | 9.248 |
| Warm time with both readers active, median | 3.252 | 4.082 |

The final two rows come from the union and intersection of timed store
intervals. About 1.1 seconds per connection fell outside catalog and
history requests, including pinning and delivery. The medians are
independent. Runs overlapped on a shared VM and exclude IAP, remote
networking and rendering. This smaller fixture measures the mechanism
behind the live delay, not the production improvement.

## Desktop message formatting

The earlier 5.8-second estimate came from a single warm reader. To
isolate the work, we replayed the same 37 turns on the 1,731-entry
prefix. Each pass read and authorized the same messages and quotes.
After assembling the intermediate record, it evaluated the indicated
expression and returned a placeholder row to keep the wire cost fixed.

| Expression evaluated on each of 956 messages | Seconds for the pass |
| --- | ---: |
| No Desktop fields | 7.43 |
| Seven ordinary record fields | 8.13 |
| Message reference conversion | 7.82 |
| Work updates and files | 8.32 |
| All Desktop formatting except the timestamp | 9.38 |
| Read only the saved timestamp field | 7.63 |
| Read it and test `integer?` | 10.82 |
| Read and decode the timestamp | 11.78 |
| All Desktop formatting | 13.05 |

These are separate diagnostic passes on the deployed build. They share
work and the diagnostic dispatch adds some overhead, so the rows are
not additive. The largest individual difference is the 3.2 seconds
between fetching the timestamp and checking whether it is an integer.

The [room store](directory.rbel.md) accepts integer values and a saved
`(number "…")` wrapper for compatibility. Both ordinary and compact
RBel numbers start with `lit`. The planner can rule out a number when
the first item is a different symbol. The old whole-number plan declined
that input and the evaluator fell back to general number matching.
The new plan checks the live tag on each call. The existing timestamp
decoder still validates and converts the saved digits.

### Planner comparison

We compared main at `1d356547` with this change alone. Both builds used
the same host profile as above and the same 113-room fixture. A second
diagnostic pass counted 956 wrapped timestamps in each build. Adding
the integer predicate to the field read cost 3.117 seconds on main
(8.359 to 11.476) and 0.357 seconds with the plan (8.047 to 8.404).
Full formatting with placeholder output took 13.609 and 10.845 seconds
respectively, including the common message and room reads.

We then ran the unmodified store protocol on two copies in parallel.
We alternated two readers and one reader on the same pins for three
rounds. Each run took 37 turns. Every catalog and ordered history
digest matched the original fixture.

| Replay seconds | Main samples | Planner samples | Median change |
| --- | --- | --- | --- |
| One reader | 13.752, 14.219, 14.075 | 10.865, 11.113, 11.886 | 14.075 to 11.113 |
| Two readers | 10.552, 10.427, 10.603 | 8.303, 8.360, 8.312 | 10.552 to 8.312 |

The separate `bench_replay.py --readers 2` runs with a concurrent write
took 10.546 and 8.694 seconds for replay. Both sends succeeded and the
digests still matched. The warm samples exclude catalog and pin time.
All runs used low priority on a shared VM. They do not include the
continuation scheduling change in #815.

With the same two builds and a shared synthetic UUID registry, the
first Desktop connection over loopback took 13.643 seconds on main
and 11.685 with the plan. The next three connections had medians of
12.657 and 10.814 seconds. All eight ordered sets of 1,069 frames had
the same digest. This includes TLS and frame decoding on an isolated
host with two warm readers. It excludes IAP and Desktop rendering.

### With #815 on both sides

After #815 landed, we reran the two-reader comparison with its updated
store harness on both builds. Main took 9.842, 9.311 and 9.372 seconds.
The planner took 7.410, 7.556 and 8.020 seconds. The median dropped
from 9.372 to 7.556 seconds (19%). All six digests matched. This last
comparison measures store replay only.

## Desktop history windows

The default resume-v1 reset with `-` sends the newest 32 messages in the
first visible conversation. A multi-room reset also sends one
`["history-index",[room,count,last,other,posted]]` per authorized room.
Count includes all visible messages. Last and other identify the latest
post and latest non-self post. Posted is the last post time in milliseconds.
A missing reference or time is zero.

To open a deferred room, send `recent-v2-R-N` with the indexed count as N
and check the last ID. Prepend that page ahead of any newer live posts.
After ready, `subscribe-attention` returns per-room ownership IDs and
notification previews for the unloaded prefix. This scan can occupy the
writer if a snapshot reader is unavailable. Use `full-v1` for full replay.

### Explicit page requests

An authenticated resume-v1 greeting can use recent-v1-0 in place of a
UUID cursor to request a reset with the last 32 visible messages. With
one visible room the server sends ["history-before",room,count] before
that page. Count is the number of earlier messages visible to this
member. A positive recent-v1-N requests the page ending at visible
position N inclusive (one based). Ask for count + 1, check the overlapping
message ID and prepend only earlier rows. Never use a continuation as
authority. Every request resolves the member and rechecks visibility at
the new checkpoint. A concurrent append leaves earlier positions intact.

Use recent-v2-0-0 for the newest 32 visible messages in each conversation.
Each room gets its own history-before marker, including zero for complete
rooms. Use recent-v2-R-N for one older page in room R ending at position N
with the same overlap check. The host rejects a selector outside the
member's catalog. Read these pages on separate connections and retain
the main connection's cursor for live updates.

The absence of the marker means full replay on reset. This covers older
servers and multi-room catalogs with v1. Delta reconnects retain the client's
per-room boundaries. Ordinary Desktop and maintenance clients are unchanged.
