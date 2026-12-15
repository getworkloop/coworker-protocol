# RBel library naming intent

## Purpose

Make the owner and purpose of a global binding apparent from its name. Reduce accidental collisions between libraries while keeping Bel’s shared global environment and ordinary symbol behavior.

## Current State

The standard library supplies `record/get`. Document, reader, REPL, and CLI bindings use `rbel/` across Bel definitions, host registrations, generated forms, and startup images. CWP and Text Adventuring sketches use their respective prefixes and retain their pending status.

The `bel/*` names retain their Bel meanings. Protocol identifiers stay unchanged. The migration’s verification notes list the retained private bootstrap names and the checks run so far. [Implementation plan](../../areas/rbel/implementation-plan.md) · [Naming verification](verification.md)

## End State

Library globals use `/` between the library and name, and kebab-case within each segment:

| Binding belongs to | Convention | Example |
| --- | --- | --- |
| Original Bel | `bel/…` | `bel/map`, `bel/first` |
| RBel lists | No prefix | `map`, `first`, `take` |
| General library additions | `std/…` | `std/io/read-text` |
| Record operations | `record/…` | `record/get` |
| RBel document, REPL, or VM behavior | `rbel/…` | `rbel/warn` |
| Coworker Protocol | `cwp/…` | `cwp/open-session` |
| Text Adventuring | `text-adventuring/…` | `text-adventuring/respond-to-message` |

The prefix describes the operation’s purpose regardless of whether its implementation is Bel or host code. Definitions, callers, host registrations, bundled initialization, examples, and documentation agree on the final names. Local names can stay short. The reader and printer preserve slash-containing symbols as ordinary names.

## Constraints

- Follow the [RBel intent](../../areas/rbel/INTENT.protected.rbel.md). This is a naming convention, not a module system: do not introduce file-private scope, import/export rules, automatic qualification, or a different global lookup model.
- Expose original Bel operations through `bel/*`. RBel can choose its own names and argument order. RBel additions such as `set-unsafe` retain explicitly agreed names; do not prefix them merely because they are new.
- Rename Bel bindings according to ownership and purpose. Do not mechanically replace every matching string, quoted symbol, or path.
- Preserve quoted protocol field keys, resource references, action names such as `respond_to--message`, file names, and other data contracts unless a separate change authorizes them. A quoted symbol used to look up an actual binding must follow that binding’s rename.
- Migrate definitions and their uses together, including host dispatch, primitive registration, bootstrap references, generated forms, startup images, and bundled dependencies where applicable. Keep public bindings distinct from evaluator-internal machinery when choosing final names.
- Preserve behavior other than the agreed binding names. Keep executable examples and pending design sketches consistent with the convention, without activating unfinished runtime behavior.
- Avoid aliases for unpublished experimental names unless a concrete dependency needs compatibility. Preserve publicly shipped or shared dependent workflows, or arrange an explicit migration before removing names they rely on.

## Tradeoffs

Prefer a consistent, inspectable naming convention over namespace machinery. Prefixes reduce likely collisions; the separate [global assignment warnings project](../rbel-global-assignment-warnings/INTENT.md) makes actual cross-file overwrites visible.

Keep renames coherent enough that each published change remains runnable. Start with `field` and its callers, then follow the actual definitions and uses into each library rather than adding a generic namespace framework.

## Judgement Guidance

Use an inventory of actual bindings and call sites to choose names. Treat the examples in this intent as the convention and intended destinations, not evidence that those functions already exist. Rename pending CWP and adventure sketches as sketches; their implementation belongs to their own projects.

Use round trips and complete document load chains to verify names, alongside targeted searches for old binding references. Distinguish stale references from deliberate mentions of historical names or unchanged protocol data. Coordinate with [Bel source completion](../bel-source-completion/INTENT.md) when new definitions become active; naming work does not require completion of unrelated library behavior.

## Escalation Conditions

Raise uncertain ownership of a public binding, a rename that would break a shipped or shared workflow, or a proposal to change protocol identifiers or symbol semantics. Explain the affected caller and the compatibility decision needed. Resolve ordinary naming choices and unpublished sketch updates independently within the convention.

## Verification Steps

- Rename `field` to `record/get` and update its definition, examples, and actual invocation callers. Verify absent keys, defaults, explicit `nil`, first-match behavior, and nested lookup remain correct.
- Check each migrated library’s definitions, references, host registrations, generated forms, and bundled source setup. Confirm intentional old-name removals do not leave unresolved calls.
- Read, evaluate, print, and read back slash-containing symbols. Verify `/` still behaves as Bel arithmetic and symbols retain identity across repeated reads.
- Run representative documents through file loads, CLI expressions, stdin, and the REPL. Confirm dependent definitions are available before use and both fresh startup and restored images use the migrated names.
- Verify quoted protocol keys, action identifiers, resource references, and saved data contracts retain their intended values. Ensure pending sketches remain pending.
- Run applicable Bel, loading, document, CLI, REPL, and startup-image checks; check native and Wasm behavior where shared bindings change. Verify diagnostics use the full new name when assignment warnings are available.

## Activation / Revalidation

Use this intent when introducing or migrating RBel library globals. The project is complete when the agreed library bindings and all relevant callers use the convention, verification passes, and any necessary compatibility paths are documented. Future definitions follow the same convention.

Revisit it if real library use demonstrates that the prefix does not identify ownership clearly or that users need actual module isolation. Those findings do not silently add a module system to this project.

## Appendix

- [Parent RBel intent](../../areas/rbel/INTENT.protected.rbel.md)
- [Implementation plan](../../areas/rbel/implementation-plan.md)
- [Standard library](../../areas/rbel/stdlib.rbel.md)
- [Bel source completion](../bel-source-completion/INTENT.md)
- [Global assignment warnings](../rbel-global-assignment-warnings/INTENT.md)
- [Text Adventuring plan](../cwp-launch/notes.md)
