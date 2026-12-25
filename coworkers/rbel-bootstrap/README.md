# RBel CLI

This directory contains the Rust bootstrap and host operations for the RBel command line. The repository entry point is [`coworkers/bin/rbel`](../bin/rbel). See [INTENT.md](INTENT.md) for the CLI’s responsibilities and the [RBel language draft](../../areas/rbel/rbel.rbel.md) for language behavior.

The [RBel Hello World project](../../archive/rbel-hello-world/README.md) defines the first milestone.

## Who reviews changes

Add execution strategies in [planner/](planner/) and diagnostic counters in
[planner_stats.rs](planner_stats.rs) through the ordinary PR process.
Keep validity checks, execution and fallback in the VM. Changes to those
paths need review from `@getworkloop/production-controls`, even when a
planner rule uses them. For example, choosing a pair order in
`planner/pair.rs` is planner work. Changing how `tree_map.rs` executes
that order needs VM review.

## Build an optimized executable

Run `./coworkers/rbel-bootstrap/build.sh /path/to/rbel` in the development
shell. The build initializes Bel once and embeds its bindings for file and stdin
execution. The scratch evaluator and REPL start from a copy of those bindings
and run their own setup before the build saves their images. Each invocation
restores an independent evaluator with its own document context. Python 3
compiles supported bundled Bel routines. The runtime attaches them after
checking their source and dependencies and falls back to interpretation when
a dependency changes. The launcher caches this
executable and regenerates it when the build inputs change. [Maintaining the compiler source hashes](../../memos/rbel-compiler-source-hashes.md)

Pass `--target wasm32-wasip1` after the output path to build for Wasm. The
image generator runs on the build host.

### Run a behavior example

Add a named example to `areas/rbel/test-*.rbel.md`, like the
[character lookup cases](../../areas/rbel/test-character-lookup.rbel.md).
From the repository root, run the full suite or one exact name.

```sh
coworkers/bin/rbel test
coworkers/bin/rbel test '~@/areas/rbel/test-character-lookup.rbel.md#nested-aliased-character-lookup-reuses-row'
coworkers/bin/rbel test --list
coworkers/bin/rbel test --catalog
```

The runner reads the files on each invocation. New examples need no Rust
registration or rebuild. Each named example gets a fresh evaluator, and
each form needs an expectation. See the [CLI policy](../../areas/rbel/cli.rbel.md)
for custom directories and catalog output.

Use standalone examples for results, errors and effects a Bel program can
observe. Keep assertions about compiler plans, caches, host APIs and private
runtime state in Rust. When a native check needs a specific evaluator setup,
reuse the named example with `document::check_named_example`. For instance,
the [callback tests](../../areas/rbel/test-callbacks.rbel.md) also run with
compiler dependencies protected. Rebuild the native test binary after
editing an embedded fixture.

### Register a native test

After adding or renaming a Rust test, regenerate the named examples and
commit them alongside the Rust change. The full run compares the registered
targets with the compiled test list before running any checks.

```sh
coworkers/bin/rbel test --register-native > tmp/registry.md &&
  mv tmp/registry.md areas/rbel/test-native.rbel.md
coworkers/bin/rbel test if-skips-false-branch native-active-reference-examples-run-in-source-order
```

The repository launcher caches the native test executable. For an existing
build, set `RBEL_NATIVE_TESTS` to its path. Catalog and list commands only
read the documents. The runner passes exact names to one native process.

### Share startup images across builds

For related builds on one machine, set `RBEL_IMAGE_CACHE` to a private
directory outside the source tree or under ignored `tmp/`. For example,
these two builds share the host-generated images.

```sh
mkdir -p tmp/rbel-builds
(
  export RBEL_IMAGE_CACHE="$PWD/tmp/rbel-builds/images"
  coworkers/rbel-bootstrap/build.sh tmp/rbel-builds/tests --test
  coworkers/rbel-bootstrap/build.sh tmp/rbel-builds/interpreter.wasm --target wasm32-wasip1
)
```

Each build regenerates `compiled.rs` and checks its contents, the Rust and
bundled Bel sources, build scripts, lockfile, compiler identity, host builder
flags and AOT setting. Matching processes generate the router, library, eval
and REPL images once under a per-key lock. Each process uses private copies.
Missing or corrupt entries trigger regeneration. Build logs show
`Startup images: hit` or `Startup images: miss` with the input hash.

Every target still compiles and every native PGO build trains afresh.
Direct builds default to no image cache. Set `RBEL_IMAGE_CACHE=` for an
explicit cold build. Keep the cache local and discard it when the related
experiments finish and no builds are running.

### Profile-guided builds

