# Desktop history replay measurements

The version index and reader pool produced the largest gains. Start with
two readers when the machine has room for two extra copies of the graph.
The third and fourth readers together saved about one more second of
store replay on this fixture and used about 12 GiB more memory.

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
