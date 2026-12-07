# rbel language core, ABI2

Owner: Randall Bennett. Implementation and integration: Assistant, November 7,
2026. Design: Astra, requested at maximum reasoning effort. This is a draft
implementation above the numeric milestone, not a release. The preserved
[Astra design](astra-design.md) describes the agreed contract; this page records
implemented behavior, build paths, and deliberate refinements.

## Language behavior

- A named function with fixed arity can call itself in tail position by updating
  its parameters and branching to the start of its Wasm loop. Other tail calls,
  including mutual recursion, closures and `apply`, use a portable trampoline.
  Ordinary non-tail recursion has a configurable, recoverable bound.
- Unreachable pairs and closure environments are reclaimed by an iterative,
  nonmoving mark-and-sweep collector. Interned symbols have weak descriptors;
  reachable symbol identities remain stable. Pair cycles do not recurse in the
  collector. Configured heap, roots, symbols and invocation limits are explicit.
- `(try expression (catch name recovery))` catches a language error payload.
  Type, dynamic arity and resource errors use this path. Invalid syntax and
  statically known invalid calls are compilation errors, including dead branches.
  Diagnostics preserve the original file, containing-form line and function.
- `(fn args body...)` accepts fixed, dotted or all-rest parameters. Rest lists
  share their original tail. `(apply function a b tail)` prepends the evaluated
  arguments `a` and `b` to `tail`. A rest binding can receive a dotted tail.
  `(apply function)` calls the function with zero arguments. The primitives
  `join`, `id`, `car`, `cdr`, `type`, `nom`, `sym`, `xar`, and `xdr` fill
  omitted arguments with nil and reject extra arguments. Primitive functions
  and `apply` can be passed as values.
- `(xar pair value)` and `(xdr pair value)` replace the car or cdr of an
  existing pair and return the assigned value. Aliases see the change.
- `(let name initializer body...)` binds after evaluating its initializer in the
  enclosing scope. `(do expression...)` sequences expressions, returning the last
  result or nil. Functions and definitions accept multiple body expressions.
- `(module name)`, `(export name...)` and `(import "relative/path" as alias)`
  provide private definitions and qualified `alias/name` references. Bare imports
  retain the legacy combined namespace only between legacy units. Binding and
  global names are renamed hygienically; root entry order is preserved.
- Characters are Unicode scalar values. Literals accept actual UTF-8 and
  `\u{HEX}` scalar escapes outside strings. Existing string backslash behavior
  remains unchanged. `char-code` and `code-char` convert through exact integers;
  [utf8](../literate/utf8.rbel.md) provides explicit strict byte-list conversion.

The [executable language chapter](../literate/language-core.rbel.md) and
[module example](../literate/module-example.rbel.md) show the syntax. Numeric
syntax from the preceding milestone is retained: integers, fractions, decimals
and exponents are exact; the `f` suffix requests a finite binary64 value.

Files, processes, subscriptions and host connections still require explicit
close/cancel behavior in their owning APIs. GC has no finalizers and introduces
no new OS operations.

## Standalone Bel programs

A Bel program can evaluate top-level expressions, assign globals with `set`,
and redefine the operators that introduce functions and macros. Plain sources
can use an unaliased import such as `(import "bel.rbel.md")` to share this
environment. The rbel compiler emits a Wasm module containing those forms and
an evaluator written in rbel. On the first call, the module initializes each
dependency once before its importer and keeps the environment for subsequent
calls. The root source supplies the entry function. A standalone script with
no definitions returns its last value. Literate examples use the same globals.
Programs with ordinary function definitions and source-local macros use the
direct code generator.

The evaluator stores pending operations, evaluated arguments, and dynamic
bindings in frames on the Wasm heap. A continuation captured with `ccc` can
be called repeatedly, even from a later host call to the same instance.
Resumption supplies the value of the original `ccc` expression and continues
its caller. Previously evaluated expressions keep their values. Shared
mutable pairs and bindings reflect subsequent writes. Jumping out of an
`after` runs its cleanup, including when another continuation is its target.

`thread` schedules its expression with the caller's lexical environment and
fresh dynamic bindings. Runnable Bel threads take turns within one Wasm
instance. A non-nil dynamic `lock` keeps the current thread running. Spawning
returns `nil` to the parent. The host call finishes when the queue is empty,
with the value of the last thread to finish. See the executable
[continuation and thread examples](../literate/resumable-control.rbel.md).

Each Bel instance has its own named files. `ops` opens an input or output
stream, `rdb` and `wrb` transfer one bit at a time, `stat` reports the
direction or `closed`, and `cls` closes the handle. Opening for output
replaces the file. Existing handles keep their previous contents and
positions. The initial input and output streams are represented by `nil`.

The host can load a file before the first call and save it afterward. In
Node, this copies bytes between two explicit paths and the instance.

```js
vm.writeFile('input', readFileSync('/path/to/input'));
vm.choose(vm.encode('copy'));
writeFileSync('/path/to/output', vm.readFile('output'));
```

Here `vm` is a `WasmValues` instance and the compiled program handles
`copy` by opening the Bel files `input` and `output`. Pass `null` as the
name to supply initial input or retrieve initial output. For a partial last
byte, `writeFile(name, bytes, bitLength)` supplies the exact bit count and
`readFileBits(name)` returns `{bytes, bitLength}`. Bits are most significant
first. The last byte is padded with zeros on readback. File contents occupy
the Wasm heap, with one pair per bit.