Set `RBEL_BUILD_MODE` on the native RBel launcher to choose LLVM
profile-guided optimization (PGO) and the execution planner together.
An unset or empty value selects **combined**. Use **pgo** to disable
planning while keeping LLVM PGO. Direct host processes also enable the
planner by default. Set **baseline** or **pgo** to disable it at startup.

| Mode | LLVM PGO | Planner | Example |
| --- | --- | --- | --- |
| `baseline` | Off | Off | `RBEL_BUILD_MODE=baseline coworkers/bin/rbel --eval t` |
| `pgo` | On | Off | `RBEL_BUILD_MODE=pgo coworkers/bin/rbel --eval t` |
| `planner` | Off | On | `RBEL_BUILD_MODE=planner coworkers/bin/rbel --eval t` |
| `combined` | On | On | `RBEL_BUILD_MODE=combined coworkers/bin/rbel --eval t` |

The launcher accepts `no-pgo` as an alias for `baseline`. It caches two
executables. Each reads the planner setting at runtime. PGO training
always runs with the planner off so cache fill order cannot change the
training workload. The normal development shell includes the matching
LLVM profile tool.

The [training script](pgo/train.sh) verifies [checksums](pgo/SHA256SUMS)
before building. It runs the [general examples](pgo/training.rbel.md)
and [short operations](pgo/training-zero-nano.rbel.md) three times each.
The [text workload](pgo/training-text.rbel.md) repeats the same one-character
file read 200 times. Each read should return `T`. These repetitions supply
the compiler with a profile of operations to optimize.

The first native planner decision covers repeated membership checks in a
guarded, read-only `some` traversal over symbol rows. After 128 symbol
visits it can index the first captured membership list on the next probe.
The index lives only for that traversal. If construction declines, the
current probe continues scanning and later probes skip index construction.
If the scan itself exceeds its bounds, ordinary evaluation takes over. The [execution planner project](../../areas/rbel/performance/projects/execution-planner/INTENT.md)
includes RBel examples and a four-mode benchmark.

The matrix applies to native executables built by the launcher. A supplied
binary keeps its own compiler settings. Rust tests, libraries and cross builds retain their existing
build settings. Setting the planner mode cannot add PGO to those targets.
For manual native builds, `build.sh OUTPUT --pgo` and `--no-pgo` choose
the compiler setting. Set `RBEL_BUILD_MODE` when running that binary to
choose the planner setting.

