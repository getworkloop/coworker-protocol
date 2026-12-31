# Cold subscriptions from maintained authorized counts

These measurements are from the original synthetic run at `67c4903a`.
CSV and log paths identify local experiment outputs. Regenerate them
with the commands below. Raw run files are excluded from this package.

Both indexed subscriptions used six block reads, two summary probes and
zero child fetches, membership probes, predicates or evaluator fallbacks.
The 10,000-task worker delivered **10,000 → 9,999 → 9,998**, omitted
the count when Lee lost access to a completed child, then restored 9,998.
The real CWP pack has three readers. Maintaining their independent
contributions moved work into the writer. All times are wall seconds.

| Tasks and plan | Registration | Cold worker through delivery | Blocks read | Bytes read | Child fetches | Predicates |
|---|---:|---:|---:|---:|---:|---:|
| 1,000 indexed (`linux-v2/1000-aggregate.csv`) | 0.230 | 17.117 | 6 | 2,142 | 0 | 0 |
| 1,000 IVM (`linux-v2/1000-ivm.csv`) | 221.069 | 238.606 | 8,009 | 6,452,200 | 2,000 | 1,000 |
| 10,000 indexed (`linux-v4/10000-paired.csv`) | 0.221 | 16.815 | 6 | 2,301 | 0 | 0 |
| 10,000 IVM (`linux-v4/10000-ivm-resumed.csv`) | 2,105.114 | 2,121.961 | 100,027 | 83,590,362 | 20,000 | 10,000 |

| Tasks and plan | Complete first | Complete second | Hide | Restore | Peak RSS (MB) |
|---|---:|---:|---:|---:|---:|
| 1,000 indexed | 1.746 | 1.604 | 1.117 | 1.134 | 178.4 |
| 1,000 IVM | 1.433 | 1.317 | 80.740 | 193.446 | 231.0 |
| 10,000 indexed | 4.253 | 3.909 | 2.854 | 2.836 | 1,252.6 |
| 10,000 IVM | 4.169 | 4.035 | — | — | 1,682.9 through setup for hide |

The 10,000-task control also delivered 10,000 → 9,999 → 9,998.
The observed differences between plans on these two writes were
under 0.13 seconds. No general speedup for ordinary writes is implied.
The resumed control rebuilt 21,363 blocks totaling 9,939,593 bytes
in 300.143 seconds, matching the indexed arm's base size.
The host and reader SHA-256 hashes match. The VM cutoff interrupted
the first permission change. Dashes mean unobserved times.

At 1,000, maintaining summaries added 0.31 and 0.29 seconds to
completions. Each indexed completion evaluated four predicates across
six old/new role checks. The control checked one predicate. Permission
loss invalidated the control's listener-local index, causing it to
visit the full collection. The indexed plan updated the hidden-input
counter. At 10,000 each indexed completion still read about 3.83 MB
and wrote about 0.55 MB. The full parent value and long postings remain
expensive to update. Only the registration path demonstrated bounded
reads on these fixtures.

Setup is separate. At 1,000 the indexed arm spent 17.996 seconds
backfilling and 86.537 seconds importing 993,465 bytes. IVM imported
992,443 bytes in 74.635 seconds. At 10,000 the indexed arm spent
186.048 seconds backfilling, 286.664 seconds importing the 9,939,593-byte
base and 0.213 seconds adding 3,415 bytes of immutable changes.
The fixture repeats equal role and field values. The builder checks
each member and reuses identical adjacent contribution inputs within
one rebuild. Backfill costs for diverse rows may be higher. Reader
count, membership replacement, and policy differences affect write cost.

The 1k phase summary (`linux-v2/summary.csv`) and
10k phase summary (`linux-v4/summary.csv`) include all observed counters.
The full authorized scan ran on the small fixture only. Its first
delivery (`linux-v2/3-scan.csv`) used 27 reads, six child fetches and
three predicate checks, as did the IVM control (`linux-v2/3-ivm.csv`).
Both delivered the same sequence as the indexed plan (`linux-v2/3-aggregate.csv`).
The [differential checks](../../areas/cwr/test-entity-aggregate.rbel.md)
also compare the full evaluator after mutations with no listeners.
See test output (`raw/checks.txt`) for the four examples and SQLite replay.

## Build and run locally

Run at the repository root with Rust 1.95 and Python 3. Use the same
host binary within each comparison. The tree adapter and fresh-thread
host started from `02b2fc20fa08e209cc8fa204fbf3646dee990ead`.
See below for the exact Linux revisions.

```sh
d=experiments/block-tree
mkdir -p "$d/out"
RBEL_SCHEDULING=0 sh coworkers/rbel-bootstrap/build.sh "$d/out/libhost.rlib" --crate-type=rlib --crate-name host
rustc --edition=2021 -O "$d/cwr.rs" --extern host="$d/out/libhost.rlib" -o "$d/out/cwr"
python3 -B experiments/authorized-counts/run.py 3 aggregate --verify
python3 -B experiments/authorized-counts/run.py 3 scan --verify
python3 -B experiments/authorized-counts/run.py 3 ivm --verify
```

