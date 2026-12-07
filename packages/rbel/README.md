# rbel

The Wasm and native compiler toolchain for RBel. For the language specification and evaluator used by the Coworker Runtime, start with [the RBel area](../../areas/rbel/INTENT.md) and [its bootstrap](../../coworkers/rbel-bootstrap/README.md). It includes the literate
language definitions, reader, compiler, Wasm runtime, native compiler command,
bootstrap implementation, and language tests. Applications and CWR rules belong
in their consuming packages.

The compiler and reader are written in rbel and run in Wasm. The portable build
starts from a copy of the compiler shipped in [bootstrap/core.wasm](bootstrap/core.wasm).
The native macOS ARM64 command uses WABT wasm2c and Apple clang to produce
executables and runs independently of Rust, Node and Python once installed.

## Build and test

To build a fresh checkout, use Make, Python 3, Node and npm. The build installs
WABT 1.0.39 under `packages/rbel/target` and needs access to npm or a populated
npm cache.

```sh
make -C packages/rbel bootstrap
```

`bootstrap` verifies the seed against its [SHA-256 pin](bootstrap/seed.json)
before running it on the compiler source. The rebuilt compiler compiles the
same source again. Successive generations must produce identical WAT and Wasm.
For the compiler source pinned with the seed, the rebuilt binary must also
match the seed byte for byte. The portable command is installed at
`packages/rbel/target/rbel-wasm-bootstrap/bin/rbel`.

`make -C packages/rbel test` builds the toolchain and runs the language,
runtime and command regression suites. Install the build prerequisites above before running these checks.

From the repository root, `bin/rbel` builds the native macOS ARM64 bundle when
missing or stale, then runs it. For example:

```sh
bin/rbel check packages/rbel/literate/language-core.rbel.md
```

Native builds additionally need Apple command-line tools and the pinned WABT
native tool build. `make native-test` verifies native command, module and numeric
behavior. Generic byte-stream examples are compiler regression fixtures, not
shipped application packages.

## Running the literate source examples

Use `rbel check PATH.rbel.md` for a standalone chapter. The published
evaluator and compiler components share definitions across chapters. From
this directory, their checks are:

```sh
python3 literate/check.py --bootstrap-chapters
python3 literate/check-compiler-chapters.py
```

The named guide corpus is recorded in
`literate/bel-named-examples.rbel.md`. It is not yet checked by the `rbel`
command. The existing `rbel check` command checks standalone literate chapters.

The bootstrap check loads the published Bel environment. The command
component check assembles the compiler and runtime before checking their
examples.

## Writing an `.rbel.md` file

Write the explanation in ordinary Markdown. A sentence, an inline expression,
or a plain code fence can illustrate a point. Use an `rbel` fence when the
program needs the content or when you want `rbel check` to verify a claim.

| Fence header | What it does |
| --- | --- |
| `rbel code` | Adds top-level forms, such as `def`, `import`, or `export`, in source order. |
| `rbel code=NAME` | Binds one expression to `NAME`. Use it for a value or a function. |
| `rbel string` | Contains an unbound text value; it has no effect on the program. |
| `rbel string=NAME` | Binds the text of the block to `NAME`, preserving interior line breaks. |
| `rbel example` | Runs one expression during `rbel check`. The arrow selects what to do with its outcome. |
| `rbel example=NAME` | Runs a step in a named REPL session. Reuse the name in the same file to share state across steps. |

Use `(export NAME)` to share a code or string binding with another module.
You can use several bare `rbel code` blocks in one file. Names declared inside
those blocks are available to later forms.

For example, “Try `(first-item '(red blue))`” works as an illustration.
To check the answer, put the expression and expected value on opposite sides
of an arrow. Write the arrow on a line by itself.

````markdown
```rbel code
(def first-item (items) (car items))
```

```rbel example
(first-item '(red blue))
=>
red
```
````

`=>` requires structural equality. `~=>` requires the result to differ from the
given value. Both evaluate the expression once and read the expected value as
data. An evaluation error fails either check. An example fence with a missing
arrow is an error.

A block can contain several steps. Give each expression its own arrow line
and, for `=>` or `~=>`, one expected value. The reader finds the end of each
expression and expected value, including forms that span multiple lines.
The steps in a bare block share a session for that block. In a named block
they also share state with other blocks of the same name in the file.

````markdown
```rbel example=remember-items
(set items '(red blue))
=>
(red blue)

(first-item items)
=>
red
```
````

To see what an expression does, follow it with `>` on its own line.
You can start the next expression immediately after that line.

````markdown
```rbel example
(err 'missing-reviewer)
>
```
````

Running `rbel check` shows `err missing-reviewer` and continues to the next
step. A returned value appears as `result VALUE`. The summary counts shown
results separately from assertions. Only `rbel check` executes example bodies,
including those in imported modules. Use `check` before `build` when you want
to verify examples before producing an executable.

