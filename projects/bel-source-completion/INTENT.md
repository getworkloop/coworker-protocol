# Bel source completion intent

## Purpose

Make the full checked-in Bel source executable in RBel. Preserve Paul Graham’s language definitions and examples while supplying the host primitives and bootstrap support needed to run them. Complete the reader and printer as the first milestone, providing ordinary printing, readable data, and the foundation for diagnostic output.

## Current State

The CLI and REPL already read forms and display evaluation results through bootstrap, RBel reader, and host formatting paths. Rust’s `impl Display for Value` in `coworkers/rbel-bootstrap/bootstrap.rs` formats values for CLI output and the REPL’s `display-text` host operation. That does not make Bel’s public `read`, `print`, `pr`, and `prn` available: the reference reader and printer remain pending in [bel.rbel.md](../../areas/rbel/bel.rbel.md).

The printer depends on much of the remaining Bel library. Shared-structure detection needs list utilities, mutation, and numeric counters. Number formatting needs arithmetic. Symbol escaping calls `saferead`, which brings in the reader, numeric parsing, and error handling. Character queues depend on queue operations and assignment. Some pending reference definitions have active bootstrap replacements; activating them requires reconciling those roles rather than loading duplicate definitions indiscriminately.

The remaining source also defines library operations beyond the reader and printer, including iteration, sorting, random values, file helpers, arrays, tables, and templates. The dependency set, missing primitives, and behavior of bootstrap replacements still need a complete audit. This project is planned; no new Bel definitions have been activated under it.

## End State

Every reference definition in [bel.rbel.md](../../areas/rbel/bel.rbel.md) works in RBel, either through the Bel definition itself or an explicitly documented and behaviorally verified bootstrap equivalent. The source’s executable examples pass. Any reference ambiguity or incompatibility is resolved explicitly; marking unsupported behavior as pending does not establish completion.

Coworkers can use Bel’s `read`, `print`, `pr`, and `prn` through RBel documents, CLI expressions, and the interactive REPL. Printing handles symbols, escaped strings, characters, Bel numbers, proper and dotted lists, and shared or cyclic pair structure according to the Bel source.

Readable output can be read back with equivalent values and the represented sharing and cycles intact. Objects without a readable representation, such as streams, retain Bel’s documented behavior. Character queues and standard output work; a distinct diagnostic stream is available for later warnings without mixing diagnostics into program output.

Rust exposes stdin, stdout, stderr, and generic primitive stream I/O. Bel formats values for program output, CLI results, REPL display and saved transcripts, and diagnostics that contain Bel values. The bespoke Rust value printer and REPL `display-text` value-formatting operation have been removed. The host writes already-formatted text or bytes without interpreting Bel objects.

Required host primitives work through the supported entry points. Existing evaluator, loading, document, REPL, and startup-image behavior continues to work. The implementation remains an execution of Graham’s Bel source rather than a redesign of the language.

## Constraints

- In `areas/rbel/bel.rbel.md`, change only RBel fence directives needed to enable existing blocks, such as removing `pending` or making a definition available to programs. Preserve block bodies, Graham’s prose, examples, expected results, and their order. Do not rewrite, rename, optimize, repair, or add definitions in this file. This restriction applies to changes from the project’s starting revision; it does not authorize reverting earlier edits.
- Prefer implementation changes in the VM, supporting Bel/bootstrap files, host primitives, loader, or test harness, following the same general approach as the optimization work. For this functionality project, edits to `areas/rbel/rbel.rbel.md` are allowed when needed for RBel setup, integration, or executable behavior. Keep them focused and preserve document semantics; they do not require a special exception merely because of the file. The stricter performance-project restriction remains in effect for optimization work. A verified bootstrap equivalent does not authorize editing the reference body or weakening its examples. If an apparent reference bug or incompatibility requires a source-body change, show the exact case to Randall and obtain an explicit exception before changing it.
- Follow the [RBel intent](../../areas/rbel/INTENT.md). Keep Bel’s source authoritative for language behavior, including evaluation, binding, mutation, control flow, library operations, formatting, numeric representation, and shared-structure notation.
- Keep parsing and formatting in Bel. The host supplies primitive operations, stream handles and lifecycle, and the predefined character information needed to connect Bel characters to stream bits. Remove the existing bespoke Rust value printer as Bel’s printer becomes available; do not retain or introduce another host path for formatting Bel objects. Host-originated plain-text failures may still be reported without a functioning evaluator, but must not require an alternate Bel value printer.
- Preserve the distinction between `print` for readable objects, `pr` for human-facing messages, and `prn` for data followed by a newline. Verify their actual Bel return values as well as output.
- Reconcile reference definitions with bootstrap replacements explicitly. Keep enough bootstrap machinery to start the evaluator and reader; identify which definitions serve programs and which serve the evaluator itself.
- Cover the whole reference source, including definitions after the printer. Features outside the reader/printer dependency chain may follow the first milestone, but remain part of project completion. Distinguish executable examples from illustrative fragments and alternate definitions so examples are checked in their intended context.
- Preserve document-order evaluation, pending/example block behavior, source-relative loads, and interactive editing and transcript behavior. Check native and Wasm compatibility when shared runtime or stream representation changes.
- Use captured output, character queues, and disposable files for checks. Standard output and diagnostics must be distinguishable.

## Tradeoffs

Prefer enabling the existing Bel definitions over adding host shortcuts. A larger dependency set is acceptable when it makes those definitions executable and keeps language behavior available in the shared source.

Use the reader and printer as the first concrete milestone while retaining completion of the whole source as the finish line. Keep dependency discovery tied to runnable examples rather than making completion depend on a perfect static dependency model.