## What runs

* Use the independent Project and Task publication and `paired` bulk
  fixture from #862. Compare the entire pre-import state against ordinary
  CWR commits with `--verify` at small size. The bulk generator copies a
  one-task template, so invoke the regular planner's rebuild on the
  complete project before migration. This explicit backfill belongs only
  to the synthetic import. Normal commits, including commits during
  replay, go through `index--changes` whether or not listeners exist.
* Each arm starts a new process. Each creates a new evaluator on a fresh
  thread after the fixture evaluator exits. Only the immutable block
  arena and the serialized manifest cross that boundary. The worker
  verifies the schema, bindings and grants against its own installation
  and registers its live query on that current root. The worker becomes
  the sole writer for the two mutations and permission edits. This handoff
  assumes an authoritative host, a trusted complete pin and no competing
  writer. A detached root from this benchmark has no history or retry
  log and cannot serve historical reads. Use the normal graph-log adapter
  for recovery and historical authorization.
* `scan` disables #862's incremental subscription. `ivm` uses its
  listener-local contribution trie. `aggregate` also enables the
  commit-time planner. All three use the same B-tree, CWP definitions,
  deterministic UUIDs, bindings, grants, query, real Sam completions,
  and replacement audiences. Permission changes hide and restore Lee's
  access to the first completed task without changing its predicate.
* Each phase measures wall seconds since the previous host marker.
  `worker-init` includes runtime and memo loading. `attach` includes
  manifest parsing, validation, session and query setup. `subscribe`
  includes registration, operation authorization, projection, synchronous
  first delivery and assertions. Add all three for cold worker time.
  `complete`, `hide` and `restore` include publication and live delivery.
  `bytes_in` and `bytes_out` count store payload, excluding the manifest,
  block handles held by the host, allocator overhead and evaluator state.
  Peak bytes are process high-water RSS, including the previous evaluator.
* After each worker phase name the colon-delimited counters are
  candidate visits, predicate evaluations, evaluator calls, writer
  contribution checks, actual child row fetches, posting probes,
  successful membership probes and summary probes. Candidate visits
  follow #862's subset length or fixture size. A current child is fetched
  twice by the ordinary endpoint and inverse checks. The independent
  adapter probe counts each actual child value read. The first-delivery
  assertions require zero child rows, predicates, postings, membership
  hits, writer checks and fallback calls in the indexed arm. Only the two
  summary paths can be consulted. In the controls the planner is disabled
  and the evaluator must visit every candidate. One denied incremental
  replacement can trigger both a subset and a full traversal.

## Reproduce the Linux run

Use a clean working directory for each export. The first host was built
from `cad46e8701639852e96e5c437e912e7d8050f334`. That source-only
archive had SHA-256 `b365a805bdbd82670836d0e699cc6b742b0049f339280fea779b3870f7b10fb1`.
At 1,000 the first attempt spent over 369 seconds in backfill before
manual termination. See the interrupted attempt (`linux/1000-aggregate.csv`).
The small checks had passed. There is no usable large measurement from
that attempt.

For the matched retry, `2e5c736c461cb6a67a84d721e9c49512532c004f`
walks lists iteratively in both the aggregate builder and evaluator
controls. The control loop edits come from the cold subscription
investigation's `iterative.patch`. The prebuilt host stays fixed. The
trial explicitly loads this revision's RBel files over its embedded
runtime. The second archive had SHA-256
`cfae7d19294bb5e3ae14d33332fa7352b2fe08bdceb8447220f8272ee370ca3f`.
The machine was a private GCP n2-standard-8, Intel Cascade Lake, eight
vCPUs and 32 GiB, Linux x86-64 in us-central1-a. One trial at a time.
See the host log (`linux-v2/progress.log`) for compiler and timing details.
These are single observations. No percentile or variance claims.

At each revision, run the following from its checkout to produce the
allowlisted source archive. No Git metadata or prebuilt dependencies
are required on the worker.

```sh
python3 -B experiments/authorized-counts/export.py /tmp/aggregate.tar.gz
```

For the first archive, extract in /tmp/aggregate and build the binary
with the two compiler commands above. Extract the second archive in
/tmp/aggregate-v2, then run there.

```sh
export RBEL_BLOCK_HOST=/tmp/aggregate/experiments/block-tree/out/cwr
sh experiments/authorized-counts/linux.sh
```

After retrieval, run the checks and expand phase counters from the
repository root.

```sh
cd experiments/authorized-counts
python3 -B summarize.py linux-v2 3 1000 > linux-v2/summary.csv
```

### Correctness checks