## Import a string into a coworker

In [review.rbel.md](literate/review-demo/review.rbel.md), a
`rbel string=review-guidance` fence supplies the prompt text. A bare
`rbel code` fence exports it and a `code=review-prompt` function. A named
example checks the full prompt. A bare example checks that it differs from the empty string.
The [coworker](literate/review-demo/coworker.rbel) imports the module as
`review` and writes the result of `(review/review-prompt input)` as UTF-8 for each input chunk.

After building the native command, run these from the package directory:

```sh
target/rbel-command/bin/rbel check literate/review-demo/review.rbel.md
target/rbel-command/bin/rbel build literate/review-demo/coworker.rbel -o target/review-coworker
echo review | target/review-coworker
```

Edit a sentence in the string block and run `check` again. The old expected text makes the
example fail. Update the expectation to match the intended prompt, check it, and rebuild
to run the coworker with that change.

## Benchmarks

For a step-by-step comparison of an evaluator change, follow the
[evaluator performance runbook](../../memos/runbooks/rbel-evaluator-performance.md).

Run `make -C packages/rbel bench` from the repository root. It builds the
portable compiler and runs three workloads serially. Each trial emits and
assembles a program importing PG’s Bel library, then starts a fresh Wasm VM.

| Workload | Measured operation | Sampling |
| --- | --- | --- |
| `rev-direct` | Call PG’s `rev` on `"able"` and check for `"elba"`. | Five trials, each with four additional warmups and five batches of 32 calls. |
| `rev-pg-evaluator` | Pass the same expression to PG’s `bel` evaluator and check the same answer. | Three trials, each with one timed call after the first result. |
| `file-load` | Run `(load "example.bel")` on the file containing PG’s one-function definition. | One trial. The VM prepares the file with PG’s `to` and `print` before timing. Afterwards it checks that `(foo 'b)` returns `(a . b)`. |

Compare [the initial baseline](bench/baseline.json) with
`target/bench/latest.json`. Both contain the host and toolchain versions or
hashes, per-trial results, and medians. From the package directory:

```sh
jq -r '.benchmarks[] | [input_filename, .name, .median.callMs, .median.pairsPerCall] | @tsv' \
  bench/baseline.json target/bench/latest.json
```

`emitMs` times the compiler command and `assembleMs` times WAT assembly.
`firstResultMs` measures Wasm compilation, VM initialization and the first
return (the reversal, or file preparation). `callMs` times the operation on
that initialized VM with a pre-encoded input. The runtime checks results
after each timed batch. For each metric the report takes the median across
trials, using each trial’s median batch for warm calls.

`pairsPerCall` counts guest pair allocations during the same timed calls,
including pairs reclaimed by garbage collection. The benchmark adds a
64-bit reclaimed-cell counter to the measured module so a long load can
cross the 32-bit counter limit. Run on a comparable machine and Node version
to compare elapsed time.

## Testing PG’s Bel source

To run PG’s evaluator as a standalone Wasm program, build the two-line
[evaluator entry point](literate/bel-evaluator.rbel) from the package directory.

```sh
target/rbel-wasm-bootstrap/bin/rbel emit literate/bel-evaluator.rbel -o target/bel-evaluator.wat
target/rbel-wasm-bootstrap/libexec/rbel/wat2wasm target/bel-evaluator.wat -o target/bel-evaluator.wasm
```

Its entry accepts one Bel expression as ABI2 data. This command evaluates
`(no nil)` with PG’s `bel` and prints `"t"`.

```sh
echo '["no",null]' | node target/rbel-wasm-bootstrap/libexec/rbel/module-query.mjs target/bel-evaluator.wasm /dev/stdin
```

For multiple expressions, keep the same `WasmValues` instance and call
`choose` for each one. A program that accepts Bel source text can use PG’s
reader and evaluator together. The [text entry point](literate/bel-eval-text.rbel)
accepts a Bel string, a list of characters.

```rbel
(import "bel.rbel.md")
(def evaluate-text (text) (bel (read (list text))))
```

For a REPL that uses PG’s reader with the compiled program’s own global
bindings, the guide tests use this entry. The local macro returns the parsed
expression for evaluation. Shared pairs survive the handoff, so a subsequent
call can test the identity of two references established by the first call.

```rbel
(import "bel.rbel.md")
(def run (text)
  (let form (read (list text))
    ((macro () form))))
```

Run the examples in [the Bel guide](literate/bel.rbel.md) with
`target/rbel-wasm-bootstrap/bin/rbel check literate/bel.rbel.md` from this package.
An `=>` block checks the published return value. A `>` block shows what this
implementation returns or signals. The text block immediately below it records
what the published REPL printed. The guide uses this form for errors, a random
sample, and three examples where PG’s source returns a different true value.

