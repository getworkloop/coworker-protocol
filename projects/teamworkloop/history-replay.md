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
