# The native rbel compiler command

`rbel` is now a native macOS ARM64 command. It reads rbel source with the
[reader written in literate rbel](../../../literate/reader.rbel.md), runs the
existing Bel-written compiler, checks literate examples as compiled native code,
and builds a Unix stdin/stdout executable. Rust, Node, Python, and a separately
installed Wasm engine are not used by the installed command.

Apple's C compiler and command-line tools remain required to build executables.
Native WABT 1.0.39 tools and their C runtime sources are included in the bundle.
Keep `bin`, `libexec`, and `share` together; the command locates them relative to
its own executable and can be moved to another directory.

## Use the bundle

After unpacking `rbel-macos-arm64.tar.gz`, from its parent directory:

```sh
./rbel-macos-arm64/bin/rbel build \
  rbel-macos-arm64/examples/unix-filter.rbel.md -o hello
printf 'hello, rbel!\n' | ./hello
```

Expected output is `HELLO, RBEL!` followed by a newline. This builds the executable
from the code blocks. Run `rbel check` on the same source to verify its seven examples.
The new executable needs only macOS system libraries; it does not need the bundle.

To build the filter that uses the foundation:

```sh
./rbel-macos-arm64/bin/rbel build \
  rbel-macos-arm64/examples/foundation-filter.rbel.md \
  --include rbel-macos-arm64/examples/foundation.rbel.md \
  --include rbel-macos-arm64/examples/unix-filter.rbel.md -o foundation-uppercase
```

Run `rbel check` with the same source and includes to verify all 77 examples.
The build combines definitions in input order and uses the first definition in the main file as its entry function.
It must accept one proper list of byte characters and return a proper list of
byte characters. The native adapter handles independent chunks of up to 256
bytes, standard input/output, and exit statuses, as documented in the
[native filter guide](native/readme.md). This command does not introduce a more
general OS I/O interface to the language.

## Commands and source format

```text
rbel build SOURCE [--include SOURCE ...] -o OUTPUT
rbel check SOURCE [--include SOURCE ...]
rbel emit SOURCE [--include SOURCE ...] -o OUTPUT.wat
rbel read SOURCE
```

`--help` and `--version` return 0. Usage errors return 2; source, example, tool,
or resource failures return 1. `--quiet` suppresses successful build/check messages.

`.md` inputs use bare `rbel code` fences for top-level forms in source order. A
bare `rbel string` fence contains an unbound text value with no program effect; `rbel string=NAME`
binds its body as text. The closing fence consumes
one preceding line ending. Interior line breaks, indentation, quotes and
backslashes are part of the value. Each literate input needs code or string.
A file with a named string or code binding has module scope, even without a module declaration.
Use `(export NAME)` and import the file with an alias to access its text.
A `rbel code=NAME` fence binds exactly one expression.
A literal `fn` defines a function and participates in ordinary entry selection.
Other expressions initialize once per Wasm instance. Imported modules initialize
first, then computed bindings initialize in source order. Reading an uninitialized
value raises an error. All callers of a computed binding receive its stored value,
including when it is nil or a closure.
A guidance-only module can be imported and checked on its own. Building an
executable requires an entry function. Examples are optional for
`read`, `emit`, and `build`. Named code and string bindings must be unique within each input. A bare
`rbel example` runs in a fresh REPL session. Blocks with the same
`rbel example=NAME` in one file share a session and run in their order in that
file. Sessions run in order of first appearance. A session begins with the
loaded definitions and keeps its own bindings and mutations. For multiple
steps inside one fence, write each expression followed by its own arrow line
and expected value when required. All steps in a fence share a session,
including in a bare fence.
Labels are local to each source unit. Imported modules may reuse them.
`=>` checks structural equality and `~=>` checks inequality. Both evaluate the
expression once and read the right side as data. Evaluation errors fail either
check. A line containing only `>` completes the step and displays the result or
signaled error. The summary counts displayed results separately. Backtick and
tilde fences, up to three leading spaces, CRLF, and explanatory fences follow
the extractor's supported rules. Unknown rbel
attributes, duplicate binding names, unclosed fences, and malformed examples fail.
Raw `.rbel`/`.bel` inputs contain definitions directly. The `check` command
requires at least one example in the program or its dependencies. Import the
foundation explicitly when a program needs it.