After `make bootstrap`, run `make bel-compatibility` from this package. It
checks all 313 guide prompts and the 37 prompts from PG’s separate *Bel
Examples for Lisp Programmers*. The first run downloads that file and caches it
under `target/bel-compatibility/belexamples.txt` after checking its SHA-256.
For an offline first run, supply a local copy with
`BEL_EXAMPLES_FILE=/path/to/belexamples.txt`. [PG’s Bel page](https://www.paulgraham.com/bel.html)

The runner verifies the source and guide against their pins, reads and emits
the whole chapter on the portable Wasm compiler, assembles its output, and
calls PG’s first function as `(no nil)`. If that fails, it tests cumulative
source prefixes to locate the next failing form. The JSON results in
`target/bel-compatibility/report.json` record each stage and each comparison.
Set `BEL_CHAPTER` to test another copy of the combined `bel.rbel.md` chapter.

The guide contains 209 independent prompts and 104 prompts grouped into REPL
sessions. Each session gets a fresh Wasm instance. The backquote examples load
the two helper definitions in the guide.
The saved-continuation transcript captures a pending call to `list`, then
resumes it twice in separate calls to the direct runtime. The shared-pair
transcript uses PG’s reader and printer. The random-number
example seeds the Wasm generator with zero and checks for ten integers from
zero through nine. This makes rejection sampling repeatable while allowing a
different sequence from the guide’s sample. Prompts that illustrate errors
check the corresponding runtime diagnostic. The file examples exercise Bel’s
stream operations. The suite also calls PG’s own interpreter, resumes one saved
continuation twice, and checks a Bel thread’s mutation of a shared pair.

Three guide examples print `t` where the published source returns another
true value. Both Wasm and the Rust bootstrap return `((nil o apply) t t)`
for the `map literal` example, `(nil b nil)` for the `combine and` example,
and the matching tail `"a9876543210"` for `(digit \a i16)`. The runner
checks the guide and source values separately. The `while` transcript also
prints one fewer `nil` than the guide. PG’s `pr` treats `nil` as an empty
string, and the REPL’s final `print` displays the return value. The guide
shows `b` for `(dyn x 'a (do (set x 'b) x))`. In both PG’s evaluator and
the direct Wasm runtime, the dynamic binding of `x` to `a` shadows the
parameter of `no`, so even `(no nil)` returns `nil`. While `do` constructs
the function it will pass to `reduce`, `append` tests its arguments with
`no`. Both tests fail, and `(append nil nil)` keeps calling itself before
the assignment runs. Changing the three occurrences of `x` in the prompt
to `dyn-slot` makes both evaluators return `b`. The checker stops the unchanged
prompt once it observes the same `append` function recurring with two `nil`
arguments under the same dynamic binding of `x` to `a`.

The sixth difference occurs in *Bel Examples for Lisp Programmers*. A typed
parameter calls `sym` on the symbol `a`. PG’s source expects a list of
characters and raises a type error where the transcript shows `(a . b)`.

The full transcript score is 344/350 under these comparison rules. The default
check passes when the six known differences reproduce and every other prompt
matches. A new difference, a change to a known result, or an unexpected timeout
fails the check. The rbel CI workflow runs this command on pull requests and
pushes to `main` that touch rbel. When a comparison fails, download the
`rbel-pg-compatibility` artifact from the workflow run for the per-prompt results.
Use `--strict-guide` to also fail on the known differences.
To run the shorter 114-prompt independent suite, use the script directly.

```sh
python3 literate/verify-bel-compatibility.py
```

## Language and host contracts

- [Foundation](literate/foundation.rbel.md) explains language evaluation.
- [Reader](literate/reader.rbel.md) keeps syntax rules beside definitions and examples.
- [Numbers](literate/numbers.md) defines exact arithmetic and explicit binary64.
- [Language core](language-core/readme.md) describes tail calls, collection,
  recoverable errors, rest/apply, local bindings, modules, Unicode and ABI2.
- [Native command](implementation/native/wasm/native-command.md) documents
  build/check/emit/read and bootstrap boundaries.
- [Literate tests](literate/testing.md) describes adjacent executable tests.

The maintained compiler bootstrap and native command live under
[`implementation/native`](implementation/native/wasm/readme.md). The separate
Rust Bel REPL was removed because it did not execute RBel documents or share
the native command's evaluator. Historical paths remain in import provenance
records. This package is the maintained RBel implementation in the repository.

## Origin and current status

[IMPORT.json](IMPORT.json) records the exact imported revision and original file
hashes. [ORIGIN.json](ORIGIN.json), [NATIVE-ORIGIN.json](NATIVE-ORIGIN.json),
[NOTICE.txt](NOTICE.txt) and [LICENSE](LICENSE) retain earlier attribution.
The imported revision includes the ABI2 language core and exact numeric work.
Historical application code, deployment bundles and application review reports
are excluded. No CWR dependency, policy evaluator integration or libcwr is part
of this package. 
