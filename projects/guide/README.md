# Create local tasks and ask Guide about Echo

Guide delegates explicit task requests to Tasks. For questions, Guide uses Apple’s on-device language model. It can answer directly or ask
Docs for the [Echo manual](../echo/README.md) before answering. Docs reads
one fixed file. The question and model output cannot select a path or command.

## Try it

On a Mac with Apple Intelligence enabled and the model downloaded, build the
helper from the repository root using the system Swift compiler (tested on
macOS 27.2.1 with Swift 6.4.2). Then run the project in the development shell.

```sh
export RBEL_LOG="$PWD/projects/guide/.rbel.sqlite-v2"
export RBEL_MODEL="$(mktemp -d)/guide"
swiftc -parse-as-library projects/guide/model.swift -o "$RBEL_MODEL"
direnv exec . coworkers/bin/rbel run projects/guide
```

```lisp
(ask 'guide "What is the capital of France?")
(ask 'guide "How do I run the Echo demo in one terminal?")
(map (history) first)
```

Guide v2 adds Tasks. Use a fresh database and keep any v1 log separate.
In a fresh log expect `(console guide console docs guide)`. Each question
starts a new model session. History includes the full manual when Docs
replies. Use a new RBEL_LOG path to start over. Only run trusted projects
and executables. The log contains plaintext.

## Create a task

```lisp
(ask 'guide "Please create a task to buy milk")
(tasks)
```

Expect `"Created task: buy milk"` and `("buy milk")`. The Swift helper
recognizes an explicit “create a task” or “add a task” prefix, optionally
preceded by “please”. It removes a leading “to”, “called” or colon from
the title and preserves the remaining text. This path skips inference.
Use `(tasks)` to list titles in creation order. The list lives in RBEL_LOG.

For separate processes, run the same launcher with the roles `console`,
`docs`, `tasks` and `guide` in four terminals sharing the same log. Only the Guide
process needs RBEL_MODEL. Run the question test with
`direnv exec . python3 -B projects/guide/test.py`. Unset RBEL_MODEL to
run it with a deterministic fixture instead.

## Model and recovery

Guide passes a list of strings to the model host. For example, a reply
of `("task" "buy milk")` gives Tasks its title. The host converts between
these lists and JSON when it talks to the executable.

The host starts the absolute executable in RBEL_MODEL for each call. It
passes a JSON array on stdin containing the question and optionally the
manual. The executable returns `["answer", text]` or, on the first call
only, `["docs"]` or `["task", title]`. Guide records the first valid choice
under the original message reference before it delegates. A restarted
Guide reuses that choice. A Docs follow-up can repeat inference.

Tasks reads the saved choice and inserts the title under the same message
reference in a separate collection. SQLite enforces one row per collection
and key. A retry returns the stored title even if the first process died
before posting its reply. Submitting a new message creates a new task,
even with the same title. This guarantee applies to the local database.
An external service would need its own deduplication or reconciliation.

Run `direnv exec . python3 -B projects/guide/test_tasks.py` with the helper
above or unset RBEL_MODEL for a fixture. The test kills Tasks after the
write and before its reply, kills Guide, then restarts both without a
model. It checks for one task and one reply from each worker before
submitting the same text again as a new request.

## Measure task creation

From the repository root in the development shell, build the same host
as the launcher and run the benchmark.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
python3 projects/guide/bench_tasks.py
```

Both executables load the Guide document in this checkout. Use builds
that accept plain lists for model calls. Save the first executable before
rebuilding and pass both paths to `bench_tasks.py --runs 6 BEFORE AFTER`.
The benchmark alternates their order, starts each run with a fresh
database and uses a fixed task response so it works without Apple
Intelligence.

The first request includes process startup. The second runs in the same
process. The last measurement repeats the four log appends from the second
request with the decoded values already in memory. It includes packing,
JSON encoding and SQLite writes. The benchmark checks both receipts, both
tasks and byte-for-byte agreement of the log entries across runs and builds.
It discards the database after each run.
