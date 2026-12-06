# RBel implementation plan

## Current behavior

Loaded files share one program global environment. Loading a file evaluates its active code again; it is not a cached import. Later global assignments replace earlier values. Lexical bindings and the evaluator’s internal environment remain separate from program globals.

Bel’s `get` and its dependency `find` are available to programs. The [standard library](stdlib.rbel.md) supplies `std/field` for records represented as lists of `(key value)` entries. It preserves an explicit `nil` value and uses the optional default only when the key is absent. Every execution starts with Bel, RBel, and `std/` available before user code runs; documents and libraries need no setup load. Explicit `load` remains available for application code and optional libraries.

The VM also has a fix for tail calls that change source files: adjacent source-restoration frames are combined without losing the outer source restoration. A regression test exercises calls across two sources.

The reference reader, printer, and their dependencies are available to programs. Cross-file global assignments warn through `rbel/warn`. Use `unsafeset` for an intentional overwrite. The combined implementation and verification merged in [PR #18](https://github.com/getworkloop/coworker-protocol/pull/18). [Integration status](../../projects/bel-source-completion/integration.md)

## Library names

The [library naming intent](../../projects/rbel-library-naming/INTENT.md) defines the migration and verification scope.

Use `/` between a library and a name, with kebab-case within each segment:

- Keep original Bel names unchanged, such as `get`, `car`, and `cdr`.
- Use `std/…` for general library helpers, including `std/field`.
- Use `rbel/…` for operations specific to RBel documents, the REPL, and VM access.
- Use `cwp/…` for protocol definitions and `text-adventuring/…` for the game library.

These are naming conventions for ordinary symbols in a shared global environment. Prefixes describe the operation’s purpose regardless of its implementation language. The RBel document, reader, REPL, and CLI bindings use `rbel/` in Bel and host code. The CWP and Text Adventuring sketches use their respective prefixes. Protocol field names, action identifiers, and resource references keep their existing values.

## Bel printing and diagnostic output

The [Bel source completion intent](../../projects/bel-source-completion/INTENT.md) defines the broader goal: make the full Bel source executable in RBel, with the reader and printer as the first milestone. That milestone brings in much of the remaining library, including numeric support. Changes to `bel.rbel.md` are limited to fence directives that enable existing blocks; source bodies, prose, examples, expectations, and order stay unchanged. Prefer the VM and supporting Bel/bootstrap files for implementation work. Focused edits to `rbel.rbel.md` are allowed for functionality and integration; edits to reference bodies in `bel.rbel.md` still require Randall’s explicit approval. The stricter restrictions for performance-only work remain unchanged.

Bel provides `print`, `prc`, `pr`, and `prn`. The CLI and REPL use Bel to print results, save transcripts, and render diagnostics containing Bel values. Bel formats objects and maps characters to stream bits. The host exposes `rbel/stdin`, `rbel/stdout`, and `rbel/stderr` and supplies stream I/O primitives, including `wrb`. It writes rendered text and bytes.

`rbel/warn` uses the Bel printer and writes to `rbel/stderr`, keeping diagnostics separate from program output.

## REPL output blocks

The [REPL](repl.rbel.md#frame-program-output) records program output in inert `rbel stdout` and `rbel stderr` blocks between input and results. Bel owns fence transitions, line tracking, escaping, and transcript fragments. The host delivers decoded stream writes before terminal I/O and displays submitted input before evaluation. Ordinary CLI output and file streams keep their existing behavior.

The shared scanner recognizes output blocks explicitly. Document checking and pasted-session parsing preserve an example's expectation across intervening output blocks without evaluating captured text. The REPL tests cover output ordering, multiline and partial writes, UTF-8, escaped fences, error recovery, and save/readback.

## Remaining terminal work

Key decoding, redraw sequence construction, and file-save orchestration still run in Rust. They can move into `repl.rbel.md` as working definitions with executable examples when that helps the REPL. Rust retains byte I/O, flushing, terminal settings, input timeouts, terminal-size queries when needed, and reliable restoration of terminal settings.

## Adapter transport follow-up

The [live Roller tool-call prototype](https://github.com/getworkloop/coworker-protocol/pull/101) uses a private wire format. Revisit both ends together: [frame encoding](../../coworkers/rbel-bootstrap/adapter_frame.rs), [host exchange](../../coworkers/rbel-bootstrap/codex_adapter.rs), [the Bel callback bridge](../../coworkers/rbel-bootstrap/base.rs), and [the Codex adapter executable](../../coworkers/rbel-codex/src/main.rs).

Prefer Bel for request and reply framing, tool-call dispatch, and tool results wherever the host can expose the needed stream operations cleanly. Pass Bel-declared schemas and tool arguments through as structured data. Remove the prototype's reserved turn marker, status-byte conventions, and integer-only field conversion as part of that exchange.

Keep subprocess lifecycle and raw I/O in Rust. Keep Codex app-server translation at the provider boundary, including receiving `item/tool/call` and returning the tool result to Codex. Verify the live Roller round trip and preserve plain Codex turns and conversation continuity.

## Cross-file global assignments

The [global assignment warnings intent](../../projects/rbel-global-assignment-warnings/INTENT.md) covers source ownership, `rbel/warn`, and `unsafeset`.

Track the source file that first establishes a global binding. A later assignment originating in another file warns and still takes effect. Preserve the original owner when an overwrite occurs. Show the full symbol and the owner and assignment locations; report a line when available.

Apply the rule to the shared global-assignment path so `set`, `def`, and `mac` receive the same behavior. Assignments within the owning file, including reloading it, remain quiet. Local and lexical assignments do not trigger the warning. Attribute a library function’s assignment to its defining source, rather than treating every caller as the writer.

Provide `unsafeset` with the same assignment behavior as `set`, suppressing only the cross-file warning for its own writes. It does not disable warnings in expressions evaluated to produce the assigned value.

The language guide specifies attribution for source-less REPL forms and macro-generated assignments. Keep ordinary startup quiet, including from restored images. The warning applies to named global assignments. Direct pair mutation retains Bel semantics. [Shared global assignments](rbel.rbel.md#shared-global-assignments)

## Verification

1. Check stream output and printer dependencies, including strings, symbols, pairs, shared structure, and newlines, using captured output and Bel examples.
2. Verify `rbel/warn` writes to diagnostics without changing program results.
3. Check same-file reloads, cross-file `set`/`def`/`mac`, lexical updates, owner-defined setters called by another file, and macro-generated writes. Ensure assignment still succeeds and diagnostics identify both sources.
4. Verify `unsafeset` suppression stays confined to its writes, including when a value expression performs another assignment.
5. Verify the slash-prefixed names across definitions and callers, including `std/field`. Check that original Bel names still work.
6. Run bootstrap, startup-image, document-loading, CLI, and REPL checks. Use the runnable Pocket Monsters walkthrough to verify the Text Adventuring load chain.

Load application dependencies before their first use. RBel and `std/` come from startup, so instance and pack setup load only their application dependencies. Omit redundant RBel setup loads, which re-evaluate definitions and can replace bindings a program has customized. Explicit imports, exports, and static dependency analysis remain possible later work.

[Language intent](INTENT.md) · [CLI behavior](cli.rbel.md) · [Text Adventuring plan](../../projects/cwp-launch/notes.md)
