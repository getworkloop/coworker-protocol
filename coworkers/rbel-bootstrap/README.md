# RBel CLI

This directory contains the Rust bootstrap and host operations for the RBel command line. The repository entry point is [`coworkers/bin/rbel`](../bin/rbel). See [INTENT.md](INTENT.md) for the CLI’s responsibilities and the [RBel language draft](../../areas/rbel/rbel.rbel.md) for language behavior.

The [RBel Hello World project](../../archive/rbel-hello-world/README.md) defines the first milestone.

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

### Execution policy (work in progress)

`RBEL_EXECUTION_MODE=auto` is the default. `optimized` stops when a covered
fast path declines or an attached compiled plan's dependency revision changes;
`reference` bypasses covered compiled plans and the public planner. The mode
is applied after startup while a workload form is evaluated, including document
forms and REPL submissions. `RBEL_AOT_DISABLE` retains its existing behavior;
combining it with `optimized` is rejected. Invalid mode values are rejected.
`--benchmark` applies the selected mode after its setup document, before timed
examples. The separate host-text benchmark supports only `auto`.

Current coverage is incomplete. Generated plans that unconditionally run for
their supported arity, nonnegative-whole `+` with each operand and sum at most
4096, `=` on nil, symbols, and characters, bounded proper-prefix `append`, and
`list` specializations, and the
separately certified short-circuit `and` path are checked for fallback. The
private `case` shortcut is checked for its bounded, local-symbol-key forms. The
public planner is bypassed in reference mode, and its one-argument `quote`
forms are checked for a decline in optimized mode. Quoted REPL examples also
use a constant-result shortcut, checked in optimized mode and bypassed in
reference mode. The public-library bridge is bypassed in reference mode; its
single-argument `no` calls are checked in optimized mode. Bounded REPL field
bindings, fixed quasiquote, image-let, and
argument/operator futures are checked when their recognized shapes hit a
dependency, binding, or depth guard; those shortcuts are bypassed in reference
mode. Other specialized compiled plans and the accumulator shortcut are
bypassed in reference mode, but their declines are not checked. Native primitives and
prepared VM templates are not disabled or checked. Do not interpret a
successful optimized run as checking those paths.

Run `rbel --optimization-inventory` to list the generated routines in this
build, their supported arities, shared dependency guards, checked shortcut
shapes, and known exclusions. Per-routine source and additional guards live in
the [compiler](compile_bel.py) and [attachment policy](aot.rs).
The checked `+` specialization requires valid nonnegative real whole values
with unit denominators and zero imaginary parts, the canonical PRS image,
trusted bundled dependencies, and the original `i1` unit binding.
The checked `append` input has 2–128 arguments, with each non-final argument a
proper list of at most 512 cells; the final tail is unrestricted. A scan-budget
decline is diagnosed while the certified plan's compiler dependencies remain
current; changed dependencies and malformed or larger prefixes are unchecked.

An embedded Rust `RbelHost` can call `set_execution_mode` after initialization.
For the experimental Python Wasm host this is available on a host created with
`reuse_evaluator=True`. The Wasm ABI exposes `rbel_set_execution_mode` for the
reusable session and `spike_host_set_execution_mode` for a stateful spike host;
both accept 0 (auto), 1 (optimized), or 2 (reference), and return -1 for an
invalid or unavailable setting. `rbel_get_execution_mode` reports the reusable
session's setting. Fresh document evaluators are independent; replacing a reused
session through the document-text API carries its mode after document setup.

Pass `--target wasm32-wasip1` after the output path to build for Wasm. The
image generator runs on the build host.

### Build a profile-guided native executable

From the repository root, run the following command with your desired output path.

```sh
nix develop .#pgo --command sh coworkers/rbel-bootstrap/build.sh /path/to/rbel --native-pgo
```

This builds for the Rust compiler's host. The repository supplies the PGO shell on
Apple Silicon macOS and x86-64 Linux. It includes the LLVM profile tool matching
the pinned Rust compiler. The build generates the startup images once, runs each
of the two frozen training documents three times, then compiles the final executable
with the merged profile. Rebuild to retrain after changing the VM or its Bel sources.
For a cached launcher build using the same mode, enter the PGO shell and set
`RBEL_BUILD_MODE=pgo` when starting RBel or the host that launches it:

```sh
nix develop .#pgo --command env RBEL_BUILD_MODE=pgo ./coworkers/bin/rbel --eval t
```

The launcher uses a separate cache key that includes the training inputs and, for
non-Nix toolchains, the profile-tool version. The first build trains and compiles; subsequent launches reuse it.
The default launcher mode remains `standard`. For a long-lived production service,
select `pgo` explicitly and build or warm the launcher cache before serving work;
the first invocation includes profile training and compilation. PGO trades a slower
cold build for faster execution after the cache is populated. Cache invalidation
requires another training build. In one local proposal-workflow comparison, cold
worker readiness took 67 seconds with PGO versus 38 seconds with standard; cached
readiness took about 1.26 seconds versus 1.63 seconds. These figures depend on the
machine and workload, and are not startup guarantees. See the
[proposal integration measurements](../../projects/abracadabra-latency/integration-measurements.md).

Use the standard build command for `--test`, additional Rust flags, and cross targets.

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

`./coworkers/bin/rbel --eval '(no nil)' "(atom '(a))"` prints `t` and `nil` on separate lines.

## Run a document

Use `rbel --eval-with <file> <expression> ...` to load a document’s code blocks and evaluate expressions in that environment.

Use `rbel <file>` to evaluate the document's code blocks in order in one Bel environment and print the results of its top-level expressions.

Every document starts with Bel, RBel, and the `std/` standard library available. No setup block is required. Use `(load "other.rbel.md")` to evaluate additional code in the caller's shared environment.

Use `rbel < areas/rbel/scratch.rbel.md` to run a Markdown document from stdin. Relative
loads start at the working directory. Use `rbel --eval` for raw Bel forms.

## Interactive REPL

The [REPL document](../../areas/rbel/repl.rbel.md) owns the session,
including editing, submission validation, fence state, and save commands.
The terminal adapter decodes input and performs redraws and file writes.

Run `rbel` without arguments in a terminal to open a scratch document with an
RBel example fence. Enter submits the current input. Shift+Enter inserts a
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
