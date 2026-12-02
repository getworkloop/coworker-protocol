# RBel global assignment warnings intent

## Purpose

Make accidental overwrites between loaded files visible while preserving Bel’s shared global environment and interactive redefinition. Give intentional overrides an explicit, searchable form through `unsafeset`.

## Current State

Loaded files share global bindings. The evaluator records the first writer's source on the global binding cell. Bel checks that source when `set`, `def`, or `mac` writes a named global. `unsafeset` skips the diagnostic for its own writes.

The [RBel language guide](../../areas/rbel/rbel.rbel.md#shared-global-assignments) describes attribution for macros, functions, and anonymous submissions. `rbel/warn` renders a message with Bel's printing rules and sends the resulting characters to stderr. Reference helpers that use `where` and pair mutation directly can bypass named assignment diagnostics.

## End State

The first assignment establishing a global binding records its source file as the owner. A later assignment from a different file emits a diagnostic and still assigns the value. The diagnostic names the full symbol and identifies the owner and writing source, with line locations when available. An overwrite does not transfer ownership.

Writes originating in the owning file remain quiet, including when that file is reloaded. A library function that updates its own global is attributed to the source containing the assignment, even when another file calls it. Local, lexical, and dynamic-binding updates do not produce global-redefinition warnings.

`unsafeset` has the assignment behavior of `set` while suppressing the cross-file warning for its own writes. Evaluating its value expressions can still produce warnings from other assignments. Intentional overrides are visible in source without disabling diagnostics for the rest of the program.

## Constraints

- Follow the [RBel intent](../../areas/rbel/INTENT.md). Preserve assignment results, evaluation order, binding precedence, and effects. Warnings neither reject nor silently skip assignments.
- Apply the rule at the shared global-assignment path so `set`, `def`, and `mac` receive the same behavior. Preserve generalized assignment behavior; writing a pair field is not automatically a write to a named global binding.
- Keep warning policy and message construction in Bel. Implement `rbel/warn` using Bel’s printing operations directed to stderr. The host supplies stdin, stdout, stderr, primitive I/O, and source information that execution requires. It writes already-formatted output rather than formatting Bel values or warning messages.
- Keep ownership stable across writes, nested loads, same-file reloads, and startup-image restoration. Recognize the same file consistently when it is reached through different load paths.
- Preserve useful assignment attribution through function calls and macro expansion. Do not mistake the calling file, or a macro implementation’s internal assignment machinery, for the source of every write.
- Define and document source-less REPL and generated-code behavior before relying on the warning. Display uncertainty honestly when no source location is available.
- Keep ordinary startup quiet without exempting all standard-library bindings from later collision warnings. Account for bundled sources, bootstrap initialization, and restored images.

## Tradeoffs

Prefer a warning and an explicit override to new module isolation or access controls. Source ownership explains a collision; it does not grant authority or prevent deliberate mutation. Direct pair mutation remains possible under Bel semantics.

Use the smallest source metadata that produces useful diagnostics. Exact line numbers help when available, but file ownership and the full symbol are the essential information. Avoid duplicate warnings caused solely by internal lowering of one assignment.

## Judgement Guidance

Use two small loaded files to establish the ordinary collision behavior, then vary the writer, binding scope, and assignment form. Verify the resulting value as well as the diagnostic. Keep original ownership after an acknowledged override so a third file does not inherit permission to overwrite quietly.

Choose implementation mechanics independently within these semantics. Resolve routine integration with the reader/printer work and [library naming](../rbel-library-naming/INTENT.md) without waiting for all unrelated Bel definitions to be activated.

## Escalation Conditions

Raise concrete ambiguities in ownership or macro/REPL attribution, proposed changes to assignment semantics, and a proposed move of language policy into the host. Explain the affected program and the behavior a reader would observe. An ambiguity in one source-attribution case need not stop independent printing or ordinary file-assignment work.

## Verification Steps

- Create a global in one file and overwrite it from another through `set`, `def`, and `mac`. Check one useful diagnostic per write, both sources, the full symbol, and successful assignment.
- Check initial assignment, repeated same-file writes, same-file reloads, and alternate paths to the same file. Verify they remain quiet where ownership is unchanged.
- Check local, lexical, and dynamic updates, generalized places, and an owner-defined setter called from another file. Confirm the global warning is limited to named global writes and uses the correct assignment source.
- Exercise macros, nested loads, REPL submissions, and generated assignments under the documented attribution rules. Do not invent a file or line when none is known.
- Check `unsafeset` results, evaluation order, multiple assignments supported by `set`, and warning suppression. A cross-file assignment inside a value expression must still warn. Subsequent ordinary writes must still warn against the original owner.
- Capture stdout and stderr independently. Check warning output through Bel’s printer, quiet startup, and unchanged program results after both fresh initialization and image restoration.
- Run existing Bel, loading, document, CLI, REPL, and startup-image checks; verify native and Wasm behavior where shared execution changes.

[The CLI check](check-warnings.py) accepts either a native RBel executable or a WASI command such as `wasmtime run --dir . /path/to/rbel.wasm`. It captures stdout and stderr separately.

## Verification Results

- Native macOS arm64 and WASI passed the warning matrix at `9a5c0e1`. The checks cover stderr separation, Unicode source names, generalized places, suppression, relative loads in anonymous code, and writes after stderr closes.
- A native PTY run at `9a5c0e1` loaded a file inside `do`, then updated its global from an interactive submission. Stderr identified the file and line and reported the writer as an unknown source. The REPL returned the new value.
- The native AOT-disabled smoke check at `8d6b935` preserved the original owner of rebound built-ins and returned their new values. The WASI stream check at `9c21374` passed byte output, direction, closure, and EOF checks.

## Activation / Revalidation

Use this intent for global assignment diagnostics, ownership metadata, explicit overrides, and `rbel/warn`. Revisit it when a real program shows that source attribution misidentifies an owner or makes ordinary library updates noisy.

This project is complete when the agreed behavior is implemented and verified through supported entry points. Namespace isolation, static analysis, and restricting direct pair mutation remain separate work.

## Appendix

- [Parent RBel intent](../../areas/rbel/INTENT.md)
- [Implementation plan](../../areas/rbel/implementation-plan.md)
- [Bel guide and source](../../areas/rbel/bel.rbel.md)
- [Bel source completion](../bel-source-completion/INTENT.md)
- [Library naming](../rbel-library-naming/INTENT.md)
