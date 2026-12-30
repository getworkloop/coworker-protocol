# Immutable RBel blocks

Local CPU prototype for one trusted process. The scheduler uses [the block store](../../coworkers/rbel-bootstrap/scheduling/store.rs) and `tree.rbel.md`. From this directory with Python 3, Git and rustc on PATH:

```sh
sh build.sh
out/tree test
python3 sweep.py 1000 10000 100000 1000000
python3 summarize.py
```

The build extracts the bootstrap and bundled sources from
`275cb503295a07a332e603de6f10b568638f8e41` into ignored `out/`.
This includes the purity gate and long keep batching fixes. The commit
must exist locally. It uses the bootstrap's optimized rlib build without
PGO or scheduling. To relink just the harness run `sh link.sh`.
Measured on Darwin arm64, rustc 1.95.0. The RSS probe assumes 64-bit
Darwin or Linux. Use the listed sizes. Each runs alone in a new child,
with a 480 s timeout and a 1 GiB peak RSS check after each batch and
verification. Logs are progress checkpoints, with no restartable state.
A failed run leaves a partial CSV. Successful reruns overwrite local results.

## Interface and lifetime

Create one `store::Store::new()` and call `store.bind(&mut host)` before
loading the tree document on each worker. The crate name here is `host`.
Keep each RBelHost on its original thread. Publish the returned text
handle together with a strong reference to the store. The benchmark
passes new handles over channels and retains older ones concurrently.

```sh
out/tree '(set old (bt/bt-put nil "a" "one"))' \
  '(set newer (bt/bt-put old "a" "two"))' \
  '(bt/bt-get old "a")' '(bt/bt-prefix newer "a" 16)' \
  '(bt/bt-range newer "a" "b" 16)' '(bt/bt-delete newer "a")'
```

* Nonempty text keys and values. Nil means missing, empty root, or open
  range bound. Ranges include the lower bound and exclude the upper.
  Use small pages. Very long shared prefixes and large pages can hit
  evaluator recursion limits. Bulk callers supply sorted unique rows.
  The harness generates them in order and verifies all rows afterward.
  Ordinary puts handle duplicates. Deletion prunes empty children, leaves
  underfull nodes and can copy a path on a miss.
* `append` seals a finite acyclic proper list or text into private bytes.
  `read` reconstructs fresh pairs for only the touched block. The 1 MiB
  encoded size and depth 64 checks do not protect the host against hostile
  cyclic inputs or huge materializations. Opaque tokens are local to one
  arena, guessable and unsuitable as authorization. A separate typed
  Rust API takes ownership of a byte vector and returns shared immutable
  `Arc<[u8]>` reads. Its tokens cannot enter the list decoder.
* A single read/write lock protects the block vector. Readers clone an
  Arc under the lock and decode after release. No per-job restoration,
  full-tree transfer, shared mutable evaluator cells or per-worker index.
  Dropping one snapshot releases its pin, **no individual blocks**.
  Dropping the last store owner releases the arena. A retained byte Arc
  keeps just that allocation alive. The test checks this via Weak and
  pointer identity, plus mutation of both original and decoded pairs.
  Continuous writes need reclamation before long-running use. No disk,
  replication, permission checks or subscription policy in this layer.

## Measurement

Raw CSV and load/checkpoint logs live in `raw/`. Load averages cover
the whole machine, including concurrent unrelated work. Interpret as
single runs under contention. No comparison to an end-to-end Metal demo
is implied. The coordinated scheduler harness owns those measurements.

* Sorted UUID-shaped composite keys use a monotonic 8-hex leading field,
  deterministic mixed suffix and event component. Values are 9 bytes.
  Timed bulk includes submitting prebuilt 256-row batches, RBel packing,
  serialization and final root creation. Data generation, worker startup,
  logging and full validation are separate. Verification walks every leaf
  in RBel and checks every key, value and ordinal in Rust. The validation
  row includes its RSS checkpoint log.
* Per size, 24 deterministic probes on the base snapshot each read a hit
  and a 16-row page, insert a gap key, replace the adjacent original key
  on that branch and remove the replacement. Timers include the host call,
  argument conversion and touched-block decoding. Checks and printing
  are outside. All replaced roots are checked again after the loop.
  The separate test uses a reference map, absent and repeated keys,
  boundary cases, forks and deletion to empty.
* Pin measurements average 4,096 Arc clones into preallocated storage
  per sample. They exclude creation of the first pin and destruction.
  Two separate worker threads each run 12 reads against the pinned base
  while the writer publishes one replacement. Each then checks both
  versions in the same evaluator. Reader CSV rates use summed service
  time. The log gives combined wall time including publication, version
  checks and teardown. Each reader row records final arena size.
* Bytes count encoded payloads at the store boundary, excluding allocator,
  evaluator and lock overhead. RSS is process high water through full
  validation before starting reader threads. The summary uses nearest
  rank p95 and total operations divided by summed timed seconds.
