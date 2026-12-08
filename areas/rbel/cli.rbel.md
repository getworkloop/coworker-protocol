# RBel CLI policy

## Running a document

`rbel <file>` evaluates the document's code blocks in order in one Bel environment and prints the results of its top-level expressions.

`rbel --check <file>` also evaluates example blocks in order. An expression
without an expectation succeeds if it evaluates; an explicit expectation is
checked against the result. Loading a document from an example checks the
loaded document's examples in the same environment.

Bel, RBel, the `std/` standard library, and `load` are available before the first block runs. Documents need no setup block. [Startup and loading](rbel.rbel.md#startup-and-loading) defines explicit loading and source resolution.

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
  (if (no operands)
      (if (if command (id (car command) \-) nil) 'usage 'file)
      (rbel/cli-operands-action command (cdr operands))))

(def rbel/cli-operands-action (command rest)
  (if (= command "--read")
      (if (no rest) 'read 'usage)
      (= command "--benchmark") (if (id (cdr rest) nil) 'benchmark 'usage)
      (= command "--check") (if (no rest) 'check 'usage)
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

```rbel example=check-document
(rbel/cli-action '("--check" "example.rbel.md") nil)
=> check
```
