# Follow an RBel log

Run these commands from the repository root in the development shell
(`nix develop`). The host embeds [the RBel library](log.rbel.md) and binds
the selected local SQLite file to the capability named `"log"`.

```sh
cd projects/rbel-log
cargo build --locked
python3 test.py
target/debug/rbel-log demo.sqlite follow.rbel.md
```

In a second terminal in the same directory, run
`target/debug/rbel-log demo.sqlite write.rbel.md`. On a fresh file the
writer prints `1` and the waiting reader prints `(1 (message "hello"))`.
Repeat the write to see `stale`. Repeat the read to replay the greeting.

See the [Echo latency measurements and reproduction steps](PROFILE.md).

## Pass data to a host capability

Use [`bind_value`](../../coworkers/rbel-bootstrap/native.rs) when the host
and RBel own both ends. The [private reader and writer](../../coworkers/rbel-bootstrap/wire.rs) take
RBel values directly. For example, `(rbel/capability "write-call" '("ready"))`
returns the text `"(ready)"`. The reader treats the operation as data.

Use JSON and JSON Schema where a file or external service requires them.
The SQLite log still stores the same encoded entries. The host passes
each entry to SQLite without wrapping the storage call in JSON. The
graph CLI converts a result to JSON when the caller asks for JSON.
See the [store protocol](../teamworkloop/rbel-protocol.md#talk-directly-to-the-store)
for the empty list and empty text conventions.

## Run a conversation project

From the repository root in the development shell, try
`coworkers/bin/rbel run projects/echo`. See [Echo](../echo/README.md)
for a session transcript and instructions for adding a coworker.

The first launch builds the host with profile-guided optimization (PGO).
It trains on the [standard RBel benchmarks](../../coworkers/rbel-bootstrap/pgo/train.sh)
before opening your project. The build can take several minutes. To skip
training, run `RBEL_BUILD_MODE=no-pgo coworkers/bin/rbel run projects/echo`.
The launcher caches the two builds separately and shares each across projects.
Editing project code takes effect on the next launch without retraining.

For a direct comparison, run `projects/rbel-log/build.sh OUTPUT --pgo` or
`projects/rbel-log/build.sh OUTPUT --no-pgo` in the development shell.
Both build the same native host. A plain `cargo build` skips training.

The launcher changes to the project directory and loads the codec, graph
adapter, [local runner](runner.rbel.md), and the project's `cwr.rbel.md`.
It calls `(project/open)` before accepting input. With `rbel run PROJECT ROLE`
it passes the role as a symbol to `project/open`. The project decides whether
to return to the prompt or keep processing work. A terminal opens the
document REPL. Piped input accepts one expression per line and exits on
the first error. The project has the full authority of the local user.
Use a dedicated SQLite file for each trusted project.

## Scheduled project reader

`rbel-log --project-reader DIR DATABASE [ROLE]` opens an existing SQLite
log read-only, calls the trusted project's `project/open-reader` once,
then runs `(project/read-turn)` with the RBel turn API. The handler reads
one data request from stdin and returns `t` to continue. EOF ends the
reader. The scheduler yields after 32,768 outer dispatches. That budget
does not limit the wall time of individual callbacks or blocking I/O.
The project owns the snapshot boundary, access checks and reply order.
Use trusted documents only. SQLite read-only mode is not a sandbox.

## Using the log

- `(log/append "log" 0 'hello)` commits only if the current position is zero.
  Save the returned position. On `stale`, check what changed before retrying.
- `(log/read "log" 1)` returns the next pair of position and value, or nil.
  A stored nil still has a position.
- `(log/follow "log" 1)` waits for the next pair. The caller saves its own
  cursor and decides when to advance it. A lost acknowledgement requires
  checking the log before attempting another append.

Only run trusted documents against a dedicated local file. No network
service or CWR is required.

## Known limitations

- **Character encoding.** Use Unicode scalar values in characters and strings.
  RBel can represent isolated surrogate code points such as U+D800. The JSON
  encoder rejects them before append. Store their integer code points if needed.

- **Blocking reads.** At the end of the log, `log/follow` blocks the calling
  evaluator until a record arrives. The [native host](src/main.rs) waits
  20 ms between SQLite checks. If the evaluator also needs to handle other
  work, run the follower in a separate process or use `log/read`, which
  returns nil when caught up.
- **Large integer literals.** Writing `9007199254740993` directly in RBel
  source hit the bootstrap evaluator’s depth limit during testing. Use
  `(rbel/integer/from-text "9007199254740993")` instead. The
  [round-trip test](test.py) verifies that the log preserves that value
  without loss of precision.

## Sample slow operations

For a managed native process, pre-create a private regular file and set
`RBEL_TIMING_LOG` to its absolute path before launch. Leave it unset for
ordinary use. The benchmark command skips installation. For example, from
this directory with a built host and a fresh database, run

```sh
dir=$(mktemp -d)
touch "$dir/workload.log"
RBEL_TIMING_LOG="$dir/workload.log" target/debug/rbel-log "$dir/demo.sqlite" write.rbel.md
cat "$dir/workload.log"
```

Each JSON line contains a fixed schema and event, random process ID (run),
sequence number, stage, completion time in Unix milliseconds and elapsed
milliseconds. No expressions, arguments, results, paths or errors are recorded.
A stage finishing can include an error. The timings overlap.

* `evaluate` measures synchronous evaluate_bel calls, including host waits and startup.
* `format` measures the host result printer.
* `order_dispatch` measures a fast_library ordering attempt including guards.
  This can include nonintegers. A later interpreted fallback lies outside this span.
* `history_read` measures one SQLite next-row lookup, excluding the follow sleep.

Per stage, the first operation under 10 ms opens a 60-second cooldown.
Operations of 10 ms or more have an independent 5-second cooldown.
Use these samples to investigate individual delays. Counts and percentiles
do not represent the full population. A background writer drains a 64-entry
queue. Setup failure, overload, write failure or exit can lose samples.
Rotate the file at restart. Unset the variable and restart to disable.

### Profile a Desktop replay

On Linux, build the host as above. Use a private offline SQLite backup
and the role and member already present in the fixture.

    RBEL_PLANNER_STATS=1 python3 ../teamworkloop/bench_replay.py BACKUP ROLE MEMBER

The benchmark starts the writer and pinned reader against a disposable
copy. It times the store portion of a full Desktop load after startup,
including one isolated foreground send, and hashes catalog and ordered
history together. It never starts an assistant or opens a network listener.
Compare the digest only on the same fixture. RSS sums the processes at the
end of replay. It is neither peak memory nor unique physical memory.
The opt-in counters include startup. Scan cells count version walks before
selection, probe cells include any unindexed suffix after selection.
