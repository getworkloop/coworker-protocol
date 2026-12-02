# RBel project integration

The three implementation branches start at `9485fe0`. Each has a separate worktree under the workspace’s `worktrees` directory. The integration branch is `work/rbel-project-integration`.

| Project | Branch | Current work |
| --- | --- | --- |
| [Bel source completion](INTENT.md) | `work/bel-source-completion` | Primitive streams, followed by reference reader/printer activation and remaining library coverage |
| [Library naming](../rbel-library-naming/INTENT.md) | `work/rbel-library-naming` | `std/field`, document and REPL public bindings, protocol and adventure sketches |
| [Assignment warnings](../rbel-global-assignment-warnings/INTENT.md) | `work/rbel-global-assignment-warnings` | Assignment-source attribution, original ownership, collision checks, and explicit overrides |

## Shared interfaces

- `rbel/stderr` will be a stream usable by Bel’s `print`, `prnice`, and `prc`; nil retains Bel’s initial input/output stream behavior. Warning formatting remains Bel code.
- Reference-source activation belongs to Bel completion. The bodies, prose, examples, expectations, and order of `bel.rbel.md` remain unchanged; only enabling fence directives may change.
- Naming preserves internal identifiers required by the frozen reference source. Renaming a public operation includes its host registration, generated forms, examples, and compiler dependencies.
- Assignment metadata tracks the actual writing source through calls and generated forms. Bootstrap setup must not hide later program collisions.

## Verification

The baseline optimized startup-image test executable passed all 67 tests. Before accepting implementation commits, inspect source preservation, run focused behavior checks, then verify the combined evaluator, loader, REPL, and image paths. Check Wasm where shared runtime behavior changes.

Audit compiler source hashes when bundled definitions or fences change. Successful interpreter fallback alone does not establish that the compiled path remains available. End-to-end printing and diagnostic tests must capture stdout and stderr separately.

The `std/field` migration is integrated, including its Pocket Monsters invocation callers. An independent bundled CLI check passed for ordinary lookup, defaults, explicit nil, first-match behavior, and nested records. The primitive stream layer and public RBel document/reader/REPL/CLI naming migration are also integrated. Native and WASI stream checks pass, and all 67 combined optimized tests pass. Reference block bodies remain unchanged. The source-attribution infrastructure and initial reader/printer activation are integrated. Their combined behavior, remaining library coverage, and end-to-end performance remain under verification.

Randall approved a supporting Bel correction for the reference evaluator’s unbound `tag` in virtual-function dispatch: use the literal tag `(cadr f)` without changing `bel.rbel.md`.

The integration candidate now routes command and REPL value formatting through Bel, captures canonical printer bindings, and removes the bespoke Rust value formatter. Generic host output accepts already-rendered character lists. Global warning policy and message construction live in supporting Bel code. These changes remain in draft PR #18 until combined native, WASI, example, and regression checks establish completion.

The current reference comparison reports 355 enabling directives and no other byte changes from `9485fe0`. Supporting corrections may address reference defects without editing the protected source; Randall authorized routine decisions of this kind. All 213 inline reference examples are enabled; their full run, the 13 legacy cases, remaining bootstrap-equivalent checks, and cycle-safe printing are still being verified. Startup setup must preserve compiler validity without bypassing user changes.