PG’s numeric tower uses lists to represent magnitudes. The compiler emits
compact exact literals and expands them into unary numerators and denominators
on the Wasm heap. The runtime checks the live definitions of frequently used
operations such as unary division and character-table search. When they match
PG’s definitions and helpers, it can walk the lists directly. The result
preserves the same shared tails and mutable table entries. Rebinding a helper
or mutating its definition makes the evaluator check the bindings again.

PG defines `let` using backquote before he defines backquote using `let`.
When his `bel` evaluator runs one of those early macro templates, the Wasm
runtime recognizes the original backquote binding and supplies its expansion.
PG’s evaluator evaluates the comma expressions in their calling environment.
This lets `load` install a definition read from a file in the same live world.

## Host contract and migration

Generated modules export `rbel_abi_version() = 2` and
`rbel_language_version() = 2`. Hosts must initialize before calling language code:
`runtime_init(pair_cells, root_slots, host_slots, symbol_slots, call_limit)`.
There is no start function and no live-instance reset. Generated Wasm has no
imports and requires neither Wasm tail-call nor exception-handling extensions.

Pair capacity is fixed by default. The check compiler calls `enable_pair_growth()`
after initialization. When collection frees no pairs, allocation can grow Wasm
memory up to the 64 MiB total limit. Pair addresses stay valid across growth.
Hosts that enable it must reacquire memory views after allocating calls.

The JavaScript and native hosts seed each instance from operating system
randomness. Bel's zero-argument `coin` returns `t` or `nil` from an
instance-local SplitMix64 generator. A custom host calls `random_seed(i64)`
before using `coin`. An unseeded call raises `entropy-unavailable`. Passing
the same `randomSeed` BigInt to `WasmValues` reproduces a sequence.

Handles remain tagged 32-bit values with eight-byte pair cells. A pair must be
validated with `pair_valid`/`value_kind`; its numeric address alone is insufficient.
Host locals are not GC roots. Retain a value with `root_retain`, release the
returned generation-bearing token with `root_release`, and preserve values across
any allocating call. Language execution, error handoff and compiler temporaries
have explicit traced roots. Root-management status is separate from the pending
language error. An invariant trap invalidates the instance.

The maintained [JavaScript adapter](../literate/wasm-values.mjs) wraps roots in
frozen owner-bound objects. The [native adapter](../implementation/native/wasm/command/value-roots.h)
adds instance epochs to reject disposed-instance handles even when native memory
addresses and raw runtime tokens are reused. Raw integers are not durable IDs.
Host adapters expose diagnostic text without allocating while reporting an error.

Default user instances reserve two million pair cells; compiler transports use
four million. Total configured linear memory, including tracing metadata and
roots, remains below the 64 MiB maximum. The native call limit is capped at 512
so the explicit error path precedes WABT's physical stack bound. Small-heap
acceptance tests exercise actual collection rather than relying on these defaults.

ABI1 artifacts and adapters must be rebuilt together. Existing persisted numeric
representations already require the migration described by the numeric milestone;
ABI2 does not make old raw pair addresses portable. No existing workspace or
persisted application data is migrated by this change.

## Source compilation and bootstrap

The reader, exact arithmetic, module resolver and compiler run as rbel. Python,
C and JavaScript transports snapshot bytes, discover files using rbel scan
results, transport source bundles, assemble output and perform filesystem work.
They do not implement expression evaluation, namespace visibility or arithmetic.
Source bundles retain authored filenames and containing-form start lines. Unknown
AST-only origins use `<ast>` and line zero instead of fabricated locations.

The default `make bootstrap` compiles current sources with the
[pinned Wasm seed](../bootstrap/seed.json). The independent
`make bootstrap-rust` build starts with the ABI transition in
[bootstrap-language.py](../implementation/native/wasm/bootstrap-language.py):

1. A pinned ABI1 compiler and reader bootstrap the updated source with an ASCII
   character helper. Only that helper is substituted in the transitional compiler.
2. That compiler emits the complete ABI2 compiler and runtime.
3. The ABI2 compiler reproduces its source through three successor generations.
4. [core_build.py](../literate/core_build.py) builds the source-aware command core
   and verifies that the shipped core recompiles its own `core.rbel` identically.

The native command also rebuilds its canonical core using an installed ABI2
`--seed` command, without Rust, Node or Python in the installed execution path.
The source-bootstrap Wasm command is a separate portable CI transport.

Example names are local to their source unit. Generated selectors are unique
ordinals, so imported modules may reuse an example label. This intentionally
relaxes the earlier cross-file label restriction. Source discovery and output
alias validation finish before an existing output is removed. Subsequent semantic,
example or compilation failures leave no stale output. Both transports reject
malformed UTF-8 throughout the original file, including literate prose.

## Verification

Run from `packages/rbel`, after the existing native/WABT bootstrap dependencies
are available:

```sh
make bootstrap-rust
python3 implementation/native/wasm/verify-runtime-core.py
python3 implementation/native/wasm/verify-language-compiler.py --native
python3 implementation/native/wasm/command/build-command.py
python3 implementation/native/wasm/command/verify-command.py
python3 implementation/native/wasm/command/verify-modules.py
python3 implementation/native/wasm/command/verify-numbers.py
```

`--native` is macOS ARM64 acceptance. Linux CI runs the same runtime, compiler,
modules, Unicode and numeric checks through Wasm. Reports and
bootstrap hashes live under ignored `target`; the original review records remain in the source repository identified by
[IMPORT.json](../IMPORT.json).
