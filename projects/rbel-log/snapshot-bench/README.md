# Disposable launch-v4 snapshot experiment

This opt-in prototype tests a prebuilt snapshot plus ten new log entries. The SQLite log remains authoritative. Keep the cache directory private to one trusted graph and release. It contains recoverable graph data and its authentication key. Anyone who can replace both can forge a cache. Never accept a key with an imported snapshot. The format assumes append-only log writes and a new graph revision whenever setup or grants change.

Build on macOS with the Rust development environment and Deno 2.9.7. Start at the checkout root.

```sh
ulimit -Ss 61440
(cd projects/rbel-log && cargo build --locked --config 'profile.dev.package.rbel-host.opt-level=3')
python3 projects/rbel-log/test_snapshot.py
python3 projects/rbel-log/test.py
for t in test_recovery test_chat test_assistant; do deno run --cached-only -A projects/teamworkloop/io.ts "$t" || exit 1; done
deno run --cached-only -A projects/teamworkloop/test_threads.ts
```

For the benchmark set WORKLOADS to the absolute directory containing the profiler's synthetic 913.sqlite, 1600.sqlite and 1826.sqlite. The directory must contain synthetic fixtures only. Use a fresh staging folder. Run the following in Bash from the checkout root.

```sh
stage=$(mktemp -d)
cp projects/rbel-log/snapshot-bench/* "$stage/"
ln -s "$PWD/projects/rbel-log/target/debug/rbel-log" "$stage/binary"
ln -s "$PWD/projects/teamworkloop" "$stage/app"
ln -s "$WORKLOADS" "$stage/workloads"
mkdir "$stage/deno-bin"
ln -s "$(command -v deno)" "$stage/deno-bin/deno"
cd "$stage"
source setup.sh
for n in 913 1600 1826; do
  python3 create.py "$n"
  bash measure.sh "$n"
done
bash compare.sh 913
bash compare.sh 1826
python3 history.py 913
python3 history.py 1826
for n in 913 1826; do
  RBEL_GRAPH_CACHE="$PWD/cache-$n" python3 host.py "workloads/$n.sqlite" binary "pair-$n" pairs "fallback-$n.log"
done
```

The builder replays a disposable prefix with no provider or external network access. RBEL_GRAPH_CACHE points to an absolute directory containing a 32-byte random key. Setting RBEL_BUILD_CACHE only during the build bypasses old state. After validating commits the host writes a temporary file, syncs it and renames it over the old state. The reported save duration covers prefix hashing, authentication and publication after encoding. The complete builder duration includes replay, encoding, recovery and shutdown. The prototype has no automatic refresh policy.

On a read, the native host authenticates the revision header, exact position, ordered prefix bytes and data with HMAC-SHA256 before decoding any graph values. Only data from commits is cached. The project reconstructs setup records and replays the tail before rebuilding sessions and queues. Missing, stale or invalid cache data triggers full replay. A corrupt log still fails normally. Omitting RBEL_GRAPH_CACHE restores ordinary startup. This feature only applies to the launch role. The worker never receives an external model command in these trials.

The harness times the loopback listener and checks the verified-cache marker. The join test measures a single Desktop reader followed by two overlapping readers, then reads as the other identities. Each client subscribes to read positions, stops and progress in Desktop order. Timing starts before the loopback connection and ends at `stops-ready`. Earlier measurements ending at `ready` omit part of the join. The harness compares all four stream digests against full replay forced by a truncated cache. Keep raw logs and digests in the private staging folder. Only share aggregate timings and match results.

The history probe runs one read-only catalog query (`catalog-read`) and one history query per conversation for a single identity over local pipes. This isolates the worker from Desktop delivery. The benchmark adapts the growth experiment’s loopback harness and uses the profiler’s synthetic workloads.

The pairs mode starts two different members together three times on one host. It compares every stream through ready with that member’s digest from the supplied full replay log. Use the control's log to compare builds. Each pair reports two elapsed times in seconds, in input order. Host startup is separate. The join budget is 30 seconds per connection. The diagnostic timeout is longer so that regressions remain measurable.

The post check sends one message on a disposable copy and reconnects to the same host. Both joins must finish in under 30 seconds. It checks the receipt, one additional message and the original log prefix.