On macOS arm64, Rust 1.95.0 and the iterative revision, these commands
passed four examples and created and replayed the task graph across
two SQLite processes.

```sh
export RBEL_BUILD_MODE=planner CWR_AUTHORIZED_AGGREGATES=1
coworkers/bin/rbel test --dir areas/cwr authorized-aggregate live-derived-count incremental-count
coworkers/bin/rbel test --dir areas/cwp/memos task-entity
cargo build --offline --locked --manifest-path projects/rbel-log/Cargo.toml --config 'profile.dev.package.rbel-host.opt-level=3' -j 1
db=$(mktemp)
projects/rbel-log/target/debug/rbel-log "$db" areas/cwp/memos/task-replay.rbel.md
projects/rbel-log/target/debug/rbel-log "$db" areas/cwp/memos/task-replay.rbel.md
```

## Paired 10,000-task import

The 1,000-task revision stalled during 10,000-task block import for
more than 26 minutes, after backfill and before registration. The
interrupted import (`linux-v2/10000-aggregate.csv`) is excluded. The index
lead traced slow large-list splits in this adapter to handling long
serialized values and sorting keys. Revision
`22675b8e84e69c0cc9320b65912ca5a268c2ebd7` uses the generic text
transport and bottom-up merge of eight-row runs from
`a500778987554a8f7d1387fa8914ed3191b74854`. The paired archive hash is
`e65b3deb7d14e4300459656daadd2de7751eb688a301fc319a78960f623bcdcd`.
The first invocation skipped initialization outside the verification
branch and stopped in Python (`linux-v3/10000-paired.log`) before starting
the large fixture. The corrected runner passed its small check. We
stopped its launcher before the 10k attempt because the index team had
observed a depth failure in large imports with that merge.

The final paired source is `3d08eab6a6f9909882c3f7ea88ad36c97297bcb1`,
archive SHA-256
`2f0892b669bde8072bb4313551b885cb9f4ac2feeb65344fb6da02208a34bfc2`.
The adapter is relinked against the original Linux host library.
A generic Rust function sorts opaque rows stably by UTF-8 text key
for bulk import only. RBel still builds the blocks, checks visibility,
runs the planner and processes every read, write and notification.

One evaluator builds the fixture, computes the counts and imports a
base tree after removing all summary paths. It then publishes a second
root by adding the compact project and three actor entries to the
base. The harness checks absence in the base before each insert. An
indexed evaluator subscribes and mutates the second root. Once it exits,
a fresh control evaluator reads the untouched base root with the
aggregate table removed. Both reauthorize the exact same changes.
The workers share only the serialized manifests and immutable arena
across evaluator boundaries. Peak RSS is cumulative. Overlay bytes include
intermediate path copies. The control does not pay for a second import.
Compare arms within each size because the adapters and process layouts
differ between sizes. The paired small check (`linux-v4/3-paired.csv`)
confirms six versus 27 reads and zero versus six child fetches.

Extract the paired archive in /tmp/aggregate-v4, then run there.

```sh
export RBEL_HOST_LIB=/tmp/aggregate/experiments/block-tree/out/libhost.rlib
sh experiments/authorized-counts/linux.sh
```

### Resume protocol

The first user pause terminated the original paired process after
the indexed worker verified all five events and the control attached.
Its phase log (`linux-v4/10000-paired.csv`) ends before a control result.
The next attempt (`linux-v4/10000-ivm-paused.csv`) stopped at the
second pause during setup. Neither interruption counts as a completed
subscription or as evidence of a lower bound on registration time.

The original arena was process-local. The final control regenerated the same
deterministic rows, membership and posting keys in a new process with
the aggregate setting disabled. It used the same host executable, source
revision, adapter, reader, hardware and fixture generator. The standalone
control opens a single manifest. It does not reuse the indexed worker's
memory or literal root handles. Each arm's counters start at the phase
boundary. Compare the base import's block and byte counts, reader and
host hashes, and delivered checkpoints across the two logs. RSS for the
indexed arm includes both the fixture and the worker. All permission
timings below concern one child audience change, not global grant
rewrites. Graph grant revocation is checked separately in the live tests.

The final control started at 00:11:33 UTC on Dec 31. The pool owner
required shutdown before 00:59:45 UTC. The following command used
the same directory and prebuilt binary as the paired run.

```sh
ulimit -s 65536
export RUST_MIN_STACK=67108864
timeout -k 5 2885 python3 -B experiments/authorized-counts/run.py 10000 ivm
```

After copying the raw control CSV and stderr as
`linux-v4/10000-ivm-resumed.csv` and `linux-v4/10000-ivm-resumed.log`,
run `python3 -B summarize.py linux-v4 3 10000 > linux-v4/summary.csv`.
The checker reports an interrupted control explicitly and validates
only the available prefix. An absent phase has no timing.