The same mode applies to [`rbel run PROJECT`](../../projects/rbel-log/README.md#run-a-conversation-project).
The launcher builds the project host separately and trains it on the same
documents as this CLI.

PGO trades a slower cold build for faster execution after the cache is populated.
In one local proposal-workflow comparison, cold worker readiness took 67 seconds
with PGO versus 38 seconds without PGO. Cached readiness took about 1.26 seconds
versus 1.63 seconds. Results depend on the machine and workload. See the
[proposal integration measurements](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/abracadabra-latency/integration-measurements.md).

## Profile selected Bel functions

Set `RBEL_FUNCTION_PROFILE` to a new output path and `RBEL_PROFILE_NAMES` to a
comma-separated list of global function names. For example, this checks a
synthetic Codex initialization response using the RBel fallback reader:

```sh
RBEL_FUNCTION_PROFILE=/tmp/rbel-functions.tsv \
RBEL_PROFILE_NAMES=std/json/decode,std/json/reader/node,std/json/reader/node-value,std/json/reader/check-schema,record/get \
  ./coworkers/bin/rbel --eval-with areas/cwr/adapters/codex-function-trace-check.rbel.md '(trace-check/decode slow-json/decode)'
```

Choose a new filename for each process. The runtime refuses to overwrite an
existing file and uses owner-only permissions in native Unix builds. It records the selected
function names, counts and timings; it does not record arguments, results or
error contents. Names are resolved once at the beginning of each evaluation;
rebinding a function during that evaluation can make calls unobservable. Select
at most 32 names, each at most 96 characters, using letters, digits and the
symbols `_-/?!*+<>=.`. Only resolved ordinary global functions are profiled.
The file is created when at least one selected name resolves.

Use one evaluator thread per profile file. To exercise the profiler's focused
checks after building an executable, run:

```sh
RBEL_PROFILE_TEST_BINARY=/path/to/rbel python3 coworkers/rbel-bootstrap/test_function_profile.py
```

Each `evaluation` begin row lists the resolved functions; its matching end row
contains elapsed nanoseconds and diagnostic flags. A begin without an end is
still running or was interrupted. `function` rows for that evaluation contain
the name, starts, completions, inclusive nanoseconds and nanoseconds excluding
other *selected* functions. Inclusive times overlap for recursive calls; do not
sum them. The elapsed and function times are wall time and can include waits.
If `inconsistent=true`, the profile has pending or crossed calls, was truncated,
or its exclusive totals exceeded the evaluation time; do not use its timing
attribution. A false value does not prove that every return was matched
correctly. Check call counts and use a known workload before drawing conclusions.

Profiling chooses the reference entry and declines compiled user-function
regions and callback specializations so calls can be observed. It can therefore
change the execution path and timing, including for functions that were not
selected. Compare with an
unprofiled run, and do not use these numbers as a benchmark of optimized
execution. The observer matches continuation and result-stack identities; its
weak references can also affect ownership-sensitive optimizations. Non-local
exits may leave calls pending. The trace records at most 4,096 simultaneous
selected calls and 65,536 evaluations, and flags either limit. It is a diagnostic
aid, not a complete call trace or a guarantee of attribution.

## Rust host experiment

Build the Rust library with `sh coworkers/rbel-bootstrap/build.sh /tmp/librbel_host.rlib --crate-type lib --crate-name rbel_host`. Compile `host_example.rs` using `rustc --edition=2021 coworkers/rbel-bootstrap/host_example.rs --extern rbel_host=/tmp/librbel_host.rlib -o /tmp/rbel-host-example`, then run `/tmp/rbel-host-example`. The experimental API binds JSON request/response callbacks to a fresh evaluator; the Rust HTTP example and Python Wasm bridge are documented in the Python integration plan.

## Read a Bel form

From the repository development shell, pass one Bel form to the launcher.

```sh
./coworkers/bin/rbel --read '(join \a nil)'
```

This prints the parsed form as `(join \a nil)`. The command uses the same reader as documents and the REPL. Bel prints the parsed form without evaluating it.

## Bel evaluator probe

```sh
./coworkers/bin/rbel --eval t nil '\a'
```

The launcher loads the checked-in `bel` function once and passes each parsed expression to it. The checked-in evaluator handles literals, quotation, and calls to the initially loaded `no` and `atom` definitions. The checked-in call path handles global lookup and argument binding. The bootstrap supplies a small set of host bridges for primitives, error reporting, quotation, and short-circuit conjunction. Use `--read` to inspect forms without evaluating them.

`./coworkers/bin/rbel --eval '(not nil)' "(atom '(a))"` prints `t` and `nil` on separate lines.

## Run a document

Use `rbel --eval-with <file> <expression> ...` to load a document’s code blocks and evaluate expressions in that environment.

Use `rbel <file>` to evaluate the document's code blocks in order in one Bel environment and print the results of its top-level expressions.

Every document starts with Bel, RBel, and the `std/` standard library available. No setup block is required. Use `(require "other.rbel.md")` to evaluate a dependency once per interpreter. Use `(bel/load "other.rbel.md")` to evaluate it again.

Use `rbel < areas/rbel/scratch.rbel.md` to read a Markdown document from
stdin. This [scratch document](../../areas/rbel/scratch.rbel.md) contains
an empty code block, so expect no output. Relative loads start at the
working directory. Use `rbel --eval` for raw Bel forms.

## Interactive REPL

The [REPL document](../../areas/rbel/repl.rbel.md) owns the session,
including editing, submission validation, fence state, and save commands.
The terminal adapter decodes input and performs redraws and file writes.

The [REPL starter](../../areas/rbel/repl-start.rbel.md) opens an example
fence and deliberately leaves it open. Run `rbel` without arguments in
a terminal to enter your first expression inside that fence. Enter submits the current input. Shift+Enter inserts a
newline when the terminal forwards modified keys. Ctrl+J also inserts a
newline. Bracketed paste stays editable until you press Enter.
In tmux, forwarding Shift+Enter requires support in the outer terminal and
the tmux server's `extended-keys` option.

Examples with an expectation are checked. Examples without one get a generated
`=>` result. Close the fence to enter Markdown, then open an RBel code or
example fence to continue evaluating in the same session.

Press Esc and enter `:w notes.rbel.md` to save submitted text and results.
`:w` saves to the same path again. Use Ctrl+D or Esc followed by `:q` to exit.

Press Esc and enter `:clear` to clear the screen and redraw the current prompt.

The editable view scrolls to keep the end of long input visible; the full
input is submitted and saved. Resizing is reflected on the next edit. The
adapter measures Unicode grapheme clusters, though terminals that use different
character-width rules can still redraw some characters imperfectly. On resize,
tmux may move part of the previous input into scrollback before the REPL can
redraw it; subsequent edits do not add more copies.

[Scheduling for Rust hosts](scheduling/README.md) shows how to pause an evaluation and run an independent request.
