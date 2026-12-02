# RBel reader and printer intent

## Purpose

Make Bel’s reader and printer work through RBel, using the checked-in Bel source for language behavior and the host for primitive I/O. Give programs ordinary printing and readable data that can be read back. This supplies the foundation for diagnostic output and later cross-file assignment warnings.

## Current State

The CLI and REPL already read forms and display evaluation results through bootstrap, RBel reader, and host formatting paths. That does not make Bel’s public `read`, `print`, `pr`, and `prn` available: the reference reader and printer remain pending in [bel.rbel.md](../../areas/rbel/bel.rbel.md).

The printer depends on much of the remaining Bel library. Shared-structure detection needs list utilities, mutation, and numeric counters. Number formatting needs arithmetic. Symbol escaping calls `saferead`, which brings in the reader, numeric parsing, and error handling. Character queues depend on queue operations and assignment. Some pending reference definitions have active bootstrap replacements; activating them requires reconciling those roles rather than loading duplicate definitions indiscriminately.

The exact dependency set and missing host primitives still need to be verified. No reader or printer activation has been implemented for this project.

## End State

People and programs can use Bel’s `read`, `print`, `pr`, and `prn` through RBel documents, CLI expressions, and the interactive REPL. Printing handles symbols, escaped strings, characters, Bel numbers, proper and dotted lists, and shared or cyclic pair structure according to the Bel source.

Readable output can be read back with equivalent values and the represented sharing and cycles intact. Objects without a readable representation, such as streams, retain Bel’s documented behavior. Character queues and standard output work; a distinct diagnostic stream is available for later warnings without mixing diagnostics into program output.

The required Bel definitions are active, their applicable examples pass, and existing evaluator, loading, document, REPL, and startup-image behavior continues to work.

## Constraints

- Follow the [RBel intent](../../areas/rbel/INTENT.md). Keep Bel’s source authoritative for reader and printer behavior, including formatting, return values, escaping, numeric representation, and shared-structure notation.
- Keep parsing and formatting in Bel. The host supplies primitive operations, stream handles and lifecycle, and the predefined character information needed to connect Bel characters to stream bits. Do not introduce a separate host printer to satisfy this project.
- Preserve the distinction between `print` for readable objects, `pr` for human-facing messages, and `prn` for data followed by a newline. Verify their actual Bel return values as well as output.
- Reconcile reference definitions with bootstrap replacements explicitly. Keep enough bootstrap machinery to start the evaluator and reader; identify which definitions serve programs and which serve the evaluator itself.
- Activate the dependencies needed for the reader and printer. Unrelated pending library features need not become executable to complete this project.
- Preserve document-order evaluation, pending/example block behavior, source-relative loads, and interactive editing and transcript behavior. Check native and Wasm compatibility when shared runtime or stream representation changes.
- Use captured output, character queues, and disposable files for checks. Standard output and diagnostics must be distinguishable.

## Tradeoffs

Prefer enabling the existing Bel definitions over adding host shortcuts. A larger dependency set is acceptable when it makes those definitions executable and keeps language behavior available in the shared source.

Use the printer as the concrete reason to bring the required library and reader support online. Keep dependency discovery tied to runnable examples rather than making completion depend on a perfect static dependency model.

## Judgement Guidance

Start with exact output into Bel character queues, then exercise primitive stream output and the supported entry points. Use each failure to identify the next missing dependency or semantic mismatch. Check ordinary values first, then escaping, numbers, shared structure, and cycles.

Use existing Bel examples and the same values across reader and printer checks. Test pair identity and mutation when checking sharing; equal-looking printed output alone does not establish that sharing survived. A successful round trip also does not establish that the printed syntax matches Bel, so check representative output directly.

The existing CLI/REPL display paths may remain during activation. Any change to their user-visible formatting or saved-session syntax should be deliberate and verified. General performance optimization belongs to the [performance project](../rbel-performance/INTENT.md); this project may activate and reconcile definitions in `bel.rbel.md` to make language features work.

## Escalation Conditions

Raise disagreements with Bel’s defined behavior, a proposed move of parsing or formatting into the host, or a change to existing document or REPL behavior with Randall. Explain the concrete value or workflow affected.

Resolve character encoding and diagnostic-stream exposure consistently with Bel’s character table and bit I/O before treating stream behavior as settled. Surface unsupported host capabilities rather than silently substituting different output semantics.

## Verification Steps

- Run `read`, `print`, `pr`, and `prn` through documents, CLI expressions, and the REPL. Check results, exact output, and relevant errors.
- Check symbols requiring escaping, strings containing quotes and backslashes, named characters, empty values, proper and dotted lists, and real, rational, negative, and complex Bel numbers.
- Print shared tails, repeated pairs, and cyclic structures. Read the output back and verify both values and pair identity, including mutation visible through shared references.
- Check character queues and primitive stream I/O, including newlines, the initial output stream, diagnostic output, and relevant invalid or closed-stream errors. Keep diagnostics out of captured program output.
- Enable and run applicable examples beside the activated Bel definitions. Keep an inspectable account of bootstrap replacements retained or superseded and any remaining unsupported dependencies.
- Run the existing evaluator, document loading, CLI, REPL, and startup-image checks. Verify newly active definitions are available after both fresh initialization and startup-image restoration. Check native and Wasm behavior where the implementation affects both.

## Activation / Revalidation

Use this intent when enabling the Bel reader, printer, their dependencies, or supporting primitive I/O. Revisit it if the dependency audit exposes a different host boundary or a concrete incompatibility with existing RBel behavior.

Cross-file assignment warnings, `unsafeset`, and library-name migration follow this project under the [RBel implementation plan](../../areas/rbel/implementation-plan.md). They are not required to complete the reader and printer work.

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
