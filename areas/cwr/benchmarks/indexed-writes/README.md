# Where an ordinary CWR write spends work

The benchmark starts on the combined #851 and #858 integration
`07c77cccfbdac2600aa2059020cbcd7ab8164c9b` before incremental view
maintenance. Its reader is `473e582d9ef5d1c988baa81f77a35a795dff1969`
(the #857 change merged as `78a3cc9e7c74f90d8f31dcb44389ec0e187f1dc1`).
The integrated tips include `bc654c6c8cf4d6f06a6855a9351785cecdf80f5f`
and `f88c4f115d79ee594eb8609aafbd51507461aff1`. I reviewed the
remaining-count driver at 894029c7 and the
ongoing paired CSVs as leads. Their 80.7–81.4 s parent times predate
subscription. They include different contention and use a trusted seed
writer, so they are excluded from the comparisons below.

## Paired writes

Two six-task processes per plan ran in original, final, final, original
order with the execution planner on. Use `bench --links --index` below
in that order to reproduce pair-1.csv and pair-2.csv. These figures
are medians / maxima in milliseconds. Include the first cycle because
its removal position differs. The earlier single-process indexed.csv
runs were more sensitive to changes in contention.

| Phase | Samples per plan | Original | Final |
|---|---:|---:|---:|
| Setup | 2 | 7699 / 8454 | 7898 / 8360 |
| Parent with seven links | 2 | 450 / 472 | 387 / 432 |
| Insert three rows | 4 | 1619 / 1887 | 1169 / 1558 |
| Append one child | 2 | 576 / 602 | 604 / 747 |
| Edit summary | 8 | 427 / 518 | 250 / 406 |
| Change status | 8 | 486 / 591 | 329 / 637 |
| Restore | 8 | 512 / 595 | 294 / 551 |

Summary edits and status changes took 42% and 32% less median time.
The append median and slowest status change got worse. The sample is
small, so the update gains do not establish a general write speedup.

In the initial original-plan controls the median three-row batch took
246 ms for scalar-only, 713 ms with relationships and 774 ms after
adding the secondary key. The last two use identical relationship
validation. The corresponding final controls were 414, 1085 and
1747 ms under heavier load. These separate processes are descriptive,
not additive cost estimates. On the original data plan with baseline
vs planner execution the indexed batch medians were 842 vs 774 ms
and status changes 287 vs 258 ms. On the final plan they were 1131
vs 1747 ms and 344 vs 361 ms. No consistent execution-mode advantage
is established for ordinary writes.

At 32 rows the final 16-row batch medians were 6152 ms with one
assigned task and 6134 ms with all 32 assigned. Key changes were
403 vs 276 ms. Repeated changes hit the head after the initial cycle.
The isolated head/tail trial below separates position from cardinality.

## Workload and correctness

The [driver](../../benchmark_writes.py) reuses the planning example's
UUID allocation, pins, graph factory, team, relationships, fields and
grants. The generated schema has no derived fields. It uses ordinary
session writes with the write-entities grant and audience checks.
The task memo's separate role-protected mutation API forbids direct
batch writes, so this fixture uses the general entity contract. It
does not time Sam's completion contract or optional revision addresses.
No query, listener, subscription or projection runs during a measurement.

The scalar control stores identical payloads without relationship
declarations. The relationship arm adds project/backlog, manager,
assignee and reviewer with their normal target validation and reverse
indexes. The indexed arm adds only (assignee, status). Lee writes one
project and its full ordered backlog, then inserts N children in batches
and one additional child with a predeclared link. A cycle edits the
summary, moves the first task from assigned to done and restores it.
The initial move can be deep. Restores prepend, so later cycles remove
the head. The driver checks prior and current posting order, checkpoint
increments and the final row. Rows within a batch apply last to first
and prepend. The standalone test also covers equal UUID branch digits,
moving a relationship, stable posting identity and middle removal.

CSV timings use consecutive Python monotonic stderr receipts. Setup
includes process and schema initialization. Batch preparation, setup
and final verification are excluded from write timings. Restore includes
saving a checkpoint pointer. Measurements share the Mac with the earlier
1k/10k jobs and builds. Load snapshots are in load.txt. Samples in one
process share a graph. Maxima are observed tails, not population p99s.
Separate traces include setup and oracle calls. Only complete profiles
with no crossings or pending calls are included.

## Reproduce

Use the repository root, Apple silicon macOS 27.2.1, Python 3.15.2, rustc 1.100.0
(0ef1bc386059596dada8fb65b50425aab2ea637a), LLVM 23.1.5. Set
`RBEL_BUILD_MODE=planner` before building for optimized non-PGO.
The driver sets the selected runtime mode for each child. The original
driver commit is `6e3525c1d711f71ebd41a7a71dbe6ba503eb260d`.
The first CWR plan is `439cb2cb22debcf28ee67095ce5be8813ac7945b`
(directory planned). The final CWR runtime is
`474908503b3f28f8d6c03fa4616db94e9ea7700d` (directory final).
The corresponding executable hashes are recorded in each directory.
Use the latest drivers with the corresponding
runtime checkout or set RBEL to that checkout's cached executable.
The embedded runtime source hash is updated with each plan to preserve
the same startup optimization eligibility.

```sh
export RBEL_BUILD_MODE=planner
coworkers/bin/rbel --eval '1'
bench() { python3 areas/cwr/benchmark_writes.py --size 6 --batch 3 --runs 4 "$@"; }
bench
bench --links
bench --links --index
bench --links --index --mode baseline
bench --links --index --hot 1 --batch 1
bench --links --index --backlog 1000 --runs 2
for hot in 1 32; do bench --size 32 --hot "$hot" --batch 16 --links --index; done
RBEL_PLANNER_STATS=1 RBEL_FUNCTION_PROFILE="$(mktemp -d)/calls.tsv" \
RBEL_PROFILE_NAMES=cwr/index--changes,cwr/indexed-reference?,record/with-entry,cwr/row-definition,cwr/key-path \
python3 areas/cwr/benchmark_writes.py --links --index --size 2 --runs 1
python3 areas/cwr/benchmarks/indexed-writes/summarize.py
coworkers/bin/rbel test --dir areas/cwr live-composite entity-append entity-registration posting-checkpoints
coworkers/bin/rbel test --dir areas/cwp/memos task-entity
```

For the isolated membership trial the Python harness extracts the
private tree operations from the specified source. It constructs an
exact ordered UUID posting once and repeatedly removes the first or
last member from that same initial state. It checks both results and the
prior tree outside timing. These numbers omit graph validation, path
construction, delivery and storage. Probe runs count member comparisons
by adding a side effect and are excluded from timing. The capture-only
arm extracts the old filter unchanged and moves its predicate creation
into a helper whose sole argument is the reference.

```sh
base=$(mktemp)
git show 07c77ccc:areas/cwr/runtime.rbel.md >"$base"
post() { python3 areas/cwr/benchmark_posting.py "$@"; }
post --runtime "$base"
post --runtime "$base" --runs 1 --probe
post
post --runs 1 --probe
for mode in baseline planner; do
  post --mode "$mode" --sizes 1000 --runs 3 --runtime "$base" --capture-only
  post --mode "$mode" --sizes 1000 --runs 3
done
post --sizes 10000 --runs 2
```

The SQLite pair used the first plan on the same rbel-log executable
with and without graph-log/open. Each run uses a fresh local database.
The durable arm reopens it in a fresh graph and checks checkpoint, latest
row and ordered membership. Its verified marker includes that replay.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir /tmp/idx-host --config 'profile.dev.package.rbel-host.opt-level=3'
bench --host /tmp/idx-host/debug/rbel-log --size 3 --links --index --runs 3
bench --host /tmp/idx-host/debug/rbel-log --size 3 --links --index --runs 3 --durable
```

## What the posting trial separates

All membership trials used the same original CLI binary with the
selected private RBel function bodies loaded from source. Times are
median / maximum milliseconds, including four removals per position in
posting.csv and three in each capture and move file.

| 1,000 members | Head | Tail | Head / tail member comparisons |
|---|---:|---:|---:|
| Original inline full filter, planner | 21092 / 24235 | 22085 / 24844 | 1000 / 1000 |
| Same full filter, narrow capture, baseline | 45.0 / 111.8 | 41.0 / 49.8 | full / full |
| Same full filter, narrow capture, planner | 28.9 / 34.0 | 16.7 / 30.0 | full / full |
| Final CWR move, baseline | 6.8 / 15.6 | 12.7 / 32.1 | 1 / 1000 |
| Final CWR move, planner | 6.7 / 26.6 | 13.5 / 73.8 | 1 / 1000 |

The original 100-member medians were 24.4 and 22.0 ms. Counts rose
tenfold at 1,000 while elapsed time rose by roughly three orders of
magnitude. The capture-only change isolates the dominant effect without
removing any membership work. The CWR plan can additionally avoid the
whole tail when the head matches because a posting contains one entry
per owner. The first prototype walked and rebuilt the prefix in loops.
A 100-member tail took 331–447 ms in an exploratory run, so the final
version keeps a bulk filter for deeper removals. It still copies much
of a long list. A separate final sample in posting.csv (19.3 / 40.1 ms
head / tail medians) illustrates host variability.

The planner's keep capture guard examines the predicate environment
before a speculative full traversal. An inline closure in move--posting
can capture the tree. The helper scopes it to the requested ref.
This experiment measures the effect of changing the closure. It does
not count guard declines directly. The generic execution comparison
is the baseline/planner pair within each shape. The very large drop
between inline and narrow capture cannot be attributed to a new VM
or to reduced comparison counts. No scheduler or VM changes were made.

## CWR plan and costs

The existing writer already walks only new history prefixes, checks
typed rows with the complete batch available, and skips posting writes
when the two constructed paths compare equal. The original still
materializes two secondary paths and up to eight reverse paths on
a scalar edit. The new plan compares the actual keys before building
paths, retaining the old token when unchanged. UUID reverse targets
branch on four tail digits and compare the complete target at the leaf.
The final check preserves collisions. Each tree node uses a single
record/with-entry update. Index admission reuses one reference check
inside index--row. Grant checks, field validation, checkpoint ordering,
durable append before publication and historical pins stay in place.

The two-row trace includes one project, two inserts, one append and
three updates. Original to first prototype, indexed-reference? calls
fell from 34 to 27 and recursive record/with-entry calls from 727 to
571. Key-path calls stayed at 31 and row-definition at 14.
Index--changes had seven calls and 3.14 s vs 2.04 s inclusive profiled
time. Its timing includes observer overhead. The search planner stats
recorded zero candidate searches or probes. They do not measure every
execution specialization. The generic VM remains unchanged.

The separate 1,000-link parent cost 26.68 s originally and 24.28 s
with the first plan. Both trials inserted six children and appended one.
The parent still validates each UUID, checks membership and rebuilds
the persistent path for each distinct link. It has no assigned-work
posting. Its time cannot be explained by posting removal. A next CWR
experiment should bulk-build this membership structure on replacement
while preserving first-occurrence order, duplicates in history, and the
exact UUID check at each leaf. Appends should keep sharing the prior
structure. Neither the stable-key check nor the removal change solves
full parent construction.

The first-plan host pair had three-cycle medians of 180 vs 208 ms
for a scalar edit, 290 vs 288 ms for a key change and 300 vs 291 ms
to restore (memory vs SQLite). A single batch of three took 920 vs
1172 ms. The noise exceeds some differences. The experiment does not
establish an isolated SQLite latency, nor does the standalone CLI
measure any disk cost.

The 10,000-member final trial is incomplete. After a head marker at
11.6 ms the first tail removal exceeded 180 seconds. I stopped that
process to bound load before its oracle, so neither number counts as a
verified timing. No full 1k or 10k child graph was seeded in this pass.
The original concurrent IVM workloads were still seeding. The practical
large measurements here cover 1,000 actual ordered parent links and
1,000-member isolated removals. The two 32-row arms keep total records
and batch size identical. They vary initial assigned membership between
1 and 32 before the append. The six-row cold arm also varies batch size
and should not be used alone to infer posting-size effects.

## Paired execution-planner follow-up

Use [compare.py](compare.py) with independently built non-PGO
executables. It checks that both contain the exact original CWR source.
The execution planner branch starts from a different CWR runtime.
Apply only the verified runtime diff to an archive of the integrated
base before building, without changing either worktree. Use a new
results directory per pair. Inspect the planner counters on stderr
alongside the verified terminal markers.

```sh
work=$(mktemp -d)
git archive 07c77ccc | tar -x -C "$work"
git diff b0f29c68 "$verified" -- coworkers/rbel-bootstrap | (cd "$work" && git apply -)
(cd "$work" && coworkers/rbel-bootstrap/build.sh "$work/after" --no-pgo)
compare=areas/cwr/benchmarks/indexed-writes/compare.py
python3 "$compare" "$before" "$work/after" "$work/filter"
python3 "$compare" "$before" "$work/after" "$work/graph" --writes 1000
python3 "$compare" "$before" "$work/after" "$work/large" --writes 10000
```

Here `before` identifies the unmodified 07c77ccc executable and
`verified` identifies the independently verified RBel revision. The
two graph commands seed all children and may take substantial time.
Schedule the larger one separately after the first graph pair.
