# Frozen macro-cache candidate 5797190: failed retention screen

Source: frozen commit 5797190. Baseline runtime: 9cc3884 at /tmp/rbel-main-9cc3884/rbel. The baseline main docs commit d1b9221 does not change the runtime.

Built native and Wasm runtime/test executables from a clean archive using the trusted checkout's direnv environment. Focused native checks passed: computed-operator regression 1, static-filter tests 3, changed-operand-shape image regression 1, macro-cache tests 14. Both original normal and static computed-operator fixtures report `(old new)` after the fix.

The original component fixture and primary definitions remain unchanged. Pair 0 is excluded as prime; pairs 1–5 alternate execution order. Median results:

| Component | Baseline ms | Candidate ms | Change |
|---|---:|---:|---:|
| Field/read sequence (primary) | 4.237425 | 3.839567 | -9.3891% |
| Literal two-write (primary) | 3.364770 | 3.028517 | -9.9933% |
| Writer (secondary) | 0.997737 | 0.960998 | -3.6822% |
| Withs two-write (secondary) | 20.170340 | 17.663465 | -12.4285% |

Both original primary components must clear at least 10%. This screen fails; do not round literal two-write up or select the secondary withs result as a replacement primary. No long native suite, Wasm execution, independent document confirmation, or real five-pair confirmation was started after this failed screen. The preceding 190-test suite belongs to 6d5ae5b, not this revision.

The generic operand-capture revision correctness fix is independent of cache retention and fixes an existing static-macro bug on the baseline. Its focused regressions are retained separately in the source commit.

Raw component outputs, rows, summary, fixture, runner, focused logs, and build outputs remain in this scratch directory. Executables and build logs are not intended for repository artifact packaging.
