# Combined verification

The integration build uses the complete reference library, compiled Bel routines, and restored startup images. The native regression executable and native/WASI command-line checks use the same Bel and bootstrap inputs.

| Check | Result |
| --- | --- |
| Reference preservation | 357 enabling fence directives; every other byte matches `9485fe0` |
| Evaluator, loader, REPL, and startup images | 80 tests passed |
| Inline reference examples in source order | All 213 passed |
| Illustrated sessions and standalone examples | All 40 groups passed: 83 prompts in 34 contexts, plus six standalone cases |
| Adjacent legacy expectations | All 13 passed with the documented truthiness interpretation |
| Additional library cases | All 32 passed, including shared and cyclic pair identity, live macro changes, queues, numbers, arrays, and templates |
| WASI library sample | Ten cases passed, covering live function construction, dynamic `do`, shared/cyclic pairs, escaping, and complex numbers |
| Native and WASI streams | Bit I/O, lifecycle, EOF, separate stdout/stderr, and system capability checks passed |
| Native and WASI assignment warnings | Source attribution, original ownership, suppression, and stderr checks passed |
| Compiler generation | Nonempty generated routines include the qualified public entry points |

The 80-test suite and the 213-example test ran separately to avoid duplicating the source-order run. Both used the final runtime with the guarded `fn` and `do` transformers and bounded metadata probes. No reference-body edits were needed. The [coverage account](reference-coverage.md) identifies retained bootstrap equivalents and supporting corrections; [example coverage](example-coverage.md) identifies differences between guide illustrations and the unchanged definitions.

To repeat the checks, build the CLI with `coworkers/rbel-bootstrap/build.sh /path/to/rbel`, build the tests with `coworkers/rbel-bootstrap/build.sh /path/to/tests --test`, run `/path/to/tests`, and run the project’s `check-library.py`, `check-sessions.py`, `check-streams.py`, and `../rbel-global-assignment-warnings/check-warnings.py` against the resulting CLI. Run `check-examples.py --truthiness-illustration --timeout 600 --command /path/to/rbel` for the adjacent legacy expectations. `check-source.py` and `reference-index.py --json` inspect preservation and coverage without executing the library.

Live changes to language helpers can invalidate compiled execution. Interpreted formatting remains correct but can be slow, including error rendering after a program changes globals. General performance work remains separate from this functionality project. WASI explicitly reports subprocess execution as unavailable.
