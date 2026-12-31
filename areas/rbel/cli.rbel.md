# RBel CLI policy

For a dependency in another checkout, put a
[pack-local binding](rbel.rbel.md#pack-local-document-bindings) before
the command or entry file.

## Running tests

From the repository root, `coworkers/bin/rbel test` runs every named
example in `areas/rbel/test-*.rbel.md`. Use `test --list` to see references,
`test NAME` for one exact name, or `test --catalog` for JSON including
the source, line, description and executable example. Put `--dir DIR`
immediately after `test` to use another directory under the working directory.

Pass several names or references to run a selection. The runner checks the
whole selection before starting and rejects unknown or repeated tests.
The generated `test-native.rbel.md` registers one Rust check per named block.
Its `(rust/test "module::name")` form is specific to this test document.
The launcher builds the native harness on demand. A prebuilt CLI uses
`RBEL_NATIVE_TESTS` to locate it. Selected native checks run together in
one process and report a single batch time.

Each standalone example starts in a fresh environment. Forms inside it share state.
Keep setup inside the example. The runner checks every expectation, reports
elapsed time and exits unsuccessfully for a failure or an empty selection.
Names must be unique within each file. A short name must match exactly
one test. To run one example directly, quote its reference for the shell.

```sh
rbel test '~@/areas/rbel/test-number-arithmetic.rbel.md#experimental-decimal-public-equality'
```

The same resolver used by `require` resolves `~@/` from the working directory.
The fragment is the exact example name. A single qualified reference scans only its file.
Prose immediately above an example describes the case.
The normal file command still executes code blocks.

## Running a document

`rbel <file> [args ...]` evaluates the document's code blocks in order in one Bel environment and prints the results of its top-level expressions.

The entry document sees the strings after its path in `rbel/args`, in order.
For example, `rbel demo.rbel.md --check "" "two words"` supplies
`("--check" nil "two words")`. A Bel string is a list of characters, so the
empty string prints as `nil` and still occupies one position. Without document
arguments, `rbel/args` is `nil`. Options before the path belong to the CLI.
File programs can use `rbel/executable`, the invocation's first word
(`argv[0]`), to show a command using the same CLI. Quote it for the shell
when displaying a command. A document that calls `err` stops evaluation,
reports the error on stderr and exits 1. Successful execution exits 0.

Bel, RBel, the `std/` standard library, and `require` are available before the first block runs. Documents need no setup block. [Startup and loading](rbel.rbel.md#startup-and-loading) defines explicit loading and source resolution.

File execution and interactive submissions share the [Bel reader](repl-reader.rbel.md). File execution reads and evaluates one form at a time. Only top-level results from the entry document are printed. A loaded document's examples run when it is checked directly.

With no arguments, `rbel` opens a scratch document when stdin is a terminal. When stdin is redirected or piped, `rbel` reads it as an RBel Markdown document using the same loader and evaluator as `rbel <file>`. This lets the same document run from a file or a pipeline. Resolve relative loads from stdin against the working directory and apply the usual source-read boundary there. Use `rbel --eval` for raw Bel expressions. Language functions have the same meaning across input sources.

The interactive REPL starts from a bundled document that supplies its opening fence. Saved sessions need no library setup block. The `--eval` option uses the same startup definitions as document execution.

A document can use the host operations supplied for that run. Describe the operations and the files or resources they can affect in the document before the run instructions. Examples that exercise file effects use fresh disposable files.

When a document illustrates a grant-based dispatch, Bel checks the same grant the trace records before issuing a dispatch instruction or recording a denial. The host carries out the dispatch and reports what happened. Record an edit as applied only after the editor confirms success.

## Command routing

The bootstrap passes the argument list and whether stdin is a terminal.
The router selects the action. The host uses the original arguments to
perform the selected action and report its exit status. The routing block
runs with the bootstrap and the foundational list operations in a private
environment. Actions that evaluate user code initialize the public evaluator.

```rbel code bootstrap
(def rbel/cli-command-action (command operands)
  (if (= command "test") 'test
      (if command (id (car command) \-) nil)
      (if operands (rbel/cli-operands-action command (cdr operands)) 'usage)
      'file))

(def rbel/cli-operands-action (command rest)
  (if (= command "--read")
      (if (no rest) 'read 'usage)
      (= command "--benchmark") (if (id (cdr rest) nil) 'benchmark 'usage)
      (= command "--eval") 'eval
      (= command "--eval-with")
      (if rest 'eval-with 'usage)
      'usage))

(def rbel/cli-action (args terminal)
  (if args (rbel/cli-command-action (car args) (cdr args))
      terminal (list 'repl "repl-start.rbel.md")
      'stdin))
```

With no arguments, terminal stdin selects the REPL and redirected stdin
selects document evaluation.

```rbel example=terminal-stdin
(rbel/cli-action nil t)
=> (repl "repl-start.rbel.md")
```

```rbel example=piped-stdin
(rbel/cli-action nil nil)
=> stdin
```