`check` compiles one example module and starts a fresh instance for each
session. A later step in that session can read a global or resume a continuation
saved by an earlier step. Failures identify the file, the line where the
expression starts, and the session name if present. The prefix `rbel-internal-`
is reserved for generated checks.

Only `check` executes example bodies. `emit` writes Wasm text for the program. It is useful for compiler
bootstrapping. `read` reports parsed definitions as a JSON value tree, using
`{"pair":[head,tail]}` for pairs, `{"char":"x"}` for characters, strings for
symbols, and null for nil. It does not evaluate source. Rendering completes in
memory before stdout is written; a bounded-render failure prints no partial JSON.

Output/source aliases, hard links to inputs, and bundle-resource output paths
are rejected before cleanup. After that validation, a previous output is removed
before reading/compiling, so failures do not leave a stale runnable product.
Successful products are renamed from a private directory beside the output.
Filenames are passed as process arguments, never interpolated into shell commands.

## Reader and compiler boundaries

The reader supports whitespace, semicolon comments, proper and dotted lists,
quotation, strings, and character notation. It reads bracket functions,
backquote, unquote, splicing, and Bel's composition, access, and typed-parameter
shorthand as lists. Punctuation in plain symbols includes the arithmetic
operators and module qualification. The numeric spellings include integers,
fractions, leading-dot decimals such as `.05`, exponents, and exact complex
literals such as `2+3i`. An `f` suffix requests a finite binary64 float. Named
characters include sp, tab, lf, cr, and bel. A string escape takes
the following character literally. Shared-structure notation such as
`#1=(a) #1` is still a gap in the compiled source reader.

Exact values use `(lit num sign numerator denominator)` with decimal character
lists; floats use `(lit float bits)` with a 64-bit binary character list. These
replace the old unary integer representation; old raw numeric value trees are
not compatible. Rebuild generated modules and migrate persisted raw numeric
values before using them with the new library. Literals evaluate to themselves,
including in quoted data. Zero is true. Use `=` for numeric equality; `id`
continues to compare pair identity.

Include [exact arithmetic](../../../literate/integers.rbel.md) for `+`, `-`, `*`,
`/`, equality, ordering, and exact text output. Include the
[float chapter](../../../literate/floats.rbel.md) too for `float`, `exact`,
`float-text`, and `number-text`. Mixed exactness is an error. Float overflow and
nonfinite results are errors; underflow rounds to signed zero. The reader chapter
itself depends on both libraries when compiled as an example suite:

```sh
bin/rbel check examples/reader.rbel.md --include examples/integers.rbel.md --include examples/floats.rbel.md
bin/rbel check examples/floats.rbel.md --include examples/integers.rbel.md
```

Run `python3 implementation/native/wasm/command/verify-numbers.py` after
building the command. It checks independent exact and binary64 expected values,
boundary/failure cases and an executable that prints a large integer. The `read`
command exposes value trees as JSON; it does not evaluate or pretty-print them.
See the [numeric contract](../../../literate/numbers.md).

The [ABI2 language core](../../../language-core/readme.md) supports proper tail
calls, GC, recoverable errors, rest arguments and `apply`, local binding,
sequencing, namespace modules, and Unicode scalar literals. That guide records
host rooting, explicit external resource lifetimes and migration requirements.
`(module name)`, `(export names...)` and `(import "relative/path" as alias)`
provide private definitions and qualified references. Bare legacy imports combine
legacy units without introducing module visibility rules.

In a linked source unit, `(mac name parameters body...)` defines a private
compile-time macro. It receives unevaluated arguments and may call helpers
defined earlier in that file. The compiler expands calls in later definitions
and in that file's examples. Backquote supports comma and comma-at splicing.
Variables bound by a surrounding function, let, or catch can shadow macro names.
In a legacy program, a named macro can also be passed to a function or used
with `apply`. If an expansion introduces a runtime form such as `dyn`, the
compiler includes the Bel evaluator in the standalone Wasm module.

