# RBel implementation plan

## Current behavior

Loaded files share one program global environment. Loading a file evaluates its active code again; it is not a cached import. Later global assignments replace earlier values. Lexical bindings and the evaluator’s internal environment remain separate from program globals.

Bel’s `get` and its dependency `find` are available to programs. The draft [standard library](stdlib.rbel.md) supplies `field` for records represented as lists of `(key value)` entries. It preserves an explicit `nil` value and uses the optional default only when the key is absent. The RBel setup loads it after Bel. Its current name is still `field`.

The VM also has a fix for tail calls that change source files: adjacent source-restoration frames are combined without losing the outer source restoration. A regression test exercises calls across two sources.

The naming changes, cross-file warnings, `unsafeset`, `rbel/warn`, and Bel printing described below remain to be implemented. Bel’s printer and its dependencies are still marked pending.

## Library names

The [library naming intent](../../projects/rbel-library-naming/INTENT.md) defines the migration and verification scope.

Use `/` between a library and a name, with kebab-case within each segment:

- Keep original Bel names unchanged, such as `get`, `car`, and `cdr`.
- Use `std/…` for general library helpers, including `std/field`.
- Use `rbel/…` for operations specific to RBel documents, the REPL, and VM access.
- Use `cwp/…` for protocol definitions and `text-adventuring/…` for the game library.

These are naming conventions for ordinary symbols. They do not add module isolation or change global lookup. Prefixes describe the operation’s purpose regardless of its implementation language. Existing draft names and runtime entry points still need migration, including their callers and host bindings. Quoted protocol field names and action identifiers keep their own contracts; this convention concerns Bel binding names.

## Printing before warnings

The [Bel source completion intent](../../projects/bel-source-completion/INTENT.md) defines the broader goal: make the full Bel source executable in RBel, with the reader and printer as the first milestone. That milestone brings in much of the remaining library, including numeric support. Changes to `bel.rbel.md` are limited to fence directives that enable existing blocks; source bodies, prose, examples, expectations, and order stay unchanged. Prefer the VM and supporting Bel/bootstrap files for implementation work. Focused edits to `rbel.rbel.md` are allowed for functionality and integration; edits to reference bodies in `bel.rbel.md` still require Randall’s explicit approval. The stricter restrictions for performance-only work remain unchanged.

Enable the Bel printer and the definitions it depends on, including `print`, `prc`, `pr`, and `prn`. The host exposes stdin, stdout, stderr, and stream I/O primitives, including `wrb`. Bel owns character encoding and object formatting. Replace Rust’s existing bespoke value formatter and the REPL `display-text` formatting operation with Bel printing; route CLI results, REPL output, saved transcripts, and value-bearing diagnostics through it. The host writes already-formatted output rather than interpreting Bel values.

Build `rbel/warn` in Bel using those printing operations with output directed to stderr. Avoid a separate host operation that formats and prints warning messages. Program output and diagnostic output must remain distinguishable. The stream binding and the warning function’s exact signature remain to be implemented.

## Cross-file global assignments

The [global assignment warnings intent](../../projects/rbel-global-assignment-warnings/INTENT.md) covers source ownership, `rbel/warn`, and `unsafeset`.

Track the source file that first establishes a global binding. A later assignment originating in another file warns and still takes effect. Preserve the original owner when an overwrite occurs. Show the full symbol and the owner and assignment locations; report a line when available.

Apply the rule to the shared global-assignment path so `set`, `def`, and `mac` receive the same behavior. Assignments within the owning file, including reloading it, remain quiet. Local and lexical assignments do not trigger the warning. Attribute a library function’s assignment to its defining source, rather than treating every caller as the writer.

Provide `unsafeset` with the same assignment behavior as `set`, suppressing only the cross-file warning for its own writes. It does not disable warnings in expressions evaluated to produce the assigned value.

Before implementation, settle how source-less REPL forms and macro-generated assignments retain useful source attribution. Account for bootstrap initialization and restored VM startup images so ordinary startup does not produce misleading collisions. Warnings diagnose assignments; direct pair mutation is a separate operation and is not made safe by this convention.

## Verification and order of work

1. Check stream output and printer dependencies, including strings, symbols, pairs, shared structure, and newlines, using captured output and Bel examples.
2. Implement `rbel/warn` through the Bel printer and verify it writes to diagnostics without changing program results.
3. Add source ownership and assignment warnings. Check same-file reloads, cross-file `set`/`def`/`mac`, lexical updates, owner-defined setters called by another file, and macro-generated writes. Ensure assignment still succeeds and diagnostics identify the sources.
4. Add `unsafeset` and verify suppression stays confined to its writes, including when a value expression performs another assignment.
5. Apply slash-prefixed names to definitions and callers. Rename `field` to `std/field`; retain Bel’s original names.
6. Run bootstrap, startup-image, document-loading, CLI, and REPL checks. Use the Text Adventuring load chain to verify the resulting definitions before enabling its pending turns.

Load dependencies before their first use. The instance and pack setup must establish the needed RBel definitions before the invocation uses them; avoid a later redundant RBel load that could reset bindings. Explicit imports, exports, and static dependency analysis remain possible later work.

[Language intent](INTENT.md) · [CLI behavior](cli.rbel.md) · [Text Adventuring plan](../../projects/cwp-launch/notes.md)