## Milestones

1. **Establish coverage.** Identify reference definitions, their active or pending state, bootstrap equivalents, and missing primitives. Separate ordinary program bindings from evaluator-internal definitions. Account for each definition and applicable example without treating raw fence counts as proof of coverage.
2. **Complete the reader and printer.** Enable their dependencies, verify exact queue output and read-back behavior, wire primitive streams, and exercise `read`, `print`, `pr`, and `prn` through the supported entry points. Keep shared and cyclic structure intact. Route CLI and REPL value output through Bel and remove the Rust formatter and its host formatting entry points.
3. **Complete the remaining library.** Bring the definitions outside that dependency chain online, including the operations after the printer. Verify the applicable source examples and add focused checks where examples do not establish the behavior.
4. **Verify full-source execution.** Confirm every definition has a working path, resolve outstanding differences, and run the source examples and existing RBel checks from fresh startup and restored images.

## Judgement Guidance

Start with exact output into Bel character queues, then exercise primitive stream output and the supported entry points. Use each failure to identify the next missing dependency or semantic mismatch. Check ordinary values first, then escaping, numbers, shared structure, and cycles.

Use existing Bel examples and the same values across reader and printer checks. Test pair identity and mutation when checking sharing; equal-looking printed output alone does not establish that sharing survived. A successful round trip also does not establish that the printed syntax matches Bel, so check representative output directly.

The existing Rust formatter may serve intermediate activation steps, but its removal is required for completion. Keep REPL layout and transcript assembly in Bel, using the Bel printer for object syntax. Identify bootstrap diagnostics and test assertions that currently format values in Rust and move their value formatting to Bel or use structural checks. Verify deliberate changes from the old host rendering to Bel’s defined syntax, including saved-session read-back. General performance optimization belongs to the [performance project](../rbel-performance/INTENT.md); this project may enable existing blocks in `bel.rbel.md` through fence-directive changes only. Reconcile bootstrap replacements in supporting files without modifying reference bodies.

## Escalation Conditions

Raise disagreements with Bel’s defined behavior, a proposed move of parsing or formatting into the host, or a change to existing document or REPL behavior with Randall. Explain the concrete value or workflow affected.

Resolve character encoding and diagnostic-stream exposure consistently with Bel’s character table and bit I/O before treating stream behavior as settled. Surface unsupported host capabilities rather than silently substituting different output semantics.

## Verification Steps

- Compare `bel.rbel.md` against the project’s starting revision. Confirm every change is an enabling fence-directive edit and that block bodies, prose, examples, expectations, and order are unchanged, except for any explicit source-change exception approved by Randall.
- Account for every reference definition and executable example. Run active definitions in their intended order and examples in the context they require. Record the evidence for retained bootstrap equivalents and resolve every remaining unsupported case before declaring the project complete.
- Check the remaining library, including control and iteration forms, generalized assignment, arithmetic, random-value constraints, file helpers, arrays, tables, and templates. Verify observable results, mutation and identity, errors, and effects as defined by the source.
- Run `read`, `print`, `pr`, and `prn` through documents, CLI expressions, and the REPL. Check results, exact output, and relevant errors.
- Check symbols requiring escaping, strings containing quotes and backslashes, named characters, empty values, proper and dotted lists, and real, rational, negative, and complex Bel numbers.
- Print shared tails, repeated pairs, and cyclic structures. Read the output back and verify both values and pair identity, including mutation visible through shared references.
- Check character queues and primitive stream I/O, including stdin, stdout, stderr, newlines, the initial output stream, and relevant invalid or closed-stream errors. Keep diagnostics out of captured program output.
- Verify that CLI results, REPL display, saved transcripts, and diagnostics containing values use Bel formatting. Confirm the bespoke Rust value formatter and `display-text` host formatting path are removed, including test and error-formatting dependencies. Check that startup failures can still report plain-text errors without invoking the Bel printer.
- Enable and run applicable examples beside the activated Bel definitions. Keep an inspectable account of bootstrap replacements retained or superseded and any remaining unsupported dependencies.
- Run the existing evaluator, document loading, CLI, REPL, and startup-image checks. Verify newly active definitions are available after both fresh initialization and startup-image restoration. Check native and Wasm behavior where the implementation affects both.

## Activation / Revalidation

Use this intent when bringing any remaining Bel reference definitions or supporting host primitives online. Revisit it if the coverage audit exposes a different host boundary, a reference ambiguity, or a concrete incompatibility with existing RBel behavior.

[Global assignment warnings](../rbel-global-assignment-warnings/INTENT.md), including `unsafeset` and `rbel/warn`, and [library naming](../rbel-library-naming/INTENT.md) have dedicated follow-up intents under the [RBel implementation plan](../../areas/rbel/implementation-plan.md). They are separate from Bel source completion and may build on the reader/printer milestone without waiting for unrelated library activation.

## Appendix

- [Parent RBel intent](../../areas/rbel/INTENT.md)
- [Bel guide and source](../../areas/rbel/bel.rbel.md)
- [Implementation plan](../../areas/rbel/implementation-plan.md)
- [CLI behavior](../../areas/rbel/cli.rbel.md)
- [Current RBel reader](../../areas/rbel/repl-reader.rbel.md)
- [REPL](../../areas/rbel/repl.rbel.md)
- [Language checks](../../areas/rbel/tests.rbel.md)
- [Host implementation](../../coworkers/rbel-bootstrap/README.md)
- [Text Adventuring plan](../cwp-launch/notes.md)