This program imports the original Bel chapter from the same directory and calls its list reversal function.

```lisp
(import "bel.rbel.md")
(def main (xs) (rev xs))
```

Emitting this file produces a standalone Wasm module whose entry calls
`main`. The program initializes each imported legacy source once before its
importer, and resolves their Bel bindings in a shared environment.

The C command handles files, Markdown extraction, UTF-8 transport, native
processes and output publication. The rbel reader constructs source values;
`frontend.rbel.md` constructs checks; `modules.rbel.md` resolves and renames bindings;
`self-compiler.rbel.md` makes compilation decisions. Native WABT assembles Wasm and
translates it to C. Apple's compiler produces the executable.

Source inputs have a combined 512 KiB transport bound. At most 32 files and 2048
block names are accepted. Compiler instances start with 4,194,304 pair cells. When a check compilation fills
its heap and collection frees no cells, the compiler adds ⅛ of its current pair
capacity, up to the 64 MiB limit for all Wasm memory. Compiler output
is limited to 64 MiB of UTF-8 text. Non-tail calls have an explicit maximum of 512; tail calls
use bounded stack. Native filters reuse an initialized collecting instance across
input chunks. Source within the byte bound can still exceed configured limits;
these failures report language errors.

## Build the command from the maintained project

The maintained source is in `wlp-mono/packages/rbel`.
The default build uses the verified Wasm compiler seed through Node, then
packages the result as a native executable. Run this from the package directory.

```sh
make native
```

`setup-tools.py` builds native WABT from the existing checksum-pinned 1.0.39
archive, plus WABT's pinned PicoSHA2 submodule. It fixes upstream CMake argument
quoting for paths with spaces. If CMake is absent it installs CMake 3.31.6 into
ignored build output; it does not change the user's global Python environment.
Third-party licenses are included in the installed bundle.

Once a native command exists, it can seed another command build:

```sh
python3 implementation/native/wasm/command/build-command.py \
  --seed target/rbel-command/bin/rbel
```

This packaging script still uses Python for build orchestration, but its seed
route uses the native command to compile the new core. An older seed with a
fixed heap builds an intermediate compiler that emits the growable runtime.
The existing command is preserved until the replacement binary compiles.
The language core is generated from the maintained reader chapter, frontend,
and compiler. Generated source/AST/WAT/C stay under `target/rbel-command-build`.
The installed command and its normal build/check/emit/read operations use no
Python script. No new machine must have Rust merely to use this bundle.

## Verification

`verify-command.py` moves a copy of the bundle into a separate temporary directory,
with only copied sources supplied to the command. Rust, Cargo, Node, Python, and
Deno names on PATH are replaced with traps recording any attempted invocation.
It also rebuilds the command from an existing native seed with Cargo and rustc
blocked. All supported operations and the native-seeded rebuild pass without
invoking either Rust tool. The external tools in the
bundle are ARM64 Mach-O executables linked only to macOS system libraries.

The verifier checks reader output, malformed and bounded input cases, 67 foundation
examples, the reader chapter’s examples, both native uppercase builds, the 77-example combined
build, and byte fixtures including NUL, UTF-8, chunk boundaries, and over 1 MiB.
It covers malformed/duplicate/unclosed fences, example mismatch and traps,
source/output aliases, stale-product cleanup, missing tools, recovery, spaces,
metacharacter filenames, and complete debug rendering before output.

The native command reproduces both the compiler's WAT and its own complete core
WAT byte-for-byte. A native-seeded command rebuild also matches the first
bootstrap's core Wasm. The old Rust reader is historical reference material;
neither native command verification nor its child processes call it.
These are bootstrap consistency checks with shared compiler/runtime definitions,
not an independent proof of all language semantics.

`target/rbel-command-verification/results.json` records the test counts, library
links, and binary hash. The bundle's `MANIFEST.json` records source and file hashes.
Original foundation definitions and their source pins remain unchanged. No code
has been committed or published by this milestone.
