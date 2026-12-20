# RBel project integration

The three projects started at `9485fe0`. Their combined implementation passed verification on `work/rbel-project-integration` and merged into `main` in [PR #18](https://github.com/getworkloop/coworker-protocol/pull/18). [Verification results](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/bel-source-completion/verification.md)

| Project | Implementation branch | Integrated changes |
| --- | --- | --- |
| [Bel source completion](INTENT.md) | `work/bel-source-completion` | Reference reader, printer, and remaining library, primitive streams, CLI and REPL formatting through Bel |
| [Library naming](../rbel-library-naming/INTENT.md) | `work/rbel-library-naming` | `std/field`, qualified RBel public bindings, and qualified CWP and Text Adventuring sketches |
| [Assignment warnings](../rbel-global-assignment-warnings/INTENT.md) | `work/rbel-global-assignment-warnings` | Assignment-source attribution, stable original ownership, `rbel/warn`, and `set-unsafe` |

## Shared interfaces

- `rbel/stderr` is a Bel output stream. `nil` retains Bel’s initial stream behavior. Bel formats warnings and other values, and the host writes the resulting text or bytes.
- The reference has 357 enabling fence changes from `9485fe0`. Every other byte matches the baseline, including block bodies, prose, examples, and expectations.
- Naming preserves internal identifiers required by the frozen reference source. Renaming a public operation includes its host registration, generated forms, examples, and compiler dependencies.
- Assignment metadata tracks the actual writing source through calls and generated forms. Bootstrap setup must not hide later program collisions.

## Verification

The baseline optimized startup-image executable passed 67 tests. The combined runs cover the reference examples and illustrated sessions, focused library and stream cases, assignment warnings, and evaluator, loader, REPL, and startup-image regressions. Check native and WASI execution where the runtime is shared. [Reference coverage](reference-coverage.md) · [Naming results](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-library-naming/verification.md) · [Warning checks](../rbel-global-assignment-warnings/INTENT.md#verification-steps)

Audit compiler source hashes when bundled definitions or fences change, and verify that compiled routines remain available. Startup setup must account for user changes when checking compiler validity. Capture stdout and stderr independently in printing and diagnostic checks.

Randall authorized supporting corrections that leave the reference bodies intact. For virtual-function dispatch, supporting Bel uses the literal’s tag `(cadr f)` in place of the reference evaluator’s unbound `tag`.
